//! Derive proof obligations before implementation and reconcile them with
//! current records afterwards. This projection never runs a checker.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io;

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use super::{
    Model, context::ContextGraph, get, implementation, items, semantics, string, verification,
};
use crate::bundle::Bundle;
use crate::decision;
use crate::input::Value;
use crate::report::{Check, CheckResult};
use crate::validation::{self, Profile, ValidationOptions, to_json};

/// A method's declared intent. Only the host can attest what actually ran.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Proof,
    Test,
    Analysis,
    Review,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Intent {
    pub kind: Kind,
    /// Zero-based indices into the authoritative action postconditions.
    pub claims: BTreeMap<String, Vec<usize>>,
    pub assumptions: Vec<String>,
    pub outside: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Action {
    pub id: String,
    pub target: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification_level: Option<verification::Level>,
    pub contract: Option<Json>,
    pub unmapped: Vec<usize>,
}

#[derive(Debug, Serialize)]
pub struct Obligation {
    pub rule: String,
    pub statement: String,
    pub rule_scope: String,
    pub targets: Vec<String>,
    pub scenarios: Vec<String>,
    pub method: String,
    pub intent: Option<Intent>,
    pub plan_id: Option<String>,
    pub check_revision: Option<String>,
    pub plan: Option<Json>,
    pub assessment: Check,
}

#[derive(Debug, Serialize)]
pub struct Plan {
    pub format: &'static str,
    pub spec_revision: Option<String>,
    pub scope: Vec<String>,
    pub model: CheckResult,
    pub readiness: CheckResult,
    pub implementation: CheckResult,
    pub evidence_gate: CheckResult,
    pub actions: Vec<Action>,
    pub obligations: Vec<Obligation>,
    pub gaps: Vec<String>,
    pub other_checks: Vec<Check>,
}

impl Plan {
    /// Planning can succeed before evidence exists. Strict mode additionally
    /// requires mapped target claims, readiness and all required methods.
    pub fn exit_code(&self, require_evidence: bool) -> u8 {
        let result = if require_evidence {
            self.evidence_gate
        } else {
            self.model
        };
        decision::exit_code(result)
    }

    pub fn text(&self) -> String {
        self.render(false)
    }

    /// Compact lead view. Scope and evidence decisions are already frozen.
    pub fn focused_text(&self) -> String {
        self.render(true)
    }

    fn render(&self, focused: bool) -> String {
        let mut s = format!(
            "Proof-Driven Development · {}\nModel {}  Readiness {}  Required checks {}  Evidence gate {}\n",
            self.spec_revision.as_deref().unwrap_or("unresolved"),
            self.model,
            self.readiness,
            self.implementation,
            self.evidence_gate
        );
        if focused {
            s.push_str("UNKNOWN is not an assignment. Check evidence first. Keep every gate. See --format text for full context.\n");
        }
        let targets: BTreeSet<_> = self
            .actions
            .iter()
            .filter(|a| a.target)
            .map(|a| &a.id)
            .chain(&self.scope)
            .collect();
        for a in &self.actions {
            if focused && !a.target {
                continue;
            }
            let area = if a.target { "target" } else { "context" };
            writeln!(s, "\n{} ({area})", a.id).unwrap();
            if let Some(level) = a.verification_level {
                writeln!(
                    s,
                    "  Verification {} · {}",
                    level.name(),
                    level.requirements()
                )
                .unwrap();
            }
            if let Some(contract) = &a.contract {
                for pre in contract["preconditions"].as_array().into_iter().flatten() {
                    writeln!(s, "  Given {pre}").unwrap();
                }
                for (n, post) in contract["postconditions"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    writeln!(s, "  [{n}] {post}").unwrap();
                }
            }
        }
        let mut shown = BTreeSet::new();
        for o in &self.obligations {
            let plan_id = o.plan_id.as_deref().unwrap_or("unresolved");
            let revision = o.check_revision.as_deref().unwrap_or("unresolved");
            if focused
                && o.assessment.result != CheckResult::Fail
                && o.rule_scope == "targeted"
                && !o.targets.is_empty()
                && !targets.contains(&o.rule)
                && !o
                    .targets
                    .iter()
                    .chain(&o.scenarios)
                    .any(|id| targets.contains(id))
            {
                writeln!(
                    s,
                    "Context gate {} / {}  {}  {plan_id} {revision}",
                    o.rule, o.method, o.assessment.result
                )
                .unwrap();
                continue;
            }
            writeln!(
                s,
                "\n{} / {}  {}\n  {}",
                o.rule, o.method, o.assessment.result, o.statement
            )
            .unwrap();
            if let Some(i) = &o.intent {
                writeln!(s, "  Declared {:?} · {:?}", i.kind, i.claims).unwrap();
                for a in &i.assumptions {
                    writeln!(s, "  Assumes {a}").unwrap();
                }
                for a in &i.outside {
                    writeln!(s, "  Outside {a}").unwrap();
                }
            }
            writeln!(s, "  Scenarios {}", o.scenarios.join(", ")).unwrap();
            let selected = o.plan_id.as_ref().zip(o.check_revision.as_ref());
            if let Some((id, _)) = selected.filter(|key| focused && !shown.insert(*key)) {
                writeln!(s, "  Shared {id}").unwrap();
            } else {
                writeln!(s, "  Plan {plan_id}\n  Check revision {revision}").unwrap();
                if let Some(plan) = &o.plan {
                    writeln!(
                        s,
                        "  Environment {} · Negative controls {}",
                        plan["required_environment"], plan["negative_controls"]
                    )
                    .unwrap();
                }
            }
            if let Some(crate::report::CheckDetails::Implementation { evidence_refs, .. }) =
                &o.assessment.details
            {
                writeln!(s, "  Evidence {}", evidence_refs.join(", ")).unwrap();
            }
            for d in &o.assessment.diagnostics {
                writeln!(s, "  {} {}", d.code, d.message).unwrap();
            }
        }
        for c in &self.other_checks {
            if c.result != CheckResult::Pass && !c.check_id.starts_with(verification::GAP_PREFIX) {
                writeln!(s, "{} {} {}", c.result, c.check_id, c.reason).unwrap();
                for d in &c.diagnostics {
                    writeln!(s, "  {} {}", d.code, d.message).unwrap();
                }
            }
        }
        for g in &self.gaps {
            writeln!(s, "Open · {g}").unwrap();
        }
        s.push_str("Method kinds describe intent. Review coverage and trust separately.\n");
        s
    }
}

fn read_intent(node: &Value, method: &str) -> io::Result<Intent> {
    let v = ["annotations", "gdd.pdd", method]
        .into_iter()
        .try_fold(node, get)
        .ok_or_else(|| {
            io::Error::other("Declare method kind, claims, assumptions and exclusions.")
        })?;
    let intent: Intent = serde_json::from_value(to_json(v)?)?;
    if intent
        .assumptions
        .iter()
        .chain(&intent.outside)
        .any(|s| s.trim().is_empty())
    {
        return Err(io::Error::other(
            "Use explicit assumptions and exclusions or empty lists.",
        ));
    }
    Ok(intent)
}

pub(super) fn mapped_intent(model: &Model<'_>, rule_id: &str, method: &str) -> io::Result<Intent> {
    let node = model.nodes[rule_id];
    let rule = get(node, "rule").expect("required rule");
    let targets = model.targets(rule_id, "constrains");
    let intent = read_intent(node, method)?;
    for (action, indices) in &intent.claims {
        let posts = model
            .nodes
            .get(action.as_str())
            .filter(|node| string(node, "kind") == "action")
            .and_then(|n| get(n, "contract"))
            .map(|c| items(c, "postconditions"))
            .unwrap_or_default();
        if (string(rule, "scope") != "global" && !targets.contains(&action.as_str()))
            || indices.is_empty()
            || indices.iter().any(|&n| n >= posts.len())
            || indices.iter().collect::<BTreeSet<_>>().len() != indices.len()
        {
            return Err(io::Error::other(format!(
                "Invalid or unrelated postcondition reference on {action}."
            )));
        }
    }
    Ok(intent)
}

/// Derive a scoped read-only plan from one capture. Only blocking methods
/// supply required checks. Unmapped postconditions remain visible.
pub fn plan(bundle: &Bundle, scope: &[String], host: Option<&Value>) -> io::Result<Plan> {
    if scope.is_empty() {
        return Err(io::Error::other("Select at least one PDD scope."));
    }
    let report = validation::validate_with_options(
        bundle,
        ValidationOptions {
            profiles: &[Profile::Readiness],
            scope,
            host_context: host,
            ..Default::default()
        },
    )?;
    let mut result = Plan {
        format: "gdd-pdd/0.1",
        model: report.result("model"),
        readiness: report.result("readiness"),
        implementation: CheckResult::Unknown,
        evidence_gate: decision::gate(
            report.result("model"),
            report.result("readiness"),
            CheckResult::Unknown,
            true,
        ),
        spec_revision: report.spec_revision,
        scope: report.scope,
        other_checks: report.checks,
        actions: vec![],
        obligations: vec![],
        gaps: vec![],
    };
    // Historical records remain diagnostic. The current snapshot is still
    // assessable, and a known failed check must dominate global uncertainty.
    if result.model != CheckResult::Pass && !only_unavailable_history(&result) {
        return Ok(result);
    }
    let manifest = bundle
        .manifest()
        .ok_or_else(|| io::Error::other("Missing model manifest."))?;
    let model = semantics(bundle, manifest, &[]);
    let graph = ContextGraph::new(bundle);
    let ids: Vec<_> = scope.iter().map(String::as_str).collect();
    if ids.iter().any(|id| !model.nodes.contains_key(id)) {
        return Err(io::Error::other("Unknown PDD scope."));
    }
    let closure = graph.obligations(ids.iter().copied());
    let evaluation = implementation::evaluate(
        &model,
        &graph,
        &ids,
        validation::present(host).unwrap_or(&Value::Null),
    );
    let outcomes: Vec<_> = evaluation
        .other
        .iter()
        .map(|c| c.result)
        .chain(evaluation.required.iter().map(|r| r.check.result))
        .collect();
    result.implementation = decision::required(&outcomes);
    result.gaps.extend(
        evaluation
            .other
            .iter()
            .filter(|check| check.check_id.starts_with(verification::GAP_PREFIX))
            .map(|check| check.reason.clone()),
    );
    result.other_checks.extend(evaluation.other);
    let mut mapped: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    let mut scenarios: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for edge in bundle
        .model_edges()
        .filter(|e| string(e.value, "relation") == "verifies")
    {
        scenarios
            .entry(string(edge.value, "to"))
            .or_default()
            .insert(string(edge.value, "from"));
    }
    for req in evaluation.required {
        let node = model.nodes[req.rule];
        let rule = get(node, "rule").expect("required rule");
        let targets = model.targets(req.rule, "constrains");
        let intent = mapped_intent(&model, req.rule, req.method);
        let intent = match intent {
            Ok(i) => {
                for (action, indices) in &i.claims {
                    mapped.entry(action.clone()).or_default().extend(indices);
                }
                Some(i)
            }
            Err(e) => {
                result
                    .gaps
                    .push(format!("{} / {} · {e}", req.rule, req.method));
                None
            }
        };
        let plan = req.plan.map(|(_, p)| to_json(p)).transpose()?;
        result.obligations.push(Obligation {
            rule: req.rule.into(),
            statement: string(rule, "statement").into(),
            rule_scope: string(rule, "scope").into(),
            targets: targets.iter().copied().map(String::from).collect(),
            scenarios: scenarios
                .get(req.rule)
                .into_iter()
                .flatten()
                .copied()
                .map(String::from)
                .collect(),
            method: req.method.into(),
            intent,
            plan_id: req.plan.map(|(id, _)| id.to_owned()),
            check_revision: plan.as_ref().map(crate::canonical_digest),
            plan,
            assessment: req.check,
        });
    }
    for id in closure.nodes() {
        let node = model.nodes[id];
        if string(node, "kind") != "action" {
            continue;
        }
        let target = closure.implementation_targets.contains(id);
        let contract = get(node, "contract");
        let posts = contract
            .map(|c| items(c, "postconditions"))
            .unwrap_or_default();
        let unmapped: Vec<_> = (0..posts.len())
            .filter(|&n| !mapped.get(id).is_some_and(|indices| indices.contains(&n)))
            .collect();
        if target && posts.is_empty() {
            result
                .gaps
                .push(format!("{id} has no declared postconditions."));
        }
        if target && !unmapped.is_empty() {
            result
                .gaps
                .push(format!("{id} has unmapped postconditions {unmapped:?}."));
        }
        result.actions.push(Action {
            id: id.into(),
            target,
            verification_level: verification::level(&manifest.value, id),
            contract: contract.map(to_json).transpose()?,
            unmapped,
        });
    }
    result.evidence_gate = decision::gate(
        result.model,
        result.readiness,
        result.implementation,
        !result.gaps.is_empty(),
    );
    Ok(result)
}

fn only_unavailable_history(plan: &Plan) -> bool {
    plan.model == CheckResult::Unknown && plan.spec_revision.is_some()
        && plan.other_checks.iter()
            .filter(|c| c.dimension == "model" && c.result != CheckResult::Pass)
            .all(|c| matches!(c.diagnostics.as_slice(), [d]
                if d.code == "REVISION_UNRESOLVED" && d.location.pointer.ends_with("/spec_revision")))
}
