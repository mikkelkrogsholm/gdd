//! Assess static Python imports or Cargo package declarations against selected rules.

mod assess;
mod bindings;
mod glob;
mod inventory;
mod runtime;
pub use assess::{Decision, PackageCheckOptions, Reach, assess_declaration_ban, check_packages};
pub use runtime::PythonRuntime;

use super::{Model, get, inspection, semantics, string};
use crate::observation::{
    Capture, CaptureError, Context, Coverage, Direction, Endpoint, Evidence, Fact, PYTHON_PROFILE,
    Relation,
};
use crate::python_imports::{Edge, ImportSite};
use crate::{bundle, python_imports, report::CheckResult, validation};
use inventory::Inventory;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::{io, path::Path};

/// Inputs for one code observation. `runtime` describes the selected CPython target.
#[derive(Debug)]
pub struct CodeCheckOptions<'a> {
    pub root: &'a Path,
    pub implementation: &'a str,
    pub profile: &'a str,
    pub records: Option<&'a Path>,
    pub scope: &'a [String],
    pub exclude: &'a [String],
    pub runtime: &'a PythonRuntime,
}

fn diagnostic(code: &str, message: &str, file: Option<&str>, ids: &[&str]) -> Value {
    let mut seen = BTreeSet::new();
    let ids: Vec<_> = ids.iter().filter(|id| seen.insert(**id)).collect();
    json!({"code":code,"severity":"warning","message":message,"location":{"file":file,"pointer":"","line":null,"column":null},"related_ids":ids})
}

fn unknown(mut report: Value, code: &str, message: &str) -> Value {
    report["checks"] = json!([{"check_id":"code.inputs","dimension":"integration","result":"UNKNOWN","scope":report["scope"],"reason":message,
                             "diagnostics":[diagnostic(code,message,None,&[])]}]);
    report
}

fn out_edges<'a>(edges: &'a [Edge<'a>]) -> BTreeMap<&'a str, Vec<&'a Edge<'a>>> {
    let mut adjacency = BTreeMap::<_, Vec<_>>::new();
    for e in edges {
        adjacency.entry(e.from).or_default().push(e);
    }
    for values in adjacency.values_mut() {
        values.sort_by_key(|e| (e.to, e.source_file, e.line, e.module));
    }
    adjacency
}

fn shortest_path<'a>(
    edges: &BTreeMap<&str, Vec<&'a Edge<'a>>>,
    source: &str,
    target: &str,
    transitive: bool,
) -> Vec<&'a Edge<'a>> {
    let mut queue = VecDeque::from([source]);
    let mut visited = BTreeSet::from([source]);
    let mut previous = BTreeMap::new();
    while let Some(current) = queue.pop_front() {
        for &edge in edges.get(current).into_iter().flatten() {
            let next = edge.to;
            if next == target {
                let mut path = vec![edge];
                let mut cursor = current;
                while cursor != source {
                    let prev: &Edge<'_> = previous[cursor];
                    path.push(prev);
                    cursor = prev.from;
                }
                path.reverse();
                return path;
            }
            if transitive && visited.insert(next) {
                previous.insert(next, edge);
                queue.push_back(next);
            }
        }
    }
    Vec::new()
}

/// Capture a model and selected source tree, then assess every requested rule.
/// A second inventory detects changes during this observation.
pub fn check_code(path: &Path, options: CodeCheckOptions<'_>) -> io::Result<Value> {
    observe(path, options, || Ok(()))
}

/// Exercise concurrent source changes deterministically in the conformance suite.
#[cfg(feature = "conformance")]
#[doc(hidden)]
pub fn check_code_with_capture_hook(
    path: &Path,
    options: CodeCheckOptions<'_>,
    after_imports: impl FnOnce() -> io::Result<()>,
) -> io::Result<Value> {
    observe(path, options, after_imports)
}

