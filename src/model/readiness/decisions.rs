use super::{Model, Value, get, string, strings, text};
use crate::model::{authorization, records};
use crate::validation::Activity;
use std::collections::{BTreeMap, BTreeSet};

/// Return the current trusted accepted decisions that remain applicable after
/// compatible supersession. Only decision records can confer readiness.
pub(in crate::model) fn accepted<'a>(
    model: &Model<'a>,
    host: Option<&Value>,
    activity: Activity,
) -> BTreeMap<&'a str, &'a Value> {
    let Some(revision) = model.bundle.snapshot().map(|s| s.revision.as_str()) else {
        return BTreeMap::new();
    };
    let Some(host) = host else {
        return BTreeMap::new();
    };
    let trusted: BTreeSet<_> = strings(host, "trusted_decisions").collect();
    if trusted.is_empty() {
        return BTreeMap::new();
    }
    let records: BTreeMap<_, _> = model.bundle.records().map(|r| (r.id, r.value)).collect();
    let invalid = model.invalid_records(&records, Some(revision));
    let mut applicable: BTreeMap<_, _> = records
        .into_iter()
        .filter(|(id, record)| {
            trusted.contains(id)
                && !invalid.contains(id)
                && string(record, "kind") == "decision"
                && matches!(string(record, "outcome"), "accepted" | "rejected")
                && get(record, "spec_revision").and_then(text) == Some(revision)
                && records::delivery_matches(record, host)
                && (string(record, "topic") != "approval"
                    || authorization::question_policy(host, activity)
                        .is_some_and(|p| authorization::approval_matches(model, record, p)))
        })
        .collect();
    let retired: BTreeSet<_> = applicable
        .values()
        .filter_map(|decision| {
            let previous = get(decision, "supersedes").and_then(text)?;
            let prior = applicable.get(previous)?;
            records::compatible_decision(decision, prior).then_some(previous)
        })
        .collect();
    applicable.retain(|id, d| !retired.contains(id) && string(d, "outcome") == "accepted");
    applicable
}

pub(in crate::model) fn resolves(
    model: &Model<'_>,
    host: Option<&Value>,
    activity: Activity,
    question: &Value,
    accepted: &BTreeMap<&str, &Value>,
) -> bool {
    get(question, "resolution")
        .and_then(|r| get(r, "decision"))
        .and_then(text)
        .and_then(|id| accepted.get(id))
        .is_some_and(|decision| {
            if string(decision, "topic") == "approval"
                && !host.is_some_and(|host| {
                    authorization::question_authorized(
                        model,
                        activity,
                        host,
                        &strings(question, "targets").collect::<Vec<_>>(),
                    )
                })
            {
                return false;
            }
            super::items(decision, "scope").is_empty()
                || strings(question, "targets")
                    .all(|target| strings(decision, "scope").any(|member| member == target))
        })
}
