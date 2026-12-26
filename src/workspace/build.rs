use super::*;
use crate::bundle::repository::{PinnedCommit, relative};
use crate::{
    bundle::{self, DocumentKind},
    context::ContextGraph,
    host, impact, input,
    input::read_ordered_json,
    pdd,
    projection::load_projection_bundle,
    sha256,
    validation::to_json,
};
use serde_json::json;
use std::collections::BTreeSet;
use std::{fs, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Trust {
    context: String,
    files: Vec<String>,
}

impl Manifest {
    fn validate(&self) -> io::Result<()> {
        if self.format != FORMAT || !crate::valid_id(&self.id) || self.graphs.is_empty() {
            return Err(invalid(
                "Expected gdd-workspace/0.1 with a workspace ID and member graphs.",
            ));
        }
        let mut sources = BTreeSet::new();
        for (alias, repo) in &self.repositories {
            if !crate::valid_id(alias)
                || repo.path.trim().is_empty()
                || repo.revision.trim().is_empty()
            {
                return Err(invalid(format!("Invalid repository {alias}.")));
            }
        }
        for (id, m) in &self.graphs {
            relative(&m.model)?;
            if !crate::valid_id(id)
                || !self.repositories.contains_key(&m.repository)
                || !sources.insert((&m.repository, &m.model))
            {
                return Err(invalid(format!("Invalid or repeated member {id}.")));
            }
            for (target, b) in &m.bindings {
                relative(&b.path)?;
                if !crate::valid_id(target) || b.symbol.trim().is_empty() {
                    return Err(invalid("Invalid code binding."));
                }
            }
        }
        let mut ids = BTreeSet::new();
        for e in &self.links {
            key(&e.from)?;
            key(&e.to)?;
            if !crate::valid_id(&e.id)
                || !ids.insert(&e.id)
                || e.source.trim().is_empty()
                || !matches!(e.basis.as_str(), "declared" | "observed" | "inferred")
                || !validate::link(&e.relation, None, None)
            {
                return Err(invalid(format!(
                    "Invalid or repeated workspace link {}.",
                    e.id
                )));
            }
        }
        validate::products(&self.products, |_| true)
    }
}

fn assess(
    bundle: &bundle::Bundle,
    local: &str,
    context: &input::Value,
    revision: &str,
    context_hash: &str,
) -> io::Result<Assessment> {
    let plan = pdd::plan(bundle, &[local.to_owned()], Some(context))?;
    let checks = plan
        .obligations
        .iter()
        .map(|o| {
            json!({
                "rule":o.rule,"method":o.method,"check":o.plan_id,"revision":o.check_revision,
                "assessment":o.assessment
            })
        })
        .collect();
    Ok(Assessment {
        result: plan.evidence_gate.to_string(),
        code_revision: revision.to_owned(),
        context_revision: context_hash.into(),
        checks,
    })
}

fn attach(nodes: &mut BTreeMap<String, Node>, edge: Edge) {
    if let Some(from) = nodes.get_mut(&edge.from) {
        from.edges.push(edge.clone());
    }
    if edge.to != edge.from
        && let Some(to) = nodes.get_mut(&edge.to)
    {
        to.edges.push(edge);
    }
}

fn local_edges(
    alias: &str,
    bundle: &bundle::Bundle,
    nodes: &mut BTreeMap<String, Node>,
) -> io::Result<()> {
    let q = |id: &str| format!("{alias}::{id}");
    let present: BTreeSet<_> = nodes.keys().cloned().collect();
    let mut add = |id: String, from: &str, to: &str, relation: &str, role: &str, source: String| {
        attach(
            nodes,
            Edge {
                id: q(&id),
                from: q(from),
                to: q(to),
                relation: relation.into(),
                role: role.into(),
                basis: "declared".into(),
                source,
                from_revision: None,
                to_revision: None,
                issue: None,
            },
        );
    };
    let context = ContextGraph::new(bundle);
    let mut dependencies = BTreeSet::new();
    for (provider, consumers) in impact::dependencies(bundle, &context) {
        for step in consumers {
            if let Some(edge) = step.edge {
                dependencies.insert(edge);
            } else {
                let relation = step.derivation;
                add(
                    format!("semantic/{relation}/{}/{provider}", step.to),
                    step.to,
                    provider,
                    relation,
                    "dependency",
                    "GDD semantic reference".into(),
                );
            }
        }
    }
    for edge in bundle.edges() {
        let v = to_json(edge.value)?;
        let relation = v["relation"].as_str().unwrap();
        let role = if dependencies.contains(edge.id) {
            "dependency"
        } else if matches!(relation, "constrains" | "exercises" | "verifies") {
            "review"
        } else {
            "context"
        };
        add(
            edge.id.to_owned(),
            v["from"].as_str().unwrap(),
            v["to"].as_str().unwrap(),
            relation,
            role,
            format!("{}#{}", edge.location.file, edge.location.pointer),
        );
    }
    let actions: Vec<_> = bundle
        .nodes()
        .filter(|n| crate::model::string(n.value, "kind") == "action")
        .map(|n| n.id)
        .collect();
    for record in bundle.nodes() {
        let v = to_json(record.value)?;
        if v["rule"]["scope"] == "global" {
            for id in &actions {
                add(
                    format!("global/{}/{id}", record.id),
                    record.id,
                    id,
                    "constrains",
                    "review",
                    "GDD global rule".into(),
                );
            }
        }
    }
    for record in bundle.records().filter(|r| present.contains(&q(r.id))) {
        let v = to_json(record.value)?;
        let (relation, field) = match v["kind"].as_str() {
            Some("check") => ("checks", "scope"),
            Some("evidence") => ("reports", "scope"),
            Some("binding") => ("binds", "targets"),
            _ => continue,
        };
        for target in v[field]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if present.contains(&q(target)) {
                add(
                    format!("record/{}/{target}", record.id),
                    record.id,
                    target,
                    relation,
                    "review",
                    format!("{}#{}", record.location.file, record.location.pointer),
                );
            }
        }
    }
    Ok(())
}

