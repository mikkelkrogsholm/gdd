//! The five checks stay mandatory even when the working tree has no host evidence.
use serde_json::Value;
use std::{fs, path::Path, process::Command};

#[test]
fn observer_plan_rejects_missing_controls_and_stale_sources() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for file in ["gdd.json", "records.json", "claims.md"] {
        fs::copy(
            Path::new("verification/observers").join(file),
            root.join(file),
        )
        .unwrap();
    }
    let complete = || {
        let out = Command::new(env!("CARGO_BIN_EXE_gdd"))
            .current_dir(root)
            .args([
                "pdd",
                "gdd.json",
                "--scope",
                "action.discovery",
                "--require-evidence",
            ])
            .output()
            .unwrap();
        assert!(!out.status.success());
        let Ok(report) = serde_json::from_slice::<Value>(&out.stdout) else {
            return false;
        };
        let Some(plans) = report["obligations"].as_array() else {
            return false;
        };
        plans.len() == 5
            && ["contract", "inputs", "decision", "tools", "discovery"]
                .iter()
                .all(|id| {
                    plans.iter().any(|p| {
                        p["plan_id"] == format!("check.{id}")
                            && p["plan"]["negative_controls"]
                                .as_array()
                                .is_some_and(|a| !a.is_empty())
                    })
                })
    };
    assert!(complete());
    let file = root.join("records.json");
    let original = fs::read(&file).unwrap();
    let mut records: Value = serde_json::from_slice(&original).unwrap();
    records["records"]
        .as_object_mut()
        .unwrap()
        .remove("check.inputs");
    fs::write(&file, records.to_string()).unwrap();
    assert!(!complete());
    fs::write(&file, original).unwrap();
    assert!(complete());
    fs::write(root.join("claims.md"), "Changed claims").unwrap();
    assert!(!complete());
}
