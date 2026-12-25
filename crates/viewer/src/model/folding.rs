//! Group visible nodes and directed edges without changing their canonical indices.
use std::collections::BTreeMap;

use super::{Graph, Visible};

/// A drawing of the visible canonical records. Member and edge indices
/// address the full model, including when a saved view reorders the shown slice.
#[derive(Default)]
pub struct FoldProjection {
    pub glyphs: Vec<Glyph>,
    pub bundles: Vec<EdgeBundle>,
    pub glyph_for: Vec<Option<usize>>,
}

pub struct Glyph {
    pub node: usize,
    pub members: Vec<usize>,
    pub internal: Vec<usize>,
}

pub struct EdgeBundle {
    pub from: usize,
    pub to: usize,
    pub edges: Vec<usize>,
}

impl Visible {
    pub fn project(&self, graph: &Graph, fold: bool) -> FoldProjection {
        let mut result = FoldProjection {
            glyph_for: vec![None; graph.shown_nodes],
            ..Default::default()
        };
        for &member in &self.nodes {
            let node = if fold && graph.nodes[member].kind != "community" {
                graph.choices.memberships[member]
                    .iter()
                    .copied()
                    .find(|community| self.nodes.binary_search(community).is_ok())
                    .unwrap_or(member)
            } else {
                member
            };
            let glyph = *result.glyph_for[node].get_or_insert_with(|| {
                result.glyphs.push(Glyph {
                    node,
                    members: Vec::new(),
                    internal: Vec::new(),
                });
                result.glyphs.len() - 1
            });
            result.glyph_for[member] = Some(glyph);
            result.glyphs[glyph].members.push(member);
        }

        let mut bundles = BTreeMap::new();
        for &index in &self.edges {
            let edge = &graph.edges[index];
            let source = result.glyph_for[edge.from].unwrap();
            let target = result.glyph_for[edge.to].unwrap();
            let from = result.glyphs[source].node;
            let to = result.glyphs[target].node;
            if from == to && (edge.from != from || edge.to != to) {
                result.glyphs[source].internal.push(index);
            } else {
                let bundle = *bundles.entry((from, to)).or_insert_with(|| {
                    result.bundles.push(EdgeBundle {
                        from,
                        to,
                        edges: Vec::new(),
                    });
                    result.bundles.len() - 1
                });
                result.bundles[bundle].edges.push(index);
            }
        }
        result
    }
}
