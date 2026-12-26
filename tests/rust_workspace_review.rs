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

// Cargo distributes the standalone skill separately. Keep every binding in
// checkout tests even if an expected file has accidentally been deleted.
fn available_in_distribution(path: &str) -> bool {
    !Path::new("Cargo.toml.orig").is_file()
        || !(path.starts_with("skills/gdd/scripts/") || path == "skills/gdd/agents/openai.yaml")
}

fn library_registry() -> Value {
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
    registry["links"].as_array_mut().unwrap().retain(|e| {
        !["from", "to"]
            .iter()
            .any(|side| e[*side].as_str().unwrap().starts_with("workspace::"))
    });
    registry["graphs"]["architecture"]["bindings"]
        .as_object_mut()
        .unwrap()
        .retain(|_, binding| available_in_distribution(binding["path"].as_str().unwrap()));
    registry["graphs"]["adoption"]["bindings"]
        .as_object_mut()
        .unwrap()
        .retain(|_, binding| {
            !binding["path"]
                .as_str()
                .unwrap()
                .starts_with("crates/viewer/")
        });
    registry
}

#[test]
fn observer_changes_reopen_advertising_and_guarded_acceptance() {
    let dir = tempfile::tempdir().unwrap();
    let mut reader = publish(dir.path(), &library_registry(), "index");
    assert!(reader.index.gaps.is_empty());
    for (profile, consumer) in [("rust", "assess"), ("python", "assess"), ("align", "guard")] {
        let seed = format!("architecture::action.{profile}");
        let slice = workspace::impact(&mut reader, &[seed], Options::default()).unwrap();
        assert!(slice.complete);
        for check in [
            "adoption::check.commands",
            "architecture::check.discover",
            "architecture::check.accept",
            "architecture::check.guard",
            &format!("architecture::check.{consumer}"),
        ] {
            assert!(
                slice.checks.iter().any(|id| id == check),
                "{profile} missed {check}"
            );
        }
        for other in ["rust", "python", "align"] {
            let id = format!("architecture::action.{other}");
            assert_eq!(slice.nodes.contains_key(&id), profile == other);
        }
    }
}

fn selected_inputs(root: &Path, paths: &[&str]) -> Value {
    let mut registry = library_registry();
    registry["repositories"]["gdd"]["path"] = json!(".");
    for member in registry["graphs"].as_object_mut().unwrap().values_mut() {
        let model = Path::new(member["model"].as_str().unwrap());
        let folder = model.parent().unwrap();
        for asset in ["gdd.json", "records.json", "claims.md", "wiki/decisions.md"] {
            let path = folder.join(asset);
            if path.exists() {
                fs::create_dir_all(root.join(path.parent().unwrap())).unwrap();
                fs::copy(&path, root.join(&path)).unwrap();
            }
        }
        member["bindings"]
            .as_object_mut()
            .unwrap()
            .retain(|_, b| paths.contains(&b["path"].as_str().unwrap()));
    }
    for path in paths {
        let target = root.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(path, target).unwrap();
    }
    registry
}

