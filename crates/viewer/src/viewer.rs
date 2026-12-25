mod action;
mod inspector;
mod knowledge;
mod navigation;
mod overview;
mod progress;
mod projection;
mod view_state;
mod work;
mod workspace_details;

use inspector::{declared_text, show_location};
use std::sync::{Arc, mpsc};
use std::thread;

use eframe::egui::{self, Button, Key, Modifiers, RichText, Ui};

use serde_json::Value as Json;

use crate::{
    canvas::{Camera, CommunityGeometry, Layout, RouteWorker, Scene, Zoom, community_color},
    design::{self, Kind, bold, muted},
    model::{Filters, FoldProjection, Graph, Lens, RecordDetails, Selection, Visible},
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
    action: action::Inspector,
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
            action: action::Inspector::default(),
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
        if self.work.poll(&self.graph) {
            self.action.invalidate_verification();
        }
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
            action: action::Inspector::default(),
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
            action: action::Inspector::default(),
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
            action: action::Inspector::default(),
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
