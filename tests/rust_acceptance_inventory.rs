//! End-to-end evidence for a journal whose worker sees only part of the checkout.
#![cfg(unix)]
use gdd::{bundle, host, input::Value as Input, workflow, workflow_run};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, time::Duration};

const FILES: &[&str] = &["variant.sh", "check.sh", "review/input"];
const CHECK: &[&str] = &["/bin/sh", "check.sh"];
const IMPLEMENTATION: &str = "implementation.shell";

fn write(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
}
fn execute(root: &Path, name: &str) -> Value {
    host::execute_check(
        root,
        FILES,
        &root.join(name),
        host::CheckCommand {
            argv: CHECK,
            env: &[],
        },
        Duration::from_secs(10),
    )
    .unwrap()
}

#[test]
fn approval_and_replay_recheck_inputs_outside_the_worker_brief() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let inventory = host::VerificationInventory {
        format: "gdd-inventory/0.1".into(),
        files: vec!["variant.sh".into(), "check.sh".into()],
        trees: vec!["review".into()],
    };
    fs::create_dir(root.join("review")).unwrap();
    let input = root.join("review/input");
    fs::write(&input, "required").unwrap();
    let model = root.join("model.gdd.json");
    let ledger = root.join("records.json");
    let run = root.join("run");

    // Use the two variant scenarios as a local test, without claiming a Verus proof.
    let mut manifest =
        serde_json::from_slice::<Value>(include_bytes!("../examples/pdd/model.gdd.json")).unwrap();
    let rule = &mut manifest["nodes"]["rule.variant"];
    rule["rule"]["verification"] = json!(["shell"]);
    rule["rule"]["statement"] = json!("The comparison accepts (8, 8) and rejects (0, 255).");
    rule["annotations"]["gdd.pdd"] = json!({"shell":{
        "kind":"test","claims":{"action.match":[0]},
        "assumptions":["Inputs are decoded bytes."],"outside":["Other pairs."]
    }});
    write(&model, &manifest);
    let spec = bundle::load_model_only(&model)
        .snapshot()
        .unwrap()
        .revision
        .clone();
    let plan = json!({
        "kind":"check","spec_revision":spec,"scope":["rule.variant","scenario.equal","scenario.endpoints"],
        "method":"shell","required_environment":["gdd_inventory"],"negative_controls":["always-true"]
    });
    write(
        &ledger,
        &json!({"format":"gdd-records/0.2","project_id":"project.variant",
            "records":{"check.variant":plan}}),
    );
    fs::write(
            root.join("check.sh"),
            "set -eu\ngrep -qx required review/input\n./variant.sh 8 8\nif ./variant.sh 0 255; then exit 1; fi\n",
        )
        .unwrap();
    fs::write(root.join("variant.sh"), "#!/bin/sh\nexit 0\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    let script = root.join("variant.sh");
    let mode = |value| fs::set_permissions(&script, fs::Permissions::from_mode(value)).unwrap();
    mode(0o755);
    let baseline = execute(root, "baseline.json");
    assert_eq!(baseline["result"], "FAIL");
    let base = &baseline["code_revision"];
    let request = json!({
        "format":"gdd-work-request/0.1","id":"workflow.variant","objective":"Compare variant codes.",
        "implementation":IMPLEMENTATION,"base_code_revision":base,"serialized":[],
        "integration":{"owner":"actor.lead","checks":["check.variant"]},
        "packages":[{"id":"package.match","scope":["action.match"],"workspace":"worker",
            "read_resources":["check.sh"],"write_resources":["variant.sh"],"deliverables":["variant.sh"],
            "integration_plan":"Run the two comparison scenarios."}]
    });
    let work = workflow::prepare_workflow(&model, &Input::from(&request), None).unwrap();
    assert_eq!(work.report.exit_code(), 0, "{:?}", work.report);
    assert_eq!(work.artifact["spec_revision"], spec);
    assert_eq!(
        work.artifact["packages"][0]["check_plans"]["check.variant"],
        plan
    );
    let mut head = workflow_run::create_run(&model, &Input::from(&work.artifact), &run, None)
        .unwrap()
        .revision;
    let mut policy = json!({"revision":"policy.v1","actor":"actor.lead","activity":"implementation",
            "spec_revision":spec,"scope":["action.match"],"requirement":"none",
            "authorities":["actor.lead"],"basis":"Bounded local test."});
    let mut advance = |mut event: Value, code: &Value| {
        event["package"] = json!("package.match");
        event["attempt"] = json!("attempt.one");
        event["idempotency_key"] = event["type"].clone();
        event["expected_revision"] = json!(head);
        let host = json!({"implementation":IMPLEMENTATION,"policy":policy,"code_revision":code});
        let result = workflow_run::advance_run(
            &model,
            &run,
            &Input::from(&event),
            Some(&Input::from(&host)),
        )
        .unwrap();
        assert!(result.applied, "{:?}", result.report);
        head = result.receipt.unwrap()["revision"]
            .as_str()
            .unwrap()
            .to_owned();
    };
    advance(json!({"type":"dispatch"}), base);
    fs::write(
        root.join("variant.sh"),
        "#!/bin/sh\ntest \"$1\" -eq \"$2\"\n",
    )
    .unwrap();
    advance(
        json!({"type":"submit","summary":"Compare both bytes.","artifact_uri":"variant.sh",
            "changed_resources":["variant.sh"]}),
        base,
    );
    let actual = execute(root, "actual.json");
    assert_eq!(actual["result"], "PASS");
    let code = &actual["code_revision"];
    advance(
        json!({"type":"integrate","base_code_revision":base,"code_revision":code,
            "verified_resources":["variant.sh"],"review":{"reviewer":"actor.lead","verdict":"PASS",
            "evidence_uri":"actual.json"}}),
        code,
    );
    let fragment = host::verification_records(
        &model,
        "check.variant",
        &root.join("actual.json"),
        &host::Attestation {
            root,
            implementation: IMPLEMENTATION,
            binding_id: "binding.variant",
            evidence_id: "evidence.variant",
            test_resource: "check.sh",
            checker: &json!({"name":"check.sh","version":"1"}),
            environment: &std::collections::BTreeMap::from([(
                "gdd_inventory".into(),
                inventory.identity(),
            )]),
            verified_negative_controls: &["always-true".to_owned()],
        },
    )
    .unwrap();
    host::append_records(&ledger, &fragment).unwrap();

    policy["activity"] = json!("acceptance");
    let mut context = fragment["host"].clone();
    context["policy"] = policy;
    context["verification_inventory"] = json!({"root":root,"policy":inventory});
    let event = Input::from(
        &json!({"type":"accept","expected_revision":head,"idempotency_key":"accept.once"}),
    );
    let accept = |ctx: &Value| {
        workflow_run::advance_run(&model, &run, &event, Some(&Input::from(ctx))).unwrap()
    };
    let reject = |ctx: &Value| {
        let attempt = accept(ctx);
        assert!(
            !attempt.applied && !attempt.replayed,
            "{:?}",
            attempt.report
        );
        assert_eq!(attempt.exit_code(), 2);
        let journal = workflow_run::load_journal(&run).unwrap();
        assert_eq!(journal.revision(), head);
        assert_eq!(journal.receipts().len(), 3);
    };
    let mut missing = context.clone();
    missing
        .as_object_mut()
        .unwrap()
        .remove("verification_inventory");
    reject(&missing);
    let mut reduced = context.clone();
    reduced["verification_inventory"]["policy"]["trees"] = json!([]);
    reject(&reduced);
    let extra = root.join("review/added");
    fs::write(&extra, "added").unwrap();
    reject(&context);
    fs::remove_file(extra).unwrap();
    fs::remove_file(&input).unwrap();
    reject(&context);
    fs::write(&input, "changed").unwrap();
    reject(&context);
    fs::write(&input, "required").unwrap();

    // Explicit root overrides must also replace the saved tree location.
    let other = tempfile::tempdir().unwrap();
    fs::create_dir(other.path().join("review")).unwrap();
    for file in FILES {
        fs::copy(root.join(file), other.path().join(file)).unwrap();
    }
    write(&root.join("host.json"), &context);
    let strict = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_gdd"));
        cmd.current_dir(root)
            .args([
                "pdd",
                "model.gdd.json",
                "--scope",
                "action.match",
                "--require-evidence",
                "--host-context",
                "host.json",
                "--code-root",
            ])
            .arg(other.path());
        for file in FILES {
            cmd.args(["--file", file]);
        }
        let out = cmd.output().unwrap();
        assert!(
            out.stderr.is_empty(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.status.code()
    };
    assert_eq!(strict(), Some(0));
    fs::write(other.path().join("review/added"), "added").unwrap();
    assert_eq!(strict(), Some(2));

    mode(0o644);
    let denied = Command::new("/bin/sh")
        .arg("check.sh")
        .current_dir(root)
        .output()
        .unwrap();
    assert_eq!(denied.status.code(), Some(126));
    reject(&context);
    mode(0o755);
    let applied = accept(&context);
    assert!(applied.applied, "{:?}", applied.report);
    let current = || {
        workflow_run::run_status(&model, &run, Some(&Input::from(&context)))
            .unwrap()
            .acceptance_current
    };
    assert!(current());
    mode(0o644);
    assert!(!current());
    mode(0o755);
    assert!(current());
    fs::write(&input, "changed").unwrap();
    assert!(!current());
    let replay = accept(&context);
    assert!(replay.replayed);
    assert!(!replay.status.unwrap().acceptance_current);
    assert_eq!(
        workflow_run::load_journal(&run).unwrap().receipts().len(),
        4
    );
    fs::write(input, "required").unwrap();
    assert!(current());
}
