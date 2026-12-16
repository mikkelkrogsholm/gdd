//! Language-neutral planning, CLI gates, and a real optional Python check.
use gdd::report::CheckResult::{Pass, Unknown};
use gdd::{bundle, host, input, pdd, validation};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::time::Duration;

const MODEL: &str = "model.gdd.json";
const ACTION: &str = "action.match";
const EXAMPLE: &str = "examples/pdd";

fn read(path: impl AsRef<Path>) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn write(path: impl AsRef<Path>, data: &Value) {
    fs::write(path, serde_json::to_vec_pretty(data).unwrap()).unwrap();
}
fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gdd"))
        .current_dir(root)
        .args(["pdd", MODEL, "--scope", ACTION])
        .args(args)
        .output()
        .unwrap()
}
fn output(run: Output, code: i32) -> Value {
    assert_eq!(run.status.code(), Some(code), "{run:?}");
    static SCHEMA: std::sync::LazyLock<jsonschema::Validator> = std::sync::LazyLock::new(|| {
        let report: Value =
            serde_json::from_str(include_str!("../schemas/report.schema.json")).unwrap();
        let id = report["$id"].as_str().unwrap().to_string();
        let registry = jsonschema::Registry::new()
            .add(&id, report)
            .unwrap()
            .prepare()
            .unwrap();
        let schema: Value =
            serde_json::from_str(include_str!("../schemas/pdd.schema.json")).unwrap();
        jsonschema::draft202012::options()
            .offline()
            .with_registry(&registry)
            .build(&schema)
            .unwrap()
    });
    let data: Value = serde_json::from_slice(&run.stdout).unwrap();
    SCHEMA.validate(&data).unwrap();
    data
}
fn copy_example(root: &Path) {
    for name in [
        MODEL,
        "records.json",
        "current.rs",
        "negative.rs",
        "policy.json",
    ] {
        fs::copy(Path::new(EXAMPLE).join(name), root.join(name)).unwrap();
    }
}

#[test]
fn plans_are_read_only_and_keep_the_actual_checker_optional() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    copy_example(root);
    let ledger = fs::read(root.join("records.json")).unwrap();
    let data = output(cli(root, &[]), 0);
    assert_eq!(data["readiness"], "PASS");
    assert_eq!(data["evidence_gate"], "UNKNOWN");
    assert_eq!(data["implementation"], "UNKNOWN");
    assert_eq!(data["actions"][0]["unmapped"], json!([]));
    let ob = &data["obligations"][0];
    assert_eq!(ob["plan_id"], "check.variant");
    assert_eq!(ob["intent"]["kind"], "proof");
    assert_eq!(
        ob["scenarios"],
        json!(["scenario.endpoints", "scenario.equal"])
    );
    assert_eq!(output(cli(root, &["--require-evidence"]), 2), data);
    let text = cli(root, &["--format", "text"]);
    let text = String::from_utf8(text.stdout).unwrap();
    for phrase in [
        "only if",
        "Assumes",
        "Outside",
        "Negative controls",
        "UNKNOWN",
    ] {
        assert!(text.contains(phrase));
    }
    assert!(cli(root, &["--output", "new.json"]).status.success());
    assert!(!cli(root, &["--output", "new.json"]).status.success());
    assert_eq!(read(root.join("new.json")), data);
    assert_eq!(fs::read(root.join("records.json")).unwrap(), ledger);
    assert!(!cli(root, &["--scope", "action.absent"]).status.success());
    let policy = read(root.join("policy.json"));
    assert_eq!(policy["spec_revision"], data["spec_revision"]);
    assert_eq!(ob["check_revision"], policy["check_revision"]);
    assert_eq!(policy["check_revision"], gdd::canonical_digest(&ob["plan"]));
    let code = host::snapshot_code(root, &["current.rs", "negative.rs"]).unwrap();
    assert_eq!(policy["source_sha256"], code.files["current.rs"]);
    assert_eq!(policy["negative_sha256"], code.files["negative.rs"]);
}

