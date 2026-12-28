//! A reviewed three-member workspace and an oracle independent of the observer.

use gdd::observation::{self, Direction, Producer, RUST_PROFILE, Relation};
use gdd::rust_packages::{Declarations, OPTIONS, observe, prepare};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

const IMPLEMENTATION: &str = "implementation.app";
const CARGO: &str = "cargo 1.94.0";
const PAIRS: [(&str, &str); 2] = [
    ("a/Cargo.toml", "b/Cargo.toml"),
    ("b/Cargo.toml", "c/Cargo.toml"),
];

fn fixture() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['a','b','c']\nresolver='3'\n",
    )
    .unwrap();
    fs::write(root.join("Cargo.lock"), "# offline fixture\n").unwrap();
    for (name, dependencies) in [
        ("a", "c = { package='b', path='../b' }"),
        ("b", "c = { path='../c' }"),
        ("c", ""),
    ] {
        let path = root.join(name);
        fs::create_dir_all(path.join("src")).unwrap();
        fs::write(path.join("src/lib.rs"), "").unwrap();
        fs::write(path.join("Cargo.toml"), format!(
            "[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n[dependencies]\n{dependencies}\n"
        )).unwrap();
    }
    fs::write(
        root.join("c/build.rs"),
        r#"fn main() { std::fs::write("../sentinel", "ran").unwrap(); }"#,
    )
    .unwrap();
    dir
}

fn dependency(root: &Path, name: &str) -> Value {
    json!({
        "name": name, "source": null, "path": root.join(name), "rename": null,
        "kind": null, "optional": false, "target": null
    })
}

fn metadata(root: &Path) -> Value {
    let mut renamed = dependency(root, "b");
    renamed["rename"] = json!("c");
    let package = |name: &str, id: &str, dependencies: Vec<Value>| {
        json!({
            "id": id, "name": name, "manifest_path": root.join(name).join("Cargo.toml"),
            "source": null, "dependencies": dependencies
        })
    };
    json!({
        "workspace_root": root, "version": 1, "resolve": null,
        "workspace_members": ["id-c", "id-a", "id-b"],
        "packages": [
            package("a", "id-a", vec![renamed]),
            package("b", "id-b", vec![dependency(root, "c")]),
            package("c", "id-c", vec![]),
        ]
    })
}

fn bytes(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).unwrap()
}

fn envelope(root: &Path) -> Value {
    serde_json::from_slice(&prepare(root, CARGO, &bytes(&metadata(root))).unwrap()).unwrap()
}

fn read(root: &Path, value: &Value) -> Declarations {
    observe(root, IMPLEMENTATION, &bytes(value)).unwrap()
}

fn pairs(declarations: &Declarations) -> Vec<(&str, &str)> {
    let capture = &declarations.capture;
    let manifest = |id: &str| {
        capture
            .endpoints
            .iter()
            .find(|e| e.id == id)
            .unwrap()
            .resource
            .as_str()
    };
    let mut pairs = capture
        .facts
        .iter()
        .map(|fact| {
            assert_eq!(fact.relation, Relation::DeclaresPackage);
            assert_eq!(fact.direction, Direction::SourceToTarget);
            assert_eq!(fact.evidence.resource, manifest(&fact.from));
            (manifest(&fact.from), manifest(&fact.to))
        })
        .collect::<Vec<_>>();
    pairs.sort_unstable();
    pairs
}