fn observe(
    path: &Path,
    options: CodeCheckOptions<'_>,
    after_imports: impl FnOnce() -> io::Result<()>,
) -> io::Result<Value> {
    let CodeCheckOptions {
        root,
        implementation,
        profile,
        records,
        scope,
        exclude,
        runtime,
    } = options;
    let bad = |s| io::Error::new(io::ErrorKind::InvalidInput, s);
    if !crate::valid_id(implementation) {
        return Err(bad("Select an explicit implementation ID."));
    }
    if scope.iter().any(|s| !crate::valid_id(s)) {
        return Err(bad("Scope must contain rule IDs."));
    }
    if profile.is_empty() {
        return Err(bad("Select an explicit observer profile."));
    }
    let mut exclusions = exclude.to_vec();
    for p in &exclusions {
        glob::validate(p)?;
    }
    exclusions.sort();
    exclusions.dedup();
    let requested: BTreeSet<_> = scope.iter().map(String::as_str).collect();
    let mut report = json!({"format":"gdd-code-observation/0.1","tool":{"name":"gdd","version":env!("CARGO_PKG_VERSION")},
        "runtime":{"python":runtime.version,"implementation":"CPython"},"profile":profile,"implementation":implementation,"spec_revision":null,"code_revision":null,
        "scope":requested,"source_root":std::path::absolute(root)?.display().to_string(),"exclude":exclusions,"ignored_directories":inventory::IGNORED,
        "omitted":[],"files":{},"bindings":{},"imports":[],"edges":[],"constraints":[],"checks":[],"result":"UNKNOWN","advisory":[runtime.provenance()],
        "notice":"Static source dependencies under an explicit local import-root assumption; no project code is executed. This observation grants no authority or trusted implementation evidence."});
    if profile != PYTHON_PROFILE {
        return Ok(unknown(
            report,
            "CODE_PROFILE_UNSUPPORTED",
            &format!("Unsupported code observer profile: {profile}"),
        ));
    }
    let mut captured = bundle::load_for_inspection(path);
    let inspected = inspection::inspect(&captured);
    let Some(manifest) = inspected.root.filter(|m| m.kind.is_manifest()) else {
        return Ok(unknown(
            report,
            "CODE_MODEL_UNRESOLVED",
            "A supported model is required.",
        ));
    };
    let revision = inspected.revision;
    report["spec_revision"] = json!(revision);
    if revision.is_none()
        || inspected
            .checks
            .iter()
            .any(|c| c.result != CheckResult::Pass)
        || super::projection_checks(&captured, manifest)
            .iter()
            .any(|c| c.result != CheckResult::Pass)
    {
        return Ok(unknown(
            report,
            "CODE_MODEL_UNRESOLVED",
            "The model and its declared assets must resolve and validate before code observation.",
        ));
    }
    if let Some(records) = records
        && let Err(message) = admit_records(&mut captured, records)
    {
        return Ok(unknown(report, "CODE_INPUT_UNAVAILABLE", &message));
    }
    let root = match bundle::resolve_local(root) {
        Ok(path) if path.is_dir() => path,
        Ok(_) => {
            return Ok(unknown(
                report,
                "CODE_INPUT_UNAVAILABLE",
                "Select an existing Python source root directory.",
            ));
        }
        Err(e) => return Ok(unknown(report, "CODE_INPUT_UNAVAILABLE", &e.message)),
    };
    report["source_root"] = crate::receipt_path(&root)?.into();
    let manifest = captured.manifest().expect("admitted manifest");
    let model = semantics(&captured, manifest, &[]);
    let mut constraints = Vec::new();
    let mut rules = BTreeSet::new();
    for (&id, &node) in &model.nodes {
        if string(node, "kind") != "rule" {
            continue;
        }
        if let Some(rule) = get(node, "rule").and_then(|r| get(r, "constraint")) {
            if !requested.is_empty() && !requested.contains(id) {
                continue;
            }
            rules.insert(id);
            let mut c = validation::to_json(rule)?;
            c["rule"] = id.into();
            constraints.push(c);
        }
    }
    if !requested.is_subset(&rules) {
        return Ok(unknown(
            report,
            "CODE_SCOPE_UNRESOLVED",
            "Scope must select existing rules with explicit architecture constraints.",
        ));
    }
    report["scope"] = json!(rules);
    report["constraints"] = json!(constraints);
    if constraints.is_empty() {
        return Ok(unknown(
            report,
            "CODE_CONSTRAINT_MISSING",
            "No explicit architecture constraint was selected; no vacuous PASS.",
        ));
    }
    assess_sources(
        report,
        &model,
        &options,
        &root,
        &exclusions,
        &constraints,
        after_imports,
    )
}

fn admit_records(captured: &mut bundle::Bundle, path: &Path) -> Result<(), String> {
    const INVALID: &str = "Additional records must be a supported, schema-valid records document.";
    let before = captured.diagnostics().len();
    bundle::add_record_input(captured, path).map_err(|d| d.message.to_string())?;
    if let Some(issue) = captured.diagnostics()[before..].first() {
        let reason = match issue.code {
            "RECORD_INVALID" if issue.message.contains("another project") => {
                "Additional records belong to a different project."
            }
            "ID_COLLISION" if issue.message.contains("loaded twice") => {
                "Additional records duplicate existing record IDs."
            }
            _ => INVALID,
        };
        return Err(reason.into());
    }
    if inspection::inspect(captured)
        .checks
        .iter()
        .any(|c| c.result != CheckResult::Pass)
    {
        return Err(INVALID.into());
    }
    Ok(())
}

