use super::context::ContextGraph;
use super::host::VerificationInventory;
use super::records::{covers, record_digest};
use super::{Model, Value, flag, get, string, strings, text};
use crate::decision::{self, Evidence};
use crate::report::{Check, CheckDetails, CheckResult, Diagnostic};
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

type Records<'a> = BTreeMap<&'a str, &'a Value>;

pub(super) fn retired<'a>(
    records: &Records<'a>,
    invalid: &BTreeSet<&str>,
    host: &Value,
) -> BTreeSet<&'a str> {
    records
        .iter()
        .filter_map(|(id, r)| {
            let previous = get(r, "supersedes").and_then(text)?;
            let prior = records.get(previous)?;
            let kind = string(r, "kind");
            if invalid.contains(id) || invalid.contains(previous) || kind != string(prior, "kind") {
                return None;
            }
            let (fields, targets): (&[&str], &str) = match kind {
                "check" => (&["spec_revision", "method"], "scope"),
                "binding" if strings(host, "verified_bindings").any(|s| s == *id) => (
                    &["implementation", "spec_revision", "code_revision"],
                    "targets",
                ),
                "evidence" if strings(host, "trusted_evidence").any(|s| s == *id) => (
                    &["check", "implementation", "spec_revision", "code_revision"],
                    "scope",
                ),
                _ => return None,
            };
            (fields
                .iter()
                .all(|field| get(r, field) == get(prior, field))
                && covers(r, prior, targets))
            .then_some(previous)
        })
        .collect()
}

fn unresolved(id: &str, scope: &[&str], reason: &str, code: &'static str, message: &str) -> Check {
    let mut check = Check::new(id, "implementation", CheckResult::Unknown, reason);
    check.scope = scope.iter().copied().map(str::to_owned).collect();
    check
        .diagnostics
        .push(Diagnostic::new(code, check.result, message, None, ""));
    check
}

/// The ordinary records report and the PDD projection must agree on every
/// selected plan, including host disambiguation and superseded records.
pub(super) struct Requirement<'a> {
    pub rule: &'a str,
    pub method: &'a str,
    pub plan: Option<(&'a str, &'a Value)>,
    pub check: Check,
}

#[derive(Default)]
pub(super) struct Evaluation<'a> {
    pub other: Vec<Check>,
    pub required: Vec<Requirement<'a>>,
}

pub(super) fn evaluate<'a>(
    model: &Model<'a>,
    graph: &ContextGraph<'a>,
    scope: &[&str],
    host: &Value,
) -> Evaluation<'a> {
    let mut result = Evaluation::default();
    if scope.iter().any(|id| !model.nodes.contains_key(id)) {
        result.other.push(unresolved(
            "implementation.scope",
            scope,
            "Requested scope does not resolve.",
            "REFERENCE_UNRESOLVED",
            "Unknown requested scope.",
        ));
        return result;
    }

    let ids = model.model_id_counts();
    let ambiguous: BTreeSet<_> = ids
        .iter()
        .filter(|(_, n)| **n > 1)
        .map(|(&id, _)| id)
        .collect();
    let ambiguous_request: Vec<_> = ambiguous
        .iter()
        .copied()
        .filter(|id| scope.is_empty() || scope.contains(id))
        .collect();
    if !ambiguous_request.is_empty() {
        let mut check = unresolved(
            "implementation.scope",
            scope,
            "Requested scope contains ambiguous model identities.",
            "REFERENCE_UNRESOLVED",
            "Requested scope does not resolve unambiguously.",
        );
        check.diagnostics[0].related_ids =
            ambiguous_request.into_iter().map(str::to_owned).collect();
        result.other.push(check);
    }
    let closure = (!scope.is_empty()).then(|| graph.obligations(scope.iter().copied()));
    let requirements: Vec<_> = model
        .nodes
        .iter()
        .filter(|(id, _)| closure.as_ref().is_none_or(|c| c.contains(id)))
        .filter_map(|(&id, node)| {
            get(node, "rule")
                .filter(|r| flag(r, "blocking"))
                .map(|r| (id, r))
        })
        .flat_map(|(id, r)| strings(r, "verification").map(move |method| (id, method)))
        .collect();
    if requirements.is_empty() {
        result.other.push(unresolved(
            "implementation.requirements",
            scope,
            "No explicit required check set; no vacuous implementation PASS.",
            "CHECK_PLAN_MISSING",
            "Required check set is absent.",
        ));
        if super::verification::profile(&model.manifest.value).is_none() {
            return result;
        }
    }
    let revision = model.bundle.snapshot().map(|s| s.revision.as_str());
    let mut active: Records<'_> = model.bundle.records().map(|r| (r.id, r.value)).collect();
    let invalid = model.invalid_records(&active, revision);
    let retired = retired(&active, &invalid, host);
    active.retain(|id, _| !retired.contains(id));
    let mapped: BTreeSet<_> = active
        .iter()
        .filter(|(id, r)| {
            string(r, "kind") == "binding"
                && !invalid.contains(*id)
                && strings(host, "verified_bindings").any(|s| s == **id)
                && matches!(string(r, "status"), "observed" | "checked")
                && get(r, "spec_revision").and_then(text) == revision
                && ["implementation", "code_revision"]
                    .iter()
                    .all(|f| get(r, f).and_then(text) == get(host, f).and_then(text))
                && matches!(string(r, "role"), "code" | "test")
        })
        .flat_map(|(_, r)| strings(r, "targets"))
        .collect();
    let assessment = Assessment {
        model,
        graph,
        host,
        inventory_current: OnceCell::new(),
        active,
        invalid,
        ids,
        ambiguous,
        mapped,
        revision,
    };
    for (index, (rule, method)) in requirements.into_iter().enumerate() {
        let plan = assessment.select_plan(rule, method);
        let check = assessment.required(index, rule, method, plan);
        result.required.push(Requirement {
            rule,
            method,
            plan,
            check,
        });
    }
    if super::verification::profile(&model.manifest.value).is_some() {
        let targets = closure.as_ref().map(|c| &c.implementation_targets);
        result
            .other
            .extend(super::verification::gaps(model, targets, &result.required));
    }
    result
}

