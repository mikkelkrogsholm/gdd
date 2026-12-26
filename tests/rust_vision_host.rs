//! Local PDD host for the reviewed adoption scenarios. The ordinary regression
//! tests run by default. This extra pass invokes Cargo and checks the receipts.
#![cfg(unix)]

use gdd::{bundle, coverage, host, input, pdd};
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
            "competing-creators",
            "retry-edited-winner",
        ],
        tests: &[
            "default_cli_draft_and_receipt_match_the_python_contract",
            "competing_initializations_publish_one_complete_bundle",
            "wiki_starter_is_navigable_before_the_first_build",
            "incomplete_graph_anchors_are_broken_only_on_the_local_graph_page",
            "acceptance_commit_and_replay_require_the_exact_delivery_approval",
            "implementation_and_acceptance_require_their_own_current_policies",
            "shared_rule_is_not_a_sibling_dependency",
            "the_current_graph_separates_an_owner_from_explicit_interface_dependencies",
        ],
    },
    Suite {
        action: "sources",
        controls: &["section-drift"],
        tests: &[
            "heading_resolution_is_bidirectional_scoped_and_frozen",
            "one_byte_edit_invalidates_a_pinned_section_in_both_directions",
            "checksum_drift_never_supplies_excerpts_or_reverse_links",
        ],
    },
    Suite {
        action: "gaps",
        controls: &["owner-removed"],
        tests: &[
            "removing_an_owner_explains_the_hole_and_restoring_it_clears_it",
            "existing_open_questions_remain_visible_in_check_mode",
        ],
    },
    Suite {
        action: "change",
        controls: &["partial-input"],
        tests: &[
            "emits_ordered_structural_advisories_but_allows_complete_invalid_comparisons",
            "partial_graph_uses_accepted_siblings_and_suppresses_absence_claims",
            "action_removal_requires_a_complete_successor",
        ],
    },
    Suite {
        action: "coverage",
        controls: &["shrinking-catalog", "link-only", "mixed-evidence"],
        tests: &[
            "a_stored_catalog_cannot_shrink_the_denominator_or_waive_a_required_item",
            "source_links_do_not_manufacture_process_evidence_or_hide_other_duties",
            "a_decision_is_distinct_from_a_mapping_and_a_verifier_result",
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

// Exercise the catalog against an actual host receipt and an unverified
// sibling before allowing this host to attest the coverage obligation.
fn assert_mixed_coverage(model: &Path, host: &Value) {
    let profile = coverage::Profile::parse(
        br#"{
        "format":"gdd-coverage-profile/0.1","id":"delivery","version":"1",
        "title":"Development controls","source":"Local test","scope":"Adoption",
        "requirements":[
            {"id":"draft","reference":"A","question":"Is draft creation controlled?"},
            {"id":"work","reference":"B","question":"Is continuation controlled?"}
        ]}"#,
    )
    .unwrap();
    let input = bundle::load_for_readiness(model, &[]);
    let mut baseline = coverage::draft(&input, &profile).unwrap();
    for (id, name) in [("draft", "model"), ("work", "coordinate")] {
        let decision = baseline.decisions.get_mut(id).unwrap();
        decision.status = coverage::Disposition::Applicable;
        decision.rationale = format!("Check {name} at the current revision.");
        decision.links.push(coverage::Link::Claim {
            action: format!("action.{name}"),
            rule: format!("rule.{name}"),
            postcondition: 0,
        });
    }
    let report = coverage::assess(
        &input,
        &profile,
        Some(&baseline),
        Some(&input::Value::from(host)),
        false,
    )
    .unwrap();
    use gdd::report::CheckResult::{Pass, Unknown};
    let states: Vec<_> = report
        .items
        .iter()
        .map(|row| (row.requirement.id.as_str(), row.evidence))
        .collect();
    assert_eq!(states, [("draft", Some(Pass)), ("work", Some(Unknown))]);
    assert_eq!(report.summary.verified, 1);
    assert_eq!(report.exit_code(coverage::Gate::Evidence), 2);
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
    let mut files = [
        "Cargo.toml",
        "Cargo.lock",
        "docs/tutorial/refined.gdd.json",
        "verification/gdd.json",
        "verification/records.json",
        "verification/wiki/decisions.md",
    ]
    .map(String::from)
    .to_vec();
    for path in [
        "src",
        "schemas",
        "templates",
        "tests",
        "examples/agent-native",
        "examples/focus",
        "examples/coverage",
        "examples/knowledge",
        "examples/pdd",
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
        "rust_gaps",
        "rust_model_diff",
        "rust_coverage",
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
    let mut mixed_checked = false;
    for suite in SUITES {
        if suite.action == "coverage" {
            assert!(mixed_checked);
        }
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
        if suite.action == "model" {
            assert_mixed_coverage(&model, &context);
            mixed_checked = true;
        }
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
