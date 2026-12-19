use gdd::{
    input::Value,
    report::CheckResult,
    work_overview::{
        EvidenceAction, WorkCheck, WorkOverview, work_overview, work_overview_text, work_report,
    },
};
use std::{fs, path::Path};

const FIXTURE: &str = "examples/agent-native";

#[test]
fn package_progress_tracks_only_targets_and_their_owners() {
    let fixture = Path::new(FIXTURE);
    let model = fixture.join("model.gdd.json");
    let run = tempfile::tempdir().unwrap();
    let events = run.path().join("events");
    fs::create_dir(&events).unwrap();
    let recorded = fixture.join("native-run");
    fs::copy(recorded.join("run.json"), run.path().join("run.json")).unwrap();
    let initial = work_overview(&model, run.path(), None).unwrap();
    let ready = initial
        .packages
        .iter()
        .filter(|p| p.available)
        .map(|p| p.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(ready, ["package.discount", "package.tax"]);
    let quote = initial.packages_for(&["component.quote".into()]);
    assert_eq!(quote.len(), 1);
    assert_eq!(quote[0].id, "package.quote");
    assert!(
        quote[0]
            .blockers
            .iter()
            .any(|s| s.contains("package.discount"))
    );
    assert!(quote[0].blockers.iter().any(|s| s.contains("package.tax")));
    assert_eq!(quote[0].verification, None);
    for n in 1..=6 {
        let name = format!("{n:06}.json");
        fs::copy(recorded.join("events").join(&name), events.join(name)).unwrap();
    }
    let mut later = work_overview(&model, run.path(), None).unwrap();
    assert!(later.retain_scope(&["action.unknown".into()]).is_err());
    later.retain_scope(&["action.quote".into()]).unwrap();
    assert_eq!(later.packages.len(), 1);
    assert!(later.packages[0].available);
    assert!(later.packages[0].blockers.is_empty());
    assert!(work_overview_text(&later, &[]).contains("available"));
    later.retain_scope(&["scenario.quote.cli".into()]).unwrap();
    assert!(later.packages.is_empty());
}

#[test]
fn captured_evidence_matches_the_run_and_keeps_original_references() {
    let legacy = WorkCheck {
        id: "check.legacy".into(),
        rule: None,
        result: CheckResult::Unknown,
        reason: "Evidence unavailable.".into(),
        code_revision: None,
        evidence_refs: vec![],
    };
    assert_eq!(serde_json::to_value(legacy).unwrap()["result"], "UNKNOWN");
    let fixture = Path::new(FIXTURE);
    let run = fixture.join("native-run");
    let model = fixture.join("model.gdd.json");
    let mut host: serde_json::Value =
        serde_json::from_slice(&fs::read(fixture.join("host.acceptance.json")).unwrap()).unwrap();
    let report = work_overview(&model, &run, Some(&Value::from(&host))).unwrap();
    assert!(report.plan_current && report.acceptance_current);
    for package in &report.packages {
        assert_eq!(package.phase, "integrated");
        assert_eq!(package.verification, Some(CheckResult::Pass));
        assert!(package.evidence.iter().any(|check| {
            check.id == "check.demo.all"
                && check
                    .evidence_refs
                    .iter()
                    .any(|r| r == "evidence.demo.final")
                && check.code_revision.as_deref() == Some(report.code_revision.as_str())
        }));
    }
    let package = &report.packages_for(&["component.discount".to_owned()])[0];
    let rules: std::collections::BTreeSet<_> = package
        .evidence
        .iter()
        .filter_map(|check| check.rule.as_deref())
        .collect();
    assert_eq!(
        rules,
        ["rule.discount_floor", "rule.input"].into_iter().collect()
    );
    let tax = &report.packages_for(&["action.tax".to_owned()])[0];
    assert!(
        tax.evidence
            .iter()
            .any(|check| check.rule.as_deref() == Some("rule.tax_floor"))
    );
    assert!(
        !tax.evidence
            .iter()
            .any(|check| check.rule.as_deref() == Some("rule.discount_floor"))
    );
    let saved = serde_json::to_vec(&report).unwrap();
    let offline: WorkOverview = serde_json::from_slice(&saved).unwrap();
    assert_eq!(offline.run_revision, report.run_revision);

    let mut untrusted = host.clone();
    untrusted["trusted_evidence"] = serde_json::json!([]);
    let untrusted = work_report(&model, &run, Some(&Value::from(&untrusted))).unwrap();
    let progress = untrusted.progress.as_ref().unwrap();
    assert!(untrusted.overview.packages.iter().any(|package| {
        package.evidence.iter().enumerate().any(|(index, check)| {
            progress.evidence_hint(package, index) == Some(EvidenceAction::AttestEvidence)
                && check.reason.contains("provenance")
                && check.evidence_refs.is_empty()
        })
    }));

    let tmp = tempfile::tempdir().unwrap();
    for name in ["model.gdd.json", "model.records.json", "REQUIREMENTS.md"] {
        fs::copy(fixture.join(name), tmp.path().join(name)).unwrap();
    }
    let records_path = tmp.path().join("model.records.json");
    let mut records: serde_json::Value =
        serde_json::from_slice(&fs::read(&records_path).unwrap()).unwrap();
    records["records"]
        .as_object_mut()
        .unwrap()
        .remove("evidence.demo.final")
        .unwrap();
    fs::write(records_path, serde_json::to_vec(&records).unwrap()).unwrap();
    let missing = work_report(
        &tmp.path().join("model.gdd.json"),
        &run,
        Some(&Value::from(&host)),
    )
    .unwrap();
    assert!(
        missing.overview.packages.iter().any(|package| {
            missing
                .progress
                .as_ref()
                .unwrap()
                .evidence_actions(package)
                .contains(&EvidenceAction::CollectEvidence)
        }),
        "{}",
        missing.text()
    );

    host["code_revision"] = "a-different-checkout".into();
    let stale = work_report(&model, &run, Some(&Value::from(&host))).unwrap();
    assert!(!stale.overview.acceptance_current);
    assert!(stale.overview.evidence_revision.is_none());
    assert!(stale.text().contains("Evidence is out of date"));
    assert!(
        stale
            .overview
            .packages
            .iter()
            .all(|p| p.verification == Some(CheckResult::Unknown)
                && p.evidence.iter().all(|e| e.evidence_refs.is_empty()))
    );
}

#[test]
fn model_changes_keep_history_and_require_a_new_plan() {
    let fixture = Path::new(FIXTURE);
    let tmp = tempfile::tempdir().unwrap();
    for name in ["model.gdd.json", "model.records.json", "REQUIREMENTS.md"] {
        fs::copy(fixture.join(name), tmp.path().join(name)).unwrap();
    }
    let model = tmp.path().join("model.gdd.json");
    let mut bytes = fs::read(&model).unwrap();
    bytes.push(b'\n');
    fs::write(&model, bytes).unwrap();
    let report = work_overview(&model, &fixture.join("native-run"), None).unwrap();
    assert_eq!(report.run_phase, "accepted");
    assert!(!report.acceptance_current && !report.plan_current);
    assert_ne!(
        report.spec_revision.as_deref(),
        Some(report.plan_spec_revision.as_str())
    );
    let history = gdd::work_overview::work_report(&model, &fixture.join("native-run"), None)
        .unwrap()
        .progress
        .unwrap();
    assert!(history.graph.is_none());
    assert_eq!(history.packages.integrated, 3);
}

fn head() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("events")).unwrap();
    fs::copy(
        Path::new(FIXTURE).join("native-run/run.json"),
        dir.path().join("run.json"),
    )
    .unwrap();
    dir
}