struct Capture {
    member: Member,
    nodes: BTreeMap<String, Node>,
    gaps: Vec<String>,
    restricted: BTreeMap<String, &'static str>,
}

// A host receipt can apply only to the exact files the host selected.
// Retain those hashes for bindings so a second read cannot change their basis.
fn host_snapshot(
    root: &Path,
    trust: &Trust,
    worktree: bool,
) -> io::Result<(input::Value, host::CodeSnapshot, String)> {
    if trust.files.is_empty() {
        return Err(invalid("A trusted assessment needs code files."));
    }
    let bytes = fs::read(&trust.context)?;
    let mut context = input::parse(&bytes).map_err(invalid)?;
    let code = host::snapshot_code(
        root,
        &trust.files.iter().map(String::as_str).collect::<Vec<_>>(),
    )?;
    let input::Value::Object(fields) = &mut context else {
        return Err(invalid("Expected a host context."));
    };
    if let Some(input::Value::Object(selection)) = fields.get_mut("verification_inventory") {
        // A sparse Git projection cannot show absence of new files in a tree.
        if !worktree {
            return Err(invalid(
                "A live verification inventory requires a complete worktree.",
            ));
        }
        let fresh = std::path::absolute(root)?;
        let path = fresh
            .to_str()
            .ok_or_else(|| invalid("Use a UTF-8 verification root."))?;
        selection.insert("root".into(), input::Value::String(path.to_owned()));
    }
    fields.insert(
        "code_revision".into(),
        input::Value::String(code.revision.clone()),
    );
    Ok((context, code, sha256(&bytes)))
}

fn owner(node: &Node) -> Option<&str> {
    if node.kind == "component" {
        return Some(&node.id);
    }
    node.edges
        .iter()
        .find(|e| e.from == node.id && e.relation == "owned_by")
        .map(|e| e.to.as_str())
}

// Keep boundary facts before flushing non-endpoint nodes to disk.
fn restricted_actions(nodes: &BTreeMap<String, Node>) -> BTreeMap<String, &'static str> {
    nodes
        .values()
        .filter(|n| n.kind == "action")
        .filter_map(|action| {
            let interfaces = owner(action)
                .and_then(|id| nodes.get(id))
                .and_then(|n| n.declaration["interfaces"].as_array());
            let (_, local) = action.id.split_once("::")?;
            let issue = match interfaces {
                Some(actions) if actions.iter().any(|id| id == local) => return None,
                Some(_) => "private",
                None => "without a resolved public interface",
            };
            Some((action.id.clone(), issue))
        })
        .collect()
}

