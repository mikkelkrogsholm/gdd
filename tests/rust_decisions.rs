//! Independent, finite oracles for the decisions in verification/gdd.json.
//! Import the production file directly without making its helpers public API.
#[path = "../src/decision.rs"]
mod kernel;
use gdd::{bundle, context::ContextGraph, impact, input, pdd, validation};
use kernel::{Authority, CheckResult::*, Evidence};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

#[test]
fn verdicts_match_the_independent_table() {
    // This order is specified here, independent of the derived Ord implementation.
    let order = [Pass, Granted, Unknown, Unresolved, Fail, Denied];
    for (i, &a) in order.iter().enumerate() {
        assert_eq!(kernel::exit_code(a), [0, 0, 2, 2, 1, 1][i]);
        for (j, &b) in order.iter().enumerate() {
            assert_eq!(kernel::stronger(a, b), order[i.max(j)]);
        }
    }
    // All lists of up to four entries, including authorization results that
    // must never be treated as evidence. Missing methods cannot give PASS.
    for size in 0..=4 {
        for mask in 0..6_usize.pow(size) {
            let entries: Vec<_> = (0..size)
                .map(|p| order[mask / 6_usize.pow(p) % 6])
                .collect();
            let rejected = entries.contains(&Fail) || entries.contains(&Denied);
            let complete = !entries.is_empty() && entries.iter().all(|&v| v == Pass);
            let actual = kernel::required(&entries);
            assert_eq!(
                actual,
                if rejected {
                    Fail
                } else if complete {
                    Pass
                } else {
                    Unknown
                }
            );
            for model in order {
                for ready in order {
                    for gap in [false, true] {
                        let hard_error = [model, ready].iter().any(|v| matches!(v, Fail | Denied));
                        let expected = if rejected || hard_error {
                            Fail
                        } else if complete && model == Pass && ready == Pass && !gap {
                            Pass
                        } else {
                            Unknown
                        };
                        assert_eq!(kernel::gate(model, ready, actual, gap), expected);
                    }
                }
            }
        }
    }
}

#[test]
fn current_evidence_needs_every_fact() {
    for bits in 0..8192_u16 {
        let yes = |n: u32| (bits >> n) & 1 == 1;
        let facts = Evidence {
            model: yes(0),
            plan: yes(1),
            implementation: yes(2),
            code: yes(3),
            trusted: yes(4),
            valid_plan: yes(5),
            valid_record: yes(6),
            known_scope: yes(7),
            scope_covered: yes(8),
            controls: yes(9),
            binding: yes(10),
            environment: yes(11),
            unambiguous: yes(12),
        };
        for verdict in [Pass, Granted, Unknown, Unresolved, Fail, Denied] {
            let expected = match (verdict, bits) {
                (Pass, 8191) => Pass,
                (Fail, 4095 | 8191) => Fail,
                _ => Unknown,
            };
            assert_eq!(
                kernel::observation(verdict, &facts),
                expected,
                "{bits} {verdict:?}"
            );
        }
    }
}

#[test]
fn independent_authority_and_writer_tables() {
    for bits in 0..256_u16 {
        let yes = |n: u32| (bits >> n) & 1 == 1;
        for approvals in [0, 1, 2, usize::MAX] {
            let f = Authority {
                policy_current: yes(0),
                denied: yes(1),
                host_scope: yes(2),
                gate_scope: yes(3),
                eligible: yes(4),
                rejected: yes(5),
                explicit: yes(6),
                ambiguous: yes(7),
                approvals,
            };
            let forbidden = f.denied
                || (f.policy_current
                    && (!f.host_scope || !f.gate_scope || (f.eligible && f.rejected)));
            let sufficient =
                f.policy_current && f.eligible && !f.ambiguous && (!f.explicit || approvals == 1);
            let expected = match (forbidden, sufficient) {
                (true, _) => Denied,
                (false, true) => Granted,
                _ => Unresolved,
            };
            assert_eq!(kernel::authority(&f), expected, "{bits} {approvals}");
        }
    }
    for mask in 0..16 {
        let actual = kernel::conflict(mask & 1 != 0, mask & 2 != 0, mask & 4 != 0, mask & 8 != 0);
        assert_eq!(actual, matches!(mask, 1..=3));
    }
}

const SCOPE: [&str; 5] = [
    "action.authority",
    "action.conflict",
    "action.evidence",
    "action.gate",
    "action.impact",
];

#[test]
fn the_self_model_cannot_attest_itself() {
    let path = Path::new("verification/gdd.json");
    let scope = SCOPE.map(String::from);
    let b = bundle::load_for_readiness(path, &scope);
    let plan = pdd::plan(&b, &scope, None).unwrap();
    let policy: Value =
        serde_json::from_slice(include_bytes!("../verification/policy.json")).unwrap();
    assert_eq!(
        policy["spec_revision"],
        plan.spec_revision.as_deref().unwrap()
    );
    assert_eq!(policy["check_revisions"].as_object().unwrap().len(), 2);
    assert_eq!(plan.model, gdd::report::CheckResult::Pass);
    assert_eq!(plan.readiness, gdd::report::CheckResult::Pass);
    assert!(plan.gaps.is_empty(), "{:?}", plan.gaps);
    assert_eq!(plan.actions.iter().filter(|a| a.target).count(), 5);
    assert_eq!(plan.obligations.len(), 2);
    assert_eq!(plan.exit_code(false), 0);
    assert_eq!(plan.exit_code(true), 2);
    for o in plan.obligations {
        let id = o.plan_id.unwrap();
        assert_eq!(
            policy["check_revisions"][&id],
            o.check_revision.as_deref().unwrap()
        );
        assert_eq!(o.assessment.result, gdd::report::CheckResult::Unknown);
        let mapping = o.intent.unwrap();
        match id.as_str() {
            "check.kernel" => {
                assert!(matches!(mapping.kind, pdd::Kind::Proof));
                assert_eq!(mapping.claims.len(), 4);
                assert!(!mapping.claims.contains_key("action.impact"));
            }
            "check.routes" => {
                assert!(matches!(mapping.kind, pdd::Kind::Test));
                assert_eq!(mapping.claims.len(), 5);
            }
            _ => panic!("Unexpected check {id}"),
        }
    }
}

