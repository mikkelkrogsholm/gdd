//! Project a captured bundle or a checked view into one graph for drawing and inspection.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use gdd::bundle::{Bundle, Location};
use gdd::input::Value;
use gdd::perspectives::PerspectiveBundle;
use serde_json::Value as Json;

use super::{
    ActionVerification, CapturedModel, Edge, FilterChoices, Graph, HumanConcept, Node,
    NodeInspection, Perspectives, RecordDetails, Source, ViewInput,
};

impl ViewInput {
    /// Resolve the selected action from this capture. Saved views carry project policy
    /// but no record ledger. Work assessments belong to the separately refreshed report.
    pub fn verification(
        &self,
        action: &str,
        work: Option<&gdd::work_overview::WorkReport>,
    ) -> ActionVerification {
        let plan = match self {
            Self::Model(model) => work.and_then(|w| w.action_plan(action)).or_else(|| {
                model
                    .bundle
                    .as_ref()
                    .map(|bundle| gdd::pdd::plan(bundle, &[action.to_owned()], None))
            }),
            Self::Saved(_) => None,
        };
        let level = match &plan {
            Some(Ok(plan)) => plan
                .actions
                .iter()
                .find(|a| a.id == action)
                .and_then(|a| a.verification_level),
            Some(Err(_)) => None,
            None => self
                .overview()
                .project
                .get("verification_profile")
                .and_then(|profile| {
                    let manifest =
                        serde_json::json!({"project": {"verification_profile": profile}});
                    gdd::verification::level(&Value::from(&manifest), action)
                }),
        };
        ActionVerification { level, plan }
    }
}

