//! Independent, synthetic records exercise the gate. They are never published as evidence.
use gdd::report::CheckResult::{Fail, Pass, Unknown};
use gdd::{bundle, input::Value, pdd, validation, workflow, workflow_run};
use serde_json::{Value as Json, json};
use std::{fs, path::Path, process::Command};

const ACTION: &str = "action.match";
const MODEL: &str = "model.gdd.json";
const METHODS: [(&str, &str, &str); 3] = [
    ("pairs", "test", "only-seven"),
    ("all", "proof", "always-true"),
    ("inspection", "review", ""),
];

fn write(path: &Path, doc: &Json) {
    fs::write(path, serde_json::to_vec_pretty(doc).unwrap()).unwrap();
}

fn profile(default: &str) -> Json {
    json!({"format":"gdd-verification/0.1","default":default})
}

fn fixture(root: &Path, settings: Json, methods: &[(&str, &str, &str)]) -> Json {
    fixture_with(root, settings, methods, |_| {})
}

fn fixture_with(
    root: &Path,
    settings: Json,
    methods: &[(&str, &str, &str)],
    edit: impl FnOnce(&mut Json),
) -> Json {
    let mut model: Json =
        serde_json::from_slice(include_bytes!("../examples/pdd/model.gdd.json")).unwrap();
    model["project"]["verification_profile"] = settings;
    let rule = &mut model["nodes"]["rule.variant"];
    rule["rule"]["verification"] = json!(methods.iter().map(|m| m.0).collect::<Vec<_>>());
    rule["annotations"]["gdd.pdd"] = json!({});
    for (name, kind, _) in methods {
        rule["annotations"]["gdd.pdd"][name] = json!({
            "kind":kind,"claims":{(ACTION):[0]},"assumptions":[],"outside":[]
        });
    }
    edit(&mut model);
    write(&root.join(MODEL), &model);
    let mut ledger =
        json!({"format":"gdd-records/0.2","project_id":"project.variant","records":{}});
    write(&root.join("records.json"), &ledger);
    let snapshot = bundle::load_model_only(&root.join(MODEL));
    let spec = &snapshot.snapshot().unwrap().revision;
    let records = &mut ledger["records"];
    records["binding.variant"] = json!({
        "kind":"binding","spec_revision":spec,"targets":["rule.variant"],"implementation":"app",
        "role":"test","resource":"tests.rs","selector":{"kind":"whole-document"},
        "status":"checked","revision":spec,"code_revision":"current"
    });
    let env = json!({"independent_reviewer":"reviewer.one"});
    for &(method, kind, control) in methods {
        let id = format!("check.{method}");
        let plan = json!({
            "kind":"check","spec_revision":spec,"scope":["rule.variant"],"method":method,
            "required_environment": if kind == "review" {vec!["independent_reviewer"]} else {vec![]},
            "negative_controls": if control.is_empty() {vec![]} else {vec![control]}
        });
        records[format!("evidence.{method}")] = json!({
            "kind":"evidence","check":id,"check_revision":gdd::canonical_digest(&plan),
            "implementation":"app","spec_revision":spec,"code_revision":"current","scope":["rule.variant"],
            "checker":{"name":method,"version":"test"},"result":"PASS","executed":true,
            "reason":"Synthetic receipt for a validator regression test.","environment":env,
            "evidence_uri":format!("test/{method}")
        });
        records[id] = plan;
    }
    write(&root.join("records.json"), &ledger);
    json!({
        "implementation":"app","code_revision":"current",
        "policy":{"revision":"test","actor":"tester","activity":"acceptance","spec_revision":spec,
            "scope":[ACTION],"requirement":"none","authorities":["tester"],"basis":"Test fixture."},
        "verified_bindings":["binding.variant"],"environment":env,
        "negative_controls":["only-seven","always-true"],
        "trusted_evidence":methods.iter().map(|m|format!("evidence.{}",m.0)).collect::<Vec<_>>(),
        "supported_methods":methods.iter().map(|m|m.0).collect::<Vec<_>>()
    })
}