#[test]
fn reviewed_sources_match_even_without_verus() {
    // Independent of GDD's snapshot and decision code. The policy must be
    // reviewed separately from the change for these pins to establish trust.
    let policy: Value =
        serde_json::from_slice(include_bytes!("../verification/policy.json")).unwrap();
    let sources = [
        "src/decision.rs",
        "verification/main.rs",
        "tests/rust_decisions.rs",
        "tests/rust_pdd.rs",
        "tests/rust_planning.rs",
        "tests/rust_records.rs",
    ];
    let pins = policy["reviewed_files"].as_object().unwrap();
    assert_eq!(pins.len(), sources.len());
    for path in sources {
        let actual = format!("{:x}", Sha256::digest(fs::read(path).unwrap()));
        assert_eq!(
            pins[path], actual,
            "Review the changed file against its original contract: {path}"
        );
    }
}

#[test]
fn actual_validator_rejects_stale_untrusted_and_incomplete_inputs() {
    use gdd::report::CheckResult::{Pass, Unknown};
    let root = Path::new("examples/agent-native");
    let model = bundle::load_model_only(&root.join("model.gdd.json"));
    let trusted: Value =
        serde_json::from_slice(&fs::read(root.join("host.acceptance.json")).unwrap()).unwrap();
    let assess = |host: &Value| {
        let context = input::Value::from(host);
        let report = validation::validate_with_options(
            &model,
            validation::ValidationOptions {
                profiles: &[validation::Profile::Records],
                scope: &["action.quote".into()],
                host_context: Some(&context),
                ..Default::default()
            },
        )
        .unwrap();
        report.result("implementation")
    };
    assert_eq!(assess(&trusted), Pass);
    for (field, replacement) in [
        ("code_revision", json!("changed")),
        ("implementation", json!("different")),
        ("negative_controls", json!([])),
        ("verified_bindings", json!([])),
        ("supported_methods", json!([])),
        ("trusted_evidence", json!([])),
        ("environment", json!({})),
    ] {
        let mut bad = trusted.clone();
        bad[field] = replacement;
        assert_eq!(assess(&bad), Unknown, "{field}");
    }
}

#[test]
fn all_three_action_call_graphs_agree_with_transitive_closure() {
    // Floyd-Warshall is independent of the production graph's witness search.
    // Include every possible self edge, cycle, disconnected node and root.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("calls.json");
    let ids = ["action.a", "action.b", "action.c"];
    let mut model = json!({"format":"gdd/0.3","project":{"id":"calls","title":"Calls","goal":"Test reachability."},
        "nodes":{},"edges":[]});
    for id in ids {
        model["nodes"][id] = json!({"kind":"action","description":id});
    }
    for mask in 0..512 {
        let mut reachable = [[false; 3]; 3];
        let mut edges = Vec::new();
        for (i, &from) in ids.iter().enumerate() {
            reachable[i][i] = true;
            for (j, &to) in ids.iter().enumerate() {
                if mask & (1 << (3 * i + j)) != 0 {
                    reachable[i][j] = true;
                    edges.push(json!({"id":format!("edge.e{i}{j}"),"relation":"calls","from":from,"to":to}));
                }
            }
        }
        for k in 0..3 {
            for i in 0..3 {
                for j in 0..3 {
                    reachable[i][j] |= reachable[i][k] && reachable[k][j];
                }
            }
        }
        model["edges"] = Value::Array(edges);
        fs::write(&path, serde_json::to_vec(&model).unwrap()).unwrap();
        let b = bundle::load_model_only(&path);
        let graph = ContextGraph::new(&b);
        let impact = impact::analyze_impact_from_bundle(&b, &ids.map(String::from), None).unwrap();
        assert_eq!(impact.exit_code, 0, "{mask}: {:?}", impact.diagnostics);
        assert_eq!(impact.roots.len(), 3);
        for (i, root) in impact.roots.iter().enumerate() {
            assert_eq!(root.id, ids[i]);
            let scope = graph.scope([ids[i]]);
            for (j, &id) in ids.iter().enumerate() {
                let consumer = root.items.iter().any(|m| {
                    m.id == id && matches!(m.category, "selected" | "direct" | "transitive")
                });
                assert_eq!(
                    scope.contains(id),
                    reachable[i][j],
                    "context {mask} {i} {j}"
                );
                assert_eq!(consumer, reachable[j][i], "impact {mask} {i} {j}");
            }
        }
    }
}
