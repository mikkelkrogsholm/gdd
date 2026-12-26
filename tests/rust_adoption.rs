//! A task can start with one action and keep its revision and effective policy.
use serde_json::{Value, json};
use std::{path::Path, process::Command};

fn inspect(model: &str, action: &str, command: &str, flags: &[&str], exit: i32) -> Vec<u8> {
    let result = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .args([command, model, "--scope", action])
        .args(flags)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(exit), "{result:?}");
    result.stdout
}

#[test]
fn verification_keeps_action_policy() {
    use gdd::{input, workflow, workflow_run};

    let model = "verification/cli/gdd.json";
    let dir = tempfile::tempdir().unwrap();
    let run = dir.path().join("run");
    let request = json!({
        "format":"gdd-work-request/0.1", "id":"workflow.cli", "objective":"Check CLI output.",
        "implementation":"app", "base_code_revision":"base",
        "packages":[{
            "id":"package.cli", "scope":["action.pdd"], "workspace":"cli",
            "read_resources":[], "write_resources":["tests.rs"],
            "deliverables":["tests.rs"], "integration_plan":"Check the integrated CLI."
        }],
        "serialized":[], "integration":{"owner":"tester", "checks":["check.pdd"]}
    });
    let plan =
        workflow::prepare_workflow(Path::new(model), &input::Value::from(&request), None).unwrap();
    let draft = workflow_run::create_run(
        Path::new(model),
        &input::Value::from(&plan.artifact),
        &run,
        None,
    )
    .unwrap();
    let scoped =
        |command: &str, flags: &[&str], exit| inspect(model, "action.pdd", command, flags, exit);
    let impact: Value = serde_json::from_slice(&scoped("impact", &[], 0)).unwrap();
    let pdd: Value = serde_json::from_slice(&scoped("pdd", &["--require-evidence"], 2)).unwrap();
    let work: Value =
        serde_json::from_slice(&scoped("work", &["--run", run.to_str().unwrap()], 0)).unwrap();
    let context: Value = serde_json::from_slice(&scoped("context", &[], 0)).unwrap();
    let status: Value = serde_json::from_slice(&scoped("status", &[], 0)).unwrap();
    for report in [&impact, &pdd, &work, &context, &status] {
        assert_eq!(report["spec_revision"], plan.artifact["spec_revision"]);
    }
    assert_eq!(impact["scope"], json!(["action.pdd"]));
    assert_eq!(pdd["scope"], impact["scope"]);
    assert_eq!(pdd["actions"][0]["verification_level"], "defensive");
    assert_eq!(pdd["evidence_gate"], "UNKNOWN");
    let text = String::from_utf8(scoped(
        "pdd",
        &["--require-evidence", "--format", "text"],
        2,
    ))
    .unwrap();
    assert!(text.contains("Verification defensive"));
    assert!(text.contains("Evidence gate UNKNOWN"));
    assert!(text.contains(pdd["obligations"][0]["check_revision"].as_str().unwrap()));
    assert_eq!(work["packages"][0]["scope"], impact["scope"]);
    assert_eq!(
        work["packages"][0]["verification_levels"]["action.pdd"],
        "defensive"
    );
    assert_eq!(work["run_revision"], draft.revision);
    assert_eq!(work["progress"]["event_count"], 0);
    assert!(
        std::fs::read_dir(run.join("events"))
            .unwrap()
            .next()
            .is_none()
    );
}