fn project(root: &Path, edit: impl FnOnce(&mut Value)) {
    let mut m = read(Path::new(EXAMPLE).join(MODEL));
    let rule = &mut m["nodes"]["rule.variant"];
    rule["rule"]["verification"] = json!(["byte_pairs"]);
    let mut intent = rule["annotations"]["gdd.pdd"]["verus"].take();
    intent["kind"] = json!("test");
    rule["annotations"]["gdd.pdd"] = json!({"byte_pairs":intent});
    edit(&mut m);
    write(root.join(MODEL), &m);
    let mut ledger =
        json!({"format":"gdd-records/0.2","project_id":"project.variant","records":{}});
    write(root.join("records.json"), &ledger);
    let model = bundle::load_model_only(&root.join(MODEL));
    let revision = &model.snapshot().unwrap().revision;
    ledger["records"]["check.pairs"] = json!({"kind":"check","method":"byte_pairs","spec_revision":revision,
            "scope":["rule.variant","scenario.equal","scenario.endpoints"],
            "required_environment":["python"],"negative_controls":["reject-only-seven"]});
    write(root.join("records.json"), &ledger);
}

#[test]
fn all_required_methods_survive_projection_and_bad_mappings_stay_open() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    project(root, |m| {
        let rule = &mut m["nodes"]["rule.variant"];
        rule["rule"]["verification"] = json!(["byte_pairs", "my checker --never-run"]);
        rule["annotations"]["gdd.pdd"]["byte_pairs"]["claims"][ACTION] = json!([19]);
    });
    let r = output(cli(root, &[]), 0);
    assert_eq!(r["model"], "PASS");
    assert_eq!(r["obligations"].as_array().unwrap().len(), 2);
    assert_eq!(r["obligations"][0]["plan_id"], "check.pairs");
    assert!(r["obligations"][1]["plan_id"].is_null());
    assert!(r["obligations"][0]["intent"].is_null());
    assert_eq!(r["actions"][0]["unmapped"], json!([0]));
    assert_eq!(r["gaps"].as_array().unwrap().len(), 3);
    assert_eq!(r["implementation"], "UNKNOWN");
}

#[test]
fn active_plan_selection_is_shared_with_the_records_validator() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    project(root, |_| {});
    let path = root.join("records.json");
    let mut ledger = read(&path);
    ledger["records"]["check.second"] = ledger["records"]["check.pairs"].clone();
    write(&path, &ledger);
    assert!(output(cli(root, &[]), 0)["obligations"][0]["plan_id"].is_null());
    write(
        root.join("host.json"),
        &json!({"check_selection":{"rule.variant":{"byte_pairs":"check.second"}}}),
    );
    let r = output(cli(root, &["--host-context", "host.json"]), 0);
    assert_eq!(r["obligations"][0]["plan_id"], "check.second");
    ledger["records"]["check.second"]["supersedes"] = json!("check.pairs");
    write(&path, &ledger);
    assert_eq!(
        output(cli(root, &[]), 0)["obligations"][0]["plan_id"],
        "check.second"
    );
}

#[test]
fn existing_project_keeps_global_and_related_obligations_without_new_annotations() {
    let path = Path::new("examples/agent-native/model.gdd.json");
    let bundle = bundle::load_model_only(path);
    let scope = ["action.discount".to_owned()];
    let plan = pdd::plan(&bundle, &scope, None).unwrap();
    assert_eq!(plan.model, Pass);
    assert_eq!(plan.implementation, Unknown);
    assert_eq!(
        plan.obligations
            .iter()
            .map(|o| o.rule.as_str())
            .collect::<Vec<_>>(),
        [
            "rule.discount_floor",
            "rule.input",
            "rule.quote_composition",
            "rule.tax_floor"
        ]
    );
    assert!(
        plan.obligations
            .iter()
            .all(|o| o.intent.is_none() && o.method == "stdlib_unittest")
    );
    assert!(
        plan.actions
            .iter()
            .any(|a| a.target && a.id == "action.discount")
    );
    assert!(
        plan.actions
            .iter()
            .any(|a| !a.target && a.id == "action.tax")
    );
    assert_eq!(plan.exit_code(false), 0);
    assert_eq!(plan.exit_code(true), 2);

    let trusted = input::Value::from(&read("examples/agent-native/host.acceptance.json"));
    let legacy = pdd::plan(&bundle, &scope, Some(&trusted)).unwrap();
    assert_eq!(legacy.implementation, Pass);
    assert_eq!(legacy.evidence_gate, Unknown);
    assert_eq!(legacy.exit_code(true), 2);
}