#[test]
fn alias_selects_package_identity_and_direction_without_transitive_inference() {
    let dir = fixture();
    let root = dir.path();
    let mut input = envelope(root);
    let declarations = read(root, &input);
    assert_eq!(pairs(&declarations), PAIRS);
    assert_eq!(declarations.cargo_version, CARGO);
    assert_eq!(declarations.options, OPTIONS);
    assert_eq!(
        declarations.metadata_revision,
        gdd::canonical_digest(&input["metadata"])
    );
    let capture = &declarations.capture;
    assert!(capture.coverage.complete);
    assert_eq!(capture.endpoints.len(), 3);
    assert_eq!(capture.facts[0].to, "id-b");
    assert_eq!(capture.context.source.producer, Producer::Rust);
    assert_eq!(capture.context.source.profile, RUST_PROFILE);
    assert_eq!(capture.context.implementation, IMPLEMENTATION);
    assert_eq!(capture.context.inventory.len(), 5);
    assert_eq!(
        &observation::read(&serde_json::to_vec(capture).unwrap(), &capture.context).unwrap(),
        capture
    );

    let packages = &mut input["metadata"]["packages"];
    packages[0]["dependencies"] = json!([]);
    packages[1]["dependencies"] = json!([dependency(root, "a"), dependency(root, "c")]);
    let reversed = read(root, &input);
    assert_eq!(
        pairs(&reversed),
        [("b/Cargo.toml", "a/Cargo.toml"), PAIRS[1]]
    );
    assert_ne!(capture.context_revision, reversed.capture.context_revision);
    assert!(!root.join("sentinel").exists());
}

#[test]
fn include_the_workspace_root_when_it_is_a_package() {
    let dir = fixture();
    let root = dir.path();
    let mut raw = metadata(root);
    raw["workspace_default_members"] = json!(["id-root"]);
    assert!(prepare(root, CARGO, &bytes(&raw)).is_err());
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname='core'\nversion='0.1.0'\n[workspace]\nmembers=['a','b','c']\n",
    )
    .unwrap();
    fs::write(
        root.join("c/Cargo.toml"),
        "[package]\nname='c'\nversion='0.1.0'\n[dependencies]\ncore={path='..'}\n",
    )
    .unwrap();
    raw["workspace_members"] = json!(["id-root", "id-a", "id-b", "id-c"]);
    raw["packages"].as_array_mut().unwrap().push(json!({
        "id": "id-root", "name": "core", "manifest_path": root.join("Cargo.toml"),
        "source": null, "dependencies": []
    }));
    let mut dep = dependency(root, "core");
    dep["path"] = json!(root);
    raw["packages"][2]["dependencies"] = json!([dep]);
    let input = prepare(root, CARGO, &bytes(&raw)).unwrap();
    let result = observe(root, IMPLEMENTATION, &input).unwrap();
    assert!(result.capture.coverage.complete);
    assert_eq!(
        pairs(&result),
        [PAIRS[0], PAIRS[1], ("c/Cargo.toml", "Cargo.toml")]
    );
}

#[test]
fn conflicting_names_cannot_create_a_witness_in_either_order() {
    let dir = fixture();
    let root = dir.path();
    let mut input = envelope(root);
    let mut deps = vec![
        input["metadata"]["packages"][0]["dependencies"][0].clone(),
        json!({"name":"c","source":"registry+https://example.org/index","optional":false,
            "kind":null,"target":null,"rename":null}),
    ];
    for _ in 0..2 {
        input["metadata"]["packages"][0]["dependencies"] = json!(deps);
        let result = read(root, &input);
        assert_eq!(pairs(&result), [PAIRS[1]]);
        assert!(!result.capture.coverage.complete);
        deps.reverse();
    }
}

#[test]
fn dev_build_optional_target_and_registry_are_outside_this_profile() {
    let dir = fixture();
    let root = dir.path();
    let mut input = envelope(root);
    for (field, value) in [
        ("kind", json!("dev")),
        ("kind", json!("build")),
        ("optional", json!(true)),
        ("target", json!("cfg(unix)")),
        ("source", json!("registry+https://example.org/index")),
    ] {
        let mut dep = dependency(root, "b");
        dep[field] = value;
        if field == "source" {
            dep.as_object_mut().unwrap().remove("path");
        }
        input["metadata"]["packages"][0]["dependencies"] = json!([dep]);
        let result = read(root, &input);
        assert_eq!(pairs(&result), [PAIRS[1]]);
        assert!(result.capture.coverage.complete);
    }
}

