//! Adversarial checks for the public workspace API and on-disk projections.
use gdd::workspace::{self, Options, Reader, Slice};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::Command;

fn publish(root: &Path, registry: &Value, name: &str) -> Reader {
    let path = root.join("workspace.json");
    fs::write(&path, registry.to_string()).unwrap();
    workspace::build(&path, &root.join(name), None).unwrap()
}

fn registry(root: &Path) -> Value {
    for name in ["caller", "provider"] {
        let dir = root.join(name);
        fs::create_dir(&dir).unwrap();
        for file in ["model.gdd.json", "records.json"] {
            fs::copy(Path::new("examples/pdd").join(file), dir.join(file)).unwrap();
        }
        fs::write(dir.join("service.rs"), name).unwrap();
    }
    json!({"format":workspace::FORMAT,"id":"workspace.review",
        "repositories":{"consumer":{"path":"caller","revision":"worktree"},"library":{"path":"provider","revision":"worktree"}},
        "graphs":{"client":{"repository":"consumer","model":"model.gdd.json"},
                  "api":{"repository":"library","model":"model.gdd.json","bindings":{"action.match":{"path":"service.rs","symbol":"matches"}}}},
        "links":[{"id":"call","from":"client::action.match","to":"api::action.match","relation":"calls","basis":"declared","source":"review"}],
        "products":{"app":{"title":"App","roots":["client::action.match"]}}})
}

#[test]
fn requirement_and_test_seeds_reach_consumers_without_joining_siblings() {
    let dir = tempfile::tempdir().unwrap();
    // The published source archive contains the library and CLI, not the viewer.
    let mut registry: Value =
        serde_json::from_slice(include_bytes!("../verification/workspace.json")).unwrap();
    registry["repositories"]["gdd"]["path"] = json!(env!("CARGO_MANIFEST_DIR"));
    registry["graphs"]
        .as_object_mut()
        .unwrap()
        .remove("workspace");
    registry["products"]
        .as_object_mut()
        .unwrap()
        .remove("product.workspace");
    registry["links"]
        .as_array_mut()
        .unwrap()
        .retain(|e| e["id"] != "link.consumers" && e["id"] != "link.trace");
    registry["graphs"]["adoption"]["bindings"]
        .as_object_mut()
        .unwrap()
        .retain(|_, binding| {
            !binding["path"]
                .as_str()
                .unwrap()
                .starts_with("crates/viewer/")
        });
    let mut reader = publish(dir.path(), &registry, "index");
    for seed in [
        "reports::rule.render",
        "reports::check.render",
        "reports::scenario.normal.render",
    ] {
        let slice = workspace::impact(&mut reader, &[seed.into()], Options::default()).unwrap();
        assert_eq!(
            slice.products.keys().collect::<Vec<_>>(),
            ["product.adoption", "product.cli", "product.library"],
            "{seed}"
        );
        assert_eq!(
            slice.checks,
            [
                "adoption::check.verify",
                "cli::check.pdd",
                "reports::check.render"
            ]
        );
        assert!(slice.complete);
        assert!(Slice::read(&serde_json::to_vec(&slice).unwrap()).is_ok());
    }
    let seed = "decisions::action.authority";
    let slice = workspace::impact(&mut reader, &[seed.into()], Options::default()).unwrap();
    assert!(slice.checks.iter().any(|id| id == "adoption::check.model"));
    assert!(slice.nodes.contains_key("adoption::scenario.phases"));
    assert_eq!(
        slice.products.keys().collect::<Vec<_>>(),
        ["product.adoption", "product.execution"]
    );
    assert_eq!(
        slice
            .nodes
            .iter()
            .filter(|(_, n)| n.node.kind == "action")
            .map(|(id, _)| id.as_str())
            .collect::<Vec<_>>(),
        [
            "adoption::action.coordinate",
            "adoption::action.model",
            "decisions::action.authority",
            "execution::action.advance",
            "execution::action.brief",
            "execution::action.dispatch",
            "execution::action.mandate",
            "execution::action.next",
            "execution::action.observe",
            "execution::action.preflight",
            "execution::action.repair",
            "execution::action.reserve",
            "execution::action.settle",
        ]
    );
    let slice = workspace::impact(
        &mut reader,
        &[seed.into(), "decisions::check.kernel".into()],
        Options::default(),
    )
    .unwrap();
    assert_eq!(
        slice.products.keys().collect::<Vec<_>>(),
        [
            "product.adoption",
            "product.cli",
            "product.execution",
            "product.library"
        ]
    );
    let slice = workspace::impact(
        &mut reader,
        &["execution::action.repair".into()],
        Options::default(),
    )
    .unwrap();
    assert_eq!(
        slice
            .nodes
            .iter()
            .filter(|(_, node)| node.node.kind == "action")
            .map(|(id, _)| id.as_str())
            .collect::<Vec<_>>(),
        [
            "adoption::action.coordinate",
            "execution::action.advance",
            "execution::action.brief",
            "execution::action.dispatch",
            "execution::action.next",
            "execution::action.observe",
            "execution::action.repair",
            "execution::action.reserve",
            "execution::action.settle",
        ]
    );
    assert_eq!(
        slice.products.keys().collect::<Vec<_>>(),
        ["product.adoption", "product.execution"]
    );
}

