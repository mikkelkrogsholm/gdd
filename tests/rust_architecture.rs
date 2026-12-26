//! The roadmap must be executable as a draft without certifying future code.
use gdd::{bundle, input, pdd, workflow, workflow_run};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const MODEL: &str = "verification/architecture/gdd.json";
const REQUEST: &str = include_str!("../verification/architecture/request.json");
const ACTIONS: [&str; 9] = [
    "accept", "align", "assess", "capture", "discover", "guard", "python", "rust", "snapshot",
];

#[test]
fn plans_cover_the_target_without_claiming_an_implementation() {
    let path = Path::new(MODEL);
    let scope = ACTIONS.map(|name| format!("action.{name}"));
    let model = bundle::load_for_readiness(path, &scope);
    let plan = pdd::plan(&model, &scope, None).unwrap();
    assert_eq!(plan.exit_code(false), 0);
    assert_eq!(plan.exit_code(true), 2);
    assert!(plan.gaps.is_empty());
    assert_eq!(plan.obligations.len(), scope.len());
    for name in ACTIONS {
        let id = format!("check.{name}");
        let check = plan
            .obligations
            .iter()
            .find(|o| o.plan_id.as_ref() == Some(&id))
            .unwrap();
        assert_eq!(check.targets, [format!("action.{name}")]);
        assert_eq!(check.assessment.result, gdd::report::CheckResult::Unknown);
        let record = check.plan.as_ref().unwrap();
        assert!(
            record["required_environment"]
                .as_array()
                .unwrap()
                .iter()
                .any(|key| key == "gdd_inventory")
        );
        assert!(!record["negative_controls"].as_array().unwrap().is_empty());
        for case in ["normal", "boundary"] {
            assert!(check.scenarios.contains(&format!("scenario.{case}.{name}")));
        }
    }
    let rust = ["action.rust".into()];
    let slice = pdd::plan(&bundle::load_for_readiness(path, &rust), &rust, None).unwrap();
    let checks: BTreeSet<_> = slice
        .obligations
        .iter()
        .map(|o| o.plan_id.as_deref().unwrap())
        .collect();
    assert_eq!(checks, BTreeSet::from(["check.capture", "check.rust"]));
}

#[test]
fn dispatch_order_and_ownership_survive_replanning() {
    let path = Path::new(MODEL);
    let request: Value = serde_json::from_str(REQUEST).unwrap();
    let graph: Value =
        serde_json::from_slice(include_bytes!("../verification/architecture/gdd.json")).unwrap();
    let mut plan = workflow::prepare_workflow(path, &input::Value::from(&request), None).unwrap();
    assert_eq!(plan.report.exit_code(), 0);
    let packets = plan.artifact["packages"].as_array().unwrap();
    assert_eq!(packets.len(), 8);
    let order: BTreeSet<[String; 2]> =
        serde_json::from_value(plan.artifact["request"]["serialized"].clone()).unwrap();
    let expected = [
        ["snapshot", "guard"],
        ["capture", "python"],
        ["capture", "rust"],
        ["capture", "align"],
        ["python", "assess"],
        ["rust", "assess"],
        ["align", "guard"],
        ["assess", "guard"],
        ["guard", "discover"],
    ];
    assert_eq!(
        order,
        BTreeSet::from(expected.map(|pair| pair.map(|id| format!("package.{id}"))))
    );
    let mut owners = BTreeSet::new();
    for packet in packets {
        for target in packet["scope"].as_array().unwrap() {
            let id = target.as_str().unwrap();
            assert!(owners.insert(id));
            assert_eq!(
                graph["nodes"][id]["annotations"]["gdd.roadmap"]["package"],
                packet["id"]
            );
        }
    }
    let targets: BTreeSet<_> = graph["nodes"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, n)| n["kind"] == "action")
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(owners, targets);
    assert_eq!(
        request["integration"]["checks"],
        json!(ACTIONS.map(|k| format!("check.{k}")))
    );

    let tmp = tempfile::tempdir().unwrap();
    let run = tmp.path().join("draft");
    let draft =
        workflow_run::create_run(path, &input::Value::from(&plan.artifact), &run, None).unwrap();
    assert_eq!(draft.event_count, 0);
    assert!(!draft.acceptance_current);
    assert_eq!(
        draft.available_packages,
        ["package.capture", "package.snapshot"]
    );

    let rust = plan.artifact["packages"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p["id"] == "package.rust")
        .unwrap();
    let required: BTreeSet<_> = rust["required_checks"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|group| group["checks"].as_array().unwrap())
        .map(|id| id.as_str().unwrap())
        .collect();
    assert_eq!(required, BTreeSet::from(["check.capture", "check.rust"]));
    rust["check_plans"]["check.rust"]["negative_controls"] = json!(["weaker"]);
    let rejected =
        workflow::verify_workflow(path, &input::Value::from(&plan.artifact), None).unwrap();
    assert_eq!(rejected.exit_code(), 1);
}

