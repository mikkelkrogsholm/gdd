//! Distribution controls for the optional workspace format and examples.
use gdd::workspace::Slice;
use serde_json::{Value, json};

#[test]
fn shared_validation_changes_reopen_the_five_workspace_actions() {
    use gdd::workspace;
    use std::{fs, path::Path};
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let data: Value =
        serde_json::from_slice(include_bytes!("../verification/workspace.json")).unwrap();
    let mut member = data["graphs"]["workspace"].clone();
    // Isolate this file from the rest of the checkout, including the viewer
    // sources that are distributed separately from the library archive.
    let file = "src/workspace/validate.rs";
    member["bindings"]
        .as_object_mut()
        .unwrap()
        .retain(|_, binding| binding["path"] == file);
    for path in [
        file,
        "verification/workspaces/gdd.json",
        "verification/workspaces/claims.md",
        "verification/workspaces/records.json",
    ] {
        let target = root.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join(path), target).unwrap();
    }
    let manifest = root.join("workspace.json");
    fs::write(
        &manifest,
        json!({"format":workspace::FORMAT,"id":"workspace.review",
        "repositories":{"gdd":{"path":".","revision":"worktree"}},"graphs":{"workspace":member}})
        .to_string(),
    )
    .unwrap();
    let mut before = workspace::build(&manifest, &root.join("before"), None).unwrap();
    fs::write(root.join(file), "// Changed validation input.\n").unwrap();
    let mut after = workspace::build(&manifest, &root.join("after"), None).unwrap();
    let report = workspace::compare(&mut before, &mut after, &[]).unwrap();
    assert!(report.gaps.is_empty());
    assert_eq!(report.conclusions.len(), 5);
    for name in ["capture", "slice", "compare", "impact", "view"] {
        assert_eq!(
            report.conclusions[&format!("workspace::action.{name}")].basis,
            "RECHECK"
        );
    }
}

#[test]
fn shipped_workspaces_have_qualified_endpoints_and_a_readable_prediction() {
    let schema: Value =
        serde_json::from_slice(include_bytes!("../schemas/workspace.schema.json")).unwrap();
    let validator = jsonschema::draft202012::options()
        .offline()
        .build(&schema)
        .unwrap();
    for manifest in [
        include_str!("../verification/workspace.json"),
        include_str!("../examples/workspaces/workspace.json"),
    ] {
        let mut data: Value = serde_json::from_str(manifest).unwrap();
        validator.validate(&data).unwrap();
        data["links"][0]["to"] = json!("action.render");
        assert!(!validator.is_valid(&data));
    }
    let prediction = Slice::read(include_bytes!(
        "../verification/workspaces/prediction.gddslice"
    ))
    .unwrap();
    let comparison: Value =
        serde_json::from_slice(include_bytes!("../verification/workspaces/comparison.json"))
            .unwrap();
    assert_eq!(comparison["before"], prediction.revision);
    assert_eq!(
        prediction.path("cli::action.pdd").unwrap(),
        ["reports::action.render", "cli::action.pdd"]
    );
    assert_eq!(
        prediction.checks,
        ["cli::check.pdd", "reports::check.render"]
    );
    for (name, item) in comparison["conclusions"].as_object().unwrap() {
        assert_eq!(
            prediction.nodes.contains_key(name),
            item["basis"] == "RECHECK"
        );
        assert_eq!(item["implementation"], "UNKNOWN");
    }
}

#[test]
fn changing_manifest_name_keeps_the_old_plan_historical() {
    use gdd::workspace::{self, Options};
    use std::fs;
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    // Renaming the manifest changes the model snapshot even with the same bytes.
    fs::write(
        dir.join("gdd.json"),
        include_bytes!("../examples/pdd/model.gdd.json"),
    )
    .unwrap();
    fs::write(
        dir.join("records.json"),
        include_bytes!("../examples/pdd/records.json"),
    )
    .unwrap();
    let manifest = dir.join("workspace.json");
    fs::write(
        &manifest,
        json!({"format":workspace::FORMAT,"id":"workspace.renamed",
        "repositories":{"member":{"path":".","revision":"worktree"}},
        "graphs":{"part":{"repository":"member","model":"gdd.json"}}})
        .to_string(),
    )
    .unwrap();
    let mut reader = workspace::build(&manifest, &dir.join("index"), None).unwrap();
    let result = workspace::impact(
        &mut reader,
        &["part::action.match".into()],
        Options::default(),
    )
    .unwrap();
    assert!(result.checks.is_empty());
    assert!(result.graphs["part"].omitted_records["check.variant"].contains("Historical"));
    let text = std::process::Command::new(env!("CARGO_BIN_EXE_gdd"))
        .current_dir(dir)
        .args([
            "workspace",
            "impact",
            "index",
            "--scope",
            "part::action.match",
            "--format",
            "text",
        ])
        .output()
        .unwrap();
    assert!(
        String::from_utf8(text.stdout)
            .unwrap()
            .contains("Omitted part::check.variant")
    );
}