fn capture(
    alias: &str,
    graph: &Graph,
    root: &Path,
    revision: &str,
    trust: Option<&Trust>,
) -> io::Result<Capture> {
    let path = root.join(&graph.model);
    // Validate the repository boundary before the model reader adopts its own root.
    crate::bundle::open_regular(root, Path::new(&graph.model))?;
    let bundle = if trust.is_some() {
        let b = bundle::load_for_readiness(&path, &[]);
        crate::projection::validate_projection_bundle(&b)?;
        b
    } else {
        load_projection_bundle(&path)?
    };
    let spec = bundle.snapshot().unwrap();
    let project = to_json(&bundle.manifest().unwrap().value)?;
    let docs: BTreeMap<_, _> = bundle
        .documents()
        .iter()
        .filter(|d| d.kind == DocumentKind::Records)
        .map(|d| (&d.asset.path, &d.asset.sha256))
        .collect();
    let omitted = impact::omitted_records(&bundle);
    let mut member = Member {
        repository: graph.repository.clone(),
        revision: revision.into(),
        model: graph.model.clone(),
        project: project["project"]["id"].as_str().unwrap().into(),
        title: project["project"]["title"].as_str().unwrap().into(),
        spec_revision: spec.revision.clone(),
        records_revision: crate::canonical_digest(&json!(docs)),
        catalog: String::new(),
        nodes: 0,
        omitted_records: omitted
            .iter()
            .map(|(id, reason)| (id.clone(), reason.to_string()))
            .collect(),
        unspecified_dependencies: vec![],
        missing_files: vec![],
    };
    let mut gaps = vec![];
    let trusted = trust.and_then(|t| match host_snapshot(root, t, revision == "worktree") {
        Ok(snapshot) => Some(snapshot),
        Err(e) => {
            gaps.push(format!("Host assessment unavailable for {alias}. {e}"));
            None
        }
    });
    let names: BTreeSet<_> = graph.bindings.values().map(|b| b.path.as_str()).collect();
    let mut files = BTreeMap::new();
    let mut execute_bits = BTreeMap::new();
    for path in names {
        if let Some((_, snapshot, _)) = &trusted {
            if let Some(hash) = snapshot.files.get(path) {
                files.insert(path.to_owned(), hash.clone());
                if let Some(bits) = snapshot.execute_bits.get(path) {
                    execute_bits.insert(path.to_owned(), *bits);
                }
                continue;
            }
            gaps.push(format!(
                "Binding {alias} / {path} is outside the checked code snapshot."
            ));
        }
        match host::snapshot_code(root, &[path]) {
            Ok(code) => {
                files.extend(code.files);
                execute_bits.extend(code.execute_bits);
            }
            Err(_) => member.missing_files.push(path.to_owned()),
        }
    }
    let mut nodes = BTreeMap::new();
    for record in bundle
        .nodes()
        .chain(bundle.records().filter(|r| !omitted.contains_key(r.id)))
    {
        let id = format!("{alias}::{}", record.id);
        let declaration = to_json(record.value)?;
        let kind = declaration["kind"]
            .as_str()
            .ok_or_else(|| invalid("Invalid record kind."))?
            .to_owned();
        if kind == "action" && declaration["contract"]["dependencies_complete"].is_null() {
            member.unspecified_dependencies.push(record.id.to_string());
        }
        let binding = graph.bindings.get(record.id).map(|b| Locator {
            path: b.path.clone(),
            symbol: b.symbol.clone(),
            sha256: files.get(&b.path).cloned(),
            execute_bits: (cfg!(unix) && files.contains_key(&b.path))
                .then(|| execute_bits.get(&b.path).copied().unwrap_or(0)),
        });
        let evidence = match &trusted {
            Some((ctx, code, hash)) if kind == "action" && gaps.is_empty() => {
                Some(assess(&bundle, record.id, ctx, &code.revision, hash)?)
            }
            _ => None,
        };
        let sources = ["source_refs", "design_refs"]
            .iter()
            .flat_map(|key| declaration[key].as_array().into_iter().flatten())
            .filter_map(|reference| reference["source"].as_str())
            .filter_map(|id| {
                project["sources"]
                    .get(id)
                    .map(|item| (id.to_owned(), item.clone()))
            })
            .collect();
        let node = Node {
            id: id.clone(),
            kind,
            file: record.location.file.clone(),
            pointer: record.location.pointer.clone(),
            declaration,
            sources,
            binding,
            evidence,
            edges: vec![],
        };
        if nodes.insert(id, node).is_some() {
            return Err(invalid("Duplicate model/record identity."));
        }
    }
    for id in graph.bindings.keys() {
        if !nodes.contains_key(&format!("{alias}::{id}")) {
            return Err(invalid(format!("Binding has no current target {id}.")));
        }
    }
    local_edges(alias, &bundle, &mut nodes)?;
    let restricted = if project["format"] == "gdd/0.3" {
        restricted_actions(&nodes)
    } else {
        BTreeMap::new()
    };
    Ok(Capture {
        member,
        nodes,
        gaps,
        restricted,
    })
}