#[test]
fn cross_check_faults_change_the_expected_workspace_conclusions() {
    // These are independent predictions. A direct binding alone is insufficient.
    let snapshot_consumers: &[&str] = &[
        "architecture::action.snapshot",
        "architecture::action.guard",
        "architecture::action.accept",
        "architecture::action.discover",
    ];
    let cases: &[(&str, &str, &[&str])] = &[
        (
            "src/model/host.rs",
            "architecture::scenario.mode.snapshot",
            snapshot_consumers,
        ),
        (
            "tests/rust_inventory.rs",
            "architecture::scenario.selection.snapshot",
            snapshot_consumers,
        ),
        (
            "tests/rust_acceptance_inventory.rs",
            "architecture::scenario.permission.accept",
            &["architecture::action.accept"],
        ),
        (
            "tests/rust_architecture_mutations.rs",
            "architecture::scenario.cases.discover",
            &["architecture::action.discover"],
        ),
        (
            "src/cli/check_code.rs",
            "architecture::scenario.route.discover",
            &["architecture::action.discover"],
        ),
        (
            "src/guard/git.rs",
            "architecture::scenario.branch.guard",
            &[
                "architecture::action.guard",
                "architecture::action.accept",
                "architecture::action.discover",
            ],
        ),
        (
            "src/graphify.rs",
            "architecture::scenario.provider.align",
            &[
                "architecture::action.align",
                "architecture::action.guard",
                "architecture::action.accept",
                "architecture::action.discover",
            ],
        ),
        (
            "skills/gdd/SKILL.md",
            "architecture::scenario.skill.discover",
            &["architecture::action.discover"],
        ),
        (
            "src/focus/local_host.rs",
            "execution::scenario.review.preflight",
            &["execution::action.preflight"],
        ),
        (
            "src/cli/focus.rs",
            "execution::scenario.cli.brief",
            &["execution::action.brief"],
        ),
    ];
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let inputs = cases.iter().map(|case| case.0).collect::<Vec<_>>();
    let registry = selected_inputs(root, &inputs);
    let mut before = publish(root, &registry, "before");
    for (i, (path, subject, expected)) in cases.iter().enumerate() {
        let file = root.join(path);
        fs::write(&file, "Change just one input.").unwrap();
        let mut after = publish(root, &registry, &format!("after-{i}"));
        fs::copy(path, &file).unwrap();
        let report = workspace::compare(&mut before, &mut after, &[]).unwrap();
        assert!(report.gaps.is_empty(), "{:?}", report.gaps);
        for id in *expected {
            let item = &report.conclusions[*id];
            assert_eq!(item.basis, "RECHECK", "{id} for {path}");
            assert!(
                item.changed_inputs.iter().any(|key| key == subject),
                "{id} for {path}"
            );
        }
        assert_eq!(
            report.conclusions["architecture::action.python"].basis,
            "UNCHANGED"
        );
    }
}

#[test]
fn reviewed_implementation_paths_reach_their_actions() {
    let dir = tempfile::tempdir().unwrap();
    let _published = publish(dir.path(), &library_registry(), "index");
    let index = dir.path().join("index");
    // Keep an independent reviewed diff. Reading paths from the expectations
    // would silently drop a change whenever a row was removed.
    let architecture = [
        "tests/rust_focus_local_host.rs",
        "tests/rust_guard_acceptance.rs",
        "tests/rust_architecture.rs",
        "tests/rust_layers.rs",
        "tests/rust_implementation_gaps.rs",
        "src/focus/local_host.rs",
        "src/model/host.rs",
        "tests/rust_inventory.rs",
        "tests/rust_acceptance_inventory.rs",
        "tests/rust_architecture_mutations.rs",
    ];
    let execution = [
        "src/focus/local_host.rs",
        "src/focus/local_host/checkpoint.rs",
        "tests/rust_focus_local_host.rs",
    ];
    for (name, paths) in [
        ("architecture", architecture.as_slice()),
        ("execution", execution.as_slice()),
    ] {
        let base = Path::new("verification").join(name);
        let changed = paths
            .iter()
            .map(|path| path.to_string())
            .collect::<Vec<_>>();
        let check = |map: &Path| {
            gdd::gaps::check_implementation(
                &base.join("gdd.json"),
                map,
                index.to_str().unwrap(),
                &changed,
            )
            .unwrap()
        };
        let mut map: Value =
            serde_json::from_slice(&fs::read(base.join("coverage.json")).unwrap()).unwrap();
        map["expectations"]
            .as_array_mut()
            .unwrap()
            .retain(|row| available_in_distribution(row["path"].as_str().unwrap()));
        let path = dir.path().join("coverage.json");
        fs::write(&path, map.to_string()).unwrap();
        let report = check(&path);
        assert_eq!(report.open_count(), 0, "{:?}", report.findings);
        let missing = dir.path().join("missing.json");
        for path in paths {
            let mut reduced = map.clone();
            reduced["expectations"]
                .as_array_mut()
                .unwrap()
                .retain(|row| row["path"] != *path);
            fs::write(&missing, reduced.to_string()).unwrap();
            let report = check(&missing);
            assert_eq!(report.open_count(), 1);
            assert_eq!(report.findings[0].target, *path);
            assert_eq!(report.findings[0].key, "UNMAPPED_CHANGE");
        }
    }
}

