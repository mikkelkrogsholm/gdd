//! Keep the model identity and the path back to progress in one place.
use super::{Ui, Viewer, egui};
use crate::design::{bold, color, dot, muted};
use egui::{Align, Color32, Layout, RichText, Stroke, vec2};
use gdd::work_overview::TargetState as State;

fn brand(ui: &mut Ui) {
    let (_, rect) = ui.allocate_space(vec2(32.0, 32.0));
    let paint = ui.painter();
    paint.rect_filled(rect, 9, Color32::from_rgb(15, 54, 74));
    let center = rect.center();
    let left = center + vec2(-7.0, 0.0);
    for dy in [-7.0, 7.0] {
        let right = center + vec2(7.0, dy);
        paint.line_segment([left, right], Stroke::new(1.7, Color32::WHITE));
        paint.circle_filled(right, 3.2, Color32::WHITE);
    }
    paint.circle_filled(left, 4.0, Color32::from_rgb(81, 227, 194));
}

impl Viewer {
    pub(super) fn navigation(&mut self, ui: &mut Ui, graph: Option<&egui::KeyboardShortcut>) {
        let wide = ui.available_width() >= 525.0;
        ui.horizontal(|ui| {
            ui.set_height(36.0);
            if wide || graph.is_none() {
                brand(ui);
            }
            if graph.is_some() {
                let title = self.graph.title();
                let file = &self.filename;
                let caption = if self.graph.is_workspace()
                    && let Some(hash) = file.strip_prefix("sha256:").and_then(|s| s.get(..12))
                {
                    format!("Workspace revision · {hash}")
                } else {
                    file.clone()
                };
                let reserved = match (self.work.has_progress(), wide) {
                    (true, true) => 406.0,
                    (true, false) => 186.0,
                    (false, true) => 154.0,
                    (false, false) => 0.0,
                };
                ui.vertical(|ui| {
                    ui.set_max_width((ui.available_width() - reserved).max(48.0));
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add(
                        egui::Label::new(bold(title, if wide { 20.0 } else { 16.0 })).truncate(),
                    )
                    .on_hover_text(title);
                    ui.add(
                        egui::Label::new(RichText::new(caption).small().color(muted(ui)))
                            .truncate(),
                    )
                    .on_hover_text(file);
                });
            } else {
                ui.label(bold("GDD", 19.0));
                if wide {
                    ui.add_space(5.0);
                    ui.separator();
                    ui.add_space(5.0);
                    ui.label(bold("Implementation progress", 15.0).color(muted(ui)));
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.work.has_progress() {
                    let (name, hint) = if self.work.open {
                        ("Open graph", "Return to the graph (Esc)")
                    } else {
                        ("Progress", "Follow implementation progress")
                    };

                    let button = crate::design::primary(ui, name, if wide { 110.0 } else { 96.0 });
                    let open = ui.add(button).on_hover_text(hint);
                    crate::design::focus_ring(ui, &open);
                    if open.clicked()
                        || (self.work.open
                            && ui.input(|input| input.key_pressed(egui::Key::Escape)))
                    {
                        self.work.open = !self.work.open;
                    }
                    if self.work.report.is_some() {
                        let live = self.work.updates.is_some();
                        let source = if !wide && !live {
                            "Saved"
                        } else {
                            self.work.source()
                        };
                        let fg = if live {
                            color(ui, State::Integrated)
                        } else {
                            muted(ui)
                        };
                        ui.add_space(if wide { 14.0 } else { 2.0 });
                        ui.label(bold(source, 14.0).color(fg));
                        dot(ui, fg);
                    }
                }
                if wide && let Some(shortcut) = graph {
                    self.save_button(ui, shortcut);
                }
            });
        });
    }
}
