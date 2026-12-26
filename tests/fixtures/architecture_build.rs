//! Resolve reviewed Cargo targets before compiling and bind the actual artifacts.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Artifact {
    pub package: String,
    pub target: String,
    pub kind: String,
    pub source: String,
    pub executable: PathBuf,
    pub sha256: String,
}

impl Artifact {
    pub fn check(&self) {
        assert_eq!(
            digest(&self.executable),
            self.sha256,
            "Changed executable for {}",
            self.source
        );
    }
}

fn digest(path: &Path) -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    std::io::copy(&mut fs::File::open(path).unwrap(), &mut hash).unwrap();
    format!("{:x}", hash.finalize())
}

pub type Artifacts = BTreeMap<String, Artifact>;

#[derive(Deserialize)]
struct Target {
    kind: Vec<String>,
    name: String,
    src_path: PathBuf,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    manifest_path: PathBuf,
    targets: Vec<Target>,
}

#[derive(Deserialize)]
struct Workspace {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
#[serde(tag = "reason")]
enum Message {
    #[serde(rename = "compiler-artifact")]
    Artifact {
        package_id: String,
        target: Target,
        executable: Option<PathBuf>,
        fresh: bool,
    },
    #[serde(other)]
    Other,
}

fn cargo(root: &Path) -> Command {
    let mut cmd = Command::new(env!("CARGO"));
    cmd.current_dir(root)
        .env_remove("RUSTC_WRAPPER")
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .env("CARGO_INCREMENTAL", "0");
    cmd
}

fn output(cmd: &mut Command) -> Vec<u8> {
    let out = cmd.output().unwrap();
    assert!(
        out.status.success(),
        "{cmd:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

type Key = (String, String);

fn metadata(root: &Path, tests: &[&str]) -> (String, BTreeMap<Key, String>) {
    let bytes = output(cargo(root).args([
        "metadata",
        "--offline",
        "--locked",
        "--format-version",
        "1",
        "--no-deps",
    ]));
    let ws: Workspace = serde_json::from_slice(&bytes).unwrap();
    let pkg = ws
        .packages
        .into_iter()
        .find(|p| p.manifest_path == root.join("Cargo.toml"))
        .unwrap();
    assert_eq!(pkg.name, "gdd");
    let mut wanted: BTreeMap<Key, String> = BTreeMap::from([
        (("lib".into(), "gdd".into()), "src/lib.rs".to_string()),
        (("bin".into(), "gdd".into()), "src/main.rs".to_string()),
    ]);
    for &path in tests {
        let name = path
            .strip_prefix("tests/")
            .unwrap()
            .strip_suffix(".rs")
            .unwrap();
        assert!(
            wanted
                .insert(("test".into(), name.into()), path.into())
                .is_none()
        );
    }
    for ((kind, name), path) in &wanted {
        let mut matches = pkg
            .targets
            .iter()
            .filter(|t| t.name == *name && t.kind.len() == 1 && t.kind[0] == *kind);
        let actual = matches.next().expect("Missing reviewed Cargo target");
        assert_eq!(
            actual.src_path,
            root.join(path),
            "Redirected Cargo target {name}"
        );
        assert!(matches.next().is_none(), "Ambiguous Cargo target {name}");
    }
    (pkg.id, wanted)
}

/// The caller keeps this private directory alive until the last test has exited.
pub fn compile(root: &Path, tests: &[&str]) -> (tempfile::TempDir, Artifacts) {
    let root = root.canonicalize().unwrap();
    let (package, mut wanted) = metadata(&root, tests);
    let temp = tempfile::tempdir().unwrap();
    let build = temp.path().canonicalize().unwrap();
    let mut cmd = cargo(&root);
    cmd.env("CARGO_TARGET_DIR", &build)
        .env("CARGO_BUILD_BUILD_DIR", build.join("build"))
        .args([
            "test",
            "--offline",
            "--locked",
            "-p",
            "gdd",
            "--no-run",
            "--message-format=json-render-diagnostics",
            "--lib",
        ]);
    for (kind, name) in wanted.keys() {
        if kind == "test" {
            cmd.args(["--test", name]);
        }
    }
    let mut artifacts = Artifacts::new();
    let mut paths = BTreeSet::new();
    for line in output(&mut cmd)
        .split(|b| *b == b'\n')
        .filter(|l| !l.is_empty())
    {
        let Message::Artifact {
            package_id,
            target,
            executable: Some(path),
            fresh,
        } = serde_json::from_slice(line).unwrap()
        else {
            continue;
        };
        if package_id != package {
            continue;
        }
        let [kind] = target.kind.as_slice() else {
            continue;
        };
        let key = (kind.clone(), target.name.clone());
        let Some(source) = wanted.remove(&key) else {
            continue;
        };
        assert_eq!(target.src_path, root.join(&source));
        let executable = path.canonicalize().unwrap();
        assert!(
            !fresh && executable.starts_with(&build) && paths.insert(executable.clone()),
            "Unverified build output for {source}"
        );
        artifacts.insert(
            source.clone(),
            Artifact {
                package: package.clone(),
                target: target.name,
                kind: kind.clone(),
                source,
                sha256: digest(&executable),
                executable,
            },
        );
    }
    assert!(wanted.is_empty(), "Missing compiled targets: {wanted:?}");
    (temp, artifacts)
}
