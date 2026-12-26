//! Check cross-field invariants without fetching anything outside a projection.
use super::*;
use crate::{
    bundle::{repository::relative, valid_hash},
    valid_id,
};
use std::collections::BTreeSet;

pub(super) fn revision(value: &str) -> bool {
    value.strip_prefix("sha256:").is_some_and(valid_hash)
}

// The manifest, a single node and a slice know different subsets of
// endpoint kinds. Apply the same model constraints to each available end.
pub(super) fn link(relation: &str, from: Option<&str>, to: Option<&str>) -> bool {
    crate::model::impact::is_core_dependency(relation)
        && crate::model::endpoints(relation).is_some_and(|(sources, targets)| {
            from.is_none_or(|k| sources.contains(&k)) && to.is_none_or(|k| targets.contains(&k))
        })
}

pub(super) fn members(graphs: &BTreeMap<String, Member>, clean: bool) -> io::Result<()> {
    let mut versions = BTreeMap::new();
    let mut models = BTreeSet::new();
    for (alias, m) in graphs {
        relative(&m.model)?;
        let git = matches!(m.revision.len(), 40 | 64)
            && m.revision
                .bytes()
                .all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f'));
        if !valid_id(alias)
            || !valid_id(&m.repository)
            || !valid_id(&m.project)
            || !(git || m.revision == "worktree")
            || versions
                .insert(&m.repository, &m.revision)
                .is_some_and(|v| v != &m.revision)
            || !models.insert((&m.repository, &m.model))
            || !revision(&m.spec_revision)
            || !revision(&m.records_revision)
            || !valid_hash(&m.catalog)
            || (clean && !m.missing_files.is_empty())
        {
            return Err(invalid(format!("Inconsistent workspace member {alias}.")));
        }
    }
    Ok(())
}

pub(super) fn products(
    items: &BTreeMap<String, Product>,
    exists: impl Fn(&str) -> bool,
) -> io::Result<()> {
    for (id, p) in items {
        let mut roots = BTreeSet::new();
        if !valid_id(id)
            || p.title.trim().is_empty()
            || p.roots.is_empty()
            || p.roots
                .iter()
                .any(|r| key(r).is_err() || !roots.insert(r) || !exists(r))
        {
            return Err(invalid(format!("Invalid product {id}.")));
        }
    }
    Ok(())
}

impl Index {
    pub(super) fn validate(&self) -> io::Result<()> {
        let clean = self.gaps.is_empty();
        let known = |alias: &str| valid_id(alias) && (!clean || self.graphs.contains_key(alias));
        let mut seen = BTreeSet::new();
        if self.format != INDEX
            || !valid_id(&self.workspace)
            || !valid_hash(&self.manifest_revision)
            || (clean && self.graphs.is_empty())
            || self.connections.iter().any(|c| {
                c.count == 0 || !known(&c.from) || !known(&c.to) || !seen.insert((&c.from, &c.to))
            })
        {
            return Err(invalid("Invalid workspace index or graph connections."));
        }
        members(&self.graphs, clean)?;
        products(&self.products, |r| {
            key(r).is_ok_and(|(alias, _)| known(alias))
        })
    }
}

impl Locator {
    pub(super) fn validate(&self, clean: bool) -> io::Result<()> {
        relative(&self.path)?;
        if self.symbol.trim().is_empty()
            || !self.sha256.as_deref().map_or(!clean, valid_hash)
            || self
                .execute_bits
                .is_some_and(|bits| bits & !0o111 != 0 || self.sha256.is_none())
        {
            return Err(invalid("Invalid workspace binding."));
        }
        Ok(())
    }
}

impl Node {
    pub(super) fn validate(&self, clean: bool) -> io::Result<()> {
        key(&self.id)?;
        if let Some(b) = &self.binding {
            b.validate(clean)?;
        }
        if self.kind.is_empty()
            || self.declaration["kind"] != self.kind
            || (clean && self.declaration["contract"]["dependencies_complete"] == false)
            || self
                .evidence
                .as_ref()
                .is_some_and(|a| self.kind != "action" || !a.consistent())
        {
            return Err(invalid(format!(
                "Inconsistent node or assessment for {}.",
                self.id
            )));
        }
        let mut seen = BTreeSet::new();
        for e in &self.edges {
            if (e.from != self.id && e.to != self.id) || !seen.insert(&e.id) {
                return Err(invalid("Duplicate or unrelated edge on node."));
            }
            e.validate(
                clean,
                (e.from == self.id).then_some(&self.kind),
                (e.to == self.id).then_some(&self.kind),
            )?;
        }
        Ok(())
    }
}

impl Assessment {
    fn consistent(&self) -> bool {
        revision(&self.code_revision)
            && valid_hash(&self.context_revision)
            && match self.result.as_str() {
                "UNKNOWN" | "FAIL" => true,
                "PASS" => {
                    !self.checks.is_empty()
                        && self.checks.iter().all(|c| {
                            let a = &c["assessment"];
                            c["check"].as_str().is_some_and(valid_id)
                                && c["revision"].as_str().is_some_and(revision)
                                && a["result"] == "PASS"
                                && a["code_revision"] == self.code_revision
                                && a["evidence_refs"]
                                    .as_array()
                                    .is_some_and(|refs| !refs.is_empty())
                        })
                }
                _ => false,
            }
    }
}

impl Edge {
    // A bounded slice may name an unseen graph at the frontier. The root
    // index, in contrast, must account for both endpoints of a clean link.
    pub(super) fn check_members(
        &self,
        graphs: &BTreeMap<String, Member>,
        allow_unseen: bool,
    ) -> io::Result<()> {
        for (id, pin) in [
            (&self.from, &self.from_revision),
            (&self.to, &self.to_revision),
        ] {
            match graphs.get(key(id)?.0) {
                None if !allow_unseen => return Err(invalid(format!("Missing graph for {id}."))),
                Some(m) if pin.as_ref().is_some_and(|p| p != &m.spec_revision) => {
                    return Err(invalid(format!("Conflicting pin for {id}.")));
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub(super) fn validate(
        &self,
        clean: bool,
        from: Option<&str>,
        to: Option<&str>,
    ) -> io::Result<()> {
        let a = key(&self.from)?.0;
        let b = key(&self.to)?.0;
        if let Some(id) = self.id.strip_prefix("workspace/") {
            if !valid_id(id)
                || (clean && (self.role != "dependency" || !link(&self.relation, from, to)))
            {
                return Err(invalid(format!("Inconsistent workspace link {id}.")));
            }
        } else if a != b || self.id.split_once("::").is_none_or(|(graph, _)| graph != a) {
            return Err(invalid("Invalid local edge identity."));
        }
        let review = matches!(
            self.relation.as_str(),
            "constrains" | "exercises" | "verifies" | "checks" | "reports" | "binds"
        );
        if self.id.is_empty()
            || self.source.trim().is_empty()
            || self.relation.is_empty()
            || !matches!(self.role.as_str(), "review" | "dependency" | "context")
            || review != (self.role == "review")
            || !matches!(self.basis.as_str(), "declared" | "observed" | "inferred")
            || (clean
                && (self.issue.is_some()
                    || self.basis != "declared"
                    || self
                        .from_revision
                        .as_deref()
                        .is_some_and(|pin| !revision(pin))
                    || self
                        .to_revision
                        .as_deref()
                        .is_some_and(|pin| !revision(pin))))
        {
            return Err(invalid(format!("Inconsistent workspace edge {}.", self.id)));
        }
        Ok(())
    }
}
