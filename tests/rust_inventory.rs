//! A worker's file selection must never stand in for the reviewed verification inputs.
use gdd::host::{VerificationInventory, snapshot_code};
use gdd::report::CheckResult::{Pass, Unknown};
use gdd::{bundle, canonical_digest, input, pdd};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::Command;

const FILES: &[&str] = &["Cargo.toml", "src/.hidden", "src/nested/lib.rs"];

fn project(root: &Path) -> VerificationInventory {
    fs::create_dir_all(root.join("src/nested")).unwrap();
    for name in FILES {
        fs::write(root.join(name), name).unwrap();
    }
    VerificationInventory {
        format: "gdd-inventory/0.1".into(),
        files: vec!["Cargo.toml".into()],
        trees: vec!["src".into()],
    }
}

#[test]
fn snapshots_expand_whole_trees_and_hash_the_policy_separately() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let policy = project(root);
    let expected = snapshot_code(root, FILES).unwrap();
    assert_eq!(policy.snapshot(root).unwrap(), expected);
    assert_eq!(
        policy.identity(),
        canonical_digest(&json!({
            "policy":{"format":"gdd-inventory/0.1", "files":["Cargo.toml"], "trees":["src"]},
            "snapshot":"gdd-code-snapshot/0.2","unix_execute_bits":cfg!(unix)
        }))
    );
    let explicit = VerificationInventory {
        files: FILES.iter().map(|name| name.to_string()).collect(),
        trees: vec![],
        ..policy.clone()
    };
    assert_eq!(explicit.snapshot(root).unwrap(), expected);
    assert_ne!(explicit.identity(), policy.identity());
    fs::write(root.join("outside"), "irrelevant").unwrap();
    assert_eq!(policy.snapshot(root).unwrap(), expected);
    fs::write(root.join("src/nested/new.rs"), "added").unwrap();
    let added = policy.snapshot(root).unwrap();
    assert_ne!(expected.revision, added.revision);
    assert!(added.files.contains_key("src/nested/new.rs"));
    fs::remove_file(root.join("src/.hidden")).unwrap();
    assert!(
        !policy
            .snapshot(root)
            .unwrap()
            .files
            .contains_key("src/.hidden")
    );
}

#[test]
fn snapshot_cli_requires_one_selection_and_preserves_the_explicit_file_format() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let policy = project(root);
    fs::write(
        root.join("inventory.json"),
        serde_json::to_vec(&policy).unwrap(),
    )
    .unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_gdd"))
            .current_dir(root)
            .args(["focus", "snapshot", "--root", "."])
            .args(args)
            .output()
            .unwrap()
    };
    let expanded = run(&["--inventory", "inventory.json"]);
    assert!(expanded.status.success(), "{expanded:?}");
    let explicit = run(FILES);
    assert!(explicit.status.success(), "{explicit:?}");
    assert_eq!(expanded.stdout, explicit.stdout);
    assert!(!run(&[]).status.success());
    assert!(
        !run(&["--inventory", "inventory.json", "Cargo.toml"])
            .status
            .success()
    );
}

#[test]
fn malformed_overlapping_or_missing_selections_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let policy = project(root);
    let mut invalid = json!(policy);
    invalid["exclude"] = json!(["src/nested"]);
    assert!(serde_json::from_value::<VerificationInventory>(invalid).is_err());
    let mut invalid = policy.clone();
    invalid.format = "gdd-inventory/1.0".into();
    assert!(invalid.snapshot(root).is_err());
    fs::create_dir(root.join("src/empty")).unwrap();
    for (files, trees) in [
        (vec![], vec![]),
        (vec!["Cargo.toml", "Cargo.toml"], vec![]),
        (vec!["Cargo.toml"], vec!["missing"]),
        (vec!["missing"], vec!["src"]),
        (vec!["src"], vec![]),
        (vec![], vec!["Cargo.toml"]),
        (vec![], vec!["src", "src"]),
        (vec![], vec!["src/empty", "src"]),
        (vec!["src/nested/lib.rs"], vec!["src"]),
        (vec![], vec!["src/."]),
        (vec![], vec!["src//nested"]),
        (vec![], vec!["src/../src"]),
        (vec!["./Cargo.toml"], vec![]),
        (vec!["/Cargo.toml"], vec![]),
        (vec!["src\\.hidden"], vec![]),
    ] {
        let invalid = VerificationInventory {
            files: files.into_iter().map(String::from).collect(),
            trees: trees.into_iter().map(String::from).collect(),
            ..policy.clone()
        };
        assert!(invalid.snapshot(root).is_err(), "{invalid:?}");
    }
}

