//! Compare context packages and parallel work declarations with the captured model.

use super::{
    Graph, Model, blank_text, entries, flag, get, has_cycle, items, reachable, string, strings,
    text,
};
use crate::bundle::DocumentKind;
use crate::context::{ContextGraph, ContextScope};
use crate::input::Value;
use crate::report::{Check, CheckResult, Diagnostic, quoted};
use crate::validation::CORE_KINDS;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

mod paths;
use paths::{Resource, workspace};

const INDEPENDENCE: &str = "INDEPENDENCE_UNRESOLVED";
const CONFLICT: &str = "WRITE_OWNERSHIP_CONFLICT";

fn diagnostic(code: &'static str, result: CheckResult, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(code, result, message, None, "")
}

fn uncertain(model: &Model<'_>) -> bool {
    let record_only = model.record_only_ids();
    model
        .checks
        .iter()
        .filter(|c| c.dimension == "model" && c.result != CheckResult::Pass)
        .any(|c| {
            let mut ids = c.diagnostics.iter().flat_map(|d| &d.related_ids).peekable();
            ids.peek().is_none() || ids.any(|id| !record_only.contains(id.as_str()))
        })
}

pub(super) fn list<'a>(ids: impl IntoIterator<Item = &'a str>) -> String {
    format!(
        "[{}]",
        ids.into_iter().map(quoted).collect::<Vec<_>>().join(", ")
    )
}

pub(super) fn package<'a>(
    model: &Model<'a>,
    package: &Value,
    scope: &[&'a str],
    context: &ContextScope<'a>,
) -> Check {
    let projected = super::context::project(
        model.bundle,
        model.manifest,
        scope.iter().copied().collect(),
        context,
    );
    let mut check = Check::new(
        "context.package",
        "readiness",
        CheckResult::Pass,
        "Candidate work package compared with fixed-point closure.",
    );
    check.scope = scope.iter().copied().map(str::to_owned).collect();
    let manifest = &model.manifest.value;
    let registry = |name| {
        entries(manifest, name)
            .map(|(id, _)| id.as_str())
            .collect::<BTreeSet<_>>()
    };
    let provided_nodes: BTreeSet<_> = strings(package, "nodes").collect();
    for &id in &projected.nodes {
        if !provided_nodes.contains(id) {
            let code = if model.kind(id) == Some("rule") {
                "APPLICABLE_RULE_OMITTED"
            } else {
                "READINESS_CONTRACT_MISSING"
            };
            check.diagnostics.push(
                diagnostic(code, CheckResult::Fail, format!("Context omits {id}."))
                    .with_related_ids([id]),
            );
        }
    }
    for (field, required, known) in [
        (
            "edges",
            projected.edges,
            model.bundle.model_edges().map(|e| e.id).collect(),
        ),
        ("sources", projected.sources, registry("sources")),
        (
            "questions",
            projected.questions.into_iter().collect(),
            registry("questions"),
        ),
        (
            "extensions",
            projected.extensions.into_iter().collect(),
            registry("extensions"),
        ),
        (
            "nodes",
            projected.nodes.into_iter().collect(),
            model.nodes.keys().copied().collect(),
        ),
    ] {
        let supplied: BTreeSet<_> = strings(package, field).collect();
        if field != "nodes" && !required.is_subset(&supplied) {
            check.diagnostics.push(diagnostic(
                "READINESS_CONTRACT_MISSING",
                CheckResult::Fail,
                format!(
                    "Context omits {field}: {}.",
                    list(required.difference(&supplied).copied())
                ),
            ));
        }
        if !supplied.is_subset(&known) {
            check.diagnostics.push(diagnostic(
                "REFERENCE_UNRESOLVED",
                CheckResult::Fail,
                format!(
                    "Context includes unknown {field}: {}.",
                    list(supplied.difference(&known).copied())
                ),
            ));
        }
    }
    if !check.diagnostics.is_empty() {
        check.result = CheckResult::Fail;
    } else if model
        .bundle
        .snapshot()
        .is_none_or(|s| s.revision != string(package, "spec_revision"))
        || uncertain(model)
    {
        check.result = CheckResult::Unknown;
        check.diagnostics.push(diagnostic(
            "REVISION_UNRESOLVED",
            check.result,
            "Package base revision or required model semantics are unknown.",
        ));
    }
    check
}

