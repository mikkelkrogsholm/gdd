//! Local PDD host for the reviewed adoption scenarios. The ordinary regression
//! tests run by default. This extra pass invokes Cargo and checks the receipts.
#![cfg(unix)]

use gdd::{bundle, host, input, pdd};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path, process::Command, time::Duration};

struct Suite {
    action: &'static str,
    controls: &'static [&'static str],
    tests: &'static [&'static str],
}

// These expectations are deliberately independent of the model ledger.
const SUITES: &[Suite] = &[
    Suite {
        action: "model",
        controls: &[
            "missing-behavior",
            "incomplete-graph-anchor",
            "different-decision-code",
            "different-decision-implementation",
            "phases",
            "context",
        ],
        tests: &[
            "default_cli_draft_and_receipt_match_the_python_contract",
            "wiki_starter_is_navigable_before_the_first_build",
            "incomplete_graph_anchors_are_broken_only_on_the_local_graph_page",
            "acceptance_commit_and_replay_require_the_exact_delivery_approval",
            "implementation_and_acceptance_require_their_own_current_policies",
            "shared_rule_is_not_a_sibling_dependency",
            "the_current_graph_separates_an_owner_from_explicit_interface_dependencies",
        ],
    },
    Suite {
        action: "verify",
        controls: &[
            "override-without-evidence",
            "unresolved-history-with-current-failure",
            "receipts",
        ],
        tests: &[
            "verification_keeps_action_policy",
            "unavailable_history_keeps_current_obligations_and_failures_visible",
            "historical_receipts_cannot_mask_a_current_failure",
            "archived_evidence_uses_the_captured_ledger_and_requested_code_revision",
        ],
    },
    Suite {
        action: "coordinate",
        controls: &[
            "stopped-run",
            "host-decision-withdrawn",
            "availability",
            "capacity",
        ],
        tests: &[
            "blocked_attempt_survives_restart_and_only_holds_its_successors",
            "trusted_question_survives_focus_batches_and_withdrawal_stops_resume",
            "withdrawal_only_holds_dependent_packages",
            "preview_distinguishes_start_from_completion",
            "preflight_failure_never_reserves_or_launches_and_success_releases_the_next_package",
        ],
    },
    Suite {
        action: "packages",
        controls: &[
            "missing-ownership",
            "invalid-read-resource",
            "blank-integration-owner",
            "ordering",
        ],
        tests: &[
            "workflow_rejects_malformed_package_declarations",
            "workflow_preserves_ownership_and_serialization",
            "parallel_and_generated_assignments_agree_on_ownership",
            "readers_and_writers_need_an_explicit_order",
        ],
    },
];

fn collect(path: &Path, files: &mut Vec<String>) {
    for entry in fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            collect(&entry.path(), files);
        } else {
            files.push(entry.path().to_str().unwrap().to_owned());
        }
    }
}

fn version(program: &str) -> String {
    let output = Command::new(program).arg("--version").output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
#[ignore = "runs the reviewed Cargo suites again in an isolated evidence ledger"]
fn strict_adoption_receipts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tmp = tempfile::tempdir().unwrap();
    for file in ["gdd.json", "claims.md", "records.json"] {
        fs::copy(
            root.join("verification/adoption").join(file),
            tmp.path().join(file),
        )
        .unwrap();
    }
    let model = tmp.path().join("gdd.json");
    let mut files = vec!["Cargo.toml".to_owned(), "Cargo.lock".to_owned()];
    for path in [
        "src",
        "schemas",
        "templates",
        "tests",
        "examples/agent-native",
        "examples/focus",
        "verification/adoption",
        "verification/cli",
        "verification/execution",
    ] {
        collect(Path::new(path), &mut files);
    }
    let files: Vec<_> = files.iter().map(String::as_str).collect();
    let mut argv = vec!["cargo", "test", "--locked", "-p", "gdd"];
    for target in [
        "rust_init",
        "rust_knowledge",
        "rust_workflow_run",
        "rust_vision",
        "rust_adoption",
        "rust_records",
        "rust_workflow_block",
        "rust_focus",
        "rust_focus_local_host",
        "rust_workflow",
    ] {
        argv.extend(["--test", target]);
    }
    argv.extend(["--", "--exact", "--test-threads=1", "--format=pretty"]);
    argv.extend(SUITES.iter().flat_map(|suite| suite.tests.iter().copied()));
    let output = tmp.path().join("run.json");
    let receipt = host::execute_check(
        root,
        &files,
        &output,
        host::CheckCommand {
            argv: &argv,
            env: &[],
        },
        Duration::from_secs(300),
    )
    .unwrap();
    assert_eq!(
        receipt["result"], "PASS",
        "{} {}",
        receipt["stdout"], receipt["stderr"]
    );
    let log = receipt["stdout"].as_str().unwrap();
    let environment = BTreeMap::from([
        ("rustc".to_owned(), version("rustc")),
        ("tests".to_owned(), version("cargo")),
    ]);
    let checker = json!({"name":"cargo","version":environment["tests"]});
    for suite in SUITES {
        for name in suite.tests {
            let passed = format!("test {name} ... ok");
            assert_eq!(
                log.lines().filter(|&line| line == passed).count(),
                1,
                "{name}"
            );
        }
        let fragment = host::verification_records(
            &model,
            &format!("check.{}", suite.action),
            &output,
            &host::Attestation {
                root,
                implementation: "implementation.gdd",
                binding_id: &format!("binding.{}", suite.action),
                evidence_id: &format!("evidence.{}", suite.action),
                test_resource: "tests",
                checker: &checker,
                environment: &environment,
                verified_negative_controls: &suite
                    .controls
                    .iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>(),
            },
        )
        .unwrap();
        host::append_records(&tmp.path().join("records.json"), &fragment).unwrap();
        let scope = [format!("action.{}", suite.action)];
        let b = bundle::load_for_readiness(&model, &scope);
        let mut context: Value = fragment["host"].clone();
        let assess = |ctx: &Value| pdd::plan(&b, &scope, Some(&input::Value::from(ctx))).unwrap();
        let plan = assess(&context);
        assert_eq!(plan.exit_code(true), 0, "{}", plan.text());
        context["code_revision"] = json!("changed");
        assert_eq!(assess(&context).exit_code(true), 2);
        println!(
            "{} PASS, stale UNKNOWN, {} controls, {}",
            scope[0],
            suite.controls.len(),
            receipt["code_revision"]
        );
    }
}