#[test]
#[ignore = "explicit end-to-end check with Python 3"]
fn python_exhaustive_check_and_drift() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    project(root, |_| {});
    let script = include_str!("../examples/pdd/pairs.py");
    let version = Command::new("python3").arg("--version").output().unwrap();
    assert!(version.status.success());
    let version = String::from_utf8(version.stdout).unwrap().trim().to_owned();
    let command = host::CheckCommand {
        argv: &["python3", "-I", "-B", "pairs.py"],
        env: &[],
    };
    for (name, code, verdict) in [
        (
            "mutant",
            script.replace("return a == b", "return a == b and a == 7"),
            "FAIL",
        ),
        ("current", script.to_owned(), "PASS"),
    ] {
        let subject = root.join(name);
        fs::create_dir(&subject).unwrap();
        fs::write(subject.join("pairs.py"), code).unwrap();
        let receipt = host::execute_check(
            &subject,
            &["pairs.py"],
            &root.join(name).with_extension("json"),
            command,
            Duration::from_secs(30),
        )
        .unwrap();
        assert_eq!(receipt["result"], verdict);
        if name == "mutant" {
            assert_eq!(receipt["stdout"], "Wrong result for 0 and 0\n");
        } else {
            assert_eq!(receipt["stdout"], "65536 pairs checked on both paths\n");
        }
    }
    let fragment = host::verification_records(
        &root.join(MODEL),
        "check.pairs",
        &root.join("current.json"),
        &host::Attestation {
            root: &root.join("current"),
            implementation: "implementation.python",
            binding_id: "binding.python",
            evidence_id: "evidence.python",
            test_resource: "pairs.py",
            checker: &json!({"name":"python3","version":version}),
            environment: &BTreeMap::from([("python".to_owned(), version)]),
            verified_negative_controls: &["reject-only-seven".into()],
        },
    )
    .unwrap();
    host::append_records(&root.join("records.json"), &fragment).unwrap();
    write(root.join("host.json"), &fragment["host"]);
    let args = [
        "--host-context",
        "host.json",
        "--code-root",
        "current",
        "--file",
        "pairs.py",
        "--require-evidence",
    ];
    let result = output(cli(root, &args), 0);
    assert_eq!(result["implementation"], "PASS");
    assert_eq!(result["obligations"][0]["intent"]["kind"], "test");
    assert!(result["gaps"].as_array().unwrap().is_empty());
    let host = input::Value::from(&fragment["host"]);
    let bundle = bundle::load_model_only(&root.join(MODEL));
    let records = validation::validate_with_options(
        &bundle,
        validation::ValidationOptions {
            profiles: &[validation::Profile::Records],
            scope: &[ACTION.to_owned()],
            host_context: Some(&host),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(records.result("implementation"), Pass);
    fs::write(
        root.join("current/pairs.py"),
        script.replace("return a == b", "return a <= b"),
    )
    .unwrap();
    assert_eq!(output(cli(root, &args), 2)["implementation"], "UNKNOWN");
}

#[test]
fn an_unlinked_postcondition_or_empty_rule_set_is_never_complete() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    project(root, |m| {
        m["nodes"][ACTION]["contract"]["postconditions"] = json!([
            "The result is true precisely when the inputs match.",
            "The input is unchanged."
        ]);
    });
    let r = output(cli(root, &["--require-evidence"]), 2);
    assert_eq!(r["actions"][0]["unmapped"], json!([1]));
    project(root, |m| {
        m["nodes"]["rule.variant"]["rule"]["blocking"] = json!(false)
    });
    let r = output(cli(root, &["--require-evidence"]), 2);
    assert_eq!(r["implementation"], "UNKNOWN");
    assert_eq!(r["obligations"], json!([]));
}