struct Assessment<'m, 'a> {
    model: &'m Model<'a>,
    graph: &'m ContextGraph<'a>,
    host: &'m Value,
    inventory_current: OnceCell<bool>,
    active: Records<'a>,
    invalid: BTreeSet<&'a str>,
    ids: BTreeMap<&'a str, usize>,
    ambiguous: BTreeSet<&'a str>,
    mapped: BTreeSet<&'a str>,
    revision: Option<&'a str>,
}

// Only the trusted host can select filesystem paths. Records bind the policy
// digest and snapshot revision, and cannot supply either the root or policy.
fn inventory_current(host: &Value) -> bool {
    let Some(Value::Object(selection)) = get(host, "verification_inventory") else {
        return false;
    };
    let (Some(root), Some(policy), Some(environment)) = (
        selection.get("root").and_then(text),
        selection.get("policy"),
        get(host, "environment"),
    ) else {
        return false;
    };
    let root = Path::new(root);
    if selection.len() != 2 || !root.is_absolute() {
        return false;
    }
    let Ok(policy) = VerificationInventory::try_from(policy) else {
        return false;
    };
    policy.identity() == string(environment, "gdd_inventory")
        && policy
            .snapshot(root)
            .is_ok_and(|s| s.revision == string(host, "code_revision"))
}

// Only the trusted host selects the retained file. Ledger URIs are never followed.
fn review_current(host: &Value, digest: &str) -> bool {
    retained_current(host, "verification_review", digest)
}

fn retained_current(host: &Value, field: &str, digest: &str) -> bool {
    super::host::retained_file(Path::new(string(host, field)))
        .is_ok_and(|bytes| crate::sha256(&bytes) == digest)
}

