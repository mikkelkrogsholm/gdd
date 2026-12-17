//! Apply explicit policy to the existing descriptive alignment. Never treat
//! successful extraction or a missing endpoint as evidence of compliance.
use super::{
    Report, execute,
    git::Snapshot,
    invalid,
    policy::{Architecture, Edge, Policy, edges},
};
use crate::graphify::{
    self, GraphifyOptions,
    alignment::{Mapping, align},
};
use crate::report::CheckResult::{self, Fail, Pass, Unknown};
use serde_json::Value;
use std::io;

pub(super) fn check(policy: &Policy, snapshot: &Snapshot, report: &mut Report) -> io::Result<()> {
    let rules = &policy.graphify;
    let model = snapshot.root().join(&policy.model);
    let mapping = snapshot.root().join(&rules.mapping);
    let reviewed = Mapping::review(&model, &mapping)?;
    let source = snapshot.root().join(&rules.root);
    let output = source.join("graphify-out");
    if output.try_exists()? {
        return Err(invalid(
            "The captured source contains graphify-out. Select a clean source directory.",
        ));
    }
    let run = execute(
        &source,
        &["graphify".into(), "update".into(), ".".into()],
        policy.timeout_seconds,
    )?;
    if run.result != Pass {
        return Err(io::Error::other(format!(
            "Graphify did not complete. {}",
            run.detail
        )));
    }
    if !snapshot.unchanged()? {
        return Err(invalid("The extractor modified candidate inputs."));
    }
    let tmp = tempfile::tempdir()?;
    let observations = tmp.path().join("observations");
    let imported = graphify::import_graphify(
        &output.join("graph.json"),
        &observations,
        GraphifyOptions {
            profile: Some(graphify::SCHEMA_V1_PROFILE),
            source_id: &reviewed.source_id,
            code_revision: Some(&snapshot.code.revision),
            ..Default::default()
        },
    )?;
    for check in imported.checks {
        if check.result != Pass {
            if check.check_id == "graphify.code_candidates" && check.result == Unknown {
                report.add(&check.check_id, Unknown, false, check.reason);
            } else {
                return Err(invalid(format!("{}: {}", check.check_id, check.reason)));
            }
        }
    }
    let alignment = align(&model, &observations, &mapping)?;
    if alignment["spec_revision"] != report.spec_revision {
        return Err(invalid("The alignment uses a different model revision."));
    }
    let current = &alignment["current"];
    report.observation_revision = current["observation_revision"].as_str().map(str::to_owned);
    report.mapping_revision = alignment["mapping_revision"].as_str().map(str::to_owned);
    let bundle = crate::projection::load_projection_bundle(&model)?;
    let ideal = edges(&bundle);
    let observation = Observation {
        current,
        mapping: &reviewed,
        rules,
    };
    for (set, kind, blocking) in [
        (&rules.required, "required", true),
        (&rules.optional, "optional", false),
        (&rules.advisory, "advisory", false),
    ] {
        for id in set {
            let rule = ideal
                .get(id)
                .ok_or_else(|| invalid(format!("Unknown edge {id}.")))?;
            let (mut result, mut detail) = observation.assess(rule, false);
            if kind == "optional" && result == Fail {
                result = Pass;
                detail = "Optional dependency absent.".into();
            }
            report.add(&format!("{kind}.{id}"), result, blocking, detail);
        }
    }
    for rule in &rules.forbidden {
        let (result, detail) = observation.assess(rule, true);
        report.add(
            &format!("forbidden.{}.{}.{}", rule.from, rule.relation, rule.to),
            result,
            true,
            detail,
        );
    }
    if rules.deny_unexpected {
        observation.reject_unexpected(report);
    }
    Ok(())
}

struct Observation<'a> {
    current: &'a Value,
    mapping: &'a Mapping,
    rules: &'a Architecture,
}

impl Observation<'_> {
    fn accepted_confidence(&self, confidence: &str) -> bool {
        confidence == "EXTRACTED" || (confidence == "INFERRED" && self.rules.allow_inferred)
    }

    fn reject_unexpected(&self, report: &mut Report) {
        for edge in self.current["observed_edges"].as_array().unwrap() {
            let Some(relation) = edge["relation"]
                .as_str()
                .and_then(|r| self.mapping.relations.get(r))
            else {
                continue;
            };
            if matches!(
                edge["state"].as_str(),
                Some("ambiguous_targets" | "ambiguous_ideal_edges")
            ) {
                report.add(
                    "guard.unexpected",
                    Unknown,
                    true,
                    format!("Ambiguous mapped dependency {}.", edge["observation"]),
                );
                continue;
            }
            if edge["state"] != "observed_only" {
                continue;
            }
            let from = edge["from_targets"][0].as_str().unwrap();
            let to = edge["to_targets"][0].as_str().unwrap();
            if self
                .rules
                .forbidden
                .iter()
                .any(|e| e.from == from && e.relation == *relation && e.to == to)
            {
                continue;
            }
            let confidence = edge["producer_confidence"].as_str().unwrap_or("unreported");
            let result = if self.accepted_confidence(confidence) {
                Fail
            } else {
                Unknown
            };
            report.add(
                "guard.unexpected",
                result,
                true,
                format!("No ideal dependency for {from} {relation} {to} ({confidence})."),
            );
        }
    }

    fn assess(&self, rule: &Edge, forbidden: bool) -> (CheckResult, String) {
        for id in [&rule.from, &rule.to] {
            let node = &self.current["ideal_nodes"][id];
            if node["state"] != "observed" {
                return (Unknown, format!("Endpoint {id} is {}.", node["state"]));
            }
        }
        let mut uncertain = None;
        for edge in self.current["observed_edges"].as_array().unwrap() {
            let contains = |key: &str, id: &str| {
                edge[key]
                    .as_array()
                    .is_some_and(|targets| targets.iter().any(|t| t == id))
            };
            if !contains("from_targets", &rule.from) || !contains("to_targets", &rule.to) {
                continue;
            }
            let relation = edge["relation"]
                .as_str()
                .and_then(|r| self.mapping.relations.get(r));
            if relation != Some(&rule.relation) {
                continue;
            }
            let confidence = edge["producer_confidence"].as_str().unwrap_or("unreported");
            let detail = format!(
                "{} {} {} ({confidence}, {}).",
                rule.from,
                rule.relation,
                rule.to,
                edge["observation"].as_str().unwrap_or_default()
            );
            if !matches!(
                edge["state"].as_str(),
                Some("observed" | "observed_only" | "internal")
            ) || !self.accepted_confidence(confidence)
            {
                uncertain = Some(detail);
                continue;
            }
            return (if forbidden { Fail } else { Pass }, detail);
        }
        if let Some(detail) = uncertain {
            return (
                Unknown,
                format!("Ambiguous match or insufficient confidence. {detail}"),
            );
        }
        let reason = format!("No observed {} {} {}.", rule.from, rule.relation, rule.to);
        (if forbidden { Pass } else { Fail }, reason)
    }
}
