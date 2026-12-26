//! A Guard PASS cannot supply delivery authority or an integration receipt.
//! Only Graphify is substituted. Both the checker and the journal run locally.
#![cfg(unix)]

use gdd::input::Value as Input;
use gdd::workflow_run::{self, PackagePhase, RunPhase};
use gdd::{bundle, host, workflow};
use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};
use std::time::Duration;

const GDD: &str = env!("CARGO_BIN_EXE_gdd");
const FILES: &[&str] = &["variant.sh", "check.sh", "review/input"];
const CHECK: &[&str] = &["/bin/sh", "check.sh"];
const IMPLEMENTATION: &str = "implementation.shell";

struct Fixture {
    dir: tempfile::TempDir,
    host: Value,
    event: Value,
}

fn write(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn command(root: &Path, program: &str, args: &[&str], code: i32) -> Output {
    let mut command = Command::new(program);
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            command.env_remove(key);
        }
    }
    let bin = Path::new(GDD).parent().unwrap();
    let output = command
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "PATH",
            std::env::join_paths([root, bin, Path::new("/usr/bin"), Path::new("/bin")]).unwrap(),
        )
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(code), "{args:?} {output:?}");
    output
}

fn git(root: &Path, args: &[&str]) {
    command(root, "git", args, 0);
}

fn install_guard(root: &Path) {
    let graphify = root.join("graphify");
    fs::write(
        &graphify,
        r#"#!/bin/sh
set -eu
test "$*" = "update ."
mkdir graphify-out
cat >graphify-out/graph.json <<'EOF'
{"graph":{"schema_version":1},"directed":true,"multigraph":false,
 "nodes":[{"id":"match","label":"match()","source_file":"variant.sh","file_type":"code"},
          {"id":"variant","label":"variant","source_file":"variant.sh","file_type":"code"}],
 "links":[{"source":"match","target":"variant","relation":"owned_by","confidence":"EXTRACTED"}]}
EOF
"#,
    )
    .unwrap();
    fs::set_permissions(graphify, fs::Permissions::from_mode(0o755)).unwrap();
    write(
        &root.join("mapping.json"),
        &json!({
            "format":"gdd-code-alignment/0.1","project":"project.variant","source_id":"source.graphify",
            "bindings":[
                {"id":"code.match","targets":["action.match"],"selectors":[{"symbol":{"file":"variant.sh","label":"match()"}}]},
                {"id":"code.variant","targets":["component.variant"],"selectors":[{"symbol":{"file":"variant.sh","label":"variant"}}]}
            ],"relations":{"owned_by":"owned_by"}
        }),
    );
    write(
        &root.join("policy.json"),
        &json!({
            "format":"gdd-guard/0.1","model":"model.gdd.json","scope":["action.match"],
            "code_files":FILES,"protect":["check.sh"],
            "graphify":{"root":".","mapping":"mapping.json","required":["edge.owner"]},
            "tests":[{"id":"test.variant","argv":CHECK,"cwd":"."}]
        }),
    );
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "user.name", "Guard test"]);
    git(root, &["config", "user.email", "guard@example.invalid"]);
    git(
        root,
        &[
            "add",
            "model.gdd.json",
            "records.json",
            "variant.sh",
            "check.sh",
            "review/input",
            "mapping.json",
            "policy.json",
        ],
    );
    git(
        root,
        &[
            "commit",
            "-qm",
            "Integrate comparison and reviewed receipts",
        ],
    );
    command(
        root,
        GDD,
        &["guard", "install", "--policy", "policy.json"],
        0,
    );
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

impl Fixture {
    fn integrated() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let model = root.join("model.gdd.json");
        let ledger = root.join("records.json");
        let run = root.join("run");

