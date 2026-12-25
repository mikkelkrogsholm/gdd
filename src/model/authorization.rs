use super::{Model, Value, flag, get, items, records, string, strings, text};
use crate::decision::{self, Authority};
use crate::report::{Check, CheckDetails, CheckResult, Diagnostic};
use crate::validation::Activity;
use std::collections::{BTreeMap, BTreeSet};

struct Decision<'a> {
    result: CheckResult,
    reason: &'static str,
    basis: Option<&'a str>,
}

impl<'a> Decision<'a> {
    fn unresolved() -> Self {
        Self {
            result: CheckResult::Unresolved,
            reason: "No applicable host-trusted policy and actor authority.",
            basis: None,
        }
    }
}

fn allows(record: &Value, scope: &[&str]) -> bool {
    items(record, "scope").is_empty()
        || (!scope.is_empty()
            && scope
                .iter()
                .all(|id| strings(record, "scope").any(|s| s == *id)))
}

pub(super) fn check(model: &Model<'_>, activity: Activity, scope: &[&str], host: &Value) -> Check {
    let policy = get(host, "policy");
    let mut decision = Decision::unresolved();
    let unknown_scope = scope.iter().any(|id| !model.nodes.contains_key(id));
    if unknown_scope {
        decision.reason = "Unknown scope cannot be authorized.";
    } else if let Some(policy) = policy {
        decision = resolve(model, activity, scope, host, policy);
    }
    let mut check = Check::new(
        if unknown_scope {
            "authorization.scope"
        } else {
            "authorization.activity"
        },
        "authorization",
        decision.result,
        decision.reason,
    );
    check.scope = scope.iter().copied().map(str::to_owned).collect();
    check.details = Some(CheckDetails::Authorization {
        activity,
        policy_revision: policy
            .filter(|_| !unknown_scope)
            .map(|p| string(p, "revision").into()),
        authority_basis: decision.basis.map(str::to_owned),
    });
    if decision.result != CheckResult::Granted {
        let code = if decision.result == CheckResult::Denied {
            "AUTHORIZATION_DENIED"
        } else {
            "AUTHORIZATION_UNRESOLVED"
        };
        check.diagnostics.push(Diagnostic::new(
            code,
            decision.result,
            if unknown_scope {
                "Requested node does not exist."
            } else {
                decision.reason
            },
            None,
            "",
        ));
    }
    check
}

fn authorized(policy: &Value, gate: Option<&Value>, actor: &str) -> bool {
    strings(policy, "authorities").any(|id| id == actor)
        && gate.is_none_or(|g| {
            items(g, "authorities").is_empty() || strings(g, "authorities").any(|id| id == actor)
        })
}

pub(super) fn approval_matches(model: &Model<'_>, record: &Value, policy: &Value) -> bool {
    let gate = ["project", "workflow", "gates", string(policy, "activity")]
        .into_iter()
        .try_fold(&model.manifest.value, get);
    get(record, "policy_revision") == get(policy, "revision")
        && get(record, "activity") == get(policy, "activity")
        && get(record, "spec_revision") == get(policy, "spec_revision")
        && get(record, "actor").is_some_and(|actor| authorized(policy, gate, string(actor, "id")))
}

/// Rechecking a question never changes the policy used to authorize an event.
/// A second mandate is usable only for implementation during acceptance.
pub(super) fn question_policy(host: &Value, activity: Activity) -> Option<&Value> {
    let policy = get(host, "policy")?;
    if activity == Activity::Implementation && string(policy, "activity") == "acceptance" {
        get(host, "implementation_policy")
    } else {
        (string(policy, "activity") == activity.as_str()).then_some(policy)
    }
}

pub(super) fn question_authorized(
    model: &Model<'_>,
    activity: Activity,
    host: &Value,
    targets: &[&str],
) -> bool {
    question_policy(host, activity).is_some_and(|policy| {
        resolve(model, activity, targets, host, policy).result == CheckResult::Granted
    })
}

