//! Package declarations are directed edges between workspace members.
//! Component identity selects endpoints, while package identity joins hops.

use super::{admit_records, bindings, diagnostic, unknown};
use crate::model::{Model, flag, get, inspection, items, semantics, string};
use crate::observation::{Capture, Context, Fact, RUST_PROFILE};
use crate::report::CheckResult;
use crate::{bundle, decision, input, rust_packages, validation};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque, btree_map::Entry};
use std::{io, path::Path, sync::OnceLock};

/// Inputs to the package observer. The host supplies the approved Cargo envelope.
#[derive(Debug)]
pub struct PackageCheckOptions<'a> {
    pub root: &'a Path,
    pub implementation: &'a str,
    pub records: Option<&'a Path>,
    pub scope: &'a [String],
    pub capture: &'a [u8],
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    Direct,
    Transitive,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Decision {
    pub result: CheckResult,
    /// Ordered package IDs, including both ends. Empty without a violation.
    pub witness: Vec<String>,
}

/// Assess a single declaration ban against an independently supplied context.
/// Bindings map package IDs to components. Unbound members cannot join a path.
pub fn assess_declaration_ban(
    capture: &Capture,
    current: &Context,
    bindings: &BTreeMap<String, String>,
    from: &str,
    to: &str,
    reach: Reach,
) -> Decision {
    if current.source.profile != RUST_PROFILE || capture.validate_against(current).is_err() {
        return Decision {
            result: CheckResult::Unknown,
            witness: Vec::new(),
        };
    }
    let graph = PackageGraph::new(capture, bindings);
    let (result, path) = graph.assess(from, to, reach);
    let witness = path
        .first()
        .map(|edge| edge.from.clone())
        .into_iter()
        .chain(path.iter().map(|edge| edge.to.clone()))
        .collect();
    Decision { result, witness }
}

struct PackageGraph<'a> {
    components: BTreeMap<&'a str, &'a str>,
    outgoing: BTreeMap<&'a str, Vec<&'a Fact>>,
    complete: bool,
}

impl<'a> PackageGraph<'a> {
    // Both callers have checked the Rust profile and capture freshness.
    fn new(capture: &'a Capture, bindings: &'a BTreeMap<String, String>) -> Self {
        let mut components = BTreeMap::new();
        for member in &capture.endpoints {
            if let Some(component) = bindings.get(&member.id).filter(|c| !c.trim().is_empty()) {
                components.insert(member.id.as_str(), component.as_str());
            }
        }
        let complete = capture.coverage.complete
            && components.len() == capture.endpoints.len()
            && components.len() == bindings.len();
        let mut outgoing = BTreeMap::<_, Vec<_>>::new();
        for edge in &capture.facts {
            if components.contains_key(edge.from.as_str())
                && components.contains_key(edge.to.as_str())
            {
                outgoing.entry(edge.from.as_str()).or_default().push(edge);
            }
        }
        Self {
            components,
            outgoing,
            complete,
        }
    }

    fn assess(&self, from: &str, to: &str, reach: Reach) -> (CheckResult, Vec<&'a Fact>) {
        let mut queue = VecDeque::new();
        let mut previous = BTreeMap::<_, Option<&Fact>>::new();
        for (&member, &component) in &self.components {
            if component == from {
                previous.insert(member, None);
                queue.push_back(member);
            }
        }
        if queue.is_empty() || !self.components.values().any(|&component| component == to) {
            return (CheckResult::Unknown, Vec::new());
        }
        while let Some(member) = queue.pop_front() {
            for &edge in self.outgoing.get(member).into_iter().flatten() {
                let next = edge.to.as_str();
                // Check after taking a hop and before deduplication to admit
                // self-loops and return cycles, but never a zero-length match.
                if self.components[next] == to {
                    let mut path = vec![edge];
                    let mut cursor = member;
                    while let Some(prior) = previous[cursor] {
                        path.push(prior);
                        cursor = &prior.from;
                    }
                    path.reverse();
                    return (CheckResult::Fail, path);
                }
                if reach == Reach::Transitive
                    && let Entry::Vacant(slot) = previous.entry(next)
                {
                    slot.insert(Some(edge));
                    queue.push_back(next);
                }
            }
        }
        let result = if self.complete {
            CheckResult::Pass
        } else {
            CheckResult::Unknown
        };
        (result, Vec::new())
    }
}