pub(super) struct PackageAccess<'a> {
    id: &'a str,
    writes: Vec<Resource>,
    reads: Vec<Resource>,
    workspace: Option<PathBuf>,
    pub(super) complete: bool,
}

// Keep valid writes for conflict detection even when another declaration
// is unresolved. Both entry points must parse reads with the same grammar.
pub(super) fn assess_ownership<'a, 'p>(
    model: &Model<'_>,
    id: &'a str,
    writes: impl Iterator<Item = &'p str>,
    reads: impl Iterator<Item = &'p str>,
    snapshots: impl Iterator<Item = &'p str>,
    work: Option<&str>,
) -> PackageAccess<'a> {
    let workspace = workspace(model, work);
    let mut complete = workspace.is_some();
    let mut writes_parsed = Vec::new();
    for path in writes {
        match Resource::parse(path) {
            Some(resource) => writes_parsed.push(resource),
            None => complete = false,
        }
    }
    let mut snapshots: BTreeSet<_> = snapshots.collect();
    let mut ordered_reads = Vec::new();
    for path in reads {
        match Resource::parse(path) {
            Some(file) if !file.directory && snapshots.remove(path) => (),
            Some(resource) => ordered_reads.push(resource),
            None => complete = false,
        }
    }
    complete &= snapshots.is_empty();
    PackageAccess {
        id,
        complete: complete && !writes_parsed.is_empty(),
        writes: writes_parsed,
        reads: ordered_reads,
        workspace,
    }
}

