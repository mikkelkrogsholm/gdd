//! Derive the visible records from canonical membership, saved scope and UI filters.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value as Json;

use super::{Edge, Graph, Node};

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub enum Lens {
    #[default]
    All,
    Journey,
    Components,
    Data,
}

impl Lens {
    pub const PRODUCT: [Self; 3] = [Self::Journey, Self::Components, Self::Data];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All graph",
            Self::Journey => "User journey",
            Self::Components => "Components",
            Self::Data => "Data model",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Journey => "journey",
            Self::Components => "components",
            Self::Data => "data",
        }
    }
}

// Inspector links use full model membership. Visibility also applies the saved scope.
pub struct Perspectives {
    views: BTreeMap<Lens, Membership>,
    pub gaps: Vec<(usize, String)>,
    pub has_product_extension: bool,
}

struct Membership {
    nodes: Vec<bool>,
    edges: Vec<bool>,
}

impl Perspectives {
    // The shared reader checks the envelope schema before these ID lists are used.
    pub(super) fn new(
        data: &Json,
        node_indices: &BTreeMap<&str, usize>,
        edges: &[Edge],
    ) -> Result<Self, String> {
        let edge_indices = edges
            .iter()
            .enumerate()
            .map(|(i, edge)| (edge.id.as_str(), i))
            .collect();
        let membership = |group: &Json, indices: &BTreeMap<&str, usize>| {
            let mut mask = vec![false; indices.len()];
            for id in group.as_array().unwrap() {
                let id = id.as_str().unwrap();
                let &index = indices
                    .get(id)
                    .ok_or_else(|| format!("Unknown perspective record {id}."))?;
                mask[index] = true;
            }
            Ok::<_, String>(mask)
        };
        let mut views = BTreeMap::new();
        for lens in Lens::PRODUCT {
            let shown = &data["views"][lens.key()]["shown"];
            views.insert(
                lens,
                Membership {
                    nodes: membership(&shown["node_ids"], node_indices)?,
                    edges: membership(&shown["edge_ids"], &edge_indices)?,
                },
            );
        }
        let mut gaps = Vec::new();
        for gap in data["gaps"].as_array().unwrap() {
            let id = gap["node_id"].as_str().unwrap();
            let index = node_indices
                .get(id)
                .ok_or_else(|| format!("Unknown advisory gap node {id}."))?;
            gaps.push((*index, gap["message"].as_str().unwrap().to_owned()));
        }
        Ok(Self {
            views,
            gaps,
            has_product_extension: !data["product_extension"].is_null(),
        })
    }

    pub fn includes(&self, lens: Lens, index: usize) -> bool {
        self.views.get(&lens).is_none_or(|view| view.nodes[index])
    }
}

pub struct Filters {
    pub show_scenarios: bool,
    pub lens: Lens,
    pub search: String,
    pub kind: String,
    pub relation: String,
    pub community: String,
}

// Clearing filters includes every record in the saved scope.
impl Default for Filters {
    fn default() -> Self {
        Self {
            show_scenarios: true,
            lens: Lens::All,
            search: String::new(),
            kind: String::new(),
            relation: String::new(),
            community: String::new(),
        }
    }
}

impl Filters {
    pub fn narrowed(&self) -> bool {
        !self.search.trim().is_empty()
            || !self.kind.is_empty()
            || !self.relation.is_empty()
            || !self.community.is_empty()
    }
}

#[derive(Default)]
pub struct FilterChoices {
    pub scenario_count: usize,
    pub kinds: BTreeSet<String>,
    pub relations: BTreeSet<String>,
    pub communities: BTreeMap<String, usize>,
    // Each node's distinct direct communities in canonical ID order.
    pub memberships: Vec<Vec<usize>>,
}