#[test]
fn malformed_or_outside_dependencies_leave_independent_witnesses_visible() {
    let dir = fixture();
    let root = dir.path();
    let mut input = envelope(root);
    for (field, value) in [
        ("kind", json!("normal")),
        ("optional", json!("false")),
        ("name", json!("c")),
        ("rename", json!("")),
        ("target", json!(false)),
        ("path", json!(format!("{}/./b", root.display()))),
        ("path", json!(format!("{}//b", root.display()))),
        ("path", json!(root.join("a/../b"))),
        ("path", json!(root.join("missing"))),
        ("path", json!(root.with_extension("other").join("b"))),
    ] {
        let mut dep = dependency(root, "b");
        dep[field] = value;
        input["metadata"]["packages"][0]["dependencies"] = json!([dep]);
        let result = read(root, &input);
        assert_eq!(pairs(&result), [PAIRS[1]], "{field}");
        assert!(!result.capture.coverage.complete);
    }
    for field in [
        "kind", "optional", "target", "source", "name", "path", "rename",
    ] {
        let mut dep = dependency(root, "b");
        dep.as_object_mut().unwrap().remove(field);
        input["metadata"]["packages"][0]["dependencies"] = json!([dep]);
        assert!(!read(root, &input).capture.coverage.complete, "{field}");
    }
    input["metadata"]["packages"][0]["dependencies"] =
        json!([dependency(root, "b"), dependency(root, "b")]);
    let result = read(root, &input);
    assert_eq!(pairs(&result), [PAIRS[1]]);
    assert!(!result.capture.coverage.complete);
}