pub(super) fn parallel<'a>(
    model: &Model<'a>,
    graph: &ContextGraph<'a>,
    plan: &'a Value,
) -> Vec<Check> {
    let packages = items(plan, "packages");
    let ids: BTreeSet<_> = packages.iter().map(|p| string(p, "id")).collect();
    let mut ordered: Graph<_> = ids.iter().map(|&id| (id, Vec::new())).collect();
    let mut bad_order = ids.len() != packages.len();
    for pair in items(plan, "serialized") {
        let Value::Array(pair) = pair else {
            unreachable!("validated serialization pair")
        };
        let (a, b) = (text(&pair[0]).unwrap(), text(&pair[1]).unwrap());
        if !ids.contains(a) || !ids.contains(b) {
            bad_order = true;
        }
        if let Some(children) = ordered.get_mut(a) {
            children.push(b);
        }
    }

    let mut errors = Vec::new();
    let mut unknown = Vec::new();
    let mut unresolved =
        |message: String| unknown.push(diagnostic(INDEPENDENCE, CheckResult::Unknown, message));
    if bad_order || has_cycle(&ordered) {
        errors.push(diagnostic(
            CONFLICT,
            CheckResult::Fail,
            "Invalid or cyclic serialization plan.",
        ));
    }
    let mut access = Vec::new();
    let mut required_pairs = BTreeSet::new();
    let mut overall = BTreeSet::new();
    for package in packages {
        let scope = strings(package, "scope");
        let context = graph.obligations(scope);
        overall.extend(strings(package, "scope"));
        let work = get(package, "workspace").and_then(text);
        let declared = assess_ownership(
            model,
            string(package, "id"),
            strings(package, "write_resources"),
            strings(package, "read_resources"),
            strings(package, "snapshot_reads"),
            work,
        );
        if !declared.complete {
            unresolved("Ownership needs project-relative POSIX files/directories and a resolvable POSIX workspace; snapshot_reads must be literal files declared in read_resources.".into());
        }
        access.push(declared);
        let locks: BTreeSet<_> = strings(package, "locked_contracts").collect();
        let mut missing_lock = false;
        for id in context.nodes() {
            let kind = model.kind(id);
            let contract = model
                .nodes
                .get(id)
                .and_then(|node| get(node, "contract"))
                .unwrap_or(&Value::Null);
            if kind.is_none_or(|kind| !CORE_KINDS.contains(&kind))
                || kind == Some("action")
                    && (!flag(contract, "effects_complete")
                        || !flag(contract, "dependencies_complete"))
            {
                unresolved(format!("Unknown effects/dependencies for {id}."));
            }
            if (matches!(kind, Some("action" | "screen"))
                || kind == Some("component") && model.manifest.kind == DocumentKind::Manifest03)
                && !locks.contains(id)
            {
                missing_lock = true;
            }
            if let Some(rule) = model.nodes.get(id).and_then(|node| get(node, "rule"))
                && flag(rule, "blocking")
            {
                required_pairs.extend(strings(rule, "verification").map(|method| (id, method)));
            }
        }
        let integration_plan = string(package, "integration_plan");
        if blank_text(integration_plan)
            || model
                .bundle
                .snapshot()
                .is_none_or(|s| s.revision != string(package, "base_revision"))
        {
            unresolved("Integration plan or compatible contract revision missing.".into());
        }
        if work.is_none() || get(package, "read_resources").is_none() || missing_lock {
            unresolved(
                "Workspace, read ownership or locked boundary contracts are undeclared.".into(),
            );
        }
        if strings(package, "scope")
            .any(|id| matches!(model.kind(id), Some("rule" | "scenario" | "community")))
        {
            unresolved("Package scope is not an implementation target.".into());
        }
    }
    integration_findings(model, plan, &required_pairs, &mut unknown);
    if uncertain(model) {
        unknown.push(diagnostic(
            INDEPENDENCE,
            CheckResult::Unknown,
            "Model context has unresolved validation checks.",
        ));
    }
    ownership_conflicts(&access, &ordered, &mut errors, &mut unknown);
    let mut checks = Vec::new();
    let mut emit = |id, result, message, diagnostics| {
        let mut c = Check::new(id, "readiness", result, message);
        c.scope = overall.iter().copied().map(str::to_owned).collect();
        c.diagnostics = diagnostics;
        checks.push(c);
    };
    if errors.is_empty() && unknown.is_empty() {
        emit(
            "parallel.independence",
            CheckResult::Pass,
            "Declared resources, work order, effects, revisions and integration plans checked. Runtime isolation remains the host’s responsibility.",
            Vec::new(),
        );
    } else {
        if !errors.is_empty() {
            emit(
                "parallel.ownership",
                CheckResult::Fail,
                "Parallel write ownership conflicts.",
                errors,
            );
        }
        if !unknown.is_empty() {
            emit(
                "parallel.independence",
                CheckResult::Unknown,
                "Independence requires known declarations and compatible integration plan.",
                unknown,
            );
        }
    }
    checks
}

fn read_overlap<'a>(
    reader: &'a PackageAccess<'_>,
    writer: &'a PackageAccess<'_>,
) -> Option<(&'a str, &'a str)> {
    reader.reads.iter().find_map(|read| {
        writer
            .writes
            .iter()
            .find(|write| read.contains(write) || write.contains(read))
            .map(|write| (read.path.as_str(), write.path.as_str()))
    })
}