#[cfg(unix)]
#[test]
fn linked_inputs_and_unrepresentable_tree_members_cannot_be_ignored() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let policy = project(root);
    symlink(".", root.join("linked-root")).unwrap();
    assert!(policy.snapshot(&root.join("linked-root/")).is_err());
    symlink("Cargo.toml", root.join("linked-file")).unwrap();
    let linked = VerificationInventory {
        files: vec!["linked-file".into()],
        ..policy.clone()
    };
    assert!(linked.snapshot(root).is_err());
    symlink("src", root.join("alias")).unwrap();
    let linked = VerificationInventory {
        trees: vec!["alias/nested".into()],
        ..policy.clone()
    };
    assert!(linked.snapshot(root).is_err());
    symlink("nested/lib.rs", root.join("src/link")).unwrap();
    assert!(policy.snapshot(root).is_err());
    fs::remove_file(root.join("src/link")).unwrap();
    fs::write(root.join("src").join(OsStr::from_bytes(&[0xff])), "bad").unwrap();
    assert!(policy.snapshot(root).is_err());
}

// Model a previously accepted receipt for exactly the independently listed inputs.
fn assessment_fixture(
    root: &Path,
    policy: &VerificationInventory,
    required: bool,
) -> (bundle::Bundle, Value) {
    let model = root.join("model.gdd.json");
    fs::copy("examples/pdd/model.gdd.json", &model).unwrap();
    let mut ledger: Value =
        serde_json::from_slice(&fs::read("examples/pdd/records.json").unwrap()).unwrap();
    let records = &mut ledger["records"];
    let check = &mut records["check.variant"];
    let environment = if required {
        check["required_environment"] = json!(["gdd_inventory"]);
        json!({"gdd_inventory":policy.identity()})
    } else {
        check["required_environment"] = json!([]);
        json!({})
    };
    let snapshot = snapshot_code(root, FILES).unwrap();
    let evidence = json!({
        "kind":"evidence", "check":"check.variant", "check_revision":canonical_digest(check),
        "implementation":"implementation.variant", "spec_revision":check["spec_revision"],
        "code_revision":snapshot.revision, "checker":{"name":"fixture","version":"1"},
        "scope":check["scope"], "result":"PASS", "executed":true,
        "reason":"Synthetic receipt for the inventory test.", "environment":environment,
        "evidence_uri":"receipt.json"
    });
    records["binding.fixture"] = json!({
        "kind":"binding", "spec_revision":evidence["spec_revision"], "targets":evidence["scope"],
        "implementation":"implementation.variant", "role":"test", "resource":"src/nested/lib.rs",
        "selector":{"kind":"whole-document"}, "status":"checked",
        "revision":format!("sha256:{}",snapshot.files["src/nested/lib.rs"]),
        "code_revision":snapshot.revision
    });
    records["evidence.fixture"] = evidence;
    fs::write(
        root.join("records.json"),
        serde_json::to_vec(&ledger).unwrap(),
    )
    .unwrap();
    let host = json!({
        "implementation":"implementation.variant", "code_revision":snapshot.revision,
        "verified_bindings":["binding.fixture"], "trusted_evidence":["evidence.fixture"],
        "supported_methods":["verus"], "negative_controls":["reject-only-seven"],
        "environment":environment, "verification_inventory":{"root":root,"policy":policy}
    });
    (
        bundle::load_for_readiness(&model, &["action.match".into()]),
        host,
    )
}

fn assess(bundle: &bundle::Bundle, host: &Value, expected: gdd::report::CheckResult) {
    let plan = pdd::plan(
        bundle,
        &["action.match".into()],
        Some(&input::Value::from(host)),
    )
    .unwrap();
    assert_eq!(plan.evidence_gate, expected, "{}", plan.text());
    assert_eq!(plan.implementation, expected);
}