fn publish(dir: &Path, sequence: usize) {
    let name = format!("events/{sequence:06}.json");
    let tmp = dir.join("receipt");
    fs::copy(Path::new(FIXTURE).join("native-run").join(&name), &tmp).unwrap();
    fs::rename(tmp, dir.join(name)).unwrap();
}

fn capture(dir: &Path, args: &[&str]) -> serde_json::Value {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_gdd"))
        .current_dir(FIXTURE)
        .args(["work", "model.gdd.json", "--run"])
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn the_graph_counts_targets_once_and_requires_current_verification() {
    let tmp = head();
    let d = tmp.path();
    for (n, integrated, assigned, review) in [
        (0, 0, 0, 0),
        (1, 0, 1, 0),
        (2, 0, 2, 0),
        (3, 0, 1, 1),
        (4, 1, 1, 0),
        (5, 1, 0, 1),
        (6, 2, 0, 0),
        (7, 2, 1, 0),
        (8, 2, 0, 1),
        (9, 3, 0, 0),
        (10, 3, 0, 0),
    ] {
        if n > 0 {
            publish(d, n)
        }
        let report = capture(d, &[]);
        let p = &report["progress"];
        assert_eq!(p["event_count"], n);
        assert_eq!(p["graph"]["total"], 3);
        assert_eq!(p["graph"]["integrated"], integrated);
        assert_eq!(p["graph"]["verified"], 0);
        assert_eq!(p["packages"]["assigned"], assigned);
        assert_eq!(p["packages"]["review"], review);
        if n == 0 {
            assert_eq!(p["packages"]["ready"], 2);
            assert_eq!(p["packages"]["waiting"], 1);
            assert_eq!(p["packages"]["blocked"], 0);
        } else {
            assert_eq!(p["recent"][0]["sequence"], n);
        }
    }
    let report = capture(
        d,
        &[
            "--host-context",
            "host.acceptance.json",
            "--scope",
            "action.quote",
        ],
    );
    assert_eq!(report["progress"]["graph"]["verified"], 3);
    assert_eq!(report["progress"]["packages"]["total"], 1);
    assert_eq!(report["packages"].as_array().unwrap().len(), 1);
    let stale = capture(d, &["--host-context", "host.implementation.json"]);
    assert_eq!(stale["progress"]["graph"]["verified"], 0);
    assert_eq!(fs::read_dir(d.join("events")).unwrap().count(), 10);
}

#[test]
fn finishing_a_small_plan_leaves_other_graph_targets_unplanned() {
    use gdd::workflow_run::{advance_run, create_run};
    let root = Path::new(FIXTURE);
    let model = root.join("model.gdd.json");
    let tmp = tempfile::tempdir().unwrap();
    let run = tmp.path().join("run");
    let read = |path: &str| -> serde_json::Value {
        serde_json::from_slice(&fs::read(root.join(path)).unwrap()).unwrap()
    };
    let mut request = read("workflow.request.json");
    request["packages"].as_array_mut().unwrap().truncate(1);
    request["serialized"] = serde_json::json!([]);
    let plan = gdd::workflow::prepare_workflow(&model, &Value::from(&request), None).unwrap();
    let current = create_run(&model, &Value::from(&plan.artifact), &run, None).unwrap();
    let mut rev = current.revision;
    let mut host = read("host.implementation.json");
    for n in [1, 3, 4] {
        let mut event = read(&format!("native-run/events/{n:06}.json"))["event"].take();
        event["expected_revision"] = rev.into();
        if n == 4 {
            host["code_revision"] = event["code_revision"].clone();
        }
        let result = advance_run(
            &model,
            &run,
            &Value::from(&event),
            Some(&Value::from(&host)),
        )
        .unwrap();
        assert!(result.applied);
        rev = result.receipt.unwrap()["revision"].as_str().unwrap().into();
    }
    let report = capture(&run, &[]);
    let progress = &report["progress"];
    assert_eq!(progress["packages"]["integrated"], 1);
    assert_eq!(progress["packages"]["total"], 1);
    assert_eq!(progress["graph"]["integrated"], 1);
    assert_eq!(progress["graph"]["total"], 3);
    assert_eq!(progress["graph"]["targets"]["action.tax"], "unplanned");
    assert_eq!(progress["graph"]["targets"]["action.quote"], "unplanned");
    let parsed: gdd::work_overview::WorkReport = serde_json::from_value(report.clone()).unwrap();
    assert!(parsed.text().contains("1/3 integrated"));
    let old: WorkOverview = serde_json::from_value(report).unwrap();
    assert_eq!(old.packages.len(), 1);
}