fn check(root: &Path, host: &Json, expected: gdd::report::CheckResult) -> pdd::Plan {
    let scope = [ACTION.to_owned()];
    let bundle = bundle::load_for_readiness(&root.join(MODEL), &scope);
    let host = Value::from(host);
    let plan = pdd::plan(&bundle, &scope, Some(&host)).unwrap();
    assert_eq!(plan.model, Pass, "{}", plan.text());
    assert_eq!(plan.readiness, Pass, "{}", plan.text());
    assert_eq!(plan.evidence_gate, expected, "{}", plan.text());
    assert!(
        plan.focused_text()
            .contains(&format!("Evidence gate {expected}"))
    );
    for obligation in &plan.obligations {
        assert!(
            plan.focused_text()
                .contains(&format!("{} / {}", obligation.rule, obligation.method))
        );
    }
    let report = validation::validate_with_options(
        &bundle,
        validation::ValidationOptions {
            profiles: &[validation::Profile::Records],
            scope: &scope,
            host_context: Some(&host),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(report.result("implementation"), expected);
    plan
}

#[test]
fn profiles_are_cumulative_and_current_failures_survive_gaps() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let basic = [("pairs", "test", "")];
    let repeated = [METHODS[0], ("all", "proof", "only-seven")];
    for (name, methods, expected) in [
        ("standard", &basic[..], Pass),
        ("defensive", &basic, Unknown),
        ("defensive", &METHODS[..1], Pass),
        ("adversarial", &METHODS[..1], Unknown),
        ("adversarial", &repeated, Unknown),
        ("adversarial", &METHODS[..2], Pass),
        ("high-assurance", &METHODS[..2], Unknown),
        ("high-assurance", &METHODS, Pass),
    ] {
        let host = fixture(root, profile(name), methods);
        let plan = check(root, &host, expected);
        assert_eq!(plan.gaps.is_empty(), expected == Pass);
        assert!(plan.text().contains(&format!("Verification {name}")));
    }
    let mut host = fixture(root, profile("high-assurance"), &METHODS);
    let trust = host.clone();
    host["negative_controls"] = json!(["only-seven"]);
    check(root, &host, Unknown);
    host = trust.clone();
    host["trusted_evidence"] = json!(["evidence.pairs", "evidence.all"]);
    check(root, &host, Unknown);
    host = trust;
    host["environment"] = json!({});
    check(root, &host, Unknown);
    host["environment"] = json!({"independent_reviewer":"other"});
    check(root, &host, Unknown);
    host["negative_controls"] = json!([]);
    check(root, &host, Unknown);
    let host = fixture(root, profile("high-assurance"), &METHODS[..1]);
    let path = root.join("records.json");
    let mut records: Json = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    records["records"]["evidence.pairs"]["result"] = json!("FAIL");
    write(&path, &records);
    assert!(!check(root, &host, Fail).gaps.is_empty());
}

#[test]
fn each_postcondition_needs_its_own_depth_and_lower_overrides_keep_the_ordinary_checks() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut settings = profile("high-assurance");
    settings["overrides"] = json!({(ACTION):"standard"});
    let mut host = fixture(root, settings, &METHODS[..2]);
    check(root, &host, Pass);
    host["trusted_evidence"] = json!(["evidence.pairs"]);
    check(root, &host, Unknown);
    fixture(root, profile("adversarial"), &METHODS[..2]);
    let model = root.join(MODEL);
    let mut m: Json = serde_json::from_slice(&fs::read(&model).unwrap()).unwrap();
    m["nodes"][ACTION]["contract"]["postconditions"]
        .as_array_mut()
        .unwrap()
        .push(json!("A second claim."));
    m["nodes"]["rule.variant"]["annotations"]["gdd.pdd"]["pairs"]["claims"][ACTION] = json!([0, 1]);
    write(&model, &m);
    let spec = bundle::load_model_only(&model)
        .snapshot()
        .unwrap()
        .revision
        .clone();
    let records = root.join("records.json");
    let mut data: Json = serde_json::from_slice(&fs::read(&records).unwrap()).unwrap();
    let entries = data["records"].as_object_mut().unwrap();
    entries.retain(|_, r| r["kind"] == "check");
    for r in entries.values_mut() {
        r["spec_revision"] = json!(spec);
    }
    write(&records, &data);
    let scope = [ACTION.to_string()];
    let report = pdd::plan(&bundle::load_for_readiness(&model, &scope), &scope, None).unwrap();
    assert!(report.actions[0].unmapped.is_empty());
    assert_eq!(report.gaps.len(), 1, "{}", report.text());
    assert!(report.gaps[0].contains("action.match[1]"));
}