fn capture_imports(
    context: Context,
    observed: &python_imports::Report<'_>,
    diagnostics: &[Value],
) -> Result<Capture, CaptureError> {
    let endpoints = context
        .inventory
        .iter()
        .map(|input| Endpoint {
            id: input.resource.clone(),
            resource: input.resource.clone(),
            pointer: None,
        })
        .collect();
    let revision = context.revision();
    let facts = observed
        .sites()
        .map(|site| Fact {
            from: site.source_file.into(),
            to: site.target_file.into(),
            relation: Relation::Imports,
            direction: Direction::SourceToTarget,
            direction_basis: Some("Python import statement".into()),
            graphify: None,
            evidence: Evidence {
                context_revision: revision.clone(),
                resource: site.source_file.into(),
                pointer: None,
                line: Some(site.line),
                column: Some(site.column),
            },
        })
        .collect();
    let limits: BTreeSet<_> = diagnostics
        .iter()
        .map(|issue| issue["code"].as_str().unwrap().to_owned())
        .collect();
    let coverage = Coverage {
        complete: limits.is_empty(),
        limits: limits.into_iter().collect(),
    };
    Capture::new(context, endpoints, facts, coverage)
}

fn assess_sources(
    mut report: Value,
    model: &Model<'_>,
    options: &CodeCheckOptions<'_>,
    root: &Path,
    exclusions: &[String],
    constraints: &[Value],
    after_imports: impl FnOnce() -> io::Result<()>,
) -> io::Result<Value> {
    let implementation = options.implementation;
    let runtime = options.runtime;
    let inventory = inventory::scan(root, exclusions);
    let context = inventory.context(report["source_root"].as_str().unwrap(), options, exclusions);
    let hashes: BTreeMap<_, _> = context
        .inventory
        .iter()
        .map(|input| (input.resource.clone(), input.sha256.clone()))
        .collect();
    report["omitted"] = json!(inventory.omitted);
    report["files"] = json!(hashes);
    if !hashes.is_empty() {
        report["code_revision"] = crate::canonical_digest(&report["files"]).into();
    }
    let bindings = bindings::select(
        model,
        implementation,
        report["spec_revision"].as_str().unwrap(),
        &inventory,
        &hashes,
    )?;
    report["bindings"] = json!(bindings.selected);
    let mut advisory = report["advisory"].take();
    let advisory_entries = advisory.as_array_mut().unwrap();
    advisory_entries.extend(bindings.advisory);
    let mut diagnostics = inventory.diagnostics.clone();
    diagnostics.extend(bindings.diagnostics);
    if hashes.is_empty() {
        diagnostics.push(diagnostic(
            "CODE_SOURCE_UNAVAILABLE",
            "No Python source bytes were available.",
            None,
            &[],
        ));
    }
    let mapped: BTreeSet<_> = bindings.components.values().map(String::as_str).collect();
    for c in constraints {
        for endpoint in ["from", "to"].map(|key| c[key].as_str().unwrap()) {
            if !mapped.contains(endpoint) {
                diagnostics.push(diagnostic(
                    "CODE_BINDING_SOURCE_MISSING",
                    "Constraint endpoint has no unambiguous Python binding.",
                    None,
                    &[c["rule"].as_str().unwrap(), endpoint],
                ));
            }
        }
    }
    let mut observed = python_imports::observe(
        &inventory.sources,
        &bindings.components,
        &runtime.names,
        runtime.grammar,
    );
    diagnostics.append(&mut observed.diagnostics);
    mark_omitted_imports(
        &mut observed.imports,
        &inventory.omitted,
        runtime,
        &mut diagnostics,
    );
    report["imports"] = Value::Array(std::mem::take(&mut observed.imports));
    let capture = capture_imports(context, &observed, &diagnostics);
    after_imports()?;
    let current = inventory::scan(root, exclusions);
    let mut drift = inventory != current;
    let mut coverage = None;
    let edges = match &capture {
        Ok(capture) => {
            let current =
                current.context(report["source_root"].as_str().unwrap(), options, exclusions);
            drift |= capture.validate_against(&current).is_err();
            // Report the original observation even on drift. Only a current
            // capture supplies coverage or witnesses to the rule assessment.
            if !drift {
                coverage = Some(&capture.coverage);
            }
            let sites = capture.facts.iter().map(|fact| ImportSite {
                source_file: &fact.from,
                target_file: &fact.to,
                line: fact.evidence.line.unwrap(),
                column: fact.evidence.column.unwrap(),
            });
            observed.edges(sites, &bindings.components)
        }
        Err(error) => {
            diagnostics.push(diagnostic(
                "CODE_SOURCE_UNAVAILABLE",
                &error.to_string(),
                None,
                &[],
            ));
            Vec::new()
        }
    };
    if drift {
        diagnostics.push(diagnostic(
            "CODE_SOURCE_CHANGED",
            "Source inventory/bytes became unresolved or changed during observation.",
            None,
            &[],
        ));
    }
    for name in inventory
        .sources
        .keys()
        .filter(|p| !bindings.components.contains_key(*p))
    {
        advisory_entries.push(json!({"code":"CODE_UNCLAIMED_SOURCE","file":name,"message":"No unambiguous component binding claims this Python source."}));
    }
    undeclared_imports(model.bundle, constraints, &edges, advisory_entries);
    let (checks, overall) = assess_rules(constraints, &edges, &diagnostics, coverage);
    report["edges"] = json!(edges);
    report["checks"] = json!(checks);
    report["advisory"] = advisory;
    report["result"] = overall.into();
    Ok(report)
}