impl Graph {
    pub(super) fn from_bundle(bundle: Bundle) -> Result<Self, String> {
        let bundle = Arc::new(bundle);
        if !bundle.diagnostics().is_empty() {
            return Err(bundle
                .diagnostics()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n"));
        }
        let manifest = bundle
            .manifest()
            .ok_or_else(|| "Expected a GDD 0.2 or 0.3 model manifest.".to_owned())?;
        let document = object(&manifest.value, "model")?;
        let project = field(document, "project")?;
        text(object(project, "project")?, "title")?;
        let location = |origin: &Location| Location {
            file: bundle.declared_fragment_path(&origin.file).to_owned(),
            pointer: origin.pointer.clone(),
        };
        let mut sources = BTreeMap::new();
        if let Some(Value::Object(entries)) = document.get("sources") {
            for (id, value) in entries {
                sources.insert(
                    id.clone(),
                    Source {
                        location: location(bundle.location(id).expect("indexed source")),
                        declaration: gdd::validation::to_json(value).map_err(|e| e.to_string())?,
                    },
                );
            }
        }
        let nodes = bundle
            .nodes()
            .map(|record| {
                project_node(record.id, record.value, location(record.location))
                    .map_err(|error| record_error(record.location, &error))
            })
            .collect::<Result<_, _>>()?;
        let capture = PerspectiveBundle::admit(bundle.as_ref()).map_err(|e| e.to_string());
        let view = capture
            .and_then(|capture| gdd::view::view_data(&capture, &[]).map_err(|e| e.to_string()));
        let boundaries = view
            .as_ref()
            .ok()
            .and_then(|data| data.get("boundaries"))
            .cloned();
        let input = ViewInput::Model(Box::new(CapturedModel {
            bundle: Some(Arc::clone(&bundle)),
            project: gdd::validation::to_json(project).map_err(|e| e.to_string())?,
            questions: document
                .get("questions")
                .map(gdd::validation::to_json)
                .transpose()
                .map_err(|e| e.to_string())?,
            snapshot: bundle
                .snapshot()
                .map(serde_json::to_value)
                .transpose()
                .map_err(|e| e.to_string())?,
            boundaries,
        }));
        Self::project(
            input,
            sources,
            nodes,
            None,
            view.as_ref().map_err(Clone::clone),
            |indices| {
                bundle
                    .edges()
                    .map(|record| {
                        project_edge(record.id, record.value, indices, location(record.location))
                            .map_err(|error| record_error(record.location, &error))
                    })
                    .collect()
            },
        )
    }

    pub(super) fn project_artifact(data: Json) -> Result<Self, String> {
        let data = Arc::new(data);
        let model = &data["model"];
        // The artifact reader has checked every location against the merged registries.
        let location = |id: &str| {
            let origin = &data["locations"][id];
            Location {
                file: origin[0].as_str().unwrap().to_owned(),
                pointer: origin[1].as_str().unwrap().to_owned(),
            }
        };
        let sources = model["sources"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(id, value)| {
                (
                    id.clone(),
                    Source {
                        location: location(id),
                        declaration: value.clone(),
                    },
                )
            })
            .collect();
        let nodes = model["nodes"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(id, node)| project_node(id, &Value::from(node), location(id)))
            .collect::<Result<_, _>>()?;
        let shown = data["manifest"]["shown_nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().unwrap())
            .collect();
        Self::project(
            ViewInput::Saved(Arc::clone(&data)),
            sources,
            nodes,
            Some(&shown),
            Ok(&data),
            |indices| {
                model["edges"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|edge| {
                        let id = edge["id"].as_str().unwrap();
                        project_edge(id, &Value::from(edge), indices, location(id))
                    })
                    .collect()
            },
        )
    }

    pub(crate) fn project(
        input: ViewInput,
        sources: BTreeMap<String, Source>,
        mut nodes: Vec<Node>,
        shown: Option<&BTreeSet<&str>>,
        projection: Result<&Json, String>,
        project_edges: impl FnOnce(&BTreeMap<&str, usize>) -> Result<Vec<Edge>, String>,
    ) -> Result<Self, String> {
        let shown_nodes = if let Some(shown) = shown {
            nodes.sort_by_key(|node| !shown.contains(node.id.as_str()));
            shown.len()
        } else {
            nodes.len()
        };
        let indices = nodes
            .iter()
            .enumerate()
            .map(|(index, node)| (node.id.as_str(), index))
            .collect();
        let mut edges = project_edges(&indices)?;
        let omitted = |edge: &Edge| edge.from >= shown_nodes || edge.to >= shown_nodes;
        let shown_edges = if shown_nodes < nodes.len() {
            edges.sort_by_key(omitted);
            edges.partition_point(|edge| !omitted(edge))
        } else {
            edges.len()
        };
        let gaps = projection
            .as_ref()
            .map(|data| gdd::gaps::from_view(data))
            .map_err(Clone::clone);
        let perspectives =
            projection.and_then(|data| Perspectives::new(&data["perspectives"], &indices, &edges));
        if let Ok(report) = &gaps {
            let mut counts = BTreeMap::new();
            for finding in report
                .findings
                .iter()
                .filter(|f| f.omission_reason.is_none())
            {
                *counts.entry(finding.target.as_str()).or_insert(0) += 1;
            }
            for node in &mut nodes {
                node.open_gaps = counts.get(node.id.as_str()).copied().unwrap_or(0);
            }
        }
        Ok(Self {
            work: None,
            wiki: None,
            actions: nodes
                .iter()
                .enumerate()
                .filter(|(_, node)| node.kind == "action")
                .map(|(i, node)| (node.id.clone(), i))
                .collect(),
            choices: FilterChoices::new(&nodes, &edges),
            perspectives,
            gaps,
            input,
            sources,
            nodes,
            edges,
            shown_nodes,
            shown_edges,
        })
    }
}

impl RecordDetails {
    fn new(record: &Object, location: Location) -> Result<Self, String> {
        let mut references = Vec::new();
        for (field, label) in [
            ("source_refs", "Source references"),
            ("design_refs", "Design references"),
        ] {
            if let Some(value) = record.get(field) {
                references.push((
                    label,
                    gdd::validation::to_json(value).map_err(|e| e.to_string())?,
                ));
            }
        }
        Ok(Self {
            location,
            references,
        })
    }
}

fn search_text(value: &Value) -> Result<String, String> {
    gdd::validation::to_json(value)
        .and_then(|record| serde_json::to_string_pretty(&record))
        .map(|text| text.to_lowercase())
        .map_err(|error| error.to_string())
}

fn project_node(id: &str, value: &Value, location: Location) -> Result<Node, String> {
    let node = object(value, id)?;
    let kind = text(node, "kind")?;
    let description = text(node, "description")?;
    if id.is_empty() || kind.is_empty() || description.is_empty() {
        return Err(format!(
            "node {id:?} must have an ID, kind, and description"
        ));
    }
    let (label, has_label) = match node.get("label") {
        None => (id, false),
        Some(Value::String(label)) if label.is_empty() => (id, false),
        Some(Value::String(label)) => (label.as_str(), true),
        Some(_) => return Err(format!("label for node {id:?} must be a string")),
    };
    let detail = |key| match node.get("data") {
        Some(Value::Object(data)) => text(data, key).ok().map(str::to_owned),
        _ => None,
    };
    let human = match kind {
        "gdd.product.journey_step" => Some(HumanConcept::Step {
            action: detail("user_action"),
            response: detail("system_response"),
        }),
        "gdd.product.actor" => Some(HumanConcept::Actor {
            goal: detail("goal"),
        }),
        _ => None,
    };
    let inspection = match kind {
        "component" => NodeInspection::Component {
            boundary: node
                .get("boundary")
                .map(gdd::validation::to_json)
                .transpose()
                .map_err(|e| e.to_string())?,
            interfaces: match node.get("interfaces") {
                Some(Value::Array(ids)) => ids
                    .iter()
                    .map(|id| match id {
                        Value::String(id) => Some(id.clone()),
                        _ => None,
                    })
                    .collect(),
                _ => None,
            },
        },
        "action" => NodeInspection::Action {
            contract: node
                .get("contract")
                .map(|value| {
                    gdd::validation::to_json(value)
                        .and_then(|contract| serde_json::to_string_pretty(&contract))
                })
                .transpose()
                .map_err(|e| e.to_string())?,
        },
        _ => NodeInspection::Other,
    };
    Ok(Node {
        open_gaps: 0,
        inspection,
        details: RecordDetails::new(node, location)?,
        search_text: format!("{}\n{}", id.to_lowercase(), search_text(value)?),
        human,
        id: id.to_owned(),
        label: label.to_owned(),
        has_label,
        kind: kind.to_owned(),
        description: description.to_owned(),
    })
}

fn project_edge(
    id: &str,
    value: &Value,
    indices: &BTreeMap<&str, usize>,
    location: Location,
) -> Result<Edge, String> {
    let edge = object(value, "edge")?;
    let relation = text(edge, "relation")?;
    if id.is_empty() || relation.is_empty() {
        return Err(format!("edge {id:?} must have an ID and relation"));
    }
    let resolve = |field| {
        let end = text(edge, field)?;
        indices
            .get(end)
            .copied()
            .ok_or_else(|| format!("edge {id:?} refers to unknown node {end:?}"))
    };
    Ok(Edge {
        details: RecordDetails::new(edge, location)?,
        search_text: search_text(value)?,
        from: resolve("from")?,
        to: resolve("to")?,
        id: id.to_owned(),
        relation: relation.to_owned(),
    })
}

fn record_error(location: &Location, error: &str) -> String {
    format!("{}{}: {error}", location.file, location.pointer)
}

type Object = BTreeMap<String, Value>;

fn object<'a>(value: &'a Value, name: &str) -> Result<&'a Object, String> {
    match value {
        Value::Object(entries) => Ok(entries),
        _ => Err(format!("{name:?} must be an object")),
    }
}

fn field<'a>(object: &'a Object, name: &str) -> Result<&'a Value, String> {
    object
        .get(name)
        .ok_or_else(|| format!("missing field {name:?}"))
}

fn text<'a>(object: &'a Object, name: &str) -> Result<&'a str, String> {
    match field(object, name)? {
        Value::String(value) => Ok(value),
        _ => Err(format!("{name:?} must be a string")),
    }
}