#[test]
fn the_cli_self_model_selects_a_controlled_plan_without_attesting_its_execution() {
    let cli = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .args([
            "pdd",
            "verification/cli/gdd.json",
            "--scope",
            "action.pdd",
            "--require-evidence",
        ])
        .output()
        .unwrap();
    assert_eq!(cli.status.code(), Some(2));
    let plan: Json = serde_json::from_slice(&cli.stdout).unwrap();
    assert_eq!(plan["actions"][0]["verification_level"], "defensive");
    assert_eq!(plan["gaps"], json!([]));
    assert_eq!(
        plan["obligations"][0]["plan"]["negative_controls"],
        json!(["strict-and-planning"])
    );
    assert_eq!(plan["evidence_gate"], "UNKNOWN");
}

fn integrate_and_try_acceptance(
    root: &Path,
    methods: &[(&str, &str, &str)],
) -> (Json, workflow_run::AdvanceResult) {
    let model = root.join(MODEL);
    let mut settings = profile("standard");
    settings["overrides"] = json!({(ACTION):"high-assurance"});
    let host = fixture(root, settings, methods);
    let checks = methods
        .iter()
        .map(|m| format!("check.{}", m.0))
        .collect::<Vec<_>>();
    let request = json!({
        "format":"gdd-work-request/0.1","id":"work.example","objective":"Check comparison.",
        "implementation":"app","base_code_revision":"base","packages":[{
            "id":"package.one","scope":[ACTION],"workspace":"one","read_resources":[],
            "write_resources":["tests.rs"],"deliverables":["Test"],"integration_plan":"Check."}],
        "serialized":[],"integration":{"owner":"tester","checks":checks}
    });
    let mut packet = workflow::prepare_workflow(&model, &Value::from(&request), None)
        .unwrap()
        .artifact;
    assert_eq!(
        packet["packages"][0]["verification_levels"][ACTION],
        "high-assurance"
    );
    let original = Value::from(&packet);
    packet["packages"][0]["verification_levels"][ACTION] = json!("standard");
    assert_ne!(
        workflow::verify_workflow(&model, &Value::from(&packet), None)
            .unwrap()
            .result("readiness"),
        Pass
    );
    let run = root.join("run");
    let start = workflow_run::create_run(&model, &original, &run, None).unwrap();
    assert_eq!(start.available_packages, ["package.one"]);
    let mut actor = host.clone();
    actor["policy"]["activity"] = json!("implementation");
    actor["code_revision"] = json!("base");
    let mut head = start.revision;
    for mut event in [
        json!({"type":"dispatch","package":"package.one","attempt":"one"}),
        json!({"type":"submit","package":"package.one","attempt":"one","summary":"Tested.",
            "artifact_uri":"test","changed_resources":["tests.rs"]}),
        json!({"type":"integrate","package":"package.one","attempt":"one","base_code_revision":"base",
            "code_revision":"current","verified_resources":["tests.rs"],
            "review":{"reviewer":"tester","verdict":"PASS","evidence_uri":"review"}}),
    ] {
        if event["type"] == "integrate" {
            actor["code_revision"] = json!("current");
        }
        event["expected_revision"] = json!(head);
        event["idempotency_key"] = event["type"].clone();
        let response = workflow_run::advance_run(
            &model,
            &run,
            &Value::from(&event),
            Some(&Value::from(&actor)),
        )
        .unwrap();
        assert!(response.applied, "{response:?}");
        head = response.receipt.unwrap()["revision"]
            .as_str()
            .unwrap()
            .into();
    }
    let accept = json!({"type":"accept","expected_revision":head,"idempotency_key":"accept"});
    let result = workflow_run::advance_run(
        &model,
        &run,
        &Value::from(&accept),
        Some(&Value::from(&host)),
    )
    .unwrap();
    if !result.applied {
        assert_eq!(workflow_run::load_journal(&run).unwrap().revision(), head);
    }
    (host, result)
}