#[test]
fn guard_policy_change_reopens_only_its_declared_consumers() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let file = "src/guard/architecture.rs";
    let registry = selected_inputs(root, &[file]);
    let mut before = publish(root, &registry, "before");
    let forecast = workspace::impact(
        &mut before,
        &["architecture::rule.guard".into()],
        Options::default(),
    )
    .unwrap();
    fs::write(root.join(file), "// A changed input.\n").unwrap();
    let mut after = publish(root, &registry, "after");
    let actual = workspace::compare(&mut before, &mut after, &[]).unwrap();
    assert!(forecast.complete && actual.gaps.is_empty());
    let expected = [
        "adoption::action.commands",
        "architecture::action.accept",
        "architecture::action.discover",
        "architecture::action.guard",
    ];
    let predicted: Vec<_> = forecast
        .nodes
        .iter()
        .filter(|(_, n)| n.node.kind == "action")
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(predicted, expected);
    let changed: Vec<_> = actual
        .conclusions
        .iter()
        .filter(|(_, c)| c.basis == "RECHECK")
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(changed, expected);
    assert_eq!(
        actual.conclusions["architecture::action.python"].basis,
        "UNCHANGED"
    );
}

#[test]
fn requirement_and_test_seeds_reach_consumers_without_joining_siblings() {
    let dir = tempfile::tempdir().unwrap();
    let mut reader = publish(dir.path(), &library_registry(), "index");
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
        [
            "product.adoption",
            "product.architecture",
            "product.execution"
        ]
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
            "adoption::action.viewer",
            "architecture::action.accept",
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
            "product.architecture",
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
            "adoption::action.viewer",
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

#[test]
fn shared_verifiers_and_injections_reopen_each_consumer() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let paths = [
        "tests/fixtures/architecture_suites.rs",
        "tests/rust_architecture_host.rs",
        "tests/rust_architecture_mutations.rs",
    ];
    let registry = selected_inputs(root, &paths);
    let mut before = publish(root, &registry, "before");
    for (i, path) in paths.iter().enumerate() {
        let dest = root.join(path);
        fs::write(&dest, "Independent control changed").unwrap();
        let mut after = publish(root, &registry, &format!("post-{i}"));
        fs::copy(path, dest).unwrap();
        let report = workspace::compare(&mut before, &mut after, &[]).unwrap();
        assert!(report.gaps.is_empty());
        for action in [
            "capture", "python", "rust", "align", "assess", "guard", "snapshot", "accept",
            "discover",
        ] {
            let recheck = i != 2 || matches!(action, "guard" | "align" | "accept" | "discover");
            assert_eq!(
                report.conclusions[&format!("architecture::action.{action}")].basis,
                if recheck { "RECHECK" } else { "UNCHANGED" },
                "{path} {action}"
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn executable_bindings_reopen_trusted_and_ordinary_workspaces() {
    use std::os::unix::fs::PermissionsExt;
    for trusted in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let data = registry(root);
        let manifest = root.join("workspace.json");
        fs::write(&manifest, data.to_string()).unwrap();
        let trust = root.join("trust.json");
        fs::write(
            &trust,
            json!({"api":{"context":"context.json","files":["service.rs"]}}).to_string(),
        )
        .unwrap();
        fs::write(
            root.join("context.json"),
            json!({"implementation":"implementation.library"}).to_string(),
        )
        .unwrap();
        let build = |mode, name: &str| {
            fs::set_permissions(
                root.join("provider/service.rs"),
                fs::Permissions::from_mode(mode),
            )
            .unwrap();
            let result = workspace::build(
                &manifest,
                &root.join(name),
                trusted.then_some(trust.as_path()),
            )
            .unwrap();
            assert!(result.index.gaps.is_empty(), "{:?}", result.index.gaps);
            result
        };
        let mut before = build(0o644, "before");
        let mut after = build(0o755, "after");
        let id = "api::action.match";
        let a = before.node(id).unwrap().binding.as_ref().unwrap();
        let b = after.node(id).unwrap().binding.as_ref().unwrap();
        assert_eq!(a.sha256, b.sha256);
        assert_eq!((a.execute_bits, b.execute_bits), (Some(0), Some(0o111)));
        let report = workspace::compare(&mut before, &mut after, &[]).unwrap();
        for action in [id, "client::action.match"] {
            assert_eq!(report.conclusions[action].basis, "RECHECK");
        }
        let mut slice = workspace::query(&mut after, &[id.into()], Options::default()).unwrap();
        Slice::read(&serde_json::to_vec(&slice).unwrap()).unwrap();
        slice
            .nodes
            .get_mut(id)
            .unwrap()
            .node
            .binding
            .as_mut()
            .unwrap()
            .execute_bits = Some(0o644);
        assert!(Slice::read(&serde_json::to_vec(&slice).unwrap()).is_err());
    }
}

#[test]
fn each_reviewed_target_reopens_its_consumers() {
    mod reviewed {
        include!("fixtures/architecture_suites.rs");
        pub(super) fn targets() -> impl Iterator<Item = (&'static str, &'static str)> {
            SUITES.iter().flat_map(|suite| {
                assert!(!suite.controls.is_empty());
                suite.tests.iter().map(|(path, _)| (*path, suite.id))
            })
        }
    }
    let mut consumers = std::collections::BTreeMap::<_, std::collections::BTreeSet<_>>::new();
    for (path, action) in reviewed::targets() {
        consumers.entry(path).or_default().insert(action);
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let paths = consumers.keys().copied().collect::<Vec<_>>();
    let coverage: Value =
        serde_json::from_slice(include_bytes!("../verification/architecture/coverage.json"))
            .unwrap();
    let expectations = coverage["expectations"].as_array().unwrap();
    for (path, actions) in &consumers {
        let row = expectations
            .iter()
            .find(|row| row["path"] == *path)
            .unwrap_or_else(|| panic!("Missing target expectation for {path}"));
        for action in actions {
            assert!(
                row["actions"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(format!("action.{action}"))),
                "{path} lacks {action} coverage"
            );
        }
    }
    let registry = selected_inputs(root, &paths);
    let mut before = publish(root, &registry, "before");
    for (i, (path, actions)) in consumers.into_iter().enumerate() {
        let file = root.join(path);
        fs::write(&file, "Changed verification target").unwrap();
        let mut after = publish(root, &registry, &format!("changed-{i}"));
        fs::copy(path, &file).unwrap();
        let report = workspace::compare(&mut before, &mut after, &[]).unwrap();
        assert!(report.gaps.is_empty());
        for action in actions {
            assert_eq!(
                report.conclusions[&format!("architecture::action.{action}")].basis,
                "RECHECK",
                "{path} must reopen {action}"
            );
        }
    }
}

#[test]
fn build_inputs_reopen_their_consumers() {
    let files = [
        ("Cargo.toml", "guard"),
        ("Cargo.lock", "rust"),
        ("tests/fixtures/architecture_build.rs", "capture"),
        ("tests/rust_build_chain.rs", "snapshot"),
        ("verification/architecture/inventory.json", "snapshot"),
        ("skills/gdd/scripts/catalog.template", "snapshot"),
        ("skills/gdd/scripts/src/sync.rs", "snapshot"),
        ("skills/gdd/scripts/Cargo.lock", "snapshot"),
        ("skills/gdd/scripts/Cargo.toml", "snapshot"),
        ("skills/gdd/agents/openai.yaml", "discover"),
        ("schemas/validator-inputs.schema.json", "discover"),
    ];
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let files: Vec<_> = files
        .into_iter()
        .filter(|(path, _)| available_in_distribution(path))
        .collect();
    let paths: Vec<_> = files.iter().map(|(path, _)| *path).collect();
    let registry = selected_inputs(root, &paths);
    let mut before = publish(root, &registry, "before");
    for (i, (path, owner)) in files.iter().enumerate() {
        let dest = root.join(path);
        fs::write(&dest, "Changed input").unwrap();
        let mut after = publish(root, &registry, &format!("after-{i}"));
        fs::copy(path, dest).unwrap();
        let report = workspace::compare(&mut before, &mut after, &[]).unwrap();
        assert!(report.gaps.is_empty());
        assert_eq!(
            report.conclusions[&format!("architecture::action.{owner}")].basis,
            "RECHECK",
            "{path}"
        );
    }
}
