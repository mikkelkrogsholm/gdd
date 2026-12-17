use super::{git::Snapshot, invalid, relative};
use crate::{
    context, graphify::alignment::Mapping, model::string, projection::load_projection_bundle,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Policy {
    pub format: String,
    pub model: String,
    pub scope: Vec<String>,
    pub graphify: Architecture,
    pub tests: Vec<Test>,
    #[serde(default)]
    pub protect: Vec<String>,
    #[serde(default)]
    pub tasks: BTreeMap<String, Task>,
    #[serde(default)]
    pub run: Option<String>,
    #[serde(default)]
    pub code_files: Option<Vec<String>>,
    #[serde(default = "timeout")]
    pub timeout_seconds: u64,
}

fn timeout() -> u64 {
    300
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Architecture {
    pub root: String,
    pub mapping: String,
    #[serde(default)]
    pub allow_inferred: bool,
    #[serde(default)]
    pub deny_unexpected: bool,
    #[serde(default)]
    pub required: Vec<String>,
    #[serde(default)]
    pub forbidden: Vec<Edge>,
    #[serde(default)]
    pub optional: Vec<String>,
    #[serde(default)]
    pub advisory: Vec<String>,
}

#[derive(Deserialize, Serialize, Eq, PartialEq, Ord, PartialOrd, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Edge {
    pub from: String,
    pub relation: String,
    pub to: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Test {
    pub id: String,
    pub cwd: String,
    pub argv: Vec<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Task {
    pub objective: String,
    pub scope: Vec<String>,
    pub base: String,
    pub write_resources: Vec<String>,
}

/// The host approves a copy in the shared Git directory. A candidate branch
/// never supplies new commands, allowances, selectors or expected test bytes.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Installed {
    pub policy: Policy,
    pub spec_revision: String,
    pub protected: BTreeMap<String, String>,
}

impl Policy {
    pub fn review(self, snapshot: &Snapshot) -> io::Result<Installed> {
        if self.format != "gdd-guard/0.1"
            || self.tests.is_empty()
            || self.scope.is_empty()
            || !(1..=86400).contains(&self.timeout_seconds)
        {
            return Err(invalid(
                "Expected gdd-guard/0.1, a scope, behavior tests and a timeout of 1–86400 seconds.",
            ));
        }
        let root = snapshot.root();
        let directory = |name: &str| -> io::Result<()> {
            if name != "." {
                relative(name)?;
            }
            if !root.join(name).is_dir() {
                return Err(invalid(format!("Missing directory in HEAD: {name}.")));
            }
            Ok(())
        };
        let mut ids = BTreeSet::new();
        for test in &self.tests {
            if !crate::valid_id(&test.id)
                || !ids.insert(&test.id)
                || test.argv.first().is_none_or(|v| v.trim().is_empty())
                || test.argv.iter().any(|arg| arg.contains('\0'))
            {
                return Err(invalid(
                    "Every test needs a unique GDD ID and a literal command.",
                ));
            }
            directory(&test.cwd)?;
        }
        if let Some(run) = &self.run {
            relative(run)?;
        }
        if let Some(files) = &self.code_files {
            let mut selected = BTreeSet::new();
            if files.is_empty()
                || files
                    .iter()
                    .any(|name| !selected.insert(name) || !snapshot.code.files.contains_key(name))
            {
                return Err(invalid(
                    "code_files must select distinct files from the reviewed HEAD.",
                ));
            }
        }
        relative(&self.model)?;
        let model = root.join(&self.model);
        let bundle = load_projection_bundle(&model)?;
        context::context_manifest(&bundle, &self.scope)?;
        for (branch, task) in &self.tasks {
            if branch.is_empty()
                || task.objective.trim().is_empty()
                || task.scope.is_empty()
                || task.base.is_empty()
                || task.write_resources.is_empty()
            {
                return Err(invalid(
                    "Tasks need a branch, objective, scope, base and write resources.",
                ));
            }
            context::context_manifest(&bundle, &task.scope)?;
            for path in &task.write_resources {
                relative(path)?;
            }
        }
        let rules = &self.graphify;
        directory(&rules.root)?;
        let mut protected = BTreeMap::new();
        for path in self.protect.iter().chain([&rules.mapping]) {
            relative(path)?;
            let digest = snapshot
                .code
                .files
                .get(path)
                .ok_or_else(|| invalid(format!("Protected file missing from HEAD: {path}.")))?;
            protected.insert(path.clone(), digest.clone());
        }
        let mapping = Mapping::review(&model, &root.join(&rules.mapping))?;
        let targets = mapping.targets();
        let validate = |edge: &Edge| -> io::Result<()> {
            if !targets.contains(edge.from.as_str())
                || !targets.contains(edge.to.as_str())
                || !mapping.relations.values().any(|r| r == &edge.relation)
            {
                return Err(invalid(format!(
                    "Guard needs a mapping for {} {} {}.",
                    edge.from, edge.relation, edge.to
                )));
            }
            Ok(())
        };
        if rules.required.is_empty() && rules.forbidden.is_empty() {
            return Err(invalid(
                "Declare at least one required or forbidden dependency.",
            ));
        }
        let ideal = edges(&bundle);
        let mut seen = BTreeSet::new();
        for id in rules
            .required
            .iter()
            .chain(&rules.optional)
            .chain(&rules.advisory)
        {
            let rule = ideal
                .get(id)
                .ok_or_else(|| invalid(format!("Unknown ideal edge {id}.")))?;
            validate(rule)?;
            if !seen.insert(rule) || ideal.values().filter(|e| *e == rule).count() != 1 {
                return Err(invalid(format!("Ambiguous or repeated guard edge {id}.")));
            }
        }
        for rule in &rules.forbidden {
            validate(rule)?;
            if !seen.insert(rule) || ideal.values().any(|e| e == rule) {
                return Err(invalid(
                    "A forbidden dependency is repeated or already in the ideal graph.",
                ));
            }
        }
        let spec_revision = bundle.snapshot().unwrap().revision.clone();
        Ok(Installed {
            policy: self,
            spec_revision,
            protected,
        })
    }
}

pub(super) fn edges(bundle: &crate::bundle::Bundle) -> BTreeMap<String, Edge> {
    bundle
        .edges()
        .map(|edge| {
            let value = |key| string(edge.value, key).to_owned();
            (
                edge.id.to_owned(),
                Edge {
                    from: value("from"),
                    relation: value("relation"),
                    to: value("to"),
                },
            )
        })
        .collect()
}