#[test]
fn current_review_is_required_again_when_reconciling_an_accepted_run() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let (mut host, result) = integrate_and_try_acceptance(root, &METHODS);
    assert!(result.applied, "{result:?}");
    let current = |h: &Json| {
        workflow_run::run_status(&root.join(MODEL), &root.join("run"), Some(&Value::from(h)))
            .unwrap()
            .acceptance_current
    };
    assert!(current(&host));
    host["environment"] = json!({});
    assert!(!current(&host));
}

#[test]
fn action_overrides_reject_unknown_nodes_and_remain_bound_to_the_workplan() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let model = root.join(MODEL);
    let run = root.join("run");
    let mut settings = profile("standard");
    settings["overrides"] = json!({(ACTION):"high-assurance"});
    let (host, result) = integrate_and_try_acceptance(root, &METHODS[..1]);
    let plan = check(root, &host, Unknown);
    assert_eq!(
        plan.actions[0].verification_level,
        Some(gdd::verification::Level::HighAssurance)
    );
    assert!(!result.applied);
    assert_eq!(result.report.unwrap().result("implementation"), Unknown);
    let before = root.join("before");
    fs::create_dir(&before).unwrap();
    fixture(&before, settings.clone(), &METHODS[..1]);
    let fresh = fixture(root, profile("standard"), &METHODS[..1]);
    let diff = gdd::model_diff::diff_models(&before.join(MODEL), &model).unwrap();
    assert!(
        diff.advisories
            .iter()
            .any(|a| a.code == "VERIFICATION_LEVEL_LOWERED"
                && a.id == ACTION
                && a.before == "high-assurance"
                && a.after == "standard")
    );
    let reversed = gdd::model_diff::diff_models(&model, &before.join(MODEL)).unwrap();
    assert!(
        !reversed
            .advisories
            .iter()
            .any(|a| a.code == "VERIFICATION_LEVEL_LOWERED")
    );
    check(root, &fresh, Pass);
    assert_ne!(
        workflow_run::run_status(&model, &run, Some(&Value::from(&fresh)))
            .unwrap()
            .report
            .result("readiness"),
        Pass
    );
    for id in ["action.typo", "rule.variant"] {
        settings["overrides"] = json!({(id):"standard"});
        fixture(root, settings.clone(), &METHODS);
        let report = pdd::plan(
            &bundle::load_for_readiness(&model, &[ACTION.into()]),
            &[ACTION.into()],
            None,
        )
        .unwrap();
        assert_eq!(report.model, Fail);
    }
}