impl<'a> Assessment<'_, 'a> {
    fn select_plan(&self, rule: &str, method: &str) -> Option<(&'a str, &'a Value)> {
        let choice = ["check_selection", rule, method]
            .into_iter()
            .try_fold(self.host, get)
            .and_then(text);
        let mut plans = self.active.iter().filter(|(id, r)| {
            choice.is_none_or(|s| s == **id)
                && string(r, "kind") == "check"
                && get(r, "spec_revision").and_then(text) == self.revision
                && string(r, "method") == method
                && strings(r, "scope").any(|s| s == rule)
        });
        match (plans.next(), plans.next()) {
            (Some((&id, &plan)), None) => Some((id, plan)),
            _ => None,
        }
    }

    fn required(
        &self,
        index: usize,
        rule: &str,
        method: &str,
        plan: Option<(&str, &Value)>,
    ) -> Check {
        let mut check = Check::new(
            format!("implementation.required.{index}"),
            "implementation",
            CheckResult::Unknown,
            format!(
                "Applicability of recorded {rule}/{method}; application check not executed by validator."
            ),
        );
        check.scope.push(rule.into());
        let mut unknown = |code, message: String| {
            check.diagnostics.push(
                Diagnostic::new(code, CheckResult::Unknown, message, None, "")
                    .with_related_ids([rule]),
            )
        };
        let Some((check_id, plan)) = plan else {
            unknown(
                "CHECK_PLAN_MISSING",
                format!("No unambiguous active plan for {rule}/{method}."),
            );
            return check;
        };
        let valid_plan = !self.invalid.contains(check_id);
        if !valid_plan {
            unknown(
                "RECORD_INVALID",
                "Selected check plan has invalid record integrity.".into(),
            );
        }
        let implementation = get(self.host, "implementation").and_then(text);
        let choice = ["evidence_selection", check_id]
            .into_iter()
            .try_fold(self.host, get)
            .and_then(text);
        let mut observations = self.active.iter().filter(|(id, r)| {
            choice.is_none_or(|s| s == **id)
                && string(r, "kind") == "evidence"
                && string(r, "check") == check_id
                && implementation.is_none_or(|s| s == string(r, "implementation"))
        });
        let Some((&id, &receipt)) = observations.next() else {
            unknown(
                "EVIDENCE_MISSING",
                format!("No matching evidence for {check_id}."),
            );
            return check;
        };
        let mut remaining = observations.peekable();
        if remaining.peek().is_none() {
            return self.observation(check, rule, plan, id, receipt);
        }
        unknown(
            "EVIDENCE_SELECTION_REQUIRED",
            format!("Select one of the recorded observations for {check_id}."),
        );
        // Ambiguity precludes a pass. A failure still needs every ordinary
        // attestation, including the current binding and the immutable plan.
        for (id, receipt) in std::iter::once((id, receipt)).chain(remaining.map(|(&k, &v)| (k, v)))
        {
            if string(receipt, "result") == "FAIL" {
                let assessed = self.observation(check.clone(), rule, plan, id, receipt);
                if assessed.result == CheckResult::Fail {
                    return assessed;
                }
            }
        }
        check
    }

    fn observation(
        &self,
        mut check: Check,
        rule: &str,
        plan: &Value,
        evidence_id: &str,
        evidence: &Value,
    ) -> Check {
        let valid_plan = !self.invalid.contains(string(evidence, "check"));
        let method = string(plan, "method");
        let implementation = get(self.host, "implementation").and_then(text);
        let code_revision = get(self.host, "code_revision").and_then(text);
        let mut unknown = |code, message: String| {
            check.diagnostics.push(
                Diagnostic::new(code, CheckResult::Unknown, message, None, "")
                    .with_related_ids([rule]),
            )
        };
        let valid_record = !self.invalid.contains(evidence_id);
        if !valid_record {
            unknown(
                "RECORD_INVALID",
                "Selected evidence has invalid record integrity.".into(),
            );
        }
        let current = self.revision.is_some()
            && self.revision == get(evidence, "spec_revision").and_then(text);
        let known_scope = strings(evidence, "scope").all(|s| self.ids.contains_key(s));
        if current && !known_scope {
            unknown(
                "RECORD_INVALID",
                "Evidence scope contains unknown current model IDs.".into(),
            );
        }
        let plan_matches = string(evidence, "check_revision") == record_digest(plan);
        if !plan_matches {
            unknown(
                "CHECK_REVISION_MISMATCH",
                "Evidence does not match immutable check digest.".into(),
            );
        }
        let implementation_matches = implementation.is_some()
            && implementation == get(evidence, "implementation").and_then(text);
        let code_matches = code_revision.is_some()
            && code_revision == get(evidence, "code_revision").and_then(text);
        if !current || !implementation_matches || !code_matches {
            unknown(
                "EVIDENCE_STALE",
                "Evidence does not match requested spec, implementation and code revision.".into(),
            );
        }
        let trusted = strings(self.host, "supported_methods").any(|s| s == method)
            && strings(self.host, "trusted_evidence").any(|s| s == evidence_id)
            && flag(evidence, "executed");
        if !trusted {
            unknown(
                "EVIDENCE_ATTESTATION_MISSING",
                "Checker method/execution provenance is not host-verified.".into(),
            );
        }
        let mut environment_matches = true;
        for environment in strings(plan, "required_environment") {
            let actual = get(evidence, "environment").and_then(|e| get(e, environment));
            if actual.is_none()
                || actual != get(self.host, "environment").and_then(|e| get(e, environment))
                || (environment == "independent_reviewer"
                    && super::verification::profile(&self.model.manifest.value).is_some()
                    && actual
                        .and_then(text)
                        .is_none_or(|name| name.trim().is_empty()))
            {
                environment_matches = false;
                unknown(
                    "REQUIRED_ENVIRONMENT_MISSING",
                    format!("Required actual environment not verified: {environment}."),
                );
            } else if !actual
                .and_then(text)
                .is_some_and(|digest| match environment {
                    "review_digest" => review_current(self.host, digest),
                    "chain_digest" => retained_current(self.host, "verification_chain", digest),
                    "receipt_digest" => retained_current(self.host, "verification_receipt", digest),
                    _ => true,
                })
            {
                environment_matches = false;
                unknown(
                    "EVIDENCE_STALE",
                    format!("Supply the retained file matching {environment}."),
                );
            } else if environment == "gdd_inventory"
                && !*self
                    .inventory_current
                    .get_or_init(|| inventory_current(self.host))
            {
                environment_matches = false;
                unknown(
                    "EVIDENCE_STALE",
                    "Supply a current host verification_inventory matching gdd_inventory and code_revision.".into(),
                );
            }
        }
        let controls = covers(self.host, plan, "negative_controls");
        if !controls {
            unknown(
                "NEGATIVE_CONTROL_ATTESTATION_MISSING",
                "Declared negative controls lack host-verified execution.".into(),
            );
        }
        let scope_covered = covers(evidence, plan, "scope");
        if !scope_covered {
            unknown(
                "REVISION_UNRESOLVED",
                "Evidence does not cover plan scope.".into(),
            );
        }
        let constraint = get(self.model.nodes[rule], "rule").and_then(|r| get(r, "constraint"));
        let relevant: BTreeSet<_> = self
            .model
            .targets(rule, "constrains")
            .iter()
            .copied()
            .chain(
                ["from", "to"]
                    .into_iter()
                    .filter_map(|k| constraint.and_then(|c| get(c, k)).and_then(text)),
            )
            .collect();
        let binding = self.mapped.contains(rule)
            || (!relevant.is_empty() && relevant.is_subset(&self.mapped));
        if !binding {
            unknown(
                "BINDING_REVISION_MISSING",
                "No host-verified current implementation binding.".into(),
            );
        }
        let recorded = match string(evidence, "result") {
            "PASS" => CheckResult::Pass,
            "FAIL" => CheckResult::Fail,
            _ => CheckResult::Unknown,
        };
        let unambiguous = self.ambiguous.is_empty()
            || !self
                .graph
                .scope([rule])
                .nodes()
                .any(|s| self.ambiguous.contains(s));
        let facts = Evidence {
            model: current,
            plan: plan_matches,
            implementation: implementation_matches,
            code: code_matches,
            trusted,
            valid_plan,
            valid_record,
            known_scope,
            scope_covered,
            controls,
            binding,
            environment: environment_matches,
            unambiguous,
        };
        check.result = decision::observation(recorded, &facts);
        if !unambiguous && recorded == CheckResult::Pass && check.diagnostics.is_empty() {
            check.diagnostics.push(
                Diagnostic::new(
                    "REFERENCE_UNRESOLVED",
                    CheckResult::Unknown,
                    "Required rule context contains ambiguous model node identities.",
                    None,
                    "",
                )
                .with_related_ids([rule]),
            );
        }
        if matches!(check.result, CheckResult::Pass | CheckResult::Fail) {
            check.details = Some(CheckDetails::Implementation {
                implementation: implementation.expect("checked implementation").into(),
                code_revision: code_revision.expect("checked revision").into(),
                evidence_refs: vec![evidence_id.into()],
            });
        }
        check
    }
}
