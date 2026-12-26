//! Host-only integration test against the repository's actual Cargo workspace.
//! Both invocations of GDD run with an empty executable search path.
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::Command;

const EXAMPLE: &str = "verification/architecture/layers";
fn load(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn write(path: &Path, data: &Value) {
    fs::write(path, serde_json::to_vec_pretty(data).unwrap()).unwrap();
}

fn cargo(args: &[&str]) -> Vec<u8> {
    let out = Command::new(env!("CARGO")).args(args).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

fn cli(dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_gdd"));
    command.env("PATH", dir.join("no-programs"));
    command
}

fn observe(dir: &Path, model: &Path, code: i32) -> Value {
    let output = cli(dir)
        .arg("check-code")
        .arg(model)
        .arg("--root")
        .arg(dir.join("copy"))
        .args([
            "--implementation",
            "implementation.gdd",
            "--scope",
            "rule.headless",
            "--profile",
            "rust-package-declarations/0.1",
            "--capture",
        ])
        .arg(dir.join("capture.json"))
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(code),
        "{} {}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn reverse(dir: &Path) {
    let policy_file = dir.join("boundary.json");
    let mut policy = load(&policy_file);
    policy["from"] = json!("component.viewer");
    policy["to"] = json!("component.core");
    write(&policy_file, &policy);
    let path = dir.join("gdd.json");
    let mut model = load(&path);
    model["sources"]["source.policy"]["revision"]["sha256"] =
        json!(gdd::sha256(&fs::read(policy_file).unwrap()));
    model["nodes"]["rule.headless"]["rule"]["statement"] =
        json!("Counterexample. The viewer may not declare a path to the core.");
    write(&path, &model);
    let revision = gdd::bundle::load_model_only(&path)
        .snapshot()
        .unwrap()
        .revision
        .clone();
    let ledger = dir.join("records.json");
    let mut doc = load(&ledger);
    for record in doc["records"].as_object_mut().unwrap().values_mut() {
        record["spec_revision"] = json!(revision);
    }
    write(&ledger, &doc);
}

#[test]
#[ignore = "trusted local Cargo workspace with the five GDD members"]
fn gdd_core_is_headless_and_the_inverted_ban_has_a_real_witness() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let meta = dir.join("metadata.json");
    let raw = cargo(&[
        "metadata",
        "--offline",
        "--locked",
        "--format-version",
        "1",
        "--no-deps",
    ]);
    fs::write(&meta, &raw).unwrap();
    let version = String::from_utf8(cargo(&["--version"])).unwrap();
    let capture = dir.join("capture.json");
    let result = cli(dir)
        .args(["capture-cargo", "--root", ".", "--metadata"])
        .arg(&meta)
        .args(["--cargo-version", version.trim(), "--output"])
        .arg(&capture)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );

    // The host independently selects the five manifests and two nested
    // projects outside the Cargo workspace. An unknown new manifest is drift.
    let copy = dir.join("copy");
    for name in [
        "Cargo.toml",
        "Cargo.lock",
        "crates/conformance/Cargo.toml",
        "crates/viewer/Cargo.toml",
        "docs/tutorial/rust/Cargo.toml",
        "examples/concert-app/Cargo.toml",
        "examples/agent-native/rust/Cargo.toml",
        "skills/gdd/scripts/Cargo.toml",
    ] {
        let path = copy.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(name, path).unwrap();
    }
    for file in ["gdd.json", "boundary.json", "records.json"] {
        fs::copy(Path::new(EXAMPLE).join(file), dir.join(file)).unwrap();
    }
    let model = dir.join("gdd.json");
    let report = observe(dir, &model, 0);
    assert_eq!(report["result"], "PASS");
    let captured = &report["declarations"]["capture"];
    assert_eq!(captured["endpoints"].as_array().unwrap().len(), 5);
    assert_eq!(captured["facts"].as_array().unwrap().len(), 2);
    reverse(dir);
    let failure = observe(dir, &model, 1);
    assert_eq!(failure["result"], "FAIL");
    let hops = failure["checks"][0]["path"].as_array().unwrap();
    let seal = load(&capture);
    assert_eq!(hops.len(), 1);
    assert_eq!(hops[0]["from"], seal["members"]["crates/viewer/Cargo.toml"]);
    assert_eq!(hops[0]["to"], seal["members"]["Cargo.toml"]);
    assert_eq!(hops[0]["evidence"]["resource"], "crates/viewer/Cargo.toml");
    fs::write(copy.join("Cargo.lock"), "changed").unwrap();
    assert_eq!(observe(dir, &model, 2)["result"], "UNKNOWN");
}