#[test]
fn init_and_discovery_expose_the_same_levels_and_reject_typos() {
    let dir = tempfile::tempdir().unwrap();
    let cli = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_gdd"));
        cmd.current_dir(dir.path());
        cmd
    };
    let capabilities: Json =
        serde_json::from_slice(&cli().arg("capabilities").output().unwrap().stdout).unwrap();
    assert_eq!(
        capabilities["verification_profiles"],
        json!(["standard", "defensive", "adversarial", "high-assurance"])
    );
    for level in capabilities["verification_profiles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
    {
        let result = cli()
            .args(["init", level, "--verification-profile", level, "--wiki"])
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        let path = dir.path().join(level).join("gdd.json");
        let model: Json = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(model["project"]["verification_profile"], profile(level));
        assert!(
            cli()
                .arg("validate")
                .arg(&path)
                .args(["--profile", "model"])
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    assert!(
        !cli()
            .args(["init", "oops", "--verification-profile", "typo"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert!(!dir.path().join("oops").exists());
}

#[test]
fn one_read_for_two_targets_keeps_the_union_of_required_methods() {
    let path = Path::new("examples/agent-native/model.gdd.json");
    let bundle = bundle::load_model_only(path);
    let scope = ["action.discount".to_owned(), "action.tax".to_owned()];
    let methods = |plan: &pdd::Plan| {
        plan.obligations
            .iter()
            .map(|o| {
                (
                    o.rule.clone(),
                    o.method.clone(),
                    o.plan_id.clone(),
                    o.check_revision.clone(),
                )
            })
            .collect::<std::collections::BTreeSet<_>>()
    };
    let separate = scope
        .each_ref()
        .map(|id| pdd::plan(&bundle, std::slice::from_ref(id), None).unwrap());
    let plan = &separate[0];
    let view = plan.focused_text();
    assert!(view.len() < plan.text().len());
    assert_eq!(view.matches("Plan check.demo.all").count(), 1);
    assert!(view.contains("Shared check.demo.all"));
    assert!(view.contains("Context gate rule.tax_floor"));
    assert!(!view.contains("action.tax (context)"));
    let revision = plan
        .obligations
        .iter()
        .find(|o| o.rule == "rule.tax_floor")
        .unwrap()
        .check_revision
        .as_deref()
        .unwrap();
    assert!(view.lines().any(|line| line.starts_with("Context gate rule.tax_floor") && line.ends_with(revision)));
    for o in &plan.obligations {
        assert!(view.contains(&format!(
            "{} / {}  {}",
            o.rule, o.method, o.assessment.result
        )));
    }
    let combined = pdd::plan(&bundle, &scope, None).unwrap();
    assert_eq!(
        methods(&combined),
        &methods(&separate[0]) | &methods(&separate[1])
    );
    let view = combined.focused_text();
    assert_eq!(view.matches("Plan check.demo.all").count(), 1);
    assert_eq!(view.matches("(target)").count(), 2);
    assert!(view.len() < separate.iter().map(|p| p.text().len()).sum::<usize>());
    assert_eq!(combined.exit_code(true), 2);
    // Simulate an assessed failure to challenge the projection in isolation.
    let [mut failed, _] = separate;
    let tax = failed
        .obligations
        .iter_mut()
        .find(|o| o.rule == "rule.tax_floor")
        .unwrap();
    tax.assessment.result = Fail;
    let statement = tax.statement.clone();
    assert!(failed.focused_text().contains(&statement));
}

#[test]
fn one_restore_check_covers_two_claims_only_while_current() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mut host = fixture_with(
        root,
        profile("defensive"),
        &[("restore", "test", "revival")],
        |m| {
            m["nodes"][ACTION]["contract"]["postconditions"] =
                json!(["Keep the retained record.", "Exclude the erased record."]);
            m["nodes"]["rule.variant"]["annotations"]["gdd.pdd"]["restore"]["claims"][ACTION] =
                json!([0, 1]);
        },
    );
    host["negative_controls"] = json!(["revival"]);
    let run = |host: &Json, code| {
        write(&root.join("host.json"), host);
        let output = Command::new(env!("CARGO_BIN_EXE_gdd"))
            .current_dir(root)
            .args([
                "pdd",
                MODEL,
                "--scope",
                ACTION,
                "--format",
                "focus",
                "--require-evidence",
                "--host-context",
                "host.json",
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code), "{output:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("Keep the retained") && text.contains("Exclude the erased"));
        assert_eq!(text.matches("Plan check.restore").count(), 1);
        assert!(text.contains("[0, 1]") && text.contains("revival"));
        text
    };
    let path = root.join("records.json");
    let mut records: Json = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    for restored in [vec![], vec!["retained", "erased"], vec!["retained"]] {
        let passed = restored.contains(&"retained") && !restored.contains(&"erased");
        records["records"]["evidence.restore"]["result"] =
            json!(if passed { "PASS" } else { "FAIL" });
        write(&path, &records);
        let expected = if restored == ["retained"] { 0 } else { 1 };
        assert!(run(&host, expected).contains(if expected == 0 {
            "Evidence gate PASS"
        } else {
            "Evidence gate FAIL"
        }));
    }
    host["code_revision"] = json!("changed");
    assert!(run(&host, 2).contains("Evidence gate UNKNOWN"));
    host["code_revision"] = json!("current");
    host["trusted_evidence"] = json!([]);
    assert!(run(&host, 2).contains("UNKNOWN is not an assignment"));
    assert!(!root.join("run").exists());
}
