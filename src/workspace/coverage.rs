//! Compare independent file expectations to the same basis as workspace compare.
use super::{Reader, invalid, key, query};
use crate::bundle::{Bundle, DocumentKind, repository::relative};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Map {
    format: String,
    graph: String,
    expectations: Vec<Expectation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Expectation {
    path: String,
    actions: Vec<String>,
}

pub(crate) enum Missing {
    Unreachable { action: String, path: String },
    Unmapped(String),
}

fn unique_path<'a>(paths: &mut BTreeSet<&'a str>, path: &'a str) -> io::Result<()> {
    relative(path)?;
    if path.trim().is_empty() || !paths.insert(path) {
        return Err(invalid(format!(
            "Blank or duplicate coverage path {path:?}."
        )));
    }
    Ok(())
}

pub(crate) fn missing(
    bundle: &Bundle,
    view: &Value,
    map: &Path,
    index: &str,
    changed: &[String],
) -> io::Result<Vec<Missing>> {
    let map: Map = serde_json::from_value(crate::input::read_ordered_json(&fs::read(map)?)?)?;
    if map.format != "gdd-implementation-coverage/0.1" || map.expectations.is_empty() {
        return Err(invalid(
            "Expected a nonempty gdd-implementation-coverage/0.1 map.",
        ));
    }
    let mut reader = Reader::open(index, None)?;
    if !reader.index.gaps.is_empty() {
        return Err(invalid(format!(
            "Incomplete workspace publication. {}",
            reader.index.gaps.join(" ")
        )));
    }
    let member = reader
        .index
        .graphs
        .get(&map.graph)
        .ok_or_else(|| invalid(format!("Unknown workspace graph {:?}.", map.graph)))?;
    // The specification excludes the ledger, which can add or remove review inputs.
    // Match both revisions computed by the workspace publisher.
    let records: BTreeMap<_, _> = bundle
        .documents()
        .iter()
        .filter(|doc| doc.kind == DocumentKind::Records)
        .map(|doc| (&doc.asset.path, &doc.asset.sha256))
        .collect();
    if view["model"]["project"]["id"] != member.project
        || view["spec_revision"] != member.spec_revision
        || crate::canonical_digest(&serde_json::json!(records)) != member.records_revision
    {
        return Err(invalid(format!(
            "Workspace graph {} does not match the model and records.",
            map.graph
        )));
    }
    let repository = member.repository.clone();
    let mut expected = BTreeSet::new();
    let mut by_action = BTreeMap::<&str, BTreeSet<&str>>::new();
    for entry in &map.expectations {
        unique_path(&mut expected, &entry.path)?;
        if entry.actions.is_empty() {
            return Err(invalid(format!("No actions listed for {}.", entry.path)));
        }
        for action in &entry.actions {
            if !crate::valid_id(action) || view["model"]["nodes"][action]["kind"] != "action" {
                return Err(invalid(format!(
                    "Expected a local model action, found {action:?}."
                )));
            }
            if !by_action.entry(action).or_default().insert(&entry.path) {
                return Err(invalid(format!(
                    "Duplicate action {action} for {}.",
                    entry.path
                )));
            }
        }
    }
    let mut missing = Vec::new();
    let mut seen = BTreeSet::new();
    for path in changed {
        unique_path(&mut seen, path)?;
        if !expected.contains(path.as_str()) {
            missing.push(Missing::Unmapped(path.clone()));
        }
    }
    // A union of the roots would let one action's review discharge another's.
    for (action, mut paths) in by_action {
        let root = format!("{}::{action}", map.graph);
        let node = reader.node(&root)?;
        if node.kind != "action" || node.declaration != view["model"]["nodes"][action] {
            return Err(invalid(format!(
                "Workspace action {root} does not match the model."
            )));
        }
        let basis = query::basis(&mut reader, &root)?;
        if !basis.complete {
            return Err(invalid(format!("Incomplete comparison basis for {root}.")));
        }
        // Ownership alone is context. An explicit dependency on a component,
        // however, includes that component's binding in the comparison.
        for (id, hit) in &basis.nodes {
            if let Some(binding) = &hit.node.binding
                && binding.sha256.is_some()
                && basis.graphs[key(id)?.0].repository == repository
            {
                paths.remove(binding.path.as_str());
            }
        }
        missing.extend(paths.into_iter().map(|path| Missing::Unreachable {
            action: action.to_owned(),
            path: path.to_owned(),
        }));
    }
    Ok(missing)
}