#[test]
fn workspace_cli_refuses_a_detached_slice_the_reader_cannot_open() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let manifest = registry(root);
    let model_path = root.join("provider/model.gdd.json");
    let mut model: Value = serde_json::from_slice(&fs::read(&model_path).unwrap()).unwrap();
    model.as_object_mut().unwrap().remove("record_files");
    let deep_annotation = (0..251).fold(Value::Null, |value, _| Value::Array(vec![value]));
    model["nodes"]["action.match"]["annotations"] = json!({"audit.fixture": deep_annotation});
    fs::write(model_path, serde_json::to_vec(&model).unwrap()).unwrap();
    let mut reader = publish(root, &manifest, "index");
    let serial = workspace::query(
        &mut reader,
        &["api::action.match".into()],
        Options::default(),
    )
    .unwrap();
    assert!(serial.nodes.contains_key("api::action.match"));
    assert!(Slice::read(&serde_json::to_vec(&serial).unwrap()).is_err());
    let saved = root.join("report.gddslice");
    let result = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .args(["workspace", "query"])
        .arg(root.join("index"))
        .args(["--scope", "api::action.match", "--output"])
        .arg(&saved)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("nesting limit"));
    assert!(!saved.exists());
}

#[test]
fn calls_require_compatible_endpoints_and_public_interfaces() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut data = registry(root);
    for (field, id) in [
        ("to", "api::check.variant"),
        ("from", "client::rule.variant"),
    ] {
        let mut bad = data.clone();
        bad["links"][0][field] = json!(id);
        let reader = publish(root, &bad, field);
        assert!(!reader.index.gaps.is_empty(), "{id}");
    }
    let path = root.join("provider/model.gdd.json");
    let mut provider: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    provider["nodes"]["component.variant"]["interfaces"] = json!([]);
    fs::write(path, provider.to_string()).unwrap();
    let mut reader = publish(root, &data, "private");
    let slice = workspace::query(
        &mut reader,
        &["client::action.match".into()],
        Options::default(),
    )
    .unwrap();
    assert!(!slice.complete);
    assert!(
        slice.gaps.iter().any(|g| g.contains("private")),
        "{:?}",
        slice.gaps
    );
    data["links"][0]["relation"] = json!("depends_on");
    assert!(publish(root, &data, "depends").index.gaps.is_empty());
}

#[test]
fn removing_a_pin_and_editing_a_test_subject_reopen_conclusions() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut data = registry(root);
    let mut free = publish(root, &data, "free");
    data["links"][0]["to_revision"] = json!(free.index.graphs["api"].spec_revision);
    let mut pinned = publish(root, &data, "pinned");
    assert!(pinned.index.gaps.is_empty());
    let diff = workspace::compare(&mut pinned, &mut free, &[]).unwrap();
    assert_eq!(diff.conclusions["client::action.match"].basis, "RECHECK");
    assert_eq!(diff.conclusions["api::action.match"].basis, "UNCHANGED");
    let restored = workspace::compare(&mut free, &mut pinned, &[]).unwrap();
    assert_eq!(
        restored.conclusions["client::action.match"].basis,
        "RECHECK"
    );
    let pinned_slice = workspace::query(
        &mut pinned,
        &["client::action.match".into()],
        Options::default(),
    )
    .unwrap();
    let mut stale = serde_json::to_value(&pinned_slice).unwrap();
    assert!(Slice::read(&serde_json::to_vec(&stale).unwrap()).is_ok());
    stale["edges"][0]["to_revision"] = json!(format!("sha256:{}", "1".repeat(64)));
    assert!(Slice::read(&serde_json::to_vec(&stale).unwrap()).is_err());
    fs::write(root.join("provider/service.rs"), "new bytes").unwrap();
    let mut changed = publish(root, &data, "changed");
    for id in [
        "api::check.variant",
        "api::rule.variant",
        "api::scenario.equal",
    ] {
        let diff = workspace::compare(&mut pinned, &mut changed, &[id.into()]).unwrap();
        assert_eq!(diff.conclusions[id].basis, "RECHECK", "{id}");
        assert_eq!(diff.conclusions[id].changed_inputs, ["api::action.match"]);
    }
}