#[test]
fn reject_ambiguous_malformed_or_incomplete_captures() {
    let dir = fixture();
    let root = dir.path();
    let input = envelope(root);
    for (pointer, value) in [
        ("/format", json!("foreign")),
        ("/cargo_version", json!("")),
        (
            "/options",
            json!(["--filter-platform", "wasm32-unknown-unknown"]),
        ),
        ("/source_root", json!("other")),
        ("/members/a~1Cargo.toml", json!("id-c")),
        ("/metadata/version", json!(2)),
        ("/metadata/resolve", json!({})),
        (
            "/metadata/workspace_members",
            json!(["id-a", "id-b", "id-b"]),
        ),
        ("/metadata/packages/1/id", json!("id-a")),
        ("/metadata/packages/1/name", json!("a")),
        (
            "/metadata/packages/1/manifest_path",
            json!(root.join("a/Cargo.toml")),
        ),
        (
            "/metadata/packages/1/manifest_path",
            json!(root.join("a/../b/Cargo.toml")),
        ),
        (
            "/metadata/packages/1/manifest_path",
            json!(root.join("Cargo.lock")),
        ),
    ] {
        let mut changed = input.clone();
        *changed.pointer_mut(pointer).unwrap() = value;
        assert!(
            observe(root, IMPLEMENTATION, &bytes(&changed)).is_err(),
            "{pointer}"
        );
    }
    let mut changed = input.clone();
    changed["metadata"]["packages"]
        .as_array_mut()
        .unwrap()
        .pop();
    assert!(observe(root, IMPLEMENTATION, &bytes(&changed)).is_err());
    changed["metadata"]["workspace_members"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    assert!(observe(root, IMPLEMENTATION, &bytes(&changed)).is_err());
    let duplicate = format!(r#"{{"format":"bad",{}"#, &input.to_string()[1..]);
    assert!(observe(root, IMPLEMENTATION, duplicate.as_bytes()).is_err());
    assert!(prepare(root, CARGO, br#"{"version":1,"version":1}"#).is_err());
}

#[test]
fn verify_all_manifests_and_the_lock_on_a_relocated_copy() {
    let original = fixture();
    let input = envelope(original.path());
    let candidate = fixture();
    let root = candidate.path();
    assert_eq!(pairs(&read(root, &input)), PAIRS);
    assert!(prepare(root, CARGO, &bytes(&input["metadata"])).is_err());
    for name in ["Cargo.toml", "Cargo.lock", "c/Cargo.toml"] {
        let path = root.join(name);
        let saved = fs::read(&path).unwrap();
        fs::write(&path, "drift").unwrap();
        assert!(
            observe(root, IMPLEMENTATION, &bytes(&input)).is_err(),
            "{name}"
        );
        fs::remove_file(&path).unwrap();
        assert!(
            observe(root, IMPLEMENTATION, &bytes(&input)).is_err(),
            "{name}"
        );
        fs::write(path, saved).unwrap();
    }
    fs::create_dir(root.join("extra")).unwrap();
    fs::write(root.join("extra/Cargo.toml"), "").unwrap();
    assert!(observe(root, IMPLEMENTATION, &bytes(&input)).is_err());
    let captured = envelope(root);
    assert_eq!(read(root, &captured).capture.endpoints.len(), 3);
    fs::write(root.join("extra/Cargo.toml"), "drift").unwrap();
    assert!(observe(root, IMPLEMENTATION, &bytes(&captured)).is_err());
    assert!(!root.join("sentinel").exists());
}

#[cfg(unix)]
#[test]
fn links_cannot_supply_a_root_member_directory_or_manifest() {
    use std::os::unix::fs::symlink;
    let original = fixture();
    let input = bytes(&envelope(original.path()));
    let other = fixture();
    let root = other.path();
    symlink(original.path(), root.join("alias")).unwrap();
    assert!(observe(&root.join("alias"), IMPLEMENTATION, &input).is_err());
    fs::remove_file(root.join("alias")).unwrap();
    fs::remove_file(root.join("a/Cargo.toml")).unwrap();
    symlink(
        original.path().join("a/Cargo.toml"),
        root.join("a/Cargo.toml"),
    )
    .unwrap();
    assert!(observe(root, IMPLEMENTATION, &input).is_err());
    fs::remove_dir_all(root.join("a")).unwrap();
    symlink(original.path().join("a"), root.join("a")).unwrap();
    assert!(observe(root, IMPLEMENTATION, &input).is_err());
}

#[test]
#[ignore = "the trusted host collects real metadata in a disposable local workspace"]
fn trusted_host_real_cargo_metadata() {
    use std::process::Command;
    let dir = fixture();
    let root = dir.path();
    let cargo = |args: &[&str]| {
        let output = Command::new(env!("CARGO"))
            .args(args)
            .current_dir(root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    };
    cargo(&["generate-lockfile", "--offline"]);
    let metadata = cargo(&[
        "metadata",
        "--offline",
        "--locked",
        "--format-version",
        "1",
        "--no-deps",
    ]);
    let version = String::from_utf8(cargo(&["--version"])).unwrap();
    let approved = prepare(root, &version, &metadata).unwrap();
    let result = observe(root, IMPLEMENTATION, &approved).unwrap();
    assert_eq!(pairs(&result), PAIRS);
    assert!(result.capture.coverage.complete);
    assert!(!root.join("sentinel").exists());
}

#[cfg(unix)]
#[test]
fn cargo_collection_rejects_drift_before_sealing() {
    use std::{os::unix::fs::PermissionsExt, process::Command};
    let t = fixture();
    let root = t.path();
    let exe = root.join("producer");
    fs::write(root.join("metadata.json"), bytes(&metadata(root))).unwrap();
    fs::write(&exe,"#!/bin/sh\nif [ \"$1\" = --version ]; then echo 'cargo 1.94.0'; exit; fi\necho '# changed' >> a/Cargo.toml\ncat metadata.json\n").unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o755)).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .current_dir(root)
        .args(["capture-cargo", "--root", ".", "--cargo"])
        .arg(exe)
        .args(["--output", "new.json"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("changed during Cargo collection"),
        "{out:?}"
    );
    assert!(!root.join("new.json").exists());
}