impl FilterChoices {
    pub(super) fn new(nodes: &[Node], edges: &[Edge]) -> Self {
        let mut choices = Self {
            memberships: vec![Vec::new(); nodes.len()],
            ..Default::default()
        };
        for (i, node) in nodes.iter().enumerate() {
            choices.kinds.insert(node.kind.clone());
            if node.kind == "scenario" {
                choices.scenario_count += 1;
            }
            if node.kind == "community" {
                choices.communities.insert(node.id.clone(), i);
            }
        }
        for edge in edges {
            choices.relations.insert(edge.relation.clone());
            if edge.relation == "member_of" && nodes[edge.to].kind == "community" {
                choices.memberships[edge.from].push(edge.to);
            }
        }
        for memberships in &mut choices.memberships {
            // The released viewer sorts canonical IDs by UTF-16 code unit.
            memberships.sort_unstable_by(|&a, &b| {
                nodes[a].id.encode_utf16().cmp(nodes[b].id.encode_utf16())
            });
            memberships.dedup();
        }
        choices
    }
}

#[derive(Default)]
pub struct Visible {
    pub communities: Vec<VisibleCommunity>,
    pub nodes: Vec<usize>,
    pub edges: Vec<usize>,
}

pub struct VisibleCommunity {
    pub node: usize,
    // Stable across filters and folding, even when other areas disappear.
    pub number: usize,
    pub heading: String,
    pub members: Vec<usize>,
}

impl Graph {
    pub fn initial_filters(&self) -> Filters {
        let show_scenarios =
            self.is_workspace()
                || self.input.artifact().is_some_and(|data| {
                    data["scope"].as_array().unwrap().iter().any(|id| {
                        data["model"]["nodes"][id.as_str().unwrap()]["kind"] == "scenario"
                    })
                });
        Filters {
            show_scenarios,
            ..Default::default()
        }
    }

    pub fn visible(&self, filters: &Filters) -> Visible {
        let view = if filters.lens == Lens::All {
            None
        } else if let Ok(projection) = &self.perspectives {
            projection.views.get(&filters.lens)
        } else {
            return Visible::default();
        };
        let query = filters.search.trim().to_lowercase();
        // Edge text can match a record outside the saved scope or active lens.
        // Only eligible endpoints and edges reach the list and canvas below.
        let mut matched = vec![query.is_empty(); self.nodes.len()];
        if !query.is_empty() {
            for edge in &self.edges {
                if edge.search_text.contains(&query) {
                    matched[edge.from] = true;
                    matched[edge.to] = true;
                }
            }
        }
        let include_scenarios =
            filters.show_scenarios || filters.kind == "scenario" || !query.is_empty();
        let community = self.choices.communities.get(&filters.community);
        let nodes: Vec<_> = self.nodes[..self.shown_nodes]
            .iter()
            .enumerate()
            .filter_map(|(i, node)| {
                matched[i] = view.is_none_or(|v| v.nodes[i])
                    && (filters.kind.is_empty() || node.kind == filters.kind)
                    && (include_scenarios || node.kind != "scenario")
                    && (filters.community.is_empty()
                        || community
                            .is_some_and(|c| i == *c || self.choices.memberships[i].contains(c)))
                    && (matched[i] || node.search_text.contains(&query));
                matched[i].then_some(i)
            })
            .collect();
        let edges = self.edges[..self.shown_edges]
            .iter()
            .enumerate()
            .filter_map(|(i, edge)| {
                (matched[edge.from]
                    && matched[edge.to]
                    && view.is_none_or(|v| v.edges[i])
                    && (filters.relation.is_empty() || edge.relation == filters.relation))
                    .then_some(i)
            })
            .collect();
        let mut members = BTreeMap::<usize, Vec<usize>>::new();
        for &node in &nodes {
            for &community in &self.choices.memberships[node] {
                members.entry(community).or_default().push(node);
            }
        }
        let communities = self
            .choices
            .communities
            .values()
            .enumerate()
            .filter_map(|(i, &node)| {
                let members = members.remove(&node).unwrap_or_default();
                if members.is_empty() && nodes.binary_search(&node).is_err() {
                    return None;
                }
                let record = &self.nodes[node];
                let name = if record.has_label {
                    record.label.clone()
                } else {
                    record
                        .id
                        .split_once('.')
                        .map(|(_, tail)| tail)
                        .filter(|tail| !tail.is_empty())
                        .unwrap_or(&record.id)
                        .replace('_', " ")
                };
                Some(VisibleCommunity {
                    node,
                    number: i + 1,
                    heading: format!("{}. {name}", i + 1),
                    members,
                })
            })
            .collect();
        Visible {
            nodes,
            edges,
            communities,
        }
    }
}