fn mark_omitted_imports(
    imports: &mut [Value],
    omitted: &[String],
    runtime: &PythonRuntime,
    diagnostics: &mut Vec<Value>,
) {
    let omitted_roots: BTreeSet<_> = omitted
        .iter()
        .filter_map(|p| p.split('/').next())
        .map(|p| p.strip_suffix(".py").unwrap_or(p))
        .collect();
    for row in imports {
        let module = row["module"].as_str().unwrap();
        let root = module.split('.').next().unwrap();
        if row["external"] == true
            && omitted_roots.contains(root)
            && !runtime.names.contains(module)
            && !runtime.names.contains(root)
        {
            row["external"] = false.into();
            let mut d = diagnostic(
                "CODE_IMPORT_UNRESOLVED",
                "Import intersects omitted local source; external resolution is not established.",
                row["source_file"].as_str(),
                &[],
            );
            d["location"]["line"] = row["line"].clone();
            d["location"]["column"] = row["column"].clone();
            diagnostics.push(d);
        }
    }
}

fn undeclared_imports(
    bundle: &bundle::Bundle,
    constraints: &[Value],
    edges: &[Edge<'_>],
    advisory: &mut Vec<Value>,
) {
    let mut declared: BTreeSet<_> = bundle
        .model_edges()
        .filter(|e| string(e.value, "relation") == "imports")
        .map(|e| (string(e.value, "from"), string(e.value, "to")))
        .collect();
    declared.extend(
        constraints
            .iter()
            .map(|c| (c["from"].as_str().unwrap(), c["to"].as_str().unwrap())),
    );
    for edge in edges {
        let from = edge.from;
        let to = edge.to;
        if from != to && !declared.contains(&(from, to)) {
            advisory.push(json!({"code":"CODE_UNDECLARED_IMPORT","from":from,"to":to,"file":edge.source_file,"line":edge.line,"message":"Observed import is not declared; missing imports edges are not a prohibition."}));
        }
    }
}

fn assess_rules(
    constraints: &[Value],
    edges: &[Edge<'_>],
    diagnostics: &[Value],
    coverage: Option<&Coverage>,
) -> (Vec<Value>, &'static str) {
    let adjacency = out_edges(edges);
    let mut overall = "PASS";
    let mut checks = Vec::new();
    for (number, c) in constraints.iter().enumerate() {
        let rule = c["rule"].as_str().unwrap();
        let from = c["from"].as_str().unwrap();
        let to = c["to"].as_str().unwrap();
        let reach = c["reach"].as_str().unwrap();
        let supported = c["relation"] == "imports"
            && c["policy"] == "forbid"
            && matches!(reach, "direct" | "transitive");
        let path = if supported && coverage.is_some() {
            shortest_path(&adjacency, from, to, reach == "transitive")
        } else {
            vec![]
        };
        let mut ds = diagnostics.to_vec();
        if !supported {
            ds.push(diagnostic(
                "CODE_CONSTRAINT_UNSUPPORTED",
                "Constraint has no supported Python import meaning.",
                None,
                &[rule],
            ));
        }
        if let Some(edge) = path.first() {
            let chain = std::iter::once(from)
                .chain(path.iter().map(|e| e.to))
                .collect::<Vec<_>>()
                .join(" -> ");
            let mut d = diagnostic(
                "ARCHITECTURE_VIOLATION",
                &format!("{rule} forbids this {reach} import path: {chain}"),
                Some(edge.source_file),
                &[rule, from, to],
            );
            d["severity"] = "error".into();
            d["location"]["line"] = edge.line.into();
            d["location"]["column"] = edge.column.into();
            ds.push(d);
        }
        let verdict = if !path.is_empty() {
            "FAIL"
        } else if supported && coverage.is_some_and(|coverage| coverage.complete) {
            "PASS"
        } else {
            "UNKNOWN"
        };
        if overall == "PASS" || verdict == "FAIL" {
            overall = verdict;
        }
        checks.push(json!({"check_id":format!("code.rule.{number}"),"dimension":"integration","result":verdict,"reason":"Observed static Python imports against an explicit forbid constraint.","scope":[rule],"diagnostics":ds,"path":path}));
    }
    (checks, overall)
}
