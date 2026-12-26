//! Read immutable Git trees and raw blobs without applying checkout filters.
use crate::host;
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use tempfile::TempDir;

fn invalid(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, error.to_string())
}

pub(crate) fn relative(name: &str) -> io::Result<()> {
    if name.contains(['\\', '\0', ':'])
        || name
            .split('/')
            .any(|p| matches!(p, "" | "." | "..") || p.eq_ignore_ascii_case(".git"))
    {
        return Err(invalid(format!(
            "Expected a repository-relative path: {name:?}."
        )));
    }
    Ok(())
}

/// The active repository inherits the hook's index. An explicitly named
/// repository must resolve every command independently of the caller's Git state.
#[derive(Clone, Copy)]
pub(crate) enum Repository<'a> {
    Active,
    Named(&'a Path),
}

impl Repository<'_> {
    pub fn command(self, args: &[&str]) -> Command {
        let mut cmd = Command::new("git");
        cmd.arg("--no-replace-objects");
        if let Self::Named(path) = self {
            cmd.current_dir(path).arg("--literal-pathspecs");
            for (name, _) in std::env::vars_os() {
                if name.to_string_lossy().starts_with("GIT_") {
                    cmd.env_remove(name);
                }
            }
        }
        cmd.args(args);
        cmd
    }

    pub fn read(self, args: &[&str]) -> io::Result<String> {
        output(self.command(args))
    }

    pub fn line(self, args: &[&str]) -> io::Result<String> {
        Ok(self.read(args)?.trim_end_matches(['\r', '\n']).to_owned())
    }

    pub fn commit(self, revision: &str) -> io::Result<String> {
        self.line(&[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{revision}^{{commit}}"),
        ])
    }

    fn tree(self, commit: &str) -> io::Result<String> {
        self.line(&[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{commit}^{{tree}}"),
        ])
    }

    fn export(self, tree: &str, paths: Option<&BTreeSet<String>>) -> io::Result<Snapshot> {
        let mut list = self.command(&["ls-tree", "-rz", "--full-tree", tree, "--"]);
        if let Some(paths) = paths {
            for name in paths {
                relative(name)?;
            }
            list.args(paths);
        }
        let entries = output(list)?;
        if !entries.is_empty() && !entries.ends_with('\0') {
            return Err(invalid("Incomplete Git tree listing."));
        }
        let dir = tempfile::Builder::new().prefix("gdd-tree-").tempdir()?;
        let mut batch = self
            .command(&["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut output = BufReader::new(batch.stdout.take().unwrap());
        let mut input = batch.stdin.take().unwrap();
        let mut files = Vec::new();
        let result = (|| {
            for entry in entries.split_terminator('\0') {
                let (header, name) = entry
                    .split_once('\t')
                    .ok_or_else(|| invalid("Bad tree entry."))?;
                // ls-tree also lists descendants when a named file is a directory.
                if paths.is_some_and(|paths| !paths.contains(name)) {
                    continue;
                }
                let fields: Vec<_> = header.split_whitespace().collect();
                let [mode @ ("100644" | "100755"), "blob", oid] = fields.as_slice() else {
                    return Err(invalid(format!("Expected a regular Git file at {name}.")));
                };
                relative(name)?;
                let dest = dir.path().join(name);
                fs::create_dir_all(dest.parent().unwrap())?;
                let mut file = fs::File::create_new(&dest)?;
                writeln!(input, "{oid}")?;
                let mut response = String::new();
                output.read_line(&mut response)?;
                let size: u64 = response
                    .trim_end()
                    .strip_prefix(&format!("{oid} blob "))
                    .ok_or_else(|| invalid("Git blob unavailable."))?
                    .parse()
                    .map_err(invalid)?;
                let mut newline = [0];
                if io::copy(&mut output.by_ref().take(size), &mut file)? != size
                    || output.read_exact(&mut newline).is_err()
                    || newline[0] != b'\n'
                {
                    return Err(invalid("Incomplete Git blob."));
                }
                #[cfg(unix)]
                if *mode == "100755" {
                    use std::os::unix::fs::PermissionsExt;
                    file.set_permissions(fs::Permissions::from_mode(0o755))?;
                }
                files.push(name);
            }
            Ok(())
        })();
        drop(input);
        drop(output);
        let status = batch.wait()?;
        result?;
        if !status.success() {
            return Err(io::Error::other("Git failed to export the candidate tree."));
        }
        let code = host::snapshot_code(dir.path(), &files)?;
        Ok(Snapshot { dir, code })
    }
}

fn output(mut command: Command) -> io::Result<String> {
    let output = command.output()?;
    if !output.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    String::from_utf8(output.stdout).map_err(invalid)
}

/// Commit or active index selected in the current repository.
#[derive(serde::Serialize, PartialEq)]
pub(crate) struct Candidate {
    pub commit: Option<String>,
    pub tree: String,
}

impl Candidate {
    pub fn capture(revision: Option<&str>) -> io::Result<Self> {
        let repo = Repository::Active;
        let commit = revision.map(|rev| repo.commit(rev)).transpose()?;
        let tree = match &commit {
            Some(commit) => repo.tree(commit)?,
            None => repo.line(&["write-tree"])?,
        };
        Ok(Self { commit, tree })
    }

    pub fn materialize(&self) -> io::Result<Snapshot> {
        Repository::Active.export(&self.tree, None)
    }
}

/// Resolve a branch once so subsequent selections use the same tree.
pub(crate) struct PinnedCommit<'a> {
    repo: Repository<'a>,
    pub commit: String,
    tree: String,
}

