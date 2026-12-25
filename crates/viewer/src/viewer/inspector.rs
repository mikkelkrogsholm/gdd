//! Render selected graph records and navigate their links.
use super::{
    Arc, Graph, Json, Kind, Lens, Pane, RichText, Selection, Ui, Viewer, bold, design, egui,
    gap_label, muted,
};
use crate::model::{EdgeBundle, HumanConcept, Node, NodeInspection, RecordDetails, Source};

impl Viewer {
    pub(super) fn open_overview(&mut self) {
        self.pane = Pane::Details;
        self.selected = None;
        self.reveal_selected = false;
    }

    pub(super) fn show_details(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.spacing_mut().interact_size.y = 24.0;
        ui.set_min_width(ui.available_width());
        if self.selected.is_some() {
            let back = ui.button("Model overview").on_hover_text("Alt+Home");
            if back.clicked() {
                self.open_overview();
                ui.ctx().request_repaint();
            }
        }
        let selection = self.selected;
        let tab_changed = matches!(selection, Some(Selection::Node(i))
            if matches!(self.graph.nodes[i].inspection, NodeInspection::Action { .. }))
            && self.action.tabs(ui);
        if let Some((previous, id)) = self.inspector_scroll
            && (previous != selection || tab_changed)
        {
            egui::scroll_area::State::default().store(ui.ctx(), id);
        }
        let shrink = !matches!(selection, None | Some(Selection::Node(_)));
        let area = egui::ScrollArea::vertical()
            .id_salt("inspector")
            .auto_shrink([shrink; 2])
            .show(ui, |ui| match selection {
                Some(Selection::Node(index)) => self.show_node(ui, index),
                Some(Selection::Edge(index)) => self.show_edge(ui, index),
                Some(Selection::Bundle(from, to)) => self.show_bundle(ui, from, to),
                Some(Selection::Source(index)) => {
                    let (id, source) = self
                        .graph
                        .sources
                        .iter()
                        .nth(index)
                        .expect("selected source");
                    ui.heading("Source declaration");
                    ui.monospace(id);
                    show_source(ui, source, true);
                    if let Some(page) = self
                        .graph
                        .wiki
                        .as_ref()
                        .and_then(|w| w.pages.iter().position(|p| p.id == *id))
                        && ui.link("Read wiki page").clicked()
                    {
                        self.inspect(Selection::WikiPage(page));
                    }
                }
                Some(Selection::WikiPage(index)) => self.wiki_page(ui, index),
                Some(Selection::WikiSection(index)) => self.wiki_section(ui, index),
                Some(Selection::WikiQuestion(index)) => self.wiki_question(ui, index),
                None => self.show_overview(ui),
            });
        // An inspector link can change self.selected while this record is being drawn.
        self.inspector_scroll = Some((selection, area.id));
    }