#[test]
fn each_adoption_task_can_be_inspected_independently() {
    let model = "verification/adoption/gdd.json";
    for task in [
        "model",
        "sources",
        "change",
        "gaps",
        "coverage",
        "verify",
        "coordinate",
        "commands",
        "bundle",
        "viewer",
        "packages",
        "scale",
    ] {
        let action = format!("action.{task}");
        let bytes = inspect(model, &action, "pdd", &[], 0);
        let plan: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(plan["model"], "PASS");
        assert_eq!(plan["readiness"], "PASS");
        assert_eq!(plan["gaps"], json!([]));
        assert_eq!(plan["actions"].as_array().unwrap().len(), 1);
        assert_eq!(plan["actions"][0]["id"], action);
        assert_eq!(plan["obligations"].as_array().unwrap().len(), 1);
        let obligation = &plan["obligations"][0];
        assert_eq!(obligation["plan_id"], format!("check.{task}"));
        assert!(
            !obligation["plan"]["negative_controls"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        assert_eq!(plan["evidence_gate"], "UNKNOWN");
    }
}

#[test]
fn unavailable_history_keeps_current_obligations_and_failures_visible() {
    use std::fs;
    const MODEL: &str = "model.gdd.json";
    let source = Path::new("examples/agent-native");
    let dir = tempfile::tempdir().unwrap();
    for file in [MODEL, "REQUIREMENTS.md", "host.acceptance.json"] {
        fs::copy(source.join(file), dir.path().join(file)).unwrap();
    }
    let mut ledger: Value =
        serde_json::from_slice(&fs::read(source.join("model.records.json")).unwrap()).unwrap();
    let mut old = ledger["records"]["check.demo.all"].clone();
    old["spec_revision"] = json!(format!("sha256:{}", "a".repeat(64)));
    for (history, verdict, exit, gate) in [
        (false, "FAIL", 1, "FAIL"),
        (true, "FAIL", 1, "FAIL"),
        (true, "PASS", 2, "UNKNOWN"),
    ] {
        ledger["records"]["evidence.demo.final"]["result"] = json!(verdict);
        if history {
            ledger["records"]["check.previous"] = old.clone();
        }
        fs::write(
            dir.path().join("model.records.json"),
            serde_json::to_vec(&ledger).unwrap(),
        )
        .unwrap();
        let run = Command::new(env!("CARGO_BIN_EXE_gdd"))
            .current_dir(dir.path())
            .args([
                "pdd",
                MODEL,
                "--scope",
                "action.discount",
                "--host-context",
                "host.acceptance.json",
                "--require-evidence",
            ])
            .output()
            .unwrap();
        assert_eq!(run.status.code(), Some(exit));
        let plan: Value = serde_json::from_slice(&run.stdout).unwrap();
        assert_eq!(
            plan["other_checks"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["diagnostics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["code"] == "REVISION_UNRESOLVED")),
            history
        );
        assert_eq!(plan["model"], if history { "UNKNOWN" } else { "PASS" });
        assert_eq!(plan["implementation"], verdict);
        assert_eq!(plan["evidence_gate"], gate);
        let obligations = plan["obligations"].as_array().unwrap();
        assert_eq!(obligations.len(), 4);
        assert!(
            obligations
                .iter()
                .all(|item| item["plan_id"] == "check.demo.all"
                    && item["assessment"]["result"] == verdict)
        );
    }
}

#[test]
fn historical_receipts_cannot_mask_a_current_failure() {
    use std::fs;
    let source = Path::new("examples/agent-native");
    let dir = tempfile::tempdir().unwrap();
    for file in ["model.gdd.json", "REQUIREMENTS.md"] {
        fs::copy(source.join(file), dir.path().join(file)).unwrap();
    }
    let read =
        |file| serde_json::from_slice::<Value>(&fs::read(source.join(file)).unwrap()).unwrap();
    // The historical demo predates PDD mappings. Supply a complete synthetic
    // mapping so that the positive case really can satisfy the strict gate.
    let mut m = read("model.gdd.json");
    m["format"] = json!("gdd/0.3");
    for (id, node) in m["nodes"].as_object_mut().unwrap() {
        if node["kind"] == "component" {
            node["boundary"] = json!({"responsibility":node["description"],"rationale":"Separate test components.","excludes":[]});
        } else if node["kind"] == "action" {
            node["contract"]["postconditions"] = json!([node["description"]]);
        } else if node["kind"] == "rule" {
            let claims = if id == "rule.quote_composition" {
                json!({"action.quote":[0]})
            } else {
                json!({})
            };
            node["annotations"]["gdd.pdd"]["stdlib_unittest"] = json!({
                "kind":"test","claims":claims,"assumptions":[],"outside":[]});
        }
    }
    let path = dir.path().join("model.gdd.json");
    fs::write(&path, m.to_string()).unwrap();
    let spec = json!(
        gdd::bundle::load_model_only(&path)
            .snapshot()
            .unwrap()
            .revision
    );
    let mut ledger = read("model.records.json");
    for r in ledger["records"].as_object_mut().unwrap().values_mut() {
        r["spec_revision"] = spec.clone();
    }
    ledger["records"]["evidence.demo.final"]["check_revision"] =
        json!(gdd::canonical_digest(&ledger["records"]["check.demo.all"]));
    let mut old = ledger["records"]["evidence.demo.final"].clone();
    old["code_revision"] = json!("previous");
    ledger["records"]["evidence.previous"] = old;
    for (now, before, trust, choose, exit, gate) in [
        ("FAIL", "PASS", true, false, 1, "FAIL"),
        ("PASS", "FAIL", true, false, 2, "UNKNOWN"),
        ("FAIL", "PASS", false, false, 2, "UNKNOWN"),
        ("PASS", "FAIL", true, true, 0, "PASS"),
        ("FAIL", "PASS", true, true, 1, "FAIL"),
    ] {
        let mut host = read("host.acceptance.json");
        host["policy"]["spec_revision"] = spec.clone();
        if !trust {
            host["trusted_evidence"] = json!(["evidence.previous"]);
        }
        if choose {
            host["evidence_selection"] = json!({"check.demo.all":"evidence.demo.final"});
        }
        ledger["records"]["evidence.demo.final"]["result"] = json!(now);
        ledger["records"]["evidence.previous"]["result"] = json!(before);
        fs::write(dir.path().join("model.records.json"), ledger.to_string()).unwrap();
        fs::write(dir.path().join("host"), host.to_string()).unwrap();
        let result = Command::new(env!("CARGO_BIN_EXE_gdd"))
            .current_dir(dir.path())
            .args([
                "pdd",
                "model.gdd.json",
                "--scope",
                "action.quote",
                "--host-context",
                "host",
                "--require-evidence",
            ])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(exit), "{now} {trust} {choose}");
        let report: Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(report["evidence_gate"], gate);
        let all = report["obligations"].as_array().unwrap();
        assert_eq!(all.len(), 4);
        for item in all {
            assert_eq!(item["assessment"]["result"], gate);
            if !choose {
                assert!(
                    item["assessment"]["diagnostics"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|d| d["code"] == "EVIDENCE_SELECTION_REQUIRED")
                );
            }
        }
    }
}