        // Use the two variant scenarios as a local test, without claiming a Verus proof.
        let mut manifest = read(Path::new("examples/pdd/model.gdd.json"));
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
            "set -eu\n. ./variant.sh\nmatch 8 8\nif match 0 255; then exit 1; fi\n",
        )
        .unwrap();
        fs::write(root.join("variant.sh"), "match() { return 0; }\n").unwrap();
        fs::create_dir(root.join("review")).unwrap();
        fs::write(root.join("review/input"), "input").unwrap();
        let selection = host::VerificationInventory {
            format: "gdd-inventory/0.1".into(),
            files: vec!["variant.sh".into(), "check.sh".into()],
            trees: vec!["review".into()],
        };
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
            let host =
                json!({"implementation":IMPLEMENTATION,"policy":policy,"code_revision":code});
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
            "match() { test \"$1\" -eq \"$2\"; }\n",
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
                    selection.identity(),
                )]),
                verified_negative_controls: &["always-true".to_owned()],
            },
        )
        .unwrap();
        host::append_records(&ledger, &fragment).unwrap();
        let mut records = read(&ledger);
        records["records"]["decision.delivery"] = json!({
            "kind":"decision","topic":"approval","activity":"acceptance","scope":["action.match"],
            "spec_revision":spec,"policy_revision":policy["revision"],"implementation":IMPLEMENTATION,
            "code_revision":code,"actor":{"id":"actor.lead","kind":"human"},"outcome":"accepted",
            "rationale":"Approve this integrated fixture."
        });
        write(&ledger, &records);
        policy["activity"] = json!("acceptance");
        policy["requirement"] = json!("explicit");
        let mut host = fragment["host"].clone();
        host["policy"] = policy;
        host["trusted_decisions"] = json!(["decision.delivery"]);
        let frozen = root.join("retained-snapshot");
        fs::create_dir_all(frozen.join("review")).unwrap();
        for f in FILES {
            fs::copy(root.join(f), frozen.join(f)).unwrap();
        }
        host["verification_inventory"] = json!({"root":frozen,"policy":selection});
        install_guard(root);
        let output = command(root, GDD, &["guard", "check", "--format", "json"], 0);
        let candidate: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(candidate["spec_revision"], spec);
        assert_eq!(candidate["evidence_revision"], host["code_revision"]);
        for id in ["guard.readiness", "required.edge.owner", "test.variant"] {
            assert_eq!(finding(&candidate, "id", id)["result"], "PASS");
        }
        let event =
            json!({"type":"accept","expected_revision":head,"idempotency_key":"accept.once"});
        let fixture = Self { dir, host, event };
        fixture.assert_integrated();
        fixture
    }

    fn assert_integrated(&self) {
        let journal = workflow_run::load_journal(&self.dir.path().join("run")).unwrap();
        assert_eq!(journal.revision(), self.event["expected_revision"]);
        assert_eq!(journal.receipts().len(), 3);
        assert_eq!(journal.state().status, RunPhase::Active);
        assert_eq!(
            journal.state().packages["package.match"].status,
            PackagePhase::Integrated
        );
        assert_eq!(journal.state().code_revision, self.host["code_revision"]);
    }

    fn attempt(&self, host: &Value, event: &Value, code: i32) -> Output {
        let root = self.dir.path();
        write(&root.join("host.json"), host);
        write(&root.join("event.json"), event);
        let output = command(
            root,
            GDD,
            &[
                "workflow",
                "event",
                "model.gdd.json",
                "--run",
                "run",
                "--event",
                "event.json",
                "--host-context",
                "host.json",
                "--require-guard",
            ],
            code,
        );
        if code != 0 {
            self.assert_integrated();
        }
        output
    }

    fn guard_passed(&self) {
        let output = command(
            self.dir.path(),
            GDD,
            &["guard", "status", "--format", "json"],
            0,
        );
        let status: Value = serde_json::from_slice(&output.stdout).unwrap();
        let check = &status["check"];
        assert_eq!(check["result"], "PASS");
        assert_eq!(check["evidence_revision"], self.host["code_revision"]);
        assert_eq!(check["spec_revision"], self.host["policy"]["spec_revision"]);
        assert_eq!(finding(check, "id", "guard.evidence")["result"], "PASS");
    }
}

fn finding<'a>(report: &'a Value, key: &str, id: &str) -> &'a Value {
    report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c[key] == id)
        .unwrap_or_else(|| panic!("{id} absent from {report}"))
}