#[cfg(feature = "verus")]
mod verus {
    use super::*;
    use gdd::host::verus::{Policy, Request, verify};
    use sha2::{Digest, Sha256};

    fn request<'a>(root: &'a Path, executable: &'a Path, f: impl FnOnce(&Request<'_>, Policy)) {
        let policy = serde_json::from_value(read(root.join("policy.json"))).unwrap();
        f(
            &Request {
                model: &root.join(MODEL),
                source: &root.join("current.rs"),
                negative: &root.join("negative.rs"),
                executable,
                output: &root.join("proof"),
                binding_id: "binding.demo",
                evidence_id: "evidence.demo",
            },
            policy,
        );
    }

    #[test]
    fn rejects_changed_plan_weakened_contract_or_missing_entry_before_running_any_tool() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        copy_example(root);
        let executable = std::env::current_exe().unwrap();
        request(root, &executable, |r, mut policy| {
            policy.check_revision = "sha256:incorrect".into();
            assert!(
                verify(&policy, r)
                    .unwrap_err()
                    .to_string()
                    .contains("reviewed current")
            );
            assert!(!r.output.exists());
        });
        let source = fs::read_to_string(root.join("current.rs")).unwrap();
        for changed in [
            source.replace("ok == (variant == package)", "true"),
            source.rsplit_once("#[verus_spec").unwrap().0.to_string(),
        ] {
            fs::write(root.join("current.rs"), changed).unwrap();
            request(root, &executable, |r, policy| {
                assert!(
                    verify(&policy, r)
                        .unwrap_err()
                        .to_string()
                        .contains("reviewed bytes")
                );
                assert!(!r.output.exists());
            });
        }
    }

    #[test]
    #[ignore = "explicit verification with the reviewed Verus binary in GDD_VERUS"]
    fn real_verus_attests_pass_and_failure_and_refuses_incomplete_scope() {
        let exe = std::path::PathBuf::from(
            std::env::var_os("GDD_VERUS").expect("Set GDD_VERUS to an absolute executable path"),
        );
        for case in ["pass", "fail", "missing", "wrong-control"] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            copy_example(root);
            request(root, &exe, |r, mut policy| {
                let original = fs::read_to_string(r.source).unwrap();
                // Independently constructed fixture policies for a new candidate or bad control.
                if case == "fail" {
                    let bad =
                        original.replace("    variant == package\n", "    variant <= package\n");
                    assert_ne!(bad, original);
                    policy.source_sha256 = format!("{:x}", Sha256::digest(bad.as_bytes()));
                    fs::write(r.source, bad).unwrap();
                } else if case == "missing" {
                    policy.functions.pop();
                } else if case == "wrong-control" {
                    let good = format!("{original}\n");
                    policy.negative_sha256 = format!("{:x}", Sha256::digest(good.as_bytes()));
                    fs::write(r.negative, good).unwrap();
                }
                let result = verify(&policy, r);
                if matches!(case, "missing" | "wrong-control") {
                    assert!(result.is_err());
                    assert!(r.output.join("negative.receipt.json").exists());
                    assert!(!r.output.join("current.receipt.json").exists());
                    return;
                }
                let fragment = result.unwrap();
                host::append_records(&root.join("records.json"), &fragment).unwrap();
                write(root.join("host.json"), &fragment["host"]);
                let args = [
                    "--host-context",
                    "host.json",
                    "--code-root",
                    ".",
                    "--file",
                    "current.rs",
                    "--require-evidence",
                ];
                let report = output(cli(root, &args), if case == "pass" { 0 } else { 1 });
                assert_eq!(report["implementation"], case.to_uppercase());
                assert_eq!(
                    report["obligations"][0]["assessment"]["evidence_refs"],
                    json!(["evidence.demo"])
                );
                fs::write(r.source, "// stale source").unwrap();
                assert_eq!(output(cli(root, &args), 2)["implementation"], "UNKNOWN");
            });
        }
    }
}