fn publish_node(dir: &Path, catalog: &mut storage::Catalog, mut node: Node) -> io::Result<()> {
    node.edges.sort();
    node.edges.dedup();
    let (_, local) = key(&node.id)?;
    catalog.insert(
        local.into(),
        Entry {
            object: storage::write(dir, &node, false)?,
            kind: node.kind,
            binding: node.binding,
        },
    );
    Ok(())
}

// The GDD manifest is the only file allowed to declare additional model inputs.
// Both passes read the same commit, even if a branch moves while publishing.
fn assets(root: &Path, model: &str, advisory: bool, paths: &mut BTreeSet<String>) {
    let Some(value) = fs::read(root.join(model))
        .ok()
        .and_then(|b| input::parse(&b).ok())
        .and_then(|v| to_json(&v).ok())
    else {
        return;
    };
    let mut add = |name: &Value| {
        if let Some(name) = name.as_str() {
            let path = Path::new(model).parent().unwrap().join(name);
            if let Some(relative_path) = crate::bundle::portable_path(&path)
                && relative(&relative_path).is_ok()
            {
                paths.insert(relative_path);
            }
        }
    };
    for field in ["includes", "record_files"] {
        for item in value[field].as_array().into_iter().flatten() {
            add(item);
        }
    }
    for (field, key) in [("extensions", "path"), ("sources", "uri")] {
        for item in value[field]
            .as_object()
            .into_iter()
            .flat_map(|m| m.values())
        {
            if field == "extensions" || item["normative"] == true || advisory {
                add(&item[key]);
            }
        }
    }
}