#[test]
fn reject_inconsistent_detached_reports() {
    let original: Value = serde_json::from_slice(include_bytes!(
        "../verification/workspaces/prediction.gddslice"
    ))
    .unwrap();
    let mut wrong_relation = original.clone();
    let call = wrong_relation["edges"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|e| e["id"] == "workspace/link.print")
        .unwrap();
    call["relation"] = json!("imports");
    assert!(Slice::read(&serde_json::to_vec(&wrong_relation).unwrap()).is_err());
    for (pointer, value) in [
        ("/revision", json!("unversioned")),
        ("/checks", json!([])),
        ("/requirements", json!(["invented::rule"])),
        ("/products/product.cli/roots/0", json!("cli::unknown")),
        ("/products/product.cli/title", json!("  ")),
        ("/scope", json!(["cli::action.pdd"])),
        ("/complete", json!(false)),
        ("/nodes/cli::action.pdd/distance", json!(99)),
        ("/nodes/cli::action.pdd/via/reverse", json!(false)),
        ("/nodes/cli::action.pdd/node/kind", json!("check")),
        ("/operation", json!("dependencies")),
        ("/edges/0/issue", json!("unresolved")),
        ("/edges/0/basis", json!("observed")),
        ("/graphs/cli/spec_revision", json!("invalid")),
    ] {
        let mut input = original.clone();
        *input.pointer_mut(pointer).unwrap() = value;
        assert!(
            Slice::read(&serde_json::to_vec(&input).unwrap()).is_err(),
            "accepted {pointer}"
        );
    }
}

#[test]
fn a_null_revision_cannot_disable_a_pin() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut data = registry(root);
    data["links"][0]["to_revision"] = Value::Null;
    let manifest = root.join("workspace.json");
    fs::write(&manifest, data.to_string()).unwrap();
    assert!(workspace::build(&manifest, &root.join("bad"), None).is_err());
    assert!(!root.join("bad").exists());
}

#[test]
fn invalid_index_cannot_mask_missing_members_or_links() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let registry = registry(root);
    let published = publish(root, &registry, "published");
    let path = root.join("published");
    let mut index = serde_json::to_value(published.index).unwrap();
    index["graphs"].as_object_mut().unwrap().remove("api");
    fs::write(path.join("index.json"), index.to_string()).unwrap();
    assert!(Reader::open(path.to_str().unwrap(), None).is_err());
    // Hide the connection count too. The retained caller still needs its provider.
    index["connections"] = json!([]);
    fs::write(path.join("index.json"), index.to_string()).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .current_dir(root)
        .args([
            "workspace",
            "compare",
            "published",
            "published",
            "--scope",
            "client::action.match",
        ])
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(1));
    assert!(run.stdout.is_empty());
    assert!(String::from_utf8_lossy(&run.stderr).contains("api::action.match"));
}

#[test]
fn partial_published_slices_round_trip_in_every_direction() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut data = registry(root);
    // Preserve unconfirmed observations, stale pins and unresolved providers
    // as useful partial results. A boundary may be in an unloaded graph.
    for (name, field, value) in [
        ("clean", "basis", "declared"),
        ("lead", "basis", "observed"),
        ("old", "to_revision", "sha256:stale"),
        ("missing", "to", "missing::unknown"),
    ] {
        let mut current = data.clone();
        current["links"][0][field] = json!(value);
        let mut reader = publish(root, &current, name);
        for depth in [Some(0), None] {
            for direction in [
                workspace::Direction::Dependencies,
                workspace::Direction::Consumers,
                workspace::Direction::Both,
                workspace::Direction::All,
            ] {
                let result = workspace::query(
                    &mut reader,
                    &["client::action.match".into()],
                    Options {
                        direction,
                        depth,
                        ..Default::default()
                    },
                )
                .unwrap();
                let slice = Slice::read(&serde_json::to_vec(&result).unwrap()).unwrap();
                if name != "clean" {
                    assert!(!slice.complete);
                }
            }
        }
    }
    data["products"] = json!({});
    publish(root, &data, "unlisted");
    let change = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .current_dir(root)
        .args([
            "workspace",
            "compare",
            "clean",
            "unlisted",
            "--format",
            "text",
        ])
        .output()
        .unwrap();
    assert!(change.status.success());
    let text = String::from_utf8(change.stdout).unwrap();
    assert!(text.contains("UNCHANGED client::action.match"));
    assert!(text.contains("Product roots") && text.contains("app"));
}
