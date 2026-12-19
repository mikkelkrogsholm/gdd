mod knowledge;
mod navigation;
mod overview;
mod progress;
mod projection;
mod view_state;
mod work;
mod workspace_details;

use std::sync::{Arc, mpsc};
use std::thread;

use eframe::egui::{self, Button, Key, Modifiers, RichText, Ui};

use serde_json::Value as Json;

use crate::{
    canvas::{Camera, CommunityGeometry, Layout, RouteWorker, Scene, Zoom, community_color},
    design::{self, Kind, bold, muted},
    model::{
        EdgeBundle, Filters, FoldProjection, Graph, HumanConcept, Lens, Node, NodeInspection,
        RecordDetails, Selection, Source, Visible,
    },
};

enum LayoutState {
    Pending(mpsc::Receiver<Result<Layout, String>>),
    Ready(Layout),
    Failed(String),
}

impl LayoutState {
    fn for_projection<'a>(
        &'a mut self,
        projection: Option<&Arc<FoldProjection>>,
        folded: Option<&'a mut (Arc<FoldProjection>, Self)>,
    ) -> Option<&'a mut Self> {
        match projection {
            None => Some(self),
            Some(current) => folded
                .filter(|(prior, _)| Arc::ptr_eq(prior, current))
                .map(|(_, state)| state),
        }
    }

    fn start(graph: Arc<Graph>, fold: Option<Arc<FoldProjection>>, context: egui::Context) -> Self {
        let (sender, receiver) = mpsc::channel();
        match thread::Builder::new()
            .name("graph-layout".into())
            .spawn(move || {
                let result = std::panic::catch_unwind(|| match fold {
                    Some(fold) => Layout::folded(&graph, &fold),
                    None => Layout::new(&graph),
                })
                .unwrap_or_else(|_| Err("The layout worker panicked.".into()));
                if sender.send(result).is_ok() {
                    context.request_repaint();
                }
            }) {
            Ok(_) => Self::Pending(receiver),
            Err(error) => Self::Failed(format!("Could not start the layout worker: {error}")),
        }
    }

    fn update(&mut self) {
        if let Self::Pending(receiver) = self {
            *self = match receiver.try_recv() {
                Ok(Ok(layout)) => Self::Ready(layout),
                Ok(Err(error)) => Self::Failed(error),
                Err(mpsc::TryRecvError::Disconnected) => {
                    Self::Failed("The layout worker stopped before returning a result.".into())
                }
                Err(mpsc::TryRecvError::Empty) => return,
            };
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Pane {
    Nodes,
    Graph,
    Details,
}

pub struct Viewer {
    pane: Pane,
    work: progress::Tracker,
    graph: Arc<Graph>,
    layout: LayoutState,
    router: RouteWorker,
    filters: Filters,
    visible: Visible,
    show_areas: bool,
    area_geometry: Option<CommunityGeometry>,
    camera: Camera,
    reveal_selected: bool,
    filename: String,
    selected: Option<Selection>,
    inspector_scroll: Option<(Option<Selection>, egui::Id)>,
    folded: Option<Arc<FoldProjection>>,
    projection_text: Option<Arc<RichText>>,
    save_dialog: Option<view_state::SaveDialog>,
    saved_path: Option<std::path::PathBuf>,
    folded_layout: Option<(Arc<FoldProjection>, LayoutState)>,
}

fn gap_label(finding: &gdd::gaps::Finding) -> String {
    if let Some(reason) = &finding.omission_reason {
        format!("Intentionally omitted: {} ({reason})", finding.message)
    } else if finding.kind == "review" {
        match &finding.source {
            Some(source) => format!("Review question: {} [{source}]", finding.message),
            None => format!("Review question: {}", finding.message),
        }
    } else {
        finding.message.clone()
    }
}

impl Viewer {
    pub fn new(mut graph: Graph, filename: String, context: egui::Context) -> Self {
        context.options_mut(|options| options.fallback_theme = egui::Theme::Light);
        let work = progress::Tracker::new(graph.work.take());
        crate::design::install(&context);
        let graph = Arc::new(graph);
        let layout = LayoutState::start(Arc::clone(&graph), None, context);
        let filters = graph.initial_filters();
        let mut camera = Camera::default();
        if graph.is_workspace() || work.graph().is_some() {
            camera.reset(Zoom::Fit);
        }
        Self {
            work,
            visible: graph.visible(&filters),
            filters,
            graph,
            layout,
            pane: Pane::Nodes,
            camera,
            show_areas: true,
            area_geometry: None,
            router: RouteWorker::default(),
            reveal_selected: false,
            filename,
            selected: None,
            inspector_scroll: None,
            folded: None,
            projection_text: None,
            save_dialog: None,
            saved_path: None,
            folded_layout: None,
        }
    }

    fn refresh(&mut self) {
        self.projection_text = None;
        let visible = self.graph.visible(&self.filters);
        if self.visible.nodes != visible.nodes || self.visible.edges != visible.edges {
            self.visible = visible;
            self.set_folded(self.folded.is_some());
        }
    }

    fn set_folded(&mut self, enabled: bool) {
        if let Some(LayoutState::Ready(layout)) = self.current_layout() {
            layout.end_drag();
        }
        self.area_geometry = None;
        if !enabled && self.folded.is_none() {
            return;
        }
        let next = enabled.then(|| Arc::new(self.visible.project(&self.graph, true)));
        if let Some(Selection::Bundle(from, to)) = self.selected
            && !next
                .as_ref()
                .is_some_and(|fold| fold.bundles.iter().any(|b| (b.from, b.to) == (from, to)))
        {
            self.selected = self
                .folded
                .as_ref()
                .and_then(|fold| fold.bundles.iter().find(|b| (b.from, b.to) == (from, to)))
                .map(|b| Selection::Edge(b.edges[0]));
        }
        self.projection_text = None;
        self.folded = next;
        self.reveal_selected = true;
    }

    fn update_layout(&mut self, context: &egui::Context) {
        self.layout.update();
        if let Some((_, state)) = &mut self.folded_layout {
            state.update();
        }
        if let Some(fold) = &self.folded
            && !fold.glyphs.is_empty()
            && !self.folded_layout.as_ref().is_some_and(|(prior, state)| {
                Arc::ptr_eq(prior, fold) || matches!(state, LayoutState::Pending(_))
            })
        {
            // At most one folded computation runs. While it runs, newer filter
            // changes replace the requested projection; only the latest is laid out.
            let state = LayoutState::start(
                Arc::clone(&self.graph),
                Some(Arc::clone(fold)),
                context.clone(),
            );
            self.folded_layout = Some((Arc::clone(fold), state));
        }
    }

    fn current_layout(&mut self) -> Option<&mut LayoutState> {
        self.layout
            .for_projection(self.folded.as_ref(), self.folded_layout.as_mut())
    }

    fn inspect(&mut self, selection: Selection) {
        self.selected = Some(selection);
        self.pane = Pane::Details;
    }

    fn navigate(&mut self, index: usize, lens: Lens) {
        self.inspect(Selection::Node(index));
        if index < self.graph.shown_nodes {
            self.filters = Filters {
                lens,
                ..Default::default()
            };
            self.refresh();
            self.reveal_selected = true;
        }
    }

    fn empty_message(&self) -> String {
        if self.filters.lens != Lens::All && self.graph.perspectives.is_err() {
            "Product perspectives unavailable for this model.".into()
        } else if self.filters.narrowed()
            || (self.filters.lens == Lens::All && self.graph.shown_nodes > 0)
        {
            "No nodes match the current filters.".into()
        } else if self.filters.lens == Lens::All {
            "This view has no nodes.".into()
        } else {
            format!(
                "No {} concepts in this scope.",
                self.filters.lens.label().to_lowercase()
            )
        }
    }

    pub(crate) fn selected_id(&self) -> Option<&str> {
        let Selection::Node(i) = self.selected? else {
            return None;
        };
        Some(&self.graph.nodes[i].id)
    }

    pub(crate) fn show(&mut self, ui: &mut Ui) {
        self.work.poll(&self.graph);
        self.update_layout(ui.ctx());
        let width = ui.available_width();
        let compact = width < 960.0;
        let save_shortcut =
            egui::KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
        if ui.input_mut(|input| input.consume_shortcut(&save_shortcut)) {
            self.work.open = false;
            self.open_save_dialog();
        }
        let focus_search = self.save_dialog.is_none()
            && ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::F));
        if focus_search {
            self.work.open = false;
            self.pane = Pane::Nodes;
        }
        if self.save_dialog.is_none()
            && ui.input_mut(|input| input.consume_key(Modifiers::ALT, Key::Home))
        {
            self.open_overview();
            self.work.open = false;
        }

        if self.work.open {
            self.show_progress(ui);
            return;
        }
        design::graph_spacing(ui);
        let panel_fill = ui.visuals().panel_fill;
        egui::Panel::top("model")
            .frame(
                egui::Frame::NONE
                    .fill(panel_fill)
                    .inner_margin(if compact { 8 } else { 12 }),
            )
            .show(ui, |ui| {
                self.navigation(ui, Some(&save_shortcut));
                if compact {
                    ui.horizontal_wrapped(|ui| {
                        for (pane, label) in [
                            (Pane::Nodes, "Nodes"),
                            (Pane::Graph, "Graph"),
                            (Pane::Details, "Details"),
                        ] {
                            ui.selectable_value(&mut self.pane, pane, label);
                        }
                        if ui.max_rect().width() < 525.0 {
                            self.save_button(ui, &save_shortcut);
                        }
                    });
                } else {
                    ui.add_space(3.0);
                    ui.horizontal_wrapped(|ui| {
                        self.show_perspective(ui);
                        self.show_filters(ui);
                    });
                }
                if let Some(path) = &self.saved_path {
                    ui.label(format!("Saved view state to {}", path.display()));
                }
                if compact {
                    self.work.header(ui, true);
                }
            });

        if !compact {
            // Keep independent panel widths so a small window doesn't shrink
            // the user's desktop layout on the next resize.
            let narrow = width < 1100.0;
            egui::Panel::left(("nodes", narrow))
                .default_size(if narrow { 198.0 } else { 238.0 })
                .size_range(178.0..=if narrow { 210.0 } else { 330.0 })
                .frame(egui::Frame::NONE.fill(panel_fill).inner_margin(14))
                .show(ui, |ui| {
                    self.show_pane(ui, Pane::Nodes, false, focus_search)
                });

            egui::Panel::right(("details", narrow))
                .default_size(if narrow { 254.0 } else { 318.0 })
                .size_range(250.0..=if narrow { 270.0 } else { 430.0 })
                .frame(egui::Frame::NONE.fill(panel_fill).inner_margin(16))
                .show(ui, |ui| self.show_pane(ui, Pane::Details, false, false));
        }

        let pane = if compact { self.pane } else { Pane::Graph };
        let frame = match pane {
            Pane::Graph => egui::Frame::NONE.fill(ui.visuals().extreme_bg_color),
            _ => egui::Frame::NONE.fill(panel_fill).inner_margin(12),
        };
        egui::CentralPanel::default()
            .frame(frame)
            .show(ui, |ui| self.show_pane(ui, pane, compact, focus_search));
        if let Some(LayoutState::Ready(layout)) = self
            .layout
            .for_projection(self.folded.as_ref(), self.folded_layout.as_mut())
        {
            if pane != Pane::Graph {
                layout.end_drag();
            }
            self.router.update(layout, ui.ctx());
        }
        self.show_save_dialog(ui.ctx());
    }

    fn show_pane(&mut self, ui: &mut Ui, pane: Pane, compact: bool, focus_search: bool) {
        // Keep scroll and disclosure state when the pane moves between panels.
        let scope = egui::UiBuilder::new().scope_id(egui::Id::unique(("viewer-pane", pane)));
        ui.scope_builder(scope, |ui| match pane {
            Pane::Nodes => self.show_nodes(ui, compact, focus_search),
            Pane::Details => self.show_details(ui),
            Pane::Graph => {
                egui::Frame::NONE
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        if !compact && ui.available_width() >= 700.0 {
                            ui.horizontal(|ui| {
                                self.show_zoom(ui);
                                if self.work.has_progress() {
                                    ui.add_space(6.0);
                                    ui.separator();
                                    ui.add_space(6.0);
                                    self.work.header(ui, false);
                                }
                            });
                        } else {
                            ui.horizontal_wrapped(|ui| self.show_zoom(ui));
                            if !compact {
                                self.work.header(ui, true);
                            }
                        }
                    });
                self.show_graph(ui);
            }
        });
    }

    fn show_perspective(&mut self, ui: &mut Ui) {
        if self.graph.is_workspace() {
            return;
        }
        let old_lens = self.filters.lens;
        picker(ui, "Perspective", self.filters.lens.label(), 181.0, |ui| {
            for lens in [Lens::All, Lens::Journey, Lens::Components, Lens::Data] {
                ui.selectable_value(&mut self.filters.lens, lens, lens.label());
            }
        });
        if self.filters.lens != old_lens {
            self.refresh();
            self.reveal_selected = true;
        }
    }

    fn show_zoom(&mut self, ui: &mut Ui) {
        let ready = matches!(self.current_layout(), Some(LayoutState::Ready(_)))
            && !self.visible.nodes.is_empty();
        ui.add_enabled_ui(ready, |ui| {
            picker(ui, "Graph zoom", &self.camera.label(), 164.0, |ui| {
                // An already-open popup has its own UI outside the disabled toolbar.
                if !ready {
                    ui.close();
                    return;
                }
                for percent in [50, 75, 100, 125, 150, 200] {
                    if ui
                        .selectable_value(
                            &mut self.camera.zoom,
                            Zoom::Percent(percent),
                            format!("{percent}%"),
                        )
                        .changed()
                    {
                        self.reveal_selected = true;
                    }
                }
            });
            if ui.button("Fit graph").clicked() {
                self.camera.reset(Zoom::Fit);
                self.reveal_selected = false;
            }
            if ui.button("Reset camera").clicked() {
                self.camera.reset(Zoom::Percent(100));
                self.reveal_selected = false;
            }
        });
    }

    fn show_filters(&mut self, ui: &mut Ui) {
        let choices = &self.graph.choices;
        let kind = filter_choice(ui, "Kind", &mut self.filters.kind, choices.kinds.iter());
        let relation = filter_choice(
            ui,
            "Relation",
            &mut self.filters.relation,
            choices.relations.iter(),
        );
        let workspace = self.graph.is_workspace();
        let has_groups = !workspace && !choices.communities.is_empty();
        let community = has_groups
            && filter_choice(
                ui,
                "Community",
                &mut self.filters.community,
                choices.communities.keys(),
            );
        let scenarios = choices.scenario_count > 0
            && ui
                .checkbox(
                    &mut self.filters.show_scenarios,
                    format!("Show scenarios ({})", choices.scenario_count),
                )
                .changed();
        let mut fold = self.folded.is_some();
        if has_groups && ui.checkbox(&mut fold, "Fold communities").changed() {
            self.set_folded(fold);
            ui.ctx().request_repaint();
        }
        if ui.button("Reset filters").clicked() {
            self.set_folded(false);
            self.filters = if workspace {
                self.graph.initial_filters()
            } else {
                Filters::default()
            };
            self.refresh();
        } else if kind || relation || community || scenarios {
            self.refresh();
        }
    }

    fn show_graph(&mut self, ui: &mut Ui) {
        if self.visible.nodes.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.label(bold(self.empty_message(), 16.0).color(muted(ui)))
            });
            return;
        }
        self.update_layout(ui.ctx());
        let layout = self
            .layout
            .for_projection(self.folded.as_ref(), self.folded_layout.as_mut());
        let layout = match layout {
            Some(LayoutState::Ready(layout)) => layout,
            None | Some(LayoutState::Pending(_)) => {
                ui.centered_and_justified(|ui| {
                    ui.label(bold("Calculating graph layout…", 16.0).color(muted(ui)))
                });
                return;
            }
            Some(LayoutState::Failed(error)) => {
                ui.centered_and_justified(|ui| {
                    ui.colored_label(
                        ui.visuals().error_fg_color,
                        format!("Cannot lay out this graph: {error}"),
                    )
                });
                return;
            }
        };
        let scene = Scene {
            graph: &self.graph,
            progress: self.work.graph(),
            visible: &self.visible,
            folded: self.folded.as_deref(),
            selected: self.selected,
            show_areas: self.show_areas,
        };
        if let Some(error) = layout.route_error() {
            ui.colored_label(
                ui.visuals().error_fg_color,
                format!("Showing provisional routes: {error}"),
            );
        }
        let clicked = layout.show(
            ui,
            &scene,
            &mut self.camera,
            self.reveal_selected,
            &mut self.area_geometry,
        );
        self.reveal_selected = false;
        if let Some(selection) = clicked {
            self.inspect(selection);
            ui.ctx().request_repaint();
        }
    }

    fn show_nodes(&mut self, ui: &mut Ui, compact: bool, focus_search: bool) {
        let search_label = ui.label(bold("Search graph", 16.0)).on_hover_text(
            ui.ctx()
                .format_shortcut(&egui::KeyboardShortcut::new(Modifiers::COMMAND, Key::F)),
        );
        let search = ui
            .add_sized(
                [ui.available_width(), 28.0],
                egui::TextEdit::singleline(&mut self.filters.search)
                    .hint_text("Node or edge text")
                    .margin(egui::Margin::symmetric(8, 6)),
            )
            .labelled_by(search_label.id);
        if focus_search {
            search.request_focus();
        }
        let choose_first = search.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
        if search.changed() {
            self.refresh();
        }
        ui.label(
            RichText::new(format!(
                "{} of {} nodes · {} of {} edges",
                self.visible.nodes.len(),
                self.graph.nodes.len(),
                self.visible.edges.len(),
                self.graph.edges.len()
            ))
            .size(13.0)
            .color(muted(ui)),
        );

        if let Some(fold) = &self.folded {
            ui.label(drawing_counts(fold));
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                if compact {
                    ui.collapsing("View filters", |ui| {
                        self.show_perspective(ui);
                        ui.horizontal_wrapped(|ui| self.show_filters(ui));
                    });
                }
                if !self.visible.communities.is_empty() {
                    ui.collapsing("Community areas", |ui| self.show_community_legend(ui));
                }
                if !self.graph.is_workspace() {
                    self.show_gaps(ui);
                }
                design::divider(ui);
                ui.spacing_mut().item_spacing.y = 2.0;
                let mut picked = None;
                if choose_first {
                    let query = self.filters.search.trim();
                    picked = self
                        .visible
                        .nodes
                        .iter()
                        .find(|&&i| self.graph.nodes[i].id.eq_ignore_ascii_case(query))
                        .or_else(|| self.visible.nodes.first())
                        .copied();
                }
                for &index in &self.visible.nodes {
                    let node = &self.graph.nodes[index];
                    let row = ui.add_sized(
                        [ui.available_width(), 36.0],
                        Button::selectable(
                            self.selected == Some(Selection::Node(index)),
                            (
                                Kind::of(&node.kind).icon(22.0),
                                RichText::new(&node.label).size(14.0),
                                egui::Atom::grow(),
                            ),
                        )
                        .gap(8.0)
                        .truncate(),
                    );
                    if row
                        .on_hover_text(format!("{} · {}", node.kind, node.id))
                        .clicked()
                    {
                        picked = Some(index);
                    }
                }
                if let Some(index) = picked {
                    self.inspect(Selection::Node(index));
                    self.reveal_selected = true;
                }
            });
    }

    fn show_gaps(&mut self, ui: &mut Ui) {
        let graph = Arc::clone(&self.graph);
        match &graph.gaps {
            Ok(report) => {
                let open = report.open_count();
                ui.collapsing(format!("Graph gaps ({open} open)"), |ui| {
                    if !report.unsupported_extensions.is_empty() {
                        ui.label(format!(
                            "Extension-specific checks unavailable for {}",
                            report.unsupported_extensions.join(", ")
                        ));
                    }
                    if report.findings.is_empty() {
                        ui.label("No findings from the available graph checks.");
                    }
                    for finding in &report.findings {
                        if ui
                            .link(format!("{} · {}", finding.target, gap_label(finding)))
                            .clicked()
                        {
                            if let Some(index) =
                                graph.nodes.iter().position(|n| n.id == finding.target)
                            {
                                self.navigate(index, Lens::All);
                            } else if let Some(index) =
                                graph.sources.keys().position(|id| id == &finding.target)
                            {
                                self.inspect(Selection::Source(index));
                            }
                        }
                    }
                });
            }
            Err(error) => {
                ui.collapsing("Graph gaps unavailable", |ui| {
                    ui.label(error);
                });
            }
        }
        // A saved scope can still inspect advisory perspective links outside its drawing.
        if let Ok(projection) = &graph.perspectives {
            let mut outside = projection
                .gaps
                .iter()
                .filter(|(i, _)| *i >= graph.shown_nodes)
                .peekable();
            if outside.peek().is_some() {
                ui.label("Perspective gaps outside the saved scope");
                for (index, message) in outside {
                    if ui
                        .link(format!("{} · {message}", graph.nodes[*index].id))
                        .clicked()
                    {
                        self.navigate(*index, Lens::All);
                    }
                }
            }
        }
    }

    fn show_community_legend(&mut self, ui: &mut Ui) {
        ui.checkbox(&mut self.show_areas, "Show community areas");
        ui.label("Outlines show extent. Counts include direct members in the current view.");
        let mut picked = None;
        for group in &self.visible.communities {
            let node = &self.graph.nodes[group.node];
            let title = format!("{} · {}", group.heading, group.members.len());
            let button = Button::selectable(
                self.selected == Some(Selection::Node(group.node)),
                RichText::new(title).color(community_color(group.number, ui.visuals().dark_mode)),
            )
            .truncate();
            if ui.add(button).on_hover_text(&node.id).clicked() {
                picked = Some(group.node);
            }
        }
        if let Some(node) = picked {
            self.inspect(Selection::Node(node));
            self.reveal_selected = true;
        }
    }

    fn open_overview(&mut self) {
        self.pane = Pane::Details;
        self.selected = None;
        self.reveal_selected = false;
    }

    fn show_details(&mut self, ui: &mut Ui) {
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
        if let Some((previous, id)) = self.inspector_scroll
            && previous != selection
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
        if let Ok(report) = &graph.gaps {
            for finding in report.findings.iter().filter(|f| f.target == node.id) {
                ui.label(gap_label(finding));
            }
        }
        self.show_knowledge_for(ui, &node.id);
        self.show_work(ui, Some(index));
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

    fn follow_node(&mut self, node: usize) {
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

    fn node_link(&mut self, ui: &mut Ui, index: usize) {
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

fn counted(number: usize, singular: &str) -> String {
    let suffix = if number == 1 { "" } else { "s" };
    format!("{number} {singular}{suffix}")
}

fn drawing_counts(fold: &FoldProjection) -> String {
    let internal = fold.glyphs.iter().map(|glyph| glyph.internal.len()).sum();
    format!(
        "{} · {} · {}",
        counted(fold.glyphs.len(), "figure"),
        counted(fold.bundles.len(), "bundle"),
        counted(internal, "internal edge")
    )
}

fn show_location(ui: &mut Ui, location: &gdd::bundle::Location) {
    ui.weak(format!("Model file: {}", location.file));
    ui.weak(format!("JSON Pointer: {}", location.pointer));
}

fn show_record_details(ui: &mut Ui, graph: &Graph, id: &str, details: &RecordDetails) {
    if graph.is_workspace()
        && let Some((_, record)) = details.references.first()
    {
        workspace_details::record(ui, record, details);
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

fn declared_text(value: Option<&Json>) -> String {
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

fn picker(ui: &mut Ui, label: &str, value: &str, width: f32, menu: impl FnOnce(&mut Ui)) {
    let choice = egui::ComboBox::from_id_salt(label)
        .width(width)
        .truncate()
        .selected_text((
            RichText::new(label).size(13.0).color(muted(ui)),
            bold(value, 14.0),
        ))
        .show_ui(ui, menu)
        .response;
    ui.ctx()
        .accesskit_node_builder(choice.id, |node| node.set_label(label));
    choice.on_hover_text(format!("{label} · {value}"));
}

fn filter_choice<'a>(
    ui: &mut Ui,
    label: &str,
    selected: &mut String,
    choices: impl Iterator<Item = &'a String>,
) -> bool {
    let mut changed = false;
    let value = if selected.is_empty() {
        "All".into()
    } else {
        selected.clone()
    };
    let width = match label {
        "Kind" => 122.0,
        "Relation" => 148.0,
        _ => 162.0,
    };
    picker(ui, label, &value, width, |ui| {
        changed |= ui
            .selectable_value(selected, String::new(), "All")
            .changed();
        for value in choices {
            if ui.selectable_label(selected == value, value).clicked() {
                selected.clone_from(value);
                changed = true;
            }
        }
    });
    changed
}

impl eframe::App for Viewer {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn keyboard_selection_during_layout_is_revealed_when_the_drawing_arrives() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/fragmented.gdd.yaml");
        let graph = Arc::new(Graph::load(&path).unwrap());
        let (sender, receiver) = mpsc::channel();
        let mut viewer = Viewer {
            work: progress::Tracker::new(None),
            filters: Filters::default(),
            visible: graph.visible(&Filters::default()),
            graph: Arc::clone(&graph),
            layout: LayoutState::Pending(receiver),
            pane: Pane::Nodes,
            camera: Camera::default(),
            show_areas: true,
            area_geometry: None,
            router: RouteWorker::default(),
            reveal_selected: false,
            filename: "fragmented.gdd.yaml".into(),
            selected: Some(Selection::Node(0)),
            inspector_scroll: None,
            folded: None,
            projection_text: None,
            save_dialog: None,
            saved_path: None,
            folded_layout: None,
        };
        let context = egui::Context::default();
        let frame = |viewer: &mut Viewer, events| {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            context
                .run_ui(input, |ui| viewer.show(ui))
                .textures_delta
                .clear();
        };
        let press = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        frame(&mut viewer, vec![press(Key::F, Modifiers::COMMAND)]);
        frame(&mut viewer, vec![egui::Event::Text("entity.note".into())]);
        frame(&mut viewer, vec![press(Key::Enter, Modifiers::NONE)]);
        assert!(matches!(viewer.layout, LayoutState::Pending(_)));
        assert_eq!(viewer.selected, Some(Selection::Node(1)));
        assert!(viewer.reveal_selected);

        sender.send(Layout::new(&graph)).unwrap();
        frame(&mut viewer, Vec::new());
        assert!(matches!(viewer.layout, LayoutState::Ready(_)));
        assert_eq!(viewer.filters.search, "entity.note");
        assert_eq!(viewer.selected, Some(Selection::Node(1)));
        assert!(!viewer.reveal_selected);
    }

    #[test]
    fn gap_navigation_reveals_only_in_scope_targets_and_preserves_pending_layout() {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/product/partial.gdd.json");
        let output = tempfile::tempdir().unwrap();
        let saved = output.path().join("partial.gddview");
        gdd::view::render_view(&path, &saved, &["step.reserve".into()]).unwrap();
        let graph = Arc::new(Graph::load(&saved).unwrap());
        let gaps = &graph.perspectives.as_ref().unwrap().gaps;
        assert_eq!(gaps.len(), 5);
        let step = gaps
            .iter()
            .find(|(i, _)| graph.nodes[*i].id == "step.reserve")
            .unwrap()
            .0;
        let entity = gaps
            .iter()
            .find(|(i, _)| graph.nodes[*i].id == "entity.reservation")
            .unwrap()
            .0;

        let (_sender, receiver) = mpsc::channel();
        let filters = Filters {
            lens: Lens::Components,
            kind: "component".into(),
            relation: "owns".into(),
            community: "absent".into(),
            search: "missing".into(),
            show_scenarios: false,
        };
        let mut viewer = Viewer {
            work: progress::Tracker::new(None),
            visible: graph.visible(&filters),
            graph,
            filters,
            layout: LayoutState::Pending(receiver),
            pane: Pane::Nodes,
            camera: Camera::default(),
            show_areas: true,
            area_geometry: None,
            router: RouteWorker::default(),
            reveal_selected: false,
            filename: "partial.gddview".into(),
            selected: None,
            inspector_scroll: None,
            folded: None,
            projection_text: None,
            save_dialog: None,
            saved_path: None,
            folded_layout: None,
        };
        viewer.navigate(entity, Lens::All);
        assert_eq!(viewer.selected, Some(Selection::Node(entity)));
        assert_eq!(viewer.filters.lens, Lens::Components);
        assert_eq!(viewer.filters.search, "missing");
        assert_eq!(viewer.filters.community, "absent");
        assert_eq!(viewer.filters.kind, "component");
        assert_eq!(viewer.filters.relation, "owns");
        assert!(!viewer.filters.show_scenarios);
        assert!(viewer.visible.nodes.is_empty() && !viewer.reveal_selected);
        viewer.navigate(step, Lens::All);
        assert_eq!(viewer.filters.lens, Lens::All);
        assert_eq!(viewer.selected, Some(Selection::Node(step)));
        assert!(!viewer.filters.narrowed());
        assert!(viewer.filters.show_scenarios);
        assert_eq!(viewer.visible.nodes, [step]);
        assert!(viewer.reveal_selected);
        viewer.navigate(step, Lens::Journey);
        assert_eq!(viewer.filters.lens, Lens::Journey);
        assert_eq!(viewer.selected, Some(Selection::Node(step)));
        assert_eq!(viewer.visible.nodes, [step]);
        assert!(matches!(viewer.layout, LayoutState::Pending(_)));
    }

    #[test]
    fn folded_layout_finishes_current_work_before_starting_latest_projection() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../conformance/fixtures/viewer-multigraph.json");
        let graph = Arc::new(Graph::load(&path).unwrap());
        let context = egui::Context::default();
        let visible = graph.visible(&Filters::default());
        let prior = Arc::new(visible.project(&graph, true));
        let (sender, receiver) = mpsc::channel();
        let mut viewer = Viewer {
            work: progress::Tracker::new(None),
            filters: Filters::default(),
            visible,
            graph,
            layout: LayoutState::Failed("Unfolded layout fixture".into()),
            pane: Pane::Nodes,
            camera: Camera::default(),
            show_areas: true,
            area_geometry: None,
            router: RouteWorker::default(),
            reveal_selected: false,
            filename: "fixture".into(),
            selected: None,
            inspector_scroll: None,
            folded: Some(Arc::clone(&prior)),
            projection_text: None,
            save_dialog: None,
            saved_path: None,
            folded_layout: Some((Arc::clone(&prior), LayoutState::Pending(receiver))),
        };
        for query in ["backend", "second", "community"] {
            viewer.filters.search = query.into();
            viewer.refresh();
            viewer.update_layout(&context);
            let (in_flight, state) = viewer.folded_layout.as_ref().unwrap();
            assert!(Arc::ptr_eq(&prior, in_flight));
            assert!(matches!(state, LayoutState::Pending(_)));
            assert!(viewer.current_layout().is_none());
        }

        sender.send(Err("Previous layout finished".into())).unwrap();
        viewer.update_layout(&context);
        let (latest, state) = viewer.folded_layout.take().unwrap();
        assert!(Arc::ptr_eq(&latest, viewer.folded.as_ref().unwrap()));
        let LayoutState::Pending(receiver) = state else {
            panic!("Expected latest layout worker")
        };
        assert!(receiver.recv().unwrap().is_ok());
        viewer.set_folded(false);
        assert!(matches!(
            viewer.current_layout(),
            Some(LayoutState::Failed(_))
        ));
    }

    #[test]
    fn layout_failure_and_disconnect_leave_the_pending_state() {
        let (sender, receiver) = mpsc::channel();
        let mut state = LayoutState::Pending(receiver);
        sender.send(Err("Invalid route".into())).unwrap();
        state.update();
        assert!(matches!(state, LayoutState::Failed(error) if error == "Invalid route"));

        let (sender, receiver) = mpsc::channel();
        let mut state = LayoutState::Pending(receiver);
        drop(sender);
        state.update();
        assert!(matches!(state, LayoutState::Failed(_)));
    }
}

#[cfg(test)]
mod frame_tests;