/// Publish to a new directory. A missing repository is a named coverage gap.
/// Invalid declarations never replace an existing index.
pub fn build(manifest: &Path, output: &Path, trust: Option<&Path>) -> io::Result<Reader> {
    let raw = fs::read(manifest)?;
    let config: Manifest = serde_json::from_value(read_ordered_json(&raw)?)?;
    config.validate()?;
    let mut trusts: BTreeMap<String, Trust> = if let Some(path) = trust {
        let mut map: BTreeMap<String, Trust> =
            serde_json::from_value(read_ordered_json(&fs::read(path)?)?)?;
        for (alias, info) in &mut map {
            if !config.graphs.contains_key(alias) {
                return Err(invalid(format!("Unknown trusted member {alias}.")));
            }
            for name in &info.files {
                relative(name)?;
            }
            info.context = path
                .parent()
                .unwrap()
                .join(&info.context)
                .to_string_lossy()
                .into();
        }
        map
    } else {
        BTreeMap::new()
    };
    if output.try_exists()? {
        return Err(invalid("Workspace output must be a new directory."));
    }
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let stage = tempfile::Builder::new()
        .prefix(".gdd-workspace-")
        .tempdir_in(parent)?;
    let dir = stage.path();
    fs::create_dir(dir.join("objects"))?;
    let mut index = Index {
        format: INDEX.into(),
        workspace: config.id,
        manifest_revision: sha256(&raw),
        graphs: BTreeMap::new(),
        products: config.products,
        connections: vec![],
        gaps: vec![],
    };
    let endpoints: BTreeSet<_> = config.links.iter().flat_map(|e| [&e.from, &e.to]).collect();
    let mut pending = BTreeMap::new();
    let mut restricted = BTreeMap::new();
    let mut catalogs = BTreeMap::new();
    // Only boundary nodes need to survive until all member pins are known.
    for (repo_id, repo) in config.repositories {
        let root = manifest.parent().unwrap().join(&repo.path);
        let members: Vec<_> = config
            .graphs
            .iter()
            .filter(|(_, g)| g.repository == repo_id)
            .collect();
        if members.is_empty() {
            continue;
        }
        let git = if repo.revision == "worktree" {
            None
        } else {
            let mut paths = members
                .iter()
                .map(|(_, g)| g.model.clone())
                .collect::<BTreeSet<_>>();
            let snapshot = PinnedCommit::open(&root, &repo.revision).and_then(|pin| {
                // The second selection includes every manifest, so report any
                // absent files there while retaining unaffected members.
                let manifests = pin.select(&paths)?.available;
                for (alias, g) in &members {
                    assets(
                        manifests.root(),
                        &g.model,
                        trusts.contains_key(*alias),
                        &mut paths,
                    );
                    paths.extend(g.bindings.values().map(|b| b.path.clone()));
                    if let Some(t) = trusts.get(*alias) {
                        paths.extend(t.files.iter().cloned());
                    }
                }
                let selected = pin.select(&paths)?;
                for path in selected.missing {
                    index.gaps.push(format!(
                        "Missing Git file {repo_id} / {path} at {}.",
                        pin.commit
                    ));
                }
                Ok((pin.commit, selected.available))
            });
            match snapshot {
                Ok(c) => Some(c),
                Err(e) => {
                    index.gaps.push(format!(
                        "Repository {repo_id} at {} unavailable. {e}",
                        repo.revision
                    ));
                    continue;
                }
            }
        };
        let (revision, root) = git
            .as_ref()
            .map(|(sha, tree)| (sha.as_str(), tree.root()))
            .unwrap_or(("worktree", root.as_path()));
        for (alias, g) in members {
            let trust = trusts.remove(alias);
            let capture = match capture(alias, g, root, revision, trust.as_ref()) {
                Ok(c) => c,
                Err(e) => {
                    index.gaps.push(format!("Member {alias} unavailable. {e}"));
                    continue;
                }
            };
            let Capture { member, nodes, .. } = capture;
            restricted.extend(
                capture
                    .restricted
                    .into_iter()
                    .filter(|(id, _)| endpoints.contains(id)),
            );
            index.gaps.extend(capture.gaps);
            for path in &member.missing_files {
                index
                    .gaps
                    .push(format!("Missing code resource {alias} / {path}."));
            }
            let mut catalog = BTreeMap::new();
            for (id, node) in nodes {
                if node.declaration["contract"]["dependencies_complete"] == false {
                    index
                        .gaps
                        .push(format!("Incomplete dependency declaration for {id}."));
                }
                if endpoints.contains(&id) {
                    pending.insert(id, node);
                } else {
                    publish_node(dir, &mut catalog, node)?;
                }
            }
            catalogs.insert(alias.clone(), catalog);
            index.graphs.insert(alias.clone(), member);
        }
    }
    let mut counts = BTreeMap::new();
    for e in config.links {
        let (a, _) = key(&e.from)?;
        let (b, _) = key(&e.to)?;
        let mut issues = vec![];
        for (endpoint, alias, pin) in [(&e.from, a, &e.from_revision), (&e.to, b, &e.to_revision)] {
            if !pending.contains_key(endpoint) {
                issues.push(format!("Unresolved endpoint {endpoint}"));
            } else if let Some(pin) = pin
                && &index.graphs[alias].spec_revision != pin
            {
                issues.push(format!("Stale pin for {endpoint}, expected {pin}"));
            }
        }
        let mut role = "dependency";
        if let (Some(from), Some(to)) = (pending.get(&e.from), pending.get(&e.to)) {
            if !validate::link(&e.relation, Some(&from.kind), Some(&to.kind)) {
                issues.push(format!(
                    "Incompatible endpoints for {} ({} to {})",
                    e.relation, from.kind, to.kind
                ));
                role = "context";
            } else if e.relation == "calls"
                && (owner(from).is_none() || owner(from) != owner(to))
                && let Some(reason) = restricted.get(&e.to)
            {
                issues.push(format!("Call target {} is {reason}", e.to));
            }
        }
        if e.basis != "declared" {
            issues.push(format!("{} link awaits review", e.basis));
        }
        let issue = (!issues.is_empty()).then(|| issues.join(". "));
        if let Some(problem) = &issue {
            index.gaps.push(format!("{}: {problem}", e.id));
        }
        *counts.entry((a.to_owned(), b.to_owned())).or_insert(0) += 1;
        attach(
            &mut pending,
            Edge {
                id: format!("workspace/{}", e.id),
                from: e.from,
                to: e.to,
                relation: e.relation,
                role: role.into(),
                source: e.source,
                basis: e.basis,
                from_revision: e.from_revision,
                to_revision: e.to_revision,
                issue,
            },
        );
    }
    index.connections = counts
        .into_iter()
        .map(|((from, to), count)| Connection { from, to, count })
        .collect();
    for (id, node) in pending {
        publish_node(dir, catalogs.get_mut(key(&id)?.0).unwrap(), node)?;
    }
    for (alias, catalog) in &catalogs {
        let m = index.graphs.get_mut(alias).unwrap();
        m.nodes = catalog.len();
        m.catalog = storage::write(dir, catalog, false)?;
    }
    for (id, product) in &index.products {
        for root in &product.roots {
            let (alias, local) = key(root)?;
            if !catalogs.get(alias).is_some_and(|c| c.contains_key(local)) {
                index
                    .gaps
                    .push(format!("Product {id} has unresolved root {root}."));
            }
        }
    }
    index.validate()?;
    storage::write(dir, &index, true)?;
    crate::rename_exclusive(dir, output)?;
    let _ = stage.keep();
    Reader::open(
        output
            .to_str()
            .ok_or_else(|| invalid("Expected UTF-8 output path."))?,
        None,
    )
}
