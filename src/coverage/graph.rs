use super::{Item, Link, MethodCheck};
use crate::{
    bundle::Bundle,
    decision,
    input::Value,
    model::{get, text},
    pdd,
    report::CheckResult::{self, Fail, Pass, Unknown},
    validation,
};
use std::collections::{BTreeMap, BTreeSet};
use std::io;

/// Reuse one captured bundle. Never accept a result or execute a command from a profile.
pub(super) struct Graph<'a> {
    pub project: &'a str,
    pub revision: String,
    pub actions: BTreeSet<&'a str>,
    pub model: CheckResult,
    pub notes: Vec<String>,
    sources: Option<&'a Value>,
    plans: BTreeMap<String, pdd::Plan>,
    bundle: &'a Bundle,
    host: Option<&'a Value>,
}

impl<'a> Graph<'a> {
    pub fn new(bundle: &'a Bundle, host: Option<&'a Value>) -> io::Result<Self> {
        let report = validation::validate_with_options(
            bundle,
            validation::ValidationOptions {
                profiles: &[validation::Profile::Model],
                ..Default::default()
            },
        )?;
        let model = report.result("model");
        if model == Fail {
            return Err(io::Error::other(
                "Coverage needs a valid model. Run gdd validate on this manifest.",
            ));
        }
        // A missing historical record can leave a well-formed graph UNKNOWN.
        // Keep its diff readable, but never let that uncertainty pass a gate.
        let notes = report
            .checks
            .iter()
            .filter(|c| c.dimension == "model" && c.result != Pass)
            .map(|c| format!("Model {} · {} · {}", c.result, c.check_id, c.reason))
            .collect();
        let manifest = &bundle
            .manifest()
            .ok_or_else(|| io::Error::other("Missing GDD manifest."))?
            .value;
        let project = get(manifest, "project")
            .and_then(|v| get(v, "id"))
            .and_then(text)
            .ok_or_else(|| io::Error::other("Missing project ID."))?;
        let actions = bundle
            .nodes()
            .filter(|n| get(n.value, "kind").and_then(text) == Some("action"))
            .map(|n| n.id)
            .collect();
        Ok(Self {
            model,
            notes,
            project,
            revision: report
                .spec_revision
                .ok_or_else(|| io::Error::other("Missing model revision."))?,
            actions,
            sources: get(manifest, "sources"),
            plans: BTreeMap::new(),
            bundle,
            host,
        })
    }

    pub fn map(&mut self, item: &mut Item, links: &[Link]) -> io::Result<()> {
        if self.model != Pass {
            item.mapping = Some(Unknown);
            item.evidence = Some(Unknown);
            item.notes
                .push("Resolve the model diagnostics before assessing this link.".into());
            return Ok(());
        }
        let mut mapped = Vec::new();
        let mut verified = Vec::new();
        if links.is_empty() {
            item.notes
                .push("Link a claim or a registered process source.".into());
        }
        for link in links {
            match link {
                Link::Source { source } => {
                    if self.sources.and_then(|s| get(s, source)).is_some() {
                        mapped.push(Pass);
                        item.notes.push(format!(
                            "{source} is documented. Process execution needs separate evidence."
                        ));
                    } else {
                        mapped.push(Fail);
                        item.notes.push(format!("Unknown process source {source}."));
                    }
                    verified.push(Unknown);
                }
                Link::Claim {
                    action,
                    rule,
                    postcondition,
                } => {
                    if !self.actions.contains(action.as_str()) {
                        item.notes.push(format!("Unknown action {action}."));
                        mapped.push(Fail);
                        continue;
                    }
                    if !self.plans.contains_key(action) {
                        let plan = pdd::plan(self.bundle, std::slice::from_ref(action), self.host)?;
                        self.plans.insert(action.clone(), plan);
                    }
                    let (m, v) = claim(item, &self.plans[action], action, rule, *postcondition);
                    mapped.push(m);
                    verified.push(v);
                }
            }
        }
        let mapping = decision::required(&mapped);
        item.mapping = Some(mapping);
        item.evidence = Some(decision::gate(
            Pass,
            Pass,
            decision::required(&verified),
            mapping != Pass,
        ));
        Ok(())
    }
}

fn claim(
    item: &mut Item,
    plan: &pdd::Plan,
    action: &str,
    rule: &str,
    post: usize,
) -> (CheckResult, CheckResult) {
    let contract = plan
        .actions
        .iter()
        .find(|a| a.target && a.id == action)
        .and_then(|a| a.contract.as_ref());
    let mut scoped = false;
    let mut matched = false;
    if contract
        .and_then(|c| c["postconditions"].get(post))
        .is_some()
    {
        for o in &plan.obligations {
            if o.rule != rule
                || (o.rule_scope != "global" && !o.targets.iter().any(|id| id == action))
            {
                continue;
            }
            scoped = true;
            if o.intent
                .as_ref()
                .and_then(|i| i.claims.get(action))
                .is_some_and(|indices| indices.contains(&post))
            {
                matched = true;
                item.checks.push(MethodCheck {
                    action: action.into(),
                    rule: rule.into(),
                    postcondition: post,
                    method: o.method.clone(),
                    plan: o.plan_id.clone(),
                    check_revision: o.check_revision.clone(),
                    assessment: o.assessment.clone(),
                });
            }
        }
    }
    if !scoped {
        item.notes.push(format!(
            "No such postcondition or applicable blocking rule for {action}[{post}] / {rule}."
        ));
        return (Fail, Unknown);
    }
    if !matched {
        item.notes.push(format!(
            "No PDD method on {rule} declares {action}[{post}]."
        ));
    }
    if plan.evidence_gate != Pass {
        item.notes.push(format!(
            "PDD for {action} returned {}. Inspect gdd pdd with this action as scope.",
            plan.evidence_gate
        ));
    }
    // Require a direct declaration and the complete action gate, including other required methods.
    (
        Pass,
        decision::gate(plan.model, plan.readiness, plan.evidence_gate, !matched),
    )
}