fn resolve<'a>(
    model: &Model<'a>,
    activity: Activity,
    scope: &[&str],
    host: &'a Value,
    policy: &'a Value,
) -> Decision<'a> {
    let revision = model.bundle.snapshot().map(|s| s.revision.as_str());
    let matches = activity.as_str() == string(policy, "activity")
        && revision == get(policy, "spec_revision").and_then(text)
        && revision.is_some();
    let gate = ["project", "workflow", "gates", activity.as_str()]
        .into_iter()
        .try_fold(&model.manifest.value, get);
    let eligible = authorized(policy, gate, string(policy, "actor"))
        && (activity != Activity::Acceptance
            || ["implementation", "code_revision"].iter().all(|field| {
                get(host, field)
                    .and_then(text)
                    .is_some_and(|v| !v.is_empty())
            }));
    let records: BTreeMap<_, _> = model.bundle.records().map(|r| (r.id, r.value)).collect();
    let invalid = model.invalid_records(&records, revision);
    let trusted: BTreeSet<_> = strings(host, "trusted_decisions").collect();
    let applicable: BTreeMap<_, _> = records
        .into_iter()
        .filter(|(id, r)| {
            trusted.contains(id)
                && string(r, "kind") == "decision"
                && string(r, "topic") == "approval"
                && get(r, "activity").and_then(text) == Some(activity.as_str())
                && matches!(string(r, "outcome"), "accepted" | "rejected")
                && get(r, "spec_revision").and_then(text) == revision
                && approval_matches(model, r, policy)
                && records::delivery_matches(r, host)
        })
        .collect();
    let retired: BTreeSet<_> = applicable
        .iter()
        .filter_map(|(id, r)| {
            let previous = get(r, "supersedes").and_then(text)?;
            let prior = applicable.get(previous)?;
            (!invalid.contains(id)
                && !invalid.contains(previous)
                && records::compatible_decision(r, prior))
            .then_some(previous)
        })
        .collect();
    let mut approvals = Vec::new();
    let mut rejected = false;
    for (id, r) in applicable {
        if retired.contains(id) {
            continue;
        }
        if string(r, "outcome") == "rejected" {
            if items(r, "scope").is_empty()
                || scope.is_empty()
                || strings(r, "scope").any(|s| scope.contains(&s))
            {
                rejected = true;
                break;
            }
        } else if !invalid.contains(id) && allows(r, scope) {
            approvals.push(id);
        }
    }
    let facts = Authority {
        policy_current: matches,
        denied: flag(policy, "denied"),
        host_scope: allows(policy, scope),
        gate_scope: gate.is_none_or(|g| allows(g, scope)),
        eligible,
        rejected,
        explicit: string(policy, "requirement") == "explicit"
            || gate.is_some_and(|g| string(g, "requirement") == "explicit"),
        approvals: approvals.len(),
        ambiguous: model
            .model_id_counts()
            .into_iter()
            .any(|(id, n)| n > 1 && (scope.is_empty() || scope.contains(&id))),
    };
    let result = decision::authority(&facts);
    let (reason, basis) = match result {
        CheckResult::Denied if facts.denied || !facts.host_scope => {
            ("Host policy denies activity or requested scope.", None)
        }
        CheckResult::Denied if !facts.gate_scope => ("Requested scope exceeds model gate.", None),
        CheckResult::Denied => ("Applicable explicit rejection.", None),
        CheckResult::Granted if facts.explicit => (
            "Applicable host-authenticated approval receipt.",
            Some(approvals[0]),
        ),
        CheckResult::Granted => (
            "Applicable host-trusted standing mandate.",
            Some(string(policy, "basis")),
        ),
        _ if facts.ambiguous
            && matches
            && eligible
            && (!facts.explicit || facts.approvals == 1) =>
        {
            (
                "Requested scope contains an ambiguous model identity.",
                None,
            )
        }
        _ => return Decision::unresolved(),
    };
    Decision {
        result,
        reason,
        basis,
    }
}
