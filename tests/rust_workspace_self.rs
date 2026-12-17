//! Exercise the real public consumers predicted by verification/workspace.json.
use gdd::{bundle, pdd};
use serde_json::{Value, json};
use std::fs;
use std::process::Command;

const MODEL: &str = "examples/pdd/model.gdd.json";
const REVISION: &str = "sha256:75ecb379e8933a526a8a38c0a14f1405ed7f750e7cfb8f26338fca217987fc67";

#[test]
fn report_names_check_revision() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("model.gdd.json");
    fs::copy(MODEL, &path).unwrap();
    let mut ledger: Value =
        serde_json::from_slice(include_bytes!("../examples/pdd/records.json")).unwrap();
    let scope = ["action.match".to_string()];
    for change in ["original", "revision", "unresolved"] {
        match change {
            "revision" => {
                ledger["records"]["check.variant"]["description"] =
                    json!("Review both entry points using another plan.")
            }
            "unresolved" => ledger["records"] = json!({}),
            _ => {}
        }
        fs::write(
            dir.path().join("records.json"),
            serde_json::to_vec(&ledger).unwrap(),
        )
        .unwrap();
        let model = bundle::load_for_readiness(&path, &scope);
        let plan = pdd::plan(&model, &scope, None).unwrap();
        let check = &plan.obligations[0];
        let expected = ledger["records"]
            .get("check.variant")
            .map(gdd::canonical_digest);
        assert_eq!(check.check_revision, expected);
        assert_eq!(expected.as_deref() == Some(REVISION), change == "original");
        let (name, rev) = expected.as_ref().map_or(("unresolved", "unresolved"), |s| {
            ("check.variant", s.as_str())
        });
        assert!(
            plan.text()
                .contains(&format!("  Plan {name}\n  Check revision {rev}\n"))
        );
        assert_eq!(plan.exit_code(true), 2);
    }
}

#[test]
fn cli_exposes_check_revision() {
    let invoke = |format: &str, strict: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_gdd"));
        cmd.args(["pdd", MODEL, "--scope", "action.match", "--format", format]);
        if strict {
            cmd.arg("--require-evidence");
        }
        let result = cmd.output().unwrap();
        assert_eq!(result.status.code(), Some(if strict { 2 } else { 0 }));
        result.stdout
    };
    let bytes = invoke("json", false);
    assert_eq!(bytes, invoke("json", true));
    let report: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(report["obligations"][0]["check_revision"], REVISION);
    assert_eq!(report["evidence_gate"], "UNKNOWN");
    let text = invoke("text", false);
    assert_eq!(text, invoke("text", true));
    assert!(
        String::from_utf8(text)
            .unwrap()
            .contains(&format!("  Check revision {REVISION}\n"))
    );
}

#[test]
fn fresh_host_result_expires_after_source_drift() {
    use gdd::{host, workspace};
    use std::collections::BTreeMap;
    use std::time::Duration;

    // Run the real renderer test as a separate process. Keep the receipt and
    // context outside the repository being evaluated. Never edit its real ledger.
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let root = dir.join("repo");
    let source = "src/model/pdd.rs";
    let test = "tests/rust_workspace_self.rs";
    let files = [source, test, MODEL, "examples/pdd/records.json"];
    for name in files.into_iter().chain([
        "verification/pdd-output/gdd.json",
        "verification/pdd-output/records.json",
        "verification/pdd-output/claims.md",
    ]) {
        let target = root.join(name);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(name, target).unwrap();
    }
    let exe = std::env::current_exe().unwrap();
    let receipt = dir.join("receipt.json");
    let run = host::execute_check(
        &root,
        &files,
        &receipt,
        host::CheckCommand {
            argv: &[
                exe.to_str().unwrap(),
                "--exact",
                "report_names_check_revision",
            ],
            env: &[],
        },
        Duration::from_secs(30),
    )
    .unwrap();
    assert_eq!(run["result"], "PASS", "{run}");
    assert!(run["stdout"].as_str().unwrap().contains("1 passed"));
    let rustc = Command::new("rustc").arg("--version").output().unwrap();
    assert!(rustc.status.success());
    let env = BTreeMap::from([
        (
            "rustc".into(),
            String::from_utf8(rustc.stdout).unwrap().trim().to_owned(),
        ),
        ("tests".into(), "report_names_check_revision".into()),
    ]);
    let model = root.join("verification/pdd-output/gdd.json");
    let fragment = host::verification_records(
        &model,
        "check.render",
        &receipt,
        &host::Attestation {
            root: &root,
            implementation: "implementation.report",
            binding_id: "binding.render",
            evidence_id: "evidence.render",
            test_resource: test,
            checker: &json!({"name":"rust-tests","version":env["rustc"]}),
            environment: &env,
            verified_negative_controls: &["same-plan-new-revision".into()],
        },
    )
    .unwrap();
    host::append_records(&model.with_file_name("records.json"), &fragment).unwrap();
    let trust = dir.join("trust.json");
    fs::write(dir.join("host.json"), fragment["host"].to_string()).unwrap();
    fs::write(
        &trust,
        json!({"reports":{"context":"host.json","files":files}}).to_string(),
    )
    .unwrap();
    let manifest = dir.join("workspace.json");
    let data: Value =
        serde_json::from_slice(include_bytes!("../verification/workspace.json")).unwrap();
    fs::write(&manifest,json!({"format":workspace::FORMAT,"id":"workspace.report",
        "repositories":{"gdd":{"path":"repo","revision":"worktree"}},"graphs":{"reports":data["graphs"]["reports"]}}).to_string()).unwrap();
    let build = |name: &str, context| {
        let r = workspace::build(&manifest, &dir.join(name), context).unwrap();
        assert!(r.index.gaps.is_empty(), "{:?}", r.index.gaps);
        r
    };
    let id = "reports::action.render";
    assert!(build("no-host", None).node(id).unwrap().evidence.is_none());
    let mut before = build("before", Some(trust.as_path()));
    let assessment = before.node(id).unwrap().evidence.as_ref().unwrap();
    assert_eq!(assessment.result, "PASS", "{assessment:?}");
    let mut same = build("same", Some(trust.as_path()));
    assert_eq!(
        workspace::compare(&mut before, &mut same, &[])
            .unwrap()
            .conclusions[id]
            .implementation,
        "CURRENT_LOCAL_CHECKS"
    );
    // The host checked the original source. A registry edit alone cannot move
    // that success to a different file which was never in the checked snapshot.
    let original = fs::read(&manifest).unwrap();
    let mut moved: Value = serde_json::from_slice(&original).unwrap();
    fs::write(root.join("other.rs"), "different implementation").unwrap();
    moved["graphs"]["reports"]["bindings"]["action.render"]["path"] = json!("other.rs");
    fs::write(&manifest, moved.to_string()).unwrap();
    let mut redirected = workspace::build(&manifest, &dir.join("moved"), Some(&trust)).unwrap();
    assert!(
        redirected
            .node(id)
            .unwrap()
            .evidence
            .as_ref()
            .is_none_or(|a| a.result != "PASS")
    );
    assert!(!redirected.index.gaps.is_empty());
    fs::write(&manifest, original).unwrap();
    fs::write(root.join(source), "changed").unwrap();
    let mut after = build("after", Some(trust.as_path()));
    assert_eq!(
        after.node(id).unwrap().evidence.as_ref().unwrap().result,
        "UNKNOWN"
    );
    let diff = workspace::compare(&mut before, &mut after, &[]).unwrap();
    assert_eq!(diff.conclusions[id].basis, "RECHECK");
    assert_eq!(diff.conclusions[id].implementation, "UNKNOWN");
}
