//! Capture model files and admit optional reports for the same project and revision.
use std::collections::BTreeSet;
use std::path::Path;

use gdd::bundle;
use gdd::input::Value;
use gdd::knowledge::KnowledgeIndex;
use gdd::work_overview::WorkReport;

use super::Graph;

impl Graph {
    /// Detached views use only their captured data and an explicitly supplied report.
    pub fn load_knowledge(&mut self, model: &Path, report: Option<&Path>) -> Result<(), String> {
        let wiki: KnowledgeIndex = if let Some(path) = report {
            let file = std::fs::File::open(path)
                .map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
            serde_json::from_reader(std::io::BufReader::new(file))
                .map_err(|e| format!("Cannot read {}: {e}", path.display()))?
        } else if self.input.artifact().is_none()
            && self
                .sources
                .values()
                .any(|s| s.declaration["role"] == "knowledge")
        {
            gdd::knowledge::knowledge_index(model).map_err(|e| e.to_string())?
        } else {
            return Ok(());
        };
        let overview = self.input.overview();
        if wiki.format != gdd::knowledge::FORMAT {
            return Err(format!(
                "Unsupported knowledge report format {}.",
                wiki.format
            ));
        }
        if Some(wiki.project_id.as_str()) != overview.project["id"].as_str() {
            return Err("Knowledge report belongs to another project.".into());
        }
        let revision = overview.snapshot.and_then(|s| s["revision"].as_str());
        if revision.is_none() || wiki.spec_revision.as_deref() != revision {
            return Err(
                "Knowledge report and graph must have the same resolved model revision.".into(),
            );
        }
        let mut pages = BTreeSet::new();
        for page in &wiki.pages {
            if !self
                .sources
                .get(&page.id)
                .is_some_and(|s| s.declaration["role"] == "knowledge")
                || !pages.insert(&page.id)
            {
                return Err(format!(
                    "Unknown or duplicate knowledge source {}.",
                    page.id
                ));
            }
        }
        for link in &wiki.links {
            if !pages.contains(&link.source) {
                return Err(format!(
                    "Knowledge link refers to missing page {}.",
                    link.source
                ));
            }
        }
        self.wiki = Some(wiki);
        Ok(())
    }

    pub fn load_work_report(&mut self, path: &Path) -> Result<(), String> {
        let file = std::fs::File::open(path)
            .map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
        let report: WorkReport = serde_json::from_reader(std::io::BufReader::new(file))
            .map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
        self.check_work_report(&report)?;
        self.work = Some(report);
        Ok(())
    }

    pub fn check_work_report(&self, report: &WorkReport) -> Result<(), String> {
        let work = &report.overview;
        let model = self.input.overview();
        if work.format != gdd::work_overview::FORMAT {
            return Err(format!("Unsupported work report format {}.", work.format));
        }
        if Some(work.project_id.as_str()) != model.project["id"].as_str() {
            return Err("Work report belongs to a different project.".into());
        }
        let revision = model.snapshot.and_then(|s| s["revision"].as_str());
        if revision.is_none() || work.spec_revision.as_deref() != revision {
            return Err("Work report and graph must have the same resolved model revision.".into());
        }
        let nodes: BTreeSet<_> = self.nodes.iter().map(|n| n.id.as_str()).collect();
        if work.plan_current
            && let Some(id) = work
                .packages
                .iter()
                .flat_map(|p| p.nodes.iter().chain(&p.scope))
                .find(|id| !nodes.contains(id.as_str()))
        {
            return Err(format!("Work report refers to an unknown model node {id}."));
        }
        if let Some(g) = report.progress.as_ref().and_then(|p| p.graph.as_ref())
            && (!work.plan_current
                || g.total != g.targets.len()
                || g.targets.keys().any(|id| !nodes.contains(id.as_str()))
                || g.verified > g.integrated
                || g.integrated > g.planned
                || g.planned > g.total)
        {
            return Err("The progress overlay does not match the planned graph.".into());
        }
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let result = if path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("gddview"))
        {
            gdd::view::read_view_bytes(path)
                .map_err(|e| e.to_string())
                .and_then(|bytes| Self::from_artifact(&bytes))
        } else {
            let bundle = bundle::load_model_only(path);
            if let Some(doc) = bundle.root_document()
                && matches!(&doc.value, Value::Object(fields) if matches!(fields.get("format"), Some(Value::String(s)) if s == gdd::view::FORMAT))
            {
                Self::from_artifact(&doc.asset.bytes)
            } else {
                Self::from_bundle(bundle)
            }
        };
        result.map_err(|error| format!("Cannot open {}: {error}", path.display()))
    }

    pub(super) fn from_artifact(bytes: &[u8]) -> Result<Self, String> {
        Self::project_artifact(gdd::view::read_view(bytes).map_err(|e| e.to_string())?)
    }
}
