use super::*;
use serde_json::json;
use std::collections::BTreeSet;

#[derive(Debug, Serialize)]
pub struct Conclusion {
    pub basis: String,
    pub changed_inputs: Vec<String>,
    pub old_products: Vec<String>,
    pub new_products: Vec<String>,
    pub implementation: String,
}

#[derive(Debug, Serialize)]
pub struct Comparison {
    pub format: &'static str,
    pub workspace: String,
    pub before: String,
    pub after: String,
    pub before_graphs: BTreeMap<String, Member>,
    pub after_graphs: BTreeMap<String, Member>,
    pub conclusions: BTreeMap<String, Conclusion>,
    pub gaps: Vec<String>,
}

/// A full basis always includes every outgoing dependency and every
/// incoming review of each subject. Hash each such input once per index.
/// Adding a different consumer leaves the provider's own claim intact.
fn inputs(
    slice: &Slice,
    cache: &mut BTreeMap<String, String>,
) -> io::Result<BTreeMap<String, String>> {
    let mut inputs = BTreeMap::new();
    let mut edges: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for edge in &slice.edges {
        let subject = if edge.role == "review" {
            &edge.to
        } else {
            &edge.from
        };
        edges.entry(subject).or_default().push(edge);
    }
    for (id, hit) in &slice.nodes {
        if let Some(digest) = cache.get(id) {
            inputs.insert(id.clone(), digest.clone());
            continue;
        }
        let member = &slice.graphs[key(id)?.0];
        let value = json!([
            member.repository,
            member.project,
            member.model,
            member.spec_revision,
            member.records_revision,
            hit.node,
            edges.get(id)
        ]);
        let digest = crate::canonical_digest(&value);
        cache.insert(id.clone(), digest.clone());
        inputs.insert(id.clone(), digest);
    }
    Ok(inputs)
}

fn local_pass(slice: &Slice) -> bool {
    slice.complete
        && slice
            .nodes
            .values()
            .filter(|n| n.node.kind == "action")
            .all(|n| n.node.evidence.as_ref().is_some_and(|a| a.result == "PASS"))
        && slice.nodes.values().any(|n| n.node.kind == "action")
}

/// Compare the complete forward basis, including review obligations, on
/// both sides. A matching structural basis alone never reissues evidence.
pub fn compare(old: &mut Reader, new: &mut Reader, scope: &[String]) -> io::Result<Comparison> {
    if old.index.workspace != new.index.workspace {
        return Err(invalid("Workspace identities differ."));
    }
    let mut roots: BTreeSet<_> = scope.iter().cloned().collect();
    if roots.is_empty() {
        for reader in [&mut *old, &mut *new] {
            for alias in reader.index.graphs.keys().cloned().collect::<Vec<_>>() {
                for id in reader.ids(&alias)? {
                    if reader.node(&id)?.kind == "action" {
                        roots.insert(id);
                    }
                }
            }
        }
    }
    let mut gaps = old.index.gaps.clone();
    gaps.extend(new.index.gaps.clone());
    gaps.sort();
    gaps.dedup();
    let mut conclusions = BTreeMap::new();
    let mut before_graphs = BTreeMap::new();
    let mut after_graphs = BTreeMap::new();
    let mut before_inputs = BTreeMap::new();
    let mut after_inputs = BTreeMap::new();
    for id in roots {
        let left = old
            .contains(&id)?
            .then(|| query::basis(old, &id))
            .transpose()?;
        let right = new
            .contains(&id)?
            .then(|| query::basis(new, &id))
            .transpose()?;
        if left.is_none() && right.is_none() {
            return Err(invalid(format!("Unknown conclusion {id}.")));
        }
        if let Some(slice) = &left {
            before_graphs.extend(slice.graphs.clone());
        }
        if let Some(slice) = &right {
            after_graphs.extend(slice.graphs.clone());
        }
        let a = left
            .as_ref()
            .map(|s| inputs(s, &mut before_inputs))
            .transpose()?
            .unwrap_or_default();
        let b = right
            .as_ref()
            .map(|s| inputs(s, &mut after_inputs))
            .transpose()?
            .unwrap_or_default();
        let changed_inputs: Vec<_> = a
            .keys()
            .chain(b.keys())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter(|&key| a.get(key) != b.get(key))
            .cloned()
            .collect();
        let status = if !gaps.is_empty() || left.iter().chain(&right).any(|s| !s.complete) {
            "UNKNOWN"
        } else if left.is_none() {
            "ADDED"
        } else if right.is_none() {
            "REMOVED"
        } else if !changed_inputs.is_empty() {
            "RECHECK"
        } else {
            "UNCHANGED"
        };
        let reusable = status == "UNCHANGED"
            && left.as_ref().is_some_and(local_pass)
            && right.as_ref().is_some_and(local_pass);
        let at_root = |s: &Option<Slice>| {
            s.iter()
                .flat_map(|x| x.products.iter())
                .filter(|(_, p)| p.roots.contains(&id))
                .map(|(k, _)| k.clone())
                .collect()
        };
        let (old_products, new_products) = (at_root(&left), at_root(&right));
        conclusions.insert(
            id,
            Conclusion {
                basis: status.into(),
                changed_inputs,
                old_products,
                new_products,
                implementation: if reusable {
                    "CURRENT_LOCAL_CHECKS"
                } else {
                    "UNKNOWN"
                }
                .into(),
            },
        );
    }
    Ok(Comparison {
        format: "gdd-workspace-comparison/0.1",
        workspace: old.index.workspace.clone(),
        before: old.revision.clone(),
        after: new.revision.clone(),
        before_graphs,
        after_graphs,
        conclusions,
        gaps,
    })
}