    fn show_node(&mut self, ui: &mut Ui, index: usize) {
        let graph = Arc::clone(&self.graph);
        let node = &graph.nodes[index];
        let kind = Kind::of(&node.kind);
        ui.horizontal(|ui| {
            let (_, rect) = ui.allocate_space(egui::vec2(24.0, 24.0));
            kind.paint(ui, rect);
            ui.label(bold(&node.kind, 14.0).color(kind.color(ui)));
        });
        ui.heading(&node.label);
        if node.label != node.id {
            ui.label(RichText::new(&node.id).monospace().color(muted(ui)));
        }
        if !node.description.is_empty() {
            ui.label(&node.description);
        }
        if index >= graph.shown_nodes {
            ui.label("Outside the saved view scope");
        } else if self.visible.nodes.binary_search(&index).is_err() {
            ui.label("Hidden by current filters");
        }
        let action = matches!(node.inspection, NodeInspection::Action { .. });
        if action && self.show_action(ui, index) {
            return;
        }
        if let Ok(report) = &graph.gaps {
            for finding in report.findings.iter().filter(|f| f.target == node.id) {
                ui.label(gap_label(finding));
            }
        }
        self.show_knowledge_for(ui, &node.id);
        if !action {
            self.show_work(ui, Some(index));
        }
        self.show_boundary_details(ui, &graph, node);
        self.show_folded_node(ui, index);
        if let Ok(projection) = &graph.perspectives {
            if projection.has_product_extension
                && let Some(human) = &node.human
            {
                match human {
                    HumanConcept::Step { action, response } => {
                        design::section(ui, "User action");
                        ui.label(action.as_deref().unwrap_or("Not declared (advisory gap)"));
                        design::section(ui, "System response");
                        ui.label(response.as_deref().unwrap_or("Not declared (advisory gap)"));
                    }
                    HumanConcept::Actor { goal } => {
                        design::section(ui, "Goal");
                        ui.label(goal.as_deref().unwrap_or("Not declared"));
                    }
                }
            }
            let related: Vec<_> = Lens::PRODUCT
                .into_iter()
                .filter(|&lens| projection.includes(lens, index))
                .collect();
            if !related.is_empty() {
                design::section(ui, "Related perspectives");
                ui.horizontal_wrapped(|ui| {
                    for lens in related {
                        if ui.link(lens.label()).clicked() {
                            self.navigate(index, lens);
                            ui.ctx().request_repaint();
                        }
                    }
                });
            }
        }
        show_record_details(ui, &graph, &node.id, &node.details);
        if let Some(data) = graph.input.artifact() {
            ui.collapsing("Canonical node record", |ui| {
                ui.monospace(format!("{:#}", data["model"]["nodes"][&node.id]));
            });
        }
        ui.add_space(10.0);

        let mut connections = graph
            .edges
            .iter()
            .enumerate()
            .filter(|(_, edge)| edge.from == index || edge.to == index)
            .peekable();
        ui.heading("Connections");
        if connections.peek().is_none() {
            ui.label("No incident edges.");
        }
        for (edge_index, edge) in connections {
            let (direction, neighbor) = match (edge.from == index, edge.to == index) {
                (true, true) => ("Self-loop", index),
                (true, false) => ("Outgoing to", edge.to),
                (false, _) => ("Incoming from", edge.from),
            };
            ui.separator();
            ui.push_id(&edge.id, |ui| {
                if ui.link(RichText::new(&edge.id).monospace()).clicked() {
                    self.inspect(Selection::Edge(edge_index));
                }
                ui.label(RichText::new(&edge.relation).monospace());
                ui.horizontal_wrapped(|ui| {
                    ui.label(direction);
                    let neighbor_node = &graph.nodes[neighbor];
                    if ui
                        .link(&neighbor_node.label)
                        .on_hover_text(&neighbor_node.id)
                        .clicked()
                    {
                        self.follow_node(neighbor);
                        ui.ctx().request_repaint();
                    }
                });
            });
        }
    }

    fn show_boundary_details(&mut self, ui: &mut Ui, graph: &Graph, node: &Node) {
        let boundaries = graph.boundaries();
        match &node.inspection {
            NodeInspection::Component {
                boundary,
                interfaces,
            } => {
                if boundary.is_some() || boundaries.is_some() {
                    let boundary = boundary.as_ref().unwrap_or(&Json::Null);
                    design::section(ui, "Component responsibility");
                    ui.label(
                        boundary["responsibility"]
                            .as_str()
                            .unwrap_or("Not declared"),
                    );
                    ui.collapsing("Boundary rationale and exclusions", |ui| {
                        design::section(ui, "Rationale");
                        ui.label(boundary["rationale"].as_str().unwrap_or("Not declared"));
                        design::section(ui, "Exclusions");
                        match boundary["excludes"].as_array() {
                            None => {
                                ui.label("Not declared");
                            }
                            Some(items) if items.is_empty() => {
                                ui.label("None");
                            }
                            Some(items) => {
                                for item in items.iter().filter_map(Json::as_str) {
                                    ui.label(item);
                                }
                            }
                        }
                    });
                }
                design::section(
                    ui,
                    if boundaries.is_some() {
                        "Authoritative public action contracts"
                    } else {
                        "Declared interfaces"
                    },
                );
                match interfaces.as_deref() {
                    None => {
                        ui.label("Not declared");
                    }
                    Some([]) => {
                        ui.label("None");
                    }
                    Some(actions) => {
                        for id in actions {
                            self.action_link(ui, id);
                        }
                    }
                }
            }
            NodeInspection::Action { contract } => {
                ui.collapsing("Action contract", |ui| {
                    if let Some(text) = contract {
                        ui.monospace(text);
                    } else {
                        ui.label("Not declared");
                    }
                });
            }
            NodeInspection::Other if node.kind == "community" => {
                if let Some(boundaries) = boundaries
                    && let Some(boundary) = boundaries["communities"].get(&node.id)
                {
                    self.show_community_boundary(ui, boundary, &boundaries["components"]);
                }
            }
            _ => {}
        }
    }

    fn action_link(&mut self, ui: &mut Ui, action: &str) {
        if let Some(&index) = self.graph.actions.get(action) {
            self.node_link(ui, index);
        } else {
            ui.label(format!("{action} (action unavailable)"));
        }
    }