#[test]
fn guarded_acceptance_requires_approval_and_evidence_then_replays_once() {
    let fixture = Fixture::integrated();
    let root = fixture.dir.path();
    let ledger = root.join("records.json");
    let reviewed = read(&ledger);
    let commit = |records: &Value| {
        write(&ledger, records);
        git(root, &["commit", "-qam", "Vary reviewed delivery records"]);
    };
    for missing in ["decision.delivery", "evidence.variant"] {
        let mut records = reviewed.clone();
        records["records"]
            .as_object_mut()
            .unwrap()
            .remove(missing)
            .unwrap();
        commit(&records);
        let output = fixture.attempt(&fixture.host, &fixture.event, 2);
        fixture.guard_passed();
        let denied: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(denied["applied"], false);
        assert!(denied["receipt"].is_null());
        let report = &denied["report"];
        assert_eq!(
            finding(report, "check_id", "workflow.check_selection")["result"],
            "PASS"
        );
        let authority = finding(report, "check_id", "authorization.activity");
        let evidence = finding(report, "check_id", "implementation.required.0");
        if missing == "decision.delivery" {
            assert_eq!(authority["result"], "UNRESOLVED");
            assert_eq!(evidence["result"], "PASS");
            assert_eq!(evidence["evidence_refs"], json!(["evidence.variant"]));
        } else {
            assert_eq!(authority["result"], "GRANTED");
            assert_eq!(authority["authority_basis"], "decision.delivery");
            assert_eq!(evidence["result"], "UNKNOWN");
            assert_eq!(evidence["diagnostics"][0]["code"], "EVIDENCE_MISSING");
        }
        commit(&reviewed);
    }
    let accept = || {
        let output = fixture.attempt(&fixture.host, &fixture.event, 0);
        fixture.guard_passed();
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    let accepted = accept();
    assert_eq!(accepted["applied"], true);
    assert_eq!(accepted["receipt"]["event"], fixture.event);
    let report = &accepted["report"];
    assert_eq!(
        finding(report, "check_id", "authorization.activity")["authority_basis"],
        "decision.delivery"
    );
    assert_eq!(
        finding(report, "check_id", "implementation.required.0")["evidence_refs"],
        json!(["evidence.variant"])
    );
    let replay = accept();
    assert_eq!(replay["applied"], false);
    assert_eq!(replay["replayed"], true);
    assert_eq!(replay["receipt"], accepted["receipt"]);
    assert_eq!(replay["status"]["acceptance_current"], true);
    let journal = workflow_run::load_journal(&root.join("run")).unwrap();
    assert_eq!(journal.state().status, RunPhase::Accepted);
    assert_eq!(journal.revision(), accepted["receipt"]["revision"]);
    assert_eq!(journal.receipts().len(), 4);
}

#[test]
fn guarded_acceptance_rejects_host_drift_tracked_dirt_and_a_stale_journal_head() {
    let fixture = Fixture::integrated();
    let root = fixture.dir.path();
    let mut host = fixture.host.clone();
    host["code_revision"] = read(&root.join("baseline.json"))["code_revision"].clone();
    let wrong = fixture.attempt(&host, &fixture.event, 1);
    let report: Value = serde_json::from_slice(&wrong.stderr).unwrap();
    assert_eq!(finding(&report, "id", "guard.evidence")["result"], "FAIL");

    fs::write(root.join("variant.sh"), "uncommitted").unwrap();
    let dirty = fixture.attempt(&fixture.host, &fixture.event, 2);
    let report: Value = serde_json::from_slice(&dirty.stderr).unwrap();
    assert_eq!(finding(&report, "id", "guard.evidence")["result"], "PASS");
    assert_eq!(
        finding(&report, "id", "guard.acceptance")["result"],
        "UNKNOWN"
    );
    git(root, &["restore", "variant.sh"]);

    let mut event = fixture.event.clone();
    event["expected_revision"] = read(&root.join("run/events/000002.json"))["revision"].clone();
    let stale = fixture.attempt(&fixture.host, &event, 1);
    assert!(
        String::from_utf8_lossy(&stale.stderr).contains("Workflow head changed"),
        "{stale:?}"
    );
    fixture.guard_passed();
}

#[test]
fn guarded_acceptance_expands_the_inventory_on_head() {
    let fixture = Fixture::integrated();
    let root = fixture.dir.path();
    let journal = || {
        workflow_run::load_journal(&root.join("run"))
            .unwrap()
            .revision()
            .to_owned()
    };
    let before = journal();
    fs::write(root.join("review/added"), "new").unwrap();
    git(root, &["add", "review/added"]);
    git(
        root,
        &[
            "commit",
            "-qm",
            "Extend selected tree outside the explicit Guard list",
        ],
    );
    let denied = fixture.attempt(&fixture.host, &fixture.event, 2);
    let report: Value = serde_json::from_slice(&denied.stderr).unwrap();
    assert_eq!(
        finding(&report, "id", "guard.inventory")["result"],
        "UNKNOWN"
    );
    assert_eq!(finding(&report, "id", "guard.evidence")["result"], "PASS");
    assert_eq!(journal(), before);
    git(root, &["rm", "-q", "review/added"]);
    git(root, &["commit", "-qm", "Restore selected inputs"]);
    let accepted = fixture.attempt(&fixture.host, &fixture.event, 0);
    assert_eq!(
        serde_json::from_slice::<Value>(&accepted.stdout).unwrap()["applied"],
        true
    );
    assert_ne!(journal(), before);
}

#[test]
fn protected_mode_is_checked_in_the_index_and_commit() {
    let t = Fixture::integrated();
    let root = t.dir.path();
    git(root, &["add", "--chmod=+x", "check.sh"]);
    let denied = |args: &[&str]| {
        let out = command(root, GDD, args, 1);
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(finding(&report, "id", "guard.protected")["result"], "FAIL");
    };
    denied(&["guard", "check", "--staged", "--format", "json"]);
    git(
        root,
        &["commit", "-qm", "Change only the protected executable mode"],
    );
    denied(&["guard", "check", "--format", "json"]);
    git(root, &["add", "--chmod=-x", "check.sh"]);
    git(root, &["commit", "-qm", "Restore protected mode"]);
    command(root, GDD, &["guard", "check", "--format", "json"], 0);
}
