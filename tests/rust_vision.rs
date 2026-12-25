//! Exercise the boundary between the model, package readiness and actual dispatch.
use gdd::{
    bundle, context, focus,
    input::Value,
    validation::{self, Profile, ValidationOptions},
    workflow, workflow_run,
};
use serde_json::{Value as Json, json};
use std::{fs, path::Path};

const FIXTURE: &str = "examples/agent-native";

fn read(file: &str) -> Json {
    serde_json::from_slice(&fs::read(Path::new(FIXTURE).join(file)).unwrap()).unwrap()
}

fn two_actions(dir: &Path) -> Json {
    fs::copy(
        Path::new(FIXTURE).join("REQUIREMENTS.md"),
        dir.join("REQUIREMENTS.md"),
    )
    .unwrap();
    let mut m = read("model.gdd.json");
    m["nodes"]
        .as_object_mut()
        .unwrap()
        .retain(|k, _| !k.contains("quote"));
    m["edges"]
        .as_array_mut()
        .unwrap()
        .retain(|e| !e["id"].as_str().unwrap().contains("quote"));
    for gate in m["project"]["workflow"]["gates"]
        .as_object_mut()
        .unwrap()
        .values_mut()
    {
        gate["scope"] = json!(["action.discount", "action.tax"]);
    }
    m["questions"] = json!({"question.tax":{"targets":["action.tax"],"statement":"Confirm tax?","blocks":["implementation"],"status":"open"}});
    m
}

