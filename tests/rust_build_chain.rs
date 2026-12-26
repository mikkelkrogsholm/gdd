//! Exercise the real Cargo boundary on a tiny offline package.
#![cfg(unix)]
#[path = "fixtures/architecture_build.rs"]
mod build;
use std::{fs, path::Path, process::Command};

fn fixture() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    for path in ["src", "tests", "verification"] {
        fs::create_dir(root.join(path)).unwrap();
    }
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='gdd'\nversion='0.1.0'\nedition='2024'\n[workspace]\n",
    )
    .unwrap();
    fs::write(root.join("src/lib.rs"), "").unwrap();
    fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
    fs::write(root.join("tests/probe.rs"), "#[test] fn probe() {}").unwrap();
    assert!(
        Command::new(env!("CARGO"))
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()
            .unwrap()
            .success()
    );
    tmp
}

#[test]
fn cargo_target_alias_cannot_replace_the_reviewed_source() {
    let tmp = fixture();
    let root = tmp.path();
    let manifest = root.join("Cargo.toml");
    fs::write(
        &manifest,
        fs::read_to_string(&manifest).unwrap()
            + "\n[[test]]\nname='probe'\npath='verification/alternate.rs'\n",
    )
    .unwrap();
    fs::write(
        root.join("verification/alternate.rs"),
        "#[test] fn probe() {}",
    )
    .unwrap();
    let err = std::panic::catch_unwind(|| build::compile(root, &["tests/probe.rs"])).unwrap_err();
    assert!(
        err.downcast_ref::<String>()
            .unwrap()
            .contains("Redirected Cargo target probe")
    );
}

fn run(root: &Path) -> (String, bool) {
    let (_dir, targets) = build::compile(root, &["tests/probe.rs"]);
    let test = &targets["tests/probe.rs"];
    test.check();
    let output = Command::new(&test.executable)
        .args(["--exact", "probe"])
        .output()
        .unwrap();
    test.check();
    let log = String::from_utf8(output.stdout).unwrap();
    assert!(log.contains("test probe ..."));
    if !output.status.success() {
        assert!(log.contains("unexpected stale success"));
    }
    (test.sha256.clone(), output.status.success())
}

#[test]
fn preserved_timestamp_cannot_hide_a_failure() {
    let tmp = fixture();
    let root = tmp.path();
    let source = root.join("tests/probe.rs");
    let time = source.metadata().unwrap().modified().unwrap();
    let (good, passed) = run(root);
    assert!(passed);
    fs::write(
        &source,
        r#"#[test] fn probe() {panic!("unexpected stale success")}"#,
    )
    .unwrap();
    fs::File::open(&source).unwrap().set_modified(time).unwrap();
    assert_eq!(source.metadata().unwrap().modified().unwrap(), time);
    let (bad, passed) = run(root);
    assert!(!passed);
    assert_ne!(good, bad);
}

#[test]
fn retained_inputs_are_bounded_and_link_free() {
    use gdd::host::retained_file;
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let real = root.join("real");
    fs::create_dir(&real).unwrap();
    let path = real.join("review.json");
    let file = fs::File::create(&path).unwrap();
    file.set_len(8 * 1024 * 1024).unwrap();
    assert_eq!(retained_file(&path).unwrap().len(), 8 * 1024 * 1024);
    symlink(&real, root.join("alias")).unwrap();
    symlink(&path, root.join("leaf")).unwrap();
    assert!(retained_file(&root.join("alias/review.json")).is_err());
    assert!(retained_file(&root.join("leaf")).is_err());
    file.set_len(8 * 1024 * 1024 + 1).unwrap();
    assert!(retained_file(&path).is_err());
}
