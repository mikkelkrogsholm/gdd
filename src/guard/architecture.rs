//! Apply each selected observer to the candidate. A call observation cannot
//! discharge a package rule, and a declaration cannot prove a call.
use super::{
    Report, execute,
    git::Snapshot,
    invalid,
    policy::{Architecture, Edge, Installed, Packages, Policy, edges},
};
use crate::code_check::{PackageCheckOptions, check_packages};
use crate::graphify::{
    self, GraphifyOptions,
    alignment::{Mapping, align},
};
use crate::report::CheckResult::{self, Fail, Pass, Unknown};
use serde::Deserialize;
use serde_json::Value;
use std::{fs, io, path::Path};

pub(super) fn check(installed: &Installed, snapshot: &Snapshot, report: &mut Report) {
    let policy = &installed.policy;
    // The package observer only reads the frozen candidate. Run it before
    // Graphify creates any files in the exported tree.
    if let Some(packages) = &policy.packages
        && let Err(error) = packages.check(installed, snapshot, report)
    {
        for id in &packages.rules {
            report.add(&format!("packages.{id}"), Unknown, true, error.to_string());
        }
    }
    if let Some(rules) = &policy.graphify
        && let Err(error) = check_graphify(policy, rules, snapshot, report)
    {
        report.add("guard.graphify", Unknown, true, error.to_string());
    }
}

impl Packages {
    // The host controls this location across candidates. A digest binds one
    // check to its input bytes but cannot attest to who produced the data.
    pub(super) fn capture_bytes(&self) -> io::Result<Vec<u8>> {
        if !self.capture.is_absolute()
            || !self.capture.is_file()
            || self.capture.canonicalize()? != self.capture
            || self
                .capture
                .starts_with(std::env::current_dir()?.canonicalize()?)
        {
            return Err(invalid(
                "The Cargo capture must be an existing, canonical, absolute file outside the worktree.",
            ));
        }
        fs::read(&self.capture).map_err(|e| invalid(format!("Cannot read Cargo capture. {e}")))
    }

    fn assess(&self, model: &Path, snapshot: &Snapshot, capture: &[u8]) -> io::Result<Value> {
        check_packages(
            model,
            PackageCheckOptions {
                root: &snapshot.root().join(&self.root),
                implementation: &self.implementation,
                records: None,
                scope: &self.rules,
                capture,
            },
        )
    }

    pub(super) fn review(&self, model: &Path, snapshot: &Snapshot) -> io::Result<String> {
        let capture = self.capture_bytes()?;
        let observed = self.assess(model, snapshot, &capture)?;
        // A known violation can be the starting point for a repair. An
        // unresolved policy, member or binding cannot be approved.
        let checks = observed["checks"]
            .as_array()
            .ok_or_else(|| invalid("Missing package checks."))?;
        for rule in &self.rules {
            let check = assessment(checks, rule)
                .ok_or_else(|| invalid(format!("Missing assessment for {rule}.")))?;
            if !matches!(check["result"].as_str(), Some("PASS" | "FAIL"))
                || unresolved_binding(check)
            {
                return Err(invalid(format!(
                    "Review the package policy, bindings and HEAD capture for {rule}. {}",
                    check["reason"]
                )));
            }
        }
        if observed["declarations"]["capture"]["coverage"]["complete"] != true {
            return Err(invalid("The HEAD capture has incomplete package coverage."));
        }
        if self.capture_bytes()? != capture {
            return Err(invalid("Cargo capture changed during review."));
        }
        observed["binding_revision"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| invalid("Missing package binding revision."))
    }

    fn check(
        &self,
        installed: &Installed,
        snapshot: &Snapshot,
        report: &mut Report,
    ) -> io::Result<()> {
        let capture = self.capture_bytes()?;
        let observed = self.assess(
            &snapshot.root().join(&installed.policy.model),
            snapshot,
            &capture,
        )?;
        report.capture_revision = observed["capture_revision"].as_str().map(str::to_owned);
        report.binding_revision = observed["binding_revision"].as_str().map(str::to_owned);
        let checks = observed["checks"]
            .as_array()
            .ok_or_else(|| invalid("Missing package checks."))?;
        if report.binding_revision != installed.binding_revision {
            let result =
                if report.binding_revision.is_none() || checks.iter().any(unresolved_binding) {
                    Unknown
                } else {
                    Fail
                };
            report.add(
                "guard.bindings",
                result,
                true,
                "The package bindings cannot be matched to the reviewed implementation mapping.",
            );
        }
        for rule in &self.rules {
            let id = format!("packages.{rule}");
            let Some(check) = assessment(checks, rule) else {
                report.add(&id, Unknown, true, "Missing package assessment.");
                continue;
            };
            let result = CheckResult::deserialize(&check["result"]).unwrap_or(Unknown);
            let mut detail = check["reason"].as_str().unwrap_or_default().to_owned();
            for hop in check["path"].as_array().into_iter().flatten() {
                detail.push_str(&format!(
                    " {} → {} ({}).",
                    hop["from"], hop["to"], hop["evidence"]["resource"]
                ));
            }
            report.add(&id, result, true, detail);
        }
        report.packages = Some(observed);
        Ok(())
    }
}

// An input error can cover several selected rules with one UNKNOWN.
fn assessment<'a>(checks: &'a [Value], rule: &str) -> Option<&'a Value> {
    checks.iter().find(|c| {
        c["scope"].as_array().is_some_and(|scope| {
            scope.iter().any(|id| id == rule) && (scope.len() == 1 || c["result"] == "UNKNOWN")
        })
    })
}

fn unresolved_binding(check: &Value) -> bool {
    check["diagnostics"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|diagnostic| {
            matches!(
                diagnostic["code"].as_str(),
                Some("CODE_BINDING_AMBIGUOUS" | "CODE_BINDING_STALE" | "CODE_SELECTOR_UNSUPPORTED")
            ) || (diagnostic["code"] == "CODE_BINDING_SOURCE_MISSING"
                && diagnostic["location"]["file"].is_string())
        })
}

fn check_graphify(
    policy: &Policy,
    rules: &Architecture,
    snapshot: &Snapshot,
    report: &mut Report,
) -> io::Result<()> {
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