fn ownership_conflicts<'a>(
    access: &[PackageAccess<'a>],
    ordered: &Graph<&'a str>,
    errors: &mut Vec<Diagnostic>,
    unknown: &mut Vec<Diagnostic>,
) {
    for (index, left) in access.iter().enumerate() {
        for right in &access[index + 1..] {
            let mut overlap = BTreeSet::new();
            for a in &left.writes {
                for b in &right.writes {
                    if a.contains(b) || b.contains(a) {
                        overlap.insert((&a.path, &b.path));
                    }
                }
            }
            let same_workspace = left.workspace.is_some() && left.workspace == right.workspace;
            let reads = [
                (left, right, read_overlap(left, right)),
                (right, left, read_overlap(right, left)),
            ];
            if overlap.is_empty()
                && !same_workspace
                && reads.iter().all(|(_, _, paths)| paths.is_none())
            {
                continue;
            }
            let serialized =
                reachable(ordered, left.id, right.id) || reachable(ordered, right.id, left.id);
            if !serialized {
                for (reader, writer, paths) in reads {
                    let Some((read, write)) = paths else { continue };
                    let message = format!(
                        "{} reads {} while {} writes {}. Use serialized to order them, or explicitly allow an isolated snapshot in snapshot_reads.",
                        reader.id,
                        quoted(read),
                        writer.id,
                        quoted(write)
                    );
                    unknown.push(
                        diagnostic(INDEPENDENCE, CheckResult::Unknown, message)
                            .with_related_ids([reader.id, writer.id]),
                    );
                }
            }
            if !crate::decision::conflict(
                !overlap.is_empty(),
                same_workspace,
                left.id == right.id,
                serialized,
            ) {
                continue;
            }
            if !overlap.is_empty() {
                let paths = overlap
                    .into_iter()
                    .map(|(a, b)| format!("({}, {})", quoted(a), quoted(b)))
                    .collect::<Vec<_>>()
                    .join(", ");
                errors.push(diagnostic(
                    CONFLICT,
                    CheckResult::Fail,
                    format!("Unserialized write overlap: [{paths}]."),
                ));
            }
            if same_workspace {
                errors.push(diagnostic(
                    CONFLICT,
                    CheckResult::Fail,
                    "Concurrent writers declare the same workspace.",
                ));
            }
        }
    }
}

fn integration_findings(
    model: &Model<'_>,
    plan: &Value,
    required_pairs: &BTreeSet<(&str, &str)>,
    unknown: &mut Vec<Diagnostic>,
) {
    let mut unresolved =
        |message: String| unknown.push(diagnostic(INDEPENDENCE, CheckResult::Unknown, message));
    let integration = get(plan, "integration").unwrap_or(&Value::Null);
    let current = active_checks(model);
    let mut invalid = BTreeSet::new();
    let mut covered = BTreeSet::new();
    for id in strings(integration, "checks") {
        if let Some(check) = current.get(id) {
            covered.extend(strings(check, "scope").map(|target| (target, string(check, "method"))));
        } else {
            invalid.insert(id);
        }
    }
    if !invalid.is_empty() {
        unresolved(format!(
            "Integration references unknown, invalid, historical or retired checks: {}.",
            list(invalid)
        ));
    }
    if get(integration, "owner")
        .and_then(text)
        .is_none_or(blank_text)
        || !required_pairs.is_subset(&covered)
    {
        unresolved(
            "Integration owner/checks do not cover every required blocking rule/method pair."
                .into(),
        );
    }
}

fn active_checks<'a>(model: &Model<'a>) -> BTreeMap<&'a str, &'a Value> {
    select_active_checks(
        model,
        model.bundle.records().map(|r| (r.id, r.value)).collect(),
    )
}

pub(super) fn owns_files<'a>(
    declaration: &Value,
    mut files: impl Iterator<Item = &'a str>,
) -> bool {
    let declared: Vec<_> = strings(declaration, "write_resources")
        .filter_map(Resource::parse)
        .collect();
    files.all(|file| {
        Resource::parse(file)
            .is_some_and(|file| !file.directory && declared.iter().any(|area| area.contains(&file)))
    })
}

pub(super) fn select_active_checks<'a>(
    model: &Model<'a>,
    records: BTreeMap<&'a str, &'a Value>,
) -> BTreeMap<&'a str, &'a Value> {
    let Some(snapshot) = model.bundle.snapshot() else {
        return BTreeMap::new();
    };
    let invalid = model.invalid_records(&records, Some(&snapshot.revision));
    let mut current: BTreeMap<_, _> = records
        .into_iter()
        .filter(|(id, r)| {
            !invalid.contains(id)
                && string(r, "kind") == "check"
                && get(r, "spec_revision").and_then(text) == Some(snapshot.revision.as_str())
        })
        .collect();
    let retired: BTreeSet<_> = current
        .values()
        .filter_map(|r| {
            let previous = get(r, "supersedes").and_then(text)?;
            let old = current.get(previous)?;
            (string(r, "method") == string(old, "method")
                && strings(old, "scope").all(|target| strings(r, "scope").any(|s| s == target)))
            .then_some(previous)
        })
        .collect();
    current.retain(|id, _| !retired.contains(id));
    current
}