#[test]
fn shared_rule_is_not_a_sibling_dependency() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("model.gdd.json");
    let mut m = two_actions(dir.path());
    m.as_object_mut().unwrap().remove("record_files");
    let scope = vec!["action.discount".to_owned()];
    let inspect = |m: &Json| {
        fs::write(&path, m.to_string()).unwrap();
        let b = bundle::load(&path);
        let r = validation::validate_with_options(
            &b,
            ValidationOptions {
                profiles: &[Profile::Readiness],
                scope: &scope,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(r.result("model"), gdd::report::CheckResult::Pass, "{r:?}");
        let c = context::context_manifest(&b, &scope).unwrap();
        (r.exit_code(), serde_json::to_value(c).unwrap())
    };
    let (exit, selected) = inspect(&m);
    assert_eq!(exit, 0);
    let includes = |id: &str| {
        selected["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n == id)
    };
    assert!(includes("rule.input") && includes("scenario.discount.invalid"));
    assert!(!includes("action.tax") && !includes("scenario.tax.invalid"));
    assert_eq!(selected["questions"], json!([]));
    // A verified cross-action scenario and a global obligation still apply.
    let mut cross = m.clone();
    cross["edges"].as_array_mut().unwrap().push(json!({
        "id":"edge.cross","relation":"exercises","from":"scenario.discount.normal","to":"action.tax"}));
    assert_eq!(inspect(&cross).0, 1);
    let mut global = m.clone();
    global["nodes"]["rule.all"] = global["nodes"]["rule.input"].clone();
    global["nodes"]["rule.all"]["rule"]["scope"] = json!("global");
    global["questions"]["question.tax"]["targets"] = json!(["rule.all"]);
    assert_eq!(inspect(&global).0, 1);
    let mut blocked = m.clone();
    blocked["questions"]["question.tax"]["targets"] = json!(["rule.input"]);
    assert_eq!(inspect(&blocked).0, 1);
    m["edges"].as_array_mut().unwrap().push(
        json!({"id":"edge.depends","from":"action.discount","to":"action.tax","relation":"calls"}),
    );
    assert_eq!(inspect(&m).0, 1);
}

#[test]
fn the_current_graph_separates_an_owner_from_explicit_interface_dependencies() {
    let path = Path::new("verification/execution/gdd.json");
    let b = bundle::load(path);
    let graph = context::ContextGraph::new(&b);
    let leaf = graph.scope(["action.mandate"]);
    assert!(leaf.contains("component.lead"));
    assert!(!leaf.contains("action.brief"));
    assert!(graph.scope(["component.lead"]).contains("action.brief"));
    // The dependency can also appear through a cycle. Follow it to a fixed point.
    let next = graph.scope(["action.next"]);
    assert!(
        next.contains("action.repair")
            && next.contains("action.mandate")
            && next.contains("action.dispatch")
    );
    assert!(!next.contains("action.observe"));
    let pdd = gdd::pdd::plan(&b, &["action.mandate".into()], None).unwrap();
    assert_eq!(pdd.obligations.len(), 1);
    assert_eq!(pdd.obligations[0].rule, "rule.mandate");
}

#[test]
fn withdrawal_only_holds_dependent_packages() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let model = dir.join("model.gdd.json");
    let mut m = two_actions(dir);
    // Keep this test independent of the shared-rule projection.
    m["nodes"]["rule.tax_input"] = m["nodes"]["rule.input"].clone();
    for e in m["edges"].as_array_mut().unwrap() {
        if e["from"] == "rule.input" && e["to"] == "action.tax" {
            e["from"] = json!("rule.tax_input");
        }
        if e["to"] == "rule.input" && e["from"] == "scenario.tax.invalid" {
            e["to"] = json!("rule.tax_input");
        }
    }
    m["questions"]["question.tax"]["status"] = json!("resolved");
    m["questions"]["question.tax"]["resolution"] = json!({"decision":"decision.tax"});
    fs::write(&model, m.to_string()).unwrap();
    let spec = json!(bundle::load_model_only(&model).snapshot().unwrap().revision);
    let mut ledger = read("model.records.json");
    let mut check = ledger["records"]["check.demo.all"].clone();
    check["spec_revision"] = spec.clone();
    check["scope"] = json!([
        "rule.input",
        "rule.tax_input",
        "rule.tax_floor",
        "rule.discount_floor"
    ]);
    ledger["records"] = json!({"check.demo.all":check,"decision.tax":{
        "kind":"decision","topic":"model_change","scope":["action.tax"],"spec_revision":spec,
        "policy_revision":"demo-policy-v1","actor":{"kind":"human","id":"actor.demo_lead"},
        "outcome":"accepted","rationale":"Synthetic decision."}});
    fs::write(dir.join("model.records.json"), ledger.to_string()).unwrap();
    let mut host = read("host.implementation.json");
    host["policy"]["spec_revision"] = spec;
    host["policy"]["scope"] = json!(["action.discount", "action.tax"]);
    let withdrawn = Value::from(&host);
    host["trusted_decisions"] = json!(["decision.tax"]);
    let approved = Value::from(&host);
    let mut req = read("workflow.request.json");
    req["packages"].as_array_mut().unwrap().truncate(2);
    req["serialized"] = json!([]);
    let plan = workflow::prepare_workflow(&model, &Value::from(&req), Some(&approved)).unwrap();
    assert_eq!(plan.report.exit_code(), 0, "{:?}", plan.report);
    let mut contract: Json =
        serde_json::from_str(include_str!("../examples/focus/quote.json")).unwrap();
    contract["queue"].as_array_mut().unwrap().truncate(2);
    contract["plan_revision"] = plan.artifact["revision"].clone();
    let policy = dir.join("contract");
    fs::write(&policy, contract.to_string()).unwrap();
    let run = dir.join("run");
    let initial =
        workflow_run::create_run(&model, &Value::from(&plan.artifact), &run, Some(&approved))
            .unwrap();
    assert_eq!(initial.available_packages.len(), 2);
    let status = workflow_run::run_status(&model, &run, Some(&withdrawn)).unwrap();
    assert_eq!(status.available_packages, ["package.discount"]);
    assert_eq!(status.report.exit_code(), 2);
    let preview = focus::preview_with_context(&model, &run, &policy, Some(&withdrawn)).unwrap();
    assert_eq!(preview["batch"].as_array().unwrap().len(), 1);
    assert_eq!(preview["batch"][0]["brief"]["package"], "package.discount");
    assert_eq!(preview["completion"]["status"], "blocked");
    assert_eq!(
        preview["packages"]["package.discount"]["readiness_blockers"],
        json!([])
    );
    assert_eq!(
        preview["packages"]["package.tax"]["readiness_blockers"],
        json!(["package.tax.check.question_blocks_scope"])
    );
    // A serialized successor stays held if an already integrated prerequisite
    // loses its decision. Reinstatement must release the same run.
    let mut serial = req.clone();
    serial["serialized"] = json!([["package.tax", "package.discount"]]);
    let chained = dir.join("serial");
    let plan = workflow::prepare_workflow(&model, &Value::from(&serial), Some(&approved)).unwrap();
    let mut current = workflow_run::create_run(
        &model,
        &Value::from(&plan.artifact),
        &chained,
        Some(&approved),
    )
    .unwrap();
    assert_eq!(current.available_packages, ["package.tax"]);
    let mut approval = host.clone();
    for n in [2, 5, 6] {
        let mut event = read(&format!("native-run/events/{n:06}.json"))["event"].take();
        event["expected_revision"] = json!(current.revision);
        if n == 6 {
            event["base_code_revision"] = req["base_code_revision"].clone();
            approval["code_revision"] = event["code_revision"].clone();
        }
        let context = Value::from(&approval);
        let result =
            workflow_run::advance_run(&model, &chained, &Value::from(&event), Some(&context))
                .unwrap();
        assert!(result.applied);
        current = workflow_run::run_status(&model, &chained, Some(&context)).unwrap();
    }
    assert_eq!(current.available_packages, ["package.discount"]);
    approval["trusted_decisions"] = json!([]);
    let revoked = Value::from(&approval);
    let held = workflow_run::run_status(&model, &chained, Some(&revoked)).unwrap();
    assert!(held.available_packages.is_empty());
    let event = Value::from(&json!({"type":"dispatch","expected_revision":held.revision,
        "package":"package.discount","attempt":"serial.2","idempotency_key":"dispatch.2"}));
    assert!(
        !workflow_run::advance_run(&model, &chained, &event, Some(&revoked))
            .unwrap()
            .applied
    );
    approval["trusted_decisions"] = json!(["decision.tax"]);
    assert!(
        workflow_run::advance_run(&model, &chained, &event, Some(&Value::from(&approval)))
            .unwrap()
            .applied
    );
    let dispatch = |id: &str| {
        workflow_run::advance_run(
            &model,
            &run,
            &Value::from(&json!({
        "type":"dispatch","expected_revision":initial.revision,"package":id,
        "attempt":"test.1","idempotency_key":"dispatch.1"})),
            Some(&withdrawn),
        )
        .unwrap()
    };
    assert!(!dispatch("package.tax").applied);
    assert!(dispatch("package.discount").applied);
    assert_eq!(
        workflow_run::run_status(&model, &run, Some(&approved))
            .unwrap()
            .available_packages,
        ["package.tax"]
    );
    // A changed model invalidates the entire frozen packet.
    m["project"]["goal"] = json!("Replace the contract.");
    fs::write(&model, m.to_string()).unwrap();
    assert!(
        workflow_run::run_status(&model, &run, Some(&approved))
            .unwrap()
            .available_packages
            .is_empty()
    );
    assert!(focus::preview_with_context(&model, &run, &policy, Some(&approved)).is_err());
}