#[test]
fn a_pinned_policy_can_travel_with_a_rule_without_changing_core_constraints() {
    use gdd::validation::{Profile, ValidationOptions, validate_path};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("gdd.json");
    let policy = dir.path().join("boundary.json");
    let source = Path::new(MODEL).parent().unwrap();
    fs::copy(source.join("claims.md"), dir.path().join("claims.md")).unwrap();
    let mut model: Value = serde_json::from_slice(&fs::read(MODEL).unwrap()).unwrap();
    let document = json!({
        "format":"gdd-package-policy/0.1","project_id":model["project"]["id"],
        "rule_id":"rule.rust","profile":"rust-package-declarations/0.1",
        "relation":"declares_package","policy":"forbid","reach":"direct",
        "from":"component.observation","to":"component.integration"
    });
    let bytes = serde_json::to_vec(&document).unwrap();
    fs::write(&policy, &bytes).unwrap();
    model["sources"]["source.policy"] = json!({
        "role":"input","uri":"boundary.json","format":"application/json","title":"Boundary",
        "normative":true,"revision":{"sha256":gdd::sha256(&bytes)}
    });
    model["nodes"]["rule.rust"]["rule"]["category"] = json!("architecture");
    model["nodes"]["rule.rust"]["source_refs"] = json!([{
        "source":"source.policy","purpose":"contract","selector":{"kind":"whole-document"}
    }]);
    fs::write(&path, model.to_string()).unwrap();
    let validate = || {
        let options = ValidationOptions {
            profiles: &[Profile::Readiness],
            ..Default::default()
        };
        validate_path(&path, options, None).unwrap()
    };
    let mut ledger: Value =
        serde_json::from_slice(&fs::read(source.join("records.json")).unwrap()).unwrap();
    let revision = validate().spec_revision.unwrap();
    for record in ledger["records"].as_object_mut().unwrap().values_mut() {
        record["spec_revision"] = json!(revision);
    }
    fs::write(dir.path().join("records.json"), ledger.to_string()).unwrap();
    assert_eq!(validate().exit_code(), 0);
    gdd::projection::load_projection_bundle(&path).unwrap();
    let request = input::parse(REQUEST.as_bytes()).unwrap();
    let draft = workflow::prepare_workflow(&path, &request, None).unwrap();
    assert_eq!(draft.report.exit_code(), 0);

    fs::write(&policy, [bytes.as_slice(), b"\n"].concat()).unwrap();
    assert!(
        validate()
            .checks
            .iter()
            .any(|c| c.check_id == "check.contract_source_unpinned")
    );
    fs::write(&policy, bytes).unwrap();
    model["nodes"]["rule.rust"]["rule"]["constraint"] = json!({
        "relation":"declares_package","policy":"forbid","reach":"direct",
        "from":"component.observation","to":"component.integration"
    });
    fs::write(&path, model.to_string()).unwrap();
    assert!(
        validate()
            .checks
            .iter()
            .any(|c| c.check_id == "check.constraint_invalid")
    );
    assert!(gdd::projection::load_projection_bundle(&path).is_err());
}