impl<'a> PinnedCommit<'a> {
    pub fn open(root: &'a Path, revision: &str) -> io::Result<Self> {
        let repo = Repository::Named(root);
        if !repo.line(&["rev-parse", "--show-prefix"])?.is_empty() {
            return Err(invalid("Expected the Git repository root."));
        }
        let commit = repo.commit(revision)?;
        let tree = repo.tree(&commit)?;
        Ok(Self { repo, commit, tree })
    }

    pub fn select(&self, paths: &BTreeSet<String>) -> io::Result<Selection> {
        if paths.is_empty() {
            return Err(invalid("Select at least one repository file."));
        }
        let available = self.repo.export(&self.tree, Some(paths))?;
        // ls-tree silently omits paths absent from the selected tree.
        let missing = paths
            .iter()
            .filter(|name| !available.code.files.contains_key(*name))
            .cloned()
            .collect();
        Ok(Selection { available, missing })
    }
}

/// Callers may retain unaffected files but must report missing paths.
pub(crate) struct Selection {
    pub available: Snapshot,
    pub missing: Vec<String>,
}

pub(crate) struct Snapshot {
    dir: TempDir,
    pub code: host::CodeSnapshot,
}

impl Snapshot {
    pub fn root(&self) -> &Path {
        self.dir.path()
    }

    pub fn unchanged(&self) -> io::Result<bool> {
        let files = self
            .code
            .files
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>();
        Ok(host::snapshot_code(self.root(), &files)? == self.code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_selections_survive_branch_and_checkout_changes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let git = |args: &[&str]| {
            let mut command = Command::new("git");
            for (key, _) in std::env::vars_os() {
                if key.to_string_lossy().starts_with("GIT_") {
                    command.env_remove(key);
                }
            }
            let output = command
                .current_dir(root)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", root.join("empty.gitconfig"))
                .args([
                    "-c",
                    "user.name=Snapshot test",
                    "-c",
                    "user.email=test@example.invalid",
                ])
                .args(args)
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            String::from_utf8(output.stdout).unwrap().trim().to_owned()
        };
        let literal = "file[1].txt";
        let file = root.join(literal);
        git(&["init", "-q", "-b", "selected"]);
        fs::write(root.join(".gitattributes"), "*.txt text eol=lf\n").unwrap();
        fs::write(&file, b"first\n").unwrap();
        fs::write(root.join("file1.txt"), b"unrelated\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "Initial"]);
        let commit = git(&["rev-parse", "HEAD"]);
        let tree = git(&["rev-parse", "HEAD^{tree}"]);
        let blob = git(&["rev-parse", &format!("HEAD:{literal}")]);
        let pin = PinnedCommit::open(root, "selected").unwrap();
        assert_eq!(pin.commit, commit);
        assert_eq!(pin.tree, tree);
        let first = pin
            .select(&BTreeSet::from([".gitattributes".into()]))
            .unwrap();
        assert!(first.missing.is_empty());

        fs::write(root.join(".git/info/attributes"), "*.txt text eol=crlf\n").unwrap();
        fs::remove_file(&file).unwrap();
        git(&["checkout-index", "-f", "--", literal]);
        assert_eq!(fs::read(&file).unwrap(), b"first\r\n");
        fs::write(&file, b"second\r\n").unwrap();
        git(&["commit", "-qam", "Move selected"]);
        assert_ne!(git(&["rev-parse", "selected"]), commit);

        let paths = BTreeSet::from([literal.to_owned()]);
        let second = pin.select(&paths).unwrap();
        assert!(second.missing.is_empty());
        assert_eq!(second.available.code.files.len(), 1);
        assert_eq!(
            fs::read(second.available.root().join(literal)).unwrap(),
            b"first\n"
        );
        for invalid in ["../other", ".Git/config", "/outside", ":(glob)**"] {
            assert!(pin.select(&BTreeSet::from([invalid.to_owned()])).is_err());
        }

        // Even a readable working copy cannot replace a missing object.
        fs::remove_file(root.join(".git/objects").join(&blob[..2]).join(&blob[2..])).unwrap();
        assert!(pin.select(&paths).is_err());
    }
}