#[derive(Deserialize)]
struct Policy {
    project_id: String,
    rule_id: String,
    from: String,
    to: String,
    reach: Reach,
}

fn policy_schema() -> &'static jsonschema::Validator {
    static SCHEMA: OnceLock<jsonschema::Validator> = OnceLock::new();
    SCHEMA.get_or_init(|| {
        let schema =
            serde_json::from_str(include_str!("../../../schemas/package-policy.schema.json"))
                .expect("embedded package policy schema");
        validation::build_schema(&schema).expect("package policy schema compiles offline")
    })
}

fn policy(model: &Model<'_>, id: &str) -> Result<(Policy, String), &'static str> {
    let node = model
        .nodes
        .get(id)
        .filter(|_| model.kind(id) == Some("rule"))
        .ok_or("Select an existing package architecture rule.")?;
    let rule = get(node, "rule").ok_or("The selected rule has no definition.")?;
    if string(rule, "category") != "architecture"
        || !flag(rule, "blocking")
        || string(rule, "scope") != "targeted"
        || get(rule, "constraint").is_some()
        || !model
            .targets(id, "constrains")
            .iter()
            .any(|target| model.kind(target) == Some("action"))
    {
        return Err(
            "A package policy requires a blocking architecture rule targeting an action without an inline constraint.",
        );
    }
    let sources = get(&model.manifest.value, "sources").ok_or("Missing package policy source.")?;
    let mut candidates = items(node, "source_refs").iter().filter(|reference| {
        string(reference, "purpose") == "contract"
            && get(sources, string(reference, "source")).is_some_and(|source| {
                string(source, "role") == "input" && string(source, "format") == "application/json"
            })
    });
    let reference = candidates
        .next()
        .ok_or("Missing JSON package policy contract.")?;
    if candidates.next().is_some() || !bindings::whole_document(reference) {
        return Err("Select exactly one package policy contract using the whole document.");
    }
    // Only the bundle's verified, local, byte-pinned sources qualify. Never
    // reopen the URI after checking the snapshot.
    let asset = model
        .bundle
        .normative_sources()
        .get(string(reference, "source"))
        .ok_or("The package policy must be a pinned normative input.")?;
    let value =
        input::read_ordered_json(&asset.bytes).map_err(|_| "Invalid package policy JSON.")?;
    if !policy_schema().is_valid(&value) {
        return Err("The selected source must conform to gdd-package-policy/0.1.");
    }
    let policy: Policy = serde_json::from_value(value).expect("schema-validated package policy");
    let project = get(&model.manifest.value, "project").expect("validated manifest");
    if policy.project_id != string(project, "id") || policy.rule_id != id {
        return Err("The package policy must name the selected project and rule.");
    }
    if model.kind(&policy.from) != Some("component") || model.kind(&policy.to) != Some("component")
    {
        return Err("Package policy endpoints must name components in the model.");
    }
    Ok((policy, format!("sha256:{}", asset.sha256)))
}

/// Check each explicitly selected package rule on one approved Cargo capture.
/// The report includes the pinned policy and mapping revisions and all witness hops.
pub fn check_packages(path: &Path, options: PackageCheckOptions<'_>) -> io::Result<Value> {
    let PackageCheckOptions {
        root,
        implementation,
        records,
        scope,
        capture,
    } = options;
    if !crate::valid_id(implementation) || scope.iter().any(|id| !crate::valid_id(id)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Select a valid implementation and rule IDs.",
        ));
    }
    let scope: BTreeSet<_> = scope.iter().map(String::as_str).collect();
    let mut report = json!({
        "format":"gdd-package-observation/0.1",
        "tool":{"name":"gdd","version":env!("CARGO_PKG_VERSION")},
        "implementation":implementation,"spec_revision":null,"profile":RUST_PROFILE,
        "scope":scope,"capture_revision":format!("sha256:{}", crate::sha256(capture)),
        "binding_revision":null,"bindings":{},"declarations":null,"checks":[],"result":"UNKNOWN",
        "notice":"This check observes workspace path declarations. It grants no acceptance authority or behavior evidence."
    });
    if scope.is_empty() {
        return Ok(unknown(
            report,
            "CODE_SCOPE_UNRESOLVED",
            "Select at least one package rule.",
        ));
    }
    let mut captured = bundle::load_for_inspection(path);
    let inspected = inspection::inspect(&captured);
    let Some(revision) = inspected.revision else {
        return Ok(unknown(
            report,
            "CODE_MODEL_UNRESOLVED",
            "A current model with verified normative assets is required.",
        ));
    };
    report["spec_revision"] = json!(revision);
    if inspected
        .root
        .is_none_or(|m| m.kind != bundle::DocumentKind::Manifest03)
        || inspected
            .checks
            .iter()
            .any(|c| c.result != CheckResult::Pass)
    {
        return Ok(unknown(
            report,
            "CODE_MODEL_UNRESOLVED",
            "A valid GDD 0.3 model and records are required.",
        ));
    }
    if let Some(records) = records
        && let Err(message) = admit_records(&mut captured, records)
    {
        return Ok(unknown(report, "CODE_INPUT_UNAVAILABLE", &message));
    }
    let manifest = captured.manifest().expect("admitted manifest");
    let model = semantics(&captured, manifest, &[]);
    if model.checks.iter().any(|c| c.result != CheckResult::Pass) {
        return Ok(unknown(
            report,
            "CODE_MODEL_UNRESOLVED",
            "Resolve the model's core constraints and references first.",
        ));
    }
    let declarations = match rust_packages::observe(root, implementation, capture) {
        Ok(declarations) => declarations,
        Err(reason) => return Ok(unknown(report, "CODE_INPUT_UNAVAILABLE", &reason)),
    };
    let bindings = bindings::packages(&model, &revision, &declarations.capture)?;
    report["bindings"] = json!(bindings.selected);
    report["binding_revision"] = crate::canonical_digest(&json!({
        "implementation":implementation, "bindings":bindings.selected,
    }))
    .into();
    let mut graph = PackageGraph::new(&declarations.capture, &bindings.components);
    graph.complete &= bindings.diagnostics.is_empty();
    let mut checks = Vec::new();
    let mut results = Vec::new();
    for (number, rule) in scope.into_iter().enumerate() {
        let mut check = json!({"check_id":format!("code.rule.{number}"),"dimension":"integration",
            "scope":[rule],"profile":RUST_PROFILE,"relation":"declares_package","path":[]});
        let mut diagnostics = bindings.diagnostics.clone();
        let (result, reason) = match policy(&model, rule) {
            Err(message) => {
                diagnostics.push(diagnostic(
                    "CODE_CONSTRAINT_UNSUPPORTED",
                    message,
                    None,
                    &[rule],
                ));
                (CheckResult::Unknown, message)
            }
            Ok((policy, revision)) => {
                let (result, path) = graph.assess(&policy.from, &policy.to, policy.reach);
                check["policy_revision"] = revision.into();
                check["from"] = json!(policy.from);
                check["to"] = json!(policy.to);
                check["reach"] = json!(policy.reach);
                check["path"] = json!(path);
                let ids = &[rule, &policy.from, &policy.to];
                let reason = if let Some(first) = path.first() {
                    let message = "A continuous package declaration path violates this ban.";
                    let mut issue = diagnostic(
                        "ARCHITECTURE_VIOLATION",
                        message,
                        Some(&first.evidence.resource),
                        ids,
                    );
                    issue["severity"] = "error".into();
                    diagnostics.push(issue);
                    message
                } else if result == CheckResult::Pass {
                    "No forbidden declaration path was found in the complete workspace capture."
                } else {
                    if !declarations.capture.coverage.complete {
                        diagnostics.push(diagnostic(
                            "CODE_SOURCE_UNAVAILABLE",
                            "Cargo coverage is incomplete. See the capture limits.",
                            None,
                            ids,
                        ));
                    }
                    for endpoint in [&policy.from, &policy.to] {
                        if !bindings.components.values().any(|c| c == endpoint) {
                            diagnostics.push(diagnostic(
                                "CODE_BINDING_SOURCE_MISSING",
                                "A policy endpoint has no bound workspace member.",
                                None,
                                &[rule, endpoint],
                            ));
                        }
                    }
                    "Absence requires complete declaration coverage and unambiguous member bindings."
                };
                (result, reason)
            }
        };
        check["result"] = json!(result);
        check["reason"] = reason.into();
        check["diagnostics"] = Value::Array(diagnostics);
        checks.push(check);
        results.push(result);
    }
    report["declarations"] = json!(declarations);
    report["checks"] = Value::Array(checks);
    report["result"] = json!(decision::required(&results));
    Ok(report)
}
