//! Read raw Git blobs. Checkout filters, export-ignore, unstaged changes and
//! untracked build artifacts must not decide which code the guard checks.
use super::{invalid, relative};
use crate::host;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tempfile::TempDir;

fn git(args: &[&str]) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("--no-replace-objects").args(args);
    cmd
}

fn read(args: &[&str]) -> io::Result<String> {
    output(git(args))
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

pub fn line(args: &[&str]) -> io::Result<String> {
    Ok(read(args)?.trim_end_matches(['\r', '\n']).to_owned())
}

pub fn root() -> io::Result<PathBuf> {
    if !line(&["rev-parse", "--show-prefix"])?.is_empty() {
        return Err(invalid("Run GDD Guard from the Git worktree root."));
    }
    Ok(PathBuf::from(line(&[
        "rev-parse",
        "--path-format=absolute",
        "--git-common-dir",
    ])?)
    .join("gdd-guard"))
}

pub fn branch() -> io::Result<String> {
    line(&["rev-parse", "--abbrev-ref", "HEAD"])
}

pub fn resolve(revision: &str) -> io::Result<String> {
    line(&[
        "rev-parse",
        "--verify",
        "--end-of-options",
        &format!("{revision}^{{commit}}"),
    ])
}

pub fn changed(base: &str, tree: &str) -> io::Result<Vec<String>> {
    Ok(read(&[
        "diff-tree",
        "--no-commit-id",
        "-r",
        "--no-renames",
        "--name-only",
        "-z",
        base,
        tree,
    ])?
    .split_terminator('\0')
    .map(str::to_owned)
    .collect())
}

pub fn ancestor(base: &str, commit: &str) -> io::Result<bool> {
    match git(&["merge-base", "--is-ancestor", base, commit])
        .status()?
        .code()
    {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(io::Error::other(
            "Could not compare the candidate and target commits.",
        )),
    }
}

#[derive(serde::Serialize, PartialEq)]
pub struct Candidate {
    pub commit: Option<String>,
    pub tree: String,
}

impl Candidate {
    pub fn capture(revision: Option<&str>) -> io::Result<Self> {
        let commit = revision.map(resolve).transpose()?;
        let tree = match &commit {
            Some(commit) => line(&["rev-parse", &format!("{commit}^{{tree}}")])?,
            None => line(&["write-tree"])?,
        };
        Ok(Self { commit, tree })
    }

    pub fn materialize(&self) -> io::Result<Snapshot> {
        self.export(git(&[]), git(&[]), &[])
    }

    /// Resolve once and read raw blobs independently of the caller's Git index.
    pub fn from_repository(
        path: &Path,
        revision: &str,
        paths: &[String],
    ) -> io::Result<(String, Snapshot)> {
        let command = || {
            let mut cmd = git(&["--literal-pathspecs"]);
            cmd.current_dir(path);
            for (name, _) in std::env::vars_os() {
                if name.to_string_lossy().starts_with("GIT_") {
                    cmd.env_remove(name);
                }
            }
            cmd
        };
        let mut prefix = command();
        prefix.args(["rev-parse", "--show-prefix"]);
        if !output(prefix)?.trim_end_matches(['\r', '\n']).is_empty() {
            return Err(invalid("Expected the Git repository root."));
        }
        let resolve = |spec: &str| {
            let mut cmd = command();
            cmd.args(["rev-parse", "--verify", "--end-of-options", spec]);
            output(cmd).map(|s| s.trim().to_owned())
        };
        let commit = resolve(&format!("{revision}^{{commit}}"))?;
        let candidate = Self {
            commit: None,
            tree: resolve(&format!("{commit}^{{tree}}"))?,
        };
        Ok((commit, candidate.export(command(), command(), paths)?))
    }

    fn export(
        &self,
        mut list: Command,
        mut blobs: Command,
        paths: &[String],
    ) -> io::Result<Snapshot> {
        list.args(["ls-tree", "-rz", "--full-tree", &self.tree, "--"])
            .args(paths);
        let entries = output(list)?;
        let dir = tempfile::Builder::new().prefix("gdd-tree-").tempdir()?;
        let mut batch = blobs
            .args(["cat-file", "--batch"])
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
                if !paths.is_empty() && paths.binary_search_by(|p| p.as_str().cmp(name)).is_err() {
                    continue;
                }
                let fields: Vec<_> = header.split_whitespace().collect();
                let [mode @ ("100644" | "100755"), "blob", oid] = fields.as_slice() else {
                    return Err(invalid(format!(
                        "Guard requires regular files. Unsupported Git entry {name}."
                    )));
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

pub struct Snapshot {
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
