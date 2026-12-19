use super::{TargetState as State, Ui, Viewer, egui};
use crate::design::{badge, bold, color, divider, muted, panel, tint};
use crate::viewer::Lens;
use egui::{Button, RichText, Stroke, vec2};
use gdd::work_overview::{Progress, WorkOverview, WorkPackage};

fn filters(ui: &mut Ui, current: &mut Option<State>, p: &Progress) {
    let c = &p.packages;
    let unplanned = p
        .graph
        .as_ref()
        .map_or(0, |g| g.total.saturating_sub(g.planned));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (state, count) in [
            (None, c.total),
            (Some(State::Blocked), c.blocked),
            (Some(State::Assigned), c.assigned),
            (Some(State::Review), c.review),
            (Some(State::Ready), c.ready),
            (Some(State::Waiting), c.waiting),
            (Some(State::Integrated), c.integrated),
            (Some(State::Unplanned), unplanned),
        ] {
            let selected = *current == state;
            if state.is_some() && count == 0 && !selected {
                continue;
            }
            let name = state.map_or("All", State::label);
            let accent = color(ui, State::Ready);
            let text = bold(format!("{name}  {count}"), 14.0).color(if selected {
                accent
            } else {
                muted(ui)
            });
            let mut button = Button::selectable(selected, text)
                .corner_radius(8)
                .min_size(vec2(0.0, 31.0));
            if selected {
                button = button
                    .fill(tint(ui, accent))
                    .stroke(Stroke::new(1.0, accent));
            }
            let response = ui.add(button);
            if response.clicked() {
                *current = state;
            }
            if response.has_focus() {
                ui.painter().rect_stroke(
                    response.rect.expand(2.0),
                    9,
                    Stroke::new(2.0, ui.visuals().hyperlink_color),
                    egui::StrokeKind::Inside,
                );
            }
        }
    });
}

fn package_heading(ui: &mut Ui, title: &str, state: State) {
    if ui.available_width() > 425.0 {
        ui.horizontal(|ui| {
            let space = ui.available_width() - 115.0;
            ui.vertical(|ui| {
                ui.set_width(space);
                ui.label(bold(title, 17.0));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                badge(ui, state.label(), state);
            });
        });
    } else {
        badge(ui, state.label(), state);
        ui.label(bold(title, 16.0));
    }
}

fn assignment(ui: &mut Ui, pkg: &WorkPackage, state: State, agent: Option<&String>) {
    if agent.is_some()
        || pkg.attempt.is_some()
        || (pkg.verification.is_some() && state != State::Verified)
    {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().interact_size.y = 18.0;
            if let Some(name) = agent {
                ui.label(bold(format!("Agent  {name}"), 13.0).color(muted(ui)));
                if pkg.attempt.is_some() {
                    ui.label(RichText::new("·").color(muted(ui)));
                }
            }
            if let Some(attempt) = &pkg.attempt {
                ui.label(
                    RichText::new(format!("Attempt  {attempt}"))
                        .size(13.0)
                        .color(muted(ui)),
                );
            }
            if let Some(result) = pkg.verification
                && state != State::Verified
            {
                ui.label(bold(format!("Checks {result}"), 13.0));
            }
        });
    }
}

impl Viewer {
    fn target_index(&self, id: &str) -> Option<usize> {
        self.graph
            .actions
            .get(id)
            .copied()
            .or_else(|| self.graph.nodes.iter().position(|node| node.id == id))
    }

    fn target(&self, ui: &mut Ui, id: &str, package: Option<&str>, picked: &mut Option<usize>) {
        let Some(index) = self.target_index(id) else {
            ui.monospace(id);
            return;
        };
        let node = &self.graph.nodes[index];
        ui.horizontal_wrapped(|ui| {
            if let Some(pkg) = package {
                ui.label(RichText::new(pkg).size(14.0).color(muted(ui)));
                ui.label(RichText::new("→").color(muted(ui)));
            }
            let link = ui
                .link(bold(id, 14.0))
                .on_hover_text("Inspect this node in the graph");
            if link.clicked() {
                *picked = Some(index);
            }
            if package.is_none() && !node.description.is_empty() {
                ui.label(RichText::new(&node.description).size(14.0).color(muted(ui)));
            }
        });
    }

    pub(super) fn packages(&mut self, ui: &mut Ui, p: &Progress, work: &WorkOverview) {
        let mut picked = None;
        panel(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading("Work packages");
            ui.add_space(5.0);
            filters(ui, &mut self.work.filter, p);
            ui.add_space(8.0);
            let mut shown = 0;
            if self.work.filter == Some(State::Unplanned) {
                divider(ui);
                ui.add_space(8.0);
                ui.label("Graph targets outside this run");
                if let Some(g) = &p.graph {
                    for (id, state) in &g.targets {
                        if *state == State::Unplanned {
                            shown += 1;
                            self.target(ui, id, None, &mut picked);
                        }
                    }
                }
            } else {
                let mut list = work.packages.iter().collect::<Vec<_>>();
                list.sort_by_key(|pkg| State::package(pkg));
                for pkg in list {
                    let state = State::package(pkg);
                    if self.work.filter.is_some_and(|s| {
                        s != state && !(state == State::Verified && s == State::Integrated)
                    }) {
                        continue;
                    }
                    if shown > 0 {
                        ui.add_space(7.0);
                    }
                    shown += 1;
                    divider(ui);
                    ui.add_space(8.0);
                    ui.push_id(&pkg.id, |ui| {
                        let agent = p.focus.as_ref().and_then(|f| f.agents.get(&pkg.id));
                        // A single short description can identify the task. Composite
                        // packages keep each description alongside its own node.
                        let title = match pkg.scope.as_slice() {
                            [id] => self
                                .target_index(id)
                                .map(|i| self.graph.nodes[i].description.trim())
                                .filter(|s| !s.is_empty() && s.len() <= 120),
                            _ => None,
                        };
                        package_heading(ui, title.unwrap_or(&pkg.id), state);
                        for id in &pkg.scope {
                            self.target(ui, id, title.map(|_| pkg.id.as_str()), &mut picked);
                        }
                        assignment(ui, pkg, state, agent);
                        for action in p.evidence_actions(pkg) {
                            ui.label(RichText::new(action.label()).size(13.0).color(muted(ui)));
                        }
                        for reason in &pkg.blockers {
                            ui.label(bold(reason, 14.0).color(color(ui, state)));
                        }
                    });
                }
            }
            if shown == 0 {
                ui.label(if self.work.filter.is_some() {
                    "Nothing in this group. Select All to see other packages."
                } else {
                    "No work packages in this report."
                });
            }
        });
        if let Some(index) = picked {
            self.work.open = false;
            self.navigate(index, Lens::All);
        }
    }
}