    fn show_community_boundary(&mut self, ui: &mut Ui, boundary: &Json, components: &Json) {
        design::section(ui, "Derived public boundary");
        ui.label("Component ownership determines participation. Membership grants no permissions.");
        let basis = boundary["membership_basis"].as_object().unwrap();
        let contracts = boundary["public_contracts"].as_array().unwrap();
        ui.label(format!(
            "Participating components: {} · Public contracts: {}",
            basis.len(),
            contracts.len()
        ));
        for contract in contracts {
            ui.horizontal_wrapped(|ui| {
                ui.label(contract["provider"].as_str().unwrap());
                self.action_link(ui, contract["action"].as_str().unwrap());
            });
        }
        ui.collapsing("Membership basis, calls and omissions", |ui| {
            design::section(ui, "Membership basis");
            if basis.is_empty() {
                ui.label("No participating components in this scope.");
            }
            for (component, members) in basis {
                ui.label(component);
                ui.indent(component, |ui| {
                    for member in members.as_array().unwrap() {
                        ui.label(member.as_str().unwrap());
                    }
                    if components[component]["interfaces_known"] == false {
                        ui.weak("Interfaces not declared");
                    }
                });
            }
            for (label, ids) in [
                ("Inbound calls", &boundary["calls"]["inbound"]),
                ("Outbound calls", &boundary["calls"]["outbound"]),
                ("Internal calls", &boundary["calls"]["internal"]),
                ("Unresolved calls", &boundary["calls"]["unresolved"]),
                ("Unresolved members", &boundary["unresolved_members"]),
                ("Omitted calls", &boundary["omitted_calls"]),
                ("Omitted components", &boundary["omitted_components"]),
            ] {
                let ids = ids.as_array().unwrap();
                design::section(ui, format!("{label} ({})", ids.len()));
                for id in ids {
                    ui.label(id.as_str().unwrap());
                }
            }
        });
    }

    pub(super) fn follow_node(&mut self, node: usize) {
        let in_lens = self.filters.lens == Lens::All
            || self
                .graph
                .perspectives
                .as_ref()
                .is_ok_and(|p| p.includes(self.filters.lens, node));
        if in_lens && self.visible.nodes.binary_search(&node).is_err() {
            self.navigate(node, self.filters.lens);
        } else {
            self.inspect(Selection::Node(node));
            self.reveal_selected = true;
        }
    }

    pub(super) fn node_link(&mut self, ui: &mut Ui, index: usize) {
        let node = &self.graph.nodes[index];
        if ui.link(&node.label).on_hover_text(&node.id).clicked() {
            self.follow_node(index);
        }
    }

    fn edge_link(&mut self, ui: &mut Ui, index: usize) {
        let edge = &self.graph.edges[index];
        if ui.link(&edge.id).on_hover_text(&edge.relation).clicked() {
            self.inspect(Selection::Edge(index));
        }
    }

    fn bundle_name(&self, b: &EdgeBundle) -> String {
        format!(
            "{} → {} ({})",
            self.graph.nodes[b.from].label,
            self.graph.nodes[b.to].label,
            b.edges.len()
        )
    }

    fn show_folded_node(&mut self, ui: &mut Ui, index: usize) {
        let Some(fold) = self.folded.clone() else {
            return;
        };
        let Some(glyph) = fold
            .glyph_for
            .get(index)
            .copied()
            .flatten()
            .map(|i| &fold.glyphs[i])
        else {
            return;
        };
        let graph = Arc::clone(&self.graph);
        let memberships = &graph.choices.memberships[index];
        if !memberships.is_empty() {
            design::section(ui, format!("Direct communities ({})", memberships.len()));
            for &community in memberships {
                ui.horizontal_wrapped(|ui| {
                    self.node_link(ui, community);
                    if glyph.node == community && glyph.node != index {
                        ui.weak("Representative");
                    }
                });
            }
        }
        if glyph.node != index {
            return;
        }
        if glyph.members.len() > 1 {
            design::section(ui, format!("Represented nodes ({})", glyph.members.len()));
            for &member in &glyph.members {
                self.node_link(ui, member);
            }
        }
        if !glyph.internal.is_empty() {
            design::section(ui, format!("Internal edges ({})", glyph.internal.len()));
            for &edge in &glyph.internal {
                self.edge_link(ui, edge);
            }
        }
        let bundles: Vec<_> = fold
            .bundles
            .iter()
            .filter(|b| b.from == index || b.to == index)
            .collect();
        if !bundles.is_empty() {
            design::section(ui, format!("Directed bundles ({})", bundles.len()));
            for b in bundles {
                if ui.link(self.bundle_name(b)).clicked() {
                    self.inspect(Selection::Bundle(b.from, b.to));
                }
            }
        }
    }

