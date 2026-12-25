//! The captured project and canonical records shared by graph, inspector and progress views.
mod filters;
mod folding;
mod load;
mod projection;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::Arc;

use gdd::bundle::{Bundle, Location};
use gdd::knowledge::KnowledgeIndex;
use gdd::work_overview::WorkReport;
use serde_json::Value as Json;

pub use filters::{FilterChoices, Filters, Lens, Perspectives, Visible};
pub use folding::{EdgeBundle, FoldProjection};

pub struct Graph {
    pub input: ViewInput,
    pub work: Option<WorkReport>,
    pub wiki: Option<KnowledgeIndex>,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    // Shown records occupy the leading slice. The inspector can address every index.
    pub shown_nodes: usize,
    pub shown_edges: usize,
    pub choices: FilterChoices,
    pub sources: BTreeMap<String, Source>,
    pub actions: BTreeMap<String, usize>,
    pub perspectives: Result<Perspectives, String>,
    pub gaps: Result<gdd::gaps::GapReport, String>,
}

pub enum ViewInput {
    Model(Box<CapturedModel>),
    Saved(Arc<Json>),
}

pub struct CapturedModel {
    // Only a local model has the records needed to derive a scoped PDD plan.
    pub bundle: Option<Arc<Bundle>>,
    pub project: Json,
    pub questions: Option<Json>,
    pub snapshot: Option<Json>,
    pub boundaries: Option<Json>,
}

pub struct ActionVerification {
    pub level: Option<gdd::verification::Level>,
    pub plan: Option<std::io::Result<gdd::pdd::Plan>>,
}

pub struct Overview<'a> {
    pub project: &'a Json,
    pub questions: Option<&'a Json>,
    pub snapshot: Option<&'a Json>,
}

impl ViewInput {
    pub fn overview(&self) -> Overview<'_> {
        match self {
            Self::Model(model) => Overview {
                project: &model.project,
                questions: model.questions.as_ref(),
                snapshot: model.snapshot.as_ref(),
            },
            Self::Saved(data) => Overview {
                project: &data["model"]["project"],
                questions: data["model"].get("questions"),
                snapshot: data.get("snapshot"),
            },
        }
    }

    pub fn artifact(&self) -> Option<&Json> {
        match self {
            Self::Model(_) => None,
            Self::Saved(data) => Some(data),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    Node(usize),
    Edge(usize),
    Bundle(usize, usize),
    Source(usize),
    WikiPage(usize),
    WikiSection(usize),
    WikiQuestion(usize),
}

pub struct Source {
    pub location: Location,
    pub declaration: Json,
}

pub struct RecordDetails {
    pub location: Location,
    pub references: Vec<(&'static str, Json)>,
}

pub struct Node {
    pub open_gaps: usize,
    pub id: String,
    pub label: String,
    pub has_label: bool,
    pub kind: String,
    pub description: String,
    pub human: Option<HumanConcept>,
    pub inspection: NodeInspection,
    pub search_text: String,
    pub details: RecordDetails,
}

pub enum NodeInspection {
    Component {
        boundary: Option<Json>,
        interfaces: Option<Vec<String>>,
    },
    Action {
        contract: Option<String>,
    },
    Other,
}

pub enum HumanConcept {
    Step {
        action: Option<String>,
        response: Option<String>,
    },
    Actor {
        goal: Option<String>,
    },
}

pub struct Edge {
    pub id: String,
    pub from: usize,
    pub relation: String,
    pub to: usize,
    pub search_text: String,
    pub details: RecordDetails,
}

impl Graph {
    pub fn title(&self) -> &str {
        self.input.overview().project["title"]
            .as_str()
            .expect("checked project title")
    }

    pub fn boundaries(&self) -> Option<&Json> {
        match &self.input {
            ViewInput::Model(model) => model.boundaries.as_ref(),
            ViewInput::Saved(data) => data.get("boundaries"),
        }
    }

    pub fn is_workspace(&self) -> bool {
        self.input.overview().project["workspace"] == true
    }
}