#[test]
fn strict_pdd_recomputes_membership_and_content_despite_a_saved_revision() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let policy = project(root);
    let (bundle, host) = assessment_fixture(root, &policy, true);
    assess(&bundle, &host, Pass);
    fs::write(root.join("src/extra.rs"), "new").unwrap();
    assess(&bundle, &host, Unknown);
    let mut narrowed = host.clone();
    let policy = &mut narrowed["verification_inventory"]["policy"];
    policy["files"] = json!(FILES);
    policy["trees"] = json!([]);
    let digest = serde_json::from_value::<VerificationInventory>(policy.clone())
        .unwrap()
        .identity();
    assess(&bundle, &narrowed, Unknown);
    narrowed["environment"]["gdd_inventory"] = json!(digest);
    assess(&bundle, &narrowed, Unknown);
    fs::remove_file(root.join("src/extra.rs")).unwrap();
    assess(&bundle, &host, Pass);
    fs::write(root.join("src/.hidden"), "changed").unwrap();
    assess(&bundle, &host, Unknown);
    fs::remove_file(root.join("src/.hidden")).unwrap();
    assess(&bundle, &host, Unknown);
    fs::write(root.join("src/.hidden"), "src/.hidden").unwrap();
    assess(&bundle, &host, Pass);
    fs::remove_file(root.join("Cargo.toml")).unwrap();
    assess(&bundle, &host, Unknown);
}

#[test]
fn only_inventory_plans_require_an_explicit_valid_host_selection() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let policy = project(root);
    let (bundle, mut host) = assessment_fixture(root, &policy, true);
    for invalid in [
        Value::Null,
        json!({"root":".","policy":policy}),
        json!({"root":root,"policy":policy,"paths":[]}),
        json!({"root":root,"policy":null}),
        json!({"root":root,"policy":["gdd-inventory/0.1",["Cargo.toml"],["src"]]}),
    ] {
        host["verification_inventory"] = invalid;
        assess(&bundle, &host, Unknown);
    }
    host.as_object_mut()
        .unwrap()
        .remove("verification_inventory");
    assess(&bundle, &host, Unknown);
    let (bundle, mut host) = assessment_fixture(root, &policy, false);
    host["verification_inventory"] = Value::Null;
    assess(&bundle, &host, Pass);
}

#[cfg(unix)]
#[test]
fn executable_state_changes_the_revision_but_preserves_content_bindings() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let policy = project(root);
    let plain = policy.snapshot(root).unwrap();
    let path = root.join("src/.hidden");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    let script = snapshot_code(root, FILES).unwrap();
    assert_ne!(script.revision, plain.revision);
    assert_eq!(script.files, plain.files);
    assert_eq!(script.format, "gdd-code-snapshot/0.2");
    assert_eq!(script, policy.snapshot(root).unwrap());
    fs::set_permissions(&path, fs::Permissions::from_mode(0o744)).unwrap();
    assert_ne!(script.revision, policy.snapshot(root).unwrap().revision);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(plain, policy.snapshot(root).unwrap());
}

#[test]
#[ignore = "requires complete checkout and cached locked skill dependencies"]
fn frozen_inventory_reproduces_skill_sync() {
    let policy: VerificationInventory = serde_json::from_slice(include_bytes!(
        "../verification/architecture/inventory.json"
    ))
    .unwrap();
    let pin = policy.snapshot(Path::new(".")).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("checkout");
    for file in pin.files.keys() {
        let target = root.join(file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(file, target).unwrap();
    }
    assert_eq!(policy.snapshot(&root).unwrap(), pin);
    let check = |args: &[&str]| {
        Command::new(env!("CARGO"))
            .current_dir(&root)
            .env("CARGO_TARGET_DIR", temp.path().join("build"))
            .args([
                "run",
                "--offline",
                "--locked",
                "--manifest-path",
                "skills/gdd/scripts/Cargo.toml",
                "--",
            ])
            .args(args)
            .output()
            .unwrap()
    };
    let template = root.join("skills/gdd/scripts/catalog.template");
    let original = fs::read(&template).unwrap();
    let sync = || check(&["sync", "--check"]);
    let initial = sync();
    assert!(
        initial.status.success(),
        "{}",
        String::from_utf8_lossy(&initial.stderr)
    );
    fs::write(&template, b"Changed template\n").unwrap();
    assert_ne!(policy.snapshot(&root).unwrap().revision, pin.revision);
    let stale = sync();
    assert!(!stale.status.success());
    assert!(
        String::from_utf8_lossy(&stale.stderr)
            .contains("Generated asset differs: references/catalog.md")
    );
    fs::write(&template, original).unwrap();
    assert!(sync().status.success());
    assert!(check(&["verify"]).status.success());
    assert_eq!(policy.snapshot(&root).unwrap(), pin);
}