    fn show_bundle(&mut self, ui: &mut Ui, from: usize, to: usize) {
        let Some(fold) = self.folded.clone() else {
            return;
        };
        let Some(b) = fold.bundles.iter().find(|b| (b.from, b.to) == (from, to)) else {
            return;
        };
        ui.heading("Directed bundle");
        ui.label("From");
        self.node_link(ui, from);
        ui.label("To");
        self.node_link(ui, to);
        design::section(ui, format!("Edges ({})", b.edges.len()));
        for &edge in &b.edges {
            self.edge_link(ui, edge);
        }
    }

    fn show_edge(&mut self, ui: &mut Ui, index: usize) {
        let graph = Arc::clone(&self.graph);
        let edge = &graph.edges[index];
        ui.heading("Edge details");
        ui.label(RichText::new(&edge.id).monospace().color(muted(ui)));
        ui.label(bold(&edge.relation, 15.0).color(ui.visuals().hyperlink_color));
        design::divider(ui);
        if index >= graph.shown_edges {
            ui.label("Outside the saved view scope");
        } else if self.visible.edges.binary_search(&index).is_err() {
            ui.label("Hidden by current filters");
        } else if let Some(fold) = self.folded.clone() {
            let glyph = &fold.glyphs[fold.glyph_for[edge.from].unwrap()];
            if glyph.internal.binary_search(&index).is_ok() {
                design::section(ui, "Internal edge in");
                self.node_link(ui, glyph.node);
            } else {
                let to = fold.glyphs[fold.glyph_for[edge.to].unwrap()].node;
                if ui.link("Inspect directed bundle").clicked() {
                    self.inspect(Selection::Bundle(glyph.node, to));
                }
            }
        }
        design::section(ui, "From");
        self.node_link(ui, edge.from);
        design::section(ui, "To");
        self.node_link(ui, edge.to);
        self.show_knowledge_for(ui, &edge.id);
        show_record_details(ui, &graph, &edge.id, &edge.details);
        if let Some(data) = graph.input.artifact() {
            ui.collapsing("Canonical edge record", |ui| {
                if let Some(record) = data["model"]["edges"].as_array().and_then(|items| {
                    items
                        .iter()
                        .find(|item| item["id"].as_str() == Some(edge.id.as_str()))
                }) {
                    ui.monospace(format!("{record:#}"));
                }
            });
        }
    }
}

pub(super) fn show_location(ui: &mut Ui, location: &gdd::bundle::Location) {
    ui.weak(format!("Model file: {}", location.file));
    ui.weak(format!("JSON Pointer: {}", location.pointer));
}

fn show_record_details(ui: &mut Ui, graph: &Graph, id: &str, details: &RecordDetails) {
    if graph.is_workspace()
        && let Some((_, record)) = details.references.first()
    {
        super::workspace_details::record(ui, record, details);
        return;
    }
    show_location(ui, &details.location);
    for (label, declared) in &details.references {
        design::section(ui, *label);
        let Some(items) = declared.as_array() else {
            ui.monospace(format!("{declared:#}"));
            continue;
        };
        if items.is_empty() {
            ui.label("None");
        }
        for (index, reference) in items.iter().enumerate() {
            ui.push_id((id, label, index), |ui| {
                show_reference(ui, graph, reference)
            });
        }
    }
}

pub(super) fn declared_text(value: Option<&Json>) -> String {
    match value {
        Some(Json::String(text)) => text.clone(),
        Some(value) => format!("{value:#}"),
        None => "Not declared".into(),
    }
}

fn show_reference(ui: &mut Ui, graph: &Graph, reference: &Json) {
    if !reference.is_object() {
        ui.monospace(format!("{reference:#}"));
        return;
    }
    ui.label(format!(
        "Source: {}",
        declared_text(reference.get("source"))
    ));
    ui.label(format!(
        "Purpose: {}",
        declared_text(reference.get("purpose"))
    ));
    design::section(ui, "Selector");
    ui.monospace(declared_text(reference.get("selector")));
    let Some(id) = reference["source"].as_str() else {
        return;
    };
    let Some(source) = graph.sources.get(id) else {
        ui.label("Source declaration unavailable");
        return;
    };
    ui.collapsing(format!("Inspect source {id}"), |ui| {
        show_source(ui, source, false);
    });
}

fn show_source(ui: &mut Ui, source: &Source, full_declaration: bool) {
    show_location(ui, &source.location);
    design::section(ui, "URI");
    ui.monospace(declared_text(source.declaration.get("uri")));
    design::section(ui, "Declared SHA-256");
    ui.monospace(declared_text(
        source.declaration.pointer("/revision/sha256"),
    ));
    egui::CollapsingHeader::new("Full source declaration")
        .default_open(full_declaration)
        .show(ui, |ui| {
            ui.monospace(format!("{:#}", source.declaration));
        });
}
