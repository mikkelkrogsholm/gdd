use super::{TargetState as State, Ui, Viewer, activity, egui};
use crate::design::{badge, bold, color, content, divider, muted, panel};
use egui::{Color32, Frame, Layout, Margin, RichText, Stroke, vec2};
use gdd::work_overview::{Progress, WorkOverview};
use std::f32::consts::TAU;

impl Viewer {
    fn toolbar(&mut self, ui: &mut Ui) {
        Frame::new()
            .fill(ui.visuals().panel_fill)
            .inner_margin(Margin::symmetric(0, 13))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                content(ui, |ui| self.navigation(ui, None));
            });
        let y = ui.cursor().top() - ui.spacing().item_spacing.y;
        ui.painter()
            .hline(ui.max_rect().x_range(), y, ui.visuals().window_stroke);
    }

    pub(in crate::viewer) fn show_progress(&mut self, ui: &mut Ui) {
        egui::CentralPanel::default().frame(Frame::NONE).show(ui, |ui| {
            ui.painter().rect_filled(ui.max_rect(), 0, ui.visuals().faint_bg_color);
            self.toolbar(ui);
            egui::ScrollArea::vertical().id_salt("progress").auto_shrink([false, false])
                .show(ui, |ui| content(ui, |ui| {
                    let wide = ui.available_width() >= 900.0;
                    let gap = if wide { 17.0 } else { 11.0 };
                    ui.add_space(gap);
                    if let Some(error) = &self.work.error {
                        panel(ui).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.heading("Progress unavailable");
                            ui.colored_label(ui.visuals().error_fg_color, error);
                            if self.work.updates.is_some() {
                                ui.label("Retrying every two seconds. Check the run files or reopen the graph if its model changed.");
                            }
                        });
                        return;
                    }
                    let Some(report) = self.work.report.clone() else { return };
                    let Some(p) = &report.progress else { return };
                    let work = &report.overview;
                    let title_size = if wide { 30.0 } else { 22.0 };
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().interact_size.y = title_size + 6.0;
                        ui.spacing_mut().item_spacing.x = 14.0;
                        ui.label(bold(self.graph.title(), title_size));
                        let (phase, state) = match work.run_phase.as_str() {
                            "active" if p.startup.as_ref().is_some_and(|s| s.blocked()) => ("Startup blocked", State::Blocked),
                            "active" if p.acceptance_pending => ("Awaiting acceptance", State::Review),
                            "active" => ("Active", State::Assigned),
                            "accepted" if self.work.updates.is_none() => ("Accepted at capture", State::Unplanned),
                            "accepted" if work.acceptance_current => ("Accepted", State::Verified),
                            "accepted" => ("Acceptance recorded", State::Unplanned),
                            "cancelled" => ("Cancelled", State::Blocked),
                            other => (other, State::Unplanned),
                        };
                        badge(ui, phase, state);
                    });
                    ui.label(RichText::new(&p.objective).color(muted(ui)));
                    activity::startup(ui, p);
                    ui.add_space(gap);
                    totals(ui, p, work, self.work.updates.is_none());
                    ui.add_space(gap);
                    if wide {
                        let width = ui.available_width();
                        let side = (width * 0.32).clamp(328.0, 408.0);
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 22.0;
                            ui.vertical(|ui| {
                                ui.set_width(width - side - 22.0);
                                ui.spacing_mut().item_spacing.x = 8.0;
                                self.packages(ui, p, work);
                            });
                            ui.vertical(|ui| {
                                ui.set_width(side);
                                ui.spacing_mut().item_spacing.x = 8.0;
                                activity::budget(ui, p);
                                activity::history(ui, p, work);
                            });
                        });
                    } else {
                        activity::budget(ui, p);
                        self.packages(ui, p, work);
                        ui.add_space(gap);
                        activity::history(ui, p, work);
                    }
                    ui.add_space(24.0);
                }));
        });
    }
}

fn totals(ui: &mut Ui, p: &Progress, work: &WorkOverview, saved: bool) {
    let compact = ui.available_width() < 780.0;
    panel(ui).inner_margin(if compact { 13 } else { 22 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let Some(g) = &p.graph else {
            ui.heading("Historical workplan");
            ui.label("The model or its checks changed. Rebuild the plan to see current graph progress.");
            return;
        };
        if g.total == 0 {
            ui.label("No implementation targets in this model.");
            return;
        }
        let packages = format!("{} of {} packages integrated", p.packages.integrated, p.packages.total);
        let evidence = if saved {
            "At report capture"
        } else if work.acceptance_current {
            "Acceptance current"
        } else if work.run_phase == "accepted" {
            "Evidence unconfirmed"
        } else if p.acceptance_pending {
            "Awaiting acceptance"
        } else if work.evidence_revision.is_none() {
            "No current evidence"
        } else {
            "Acceptance pending"
        };
        let measures = [
            ("Planned", g.planned, State::Review, "Targets in this run"),
            ("Integrated", g.integrated, State::Integrated, packages.as_str()),
            ("Verified", g.verified, State::Verified, evidence),
        ];
        ui.columns(3, |cols| {
            for (i, (name, n, state, detail)) in measures.into_iter().enumerate() {
                let col = &mut cols[i];
                let accent = color(col, state);
                let count = format!("{n} / {}", g.total);
                col.spacing_mut().item_spacing.y = 3.0;
                if compact {
                    col.vertical_centered(|ui| {
                        ring(ui, n, g.total, 54.0, accent);
                        ui.label(bold(name, 14.0));
                        ui.label(bold(count, 16.0));
                    });
                } else {
                    col.horizontal_top(|ui| {
                        if i > 0 {
                            let (_, line) = ui.allocate_space(vec2(1.0, 72.0));
                            ui.painter().vline(line.center().x, line.y_range(), ui.visuals().window_stroke);
                            ui.add_space(10.0);
                        }
                        ring(ui, n, g.total, 72.0, accent);
                        ui.add_space(8.0);
                        ui.vertical(|ui| {
                            ui.label(bold(name, 15.0).color(muted(ui)));
                            ui.label(bold(count, 24.0));
                            ui.label(RichText::new(detail).size(13.0).color(muted(ui)));
                        });
                    });
                }
            }
        });
        if compact {
            ui.add_space(6.0);
            divider(ui);
            ui.label(RichText::new(format!("{packages}  ·  {evidence}")).size(13.0).color(muted(ui)));
        }
    });
}

/// Keep the text meaningful at both boundaries, even with thousands of targets.
fn percentage(n: usize, total: usize) -> String {
    let percent = (n as u128 * 100 + total as u128 / 2) / total as u128;
    match percent {
        0 if n > 0 => "<1%".into(),
        100 if n < total => ">99%".into(),
        _ => format!("{percent}%"),
    }
}

fn ring(ui: &mut Ui, n: usize, total: usize, size: f32, accent: Color32) {
    let label = bold(percentage(n, total), if size < 60.0 { 13.0 } else { 16.0 });
    let rect = ui
        .allocate_ui_with_layout(
            vec2(size, size),
            Layout::centered_and_justified(egui::Direction::TopDown),
            |ui| ui.label(label),
        )
        .response
        .rect;
    let width = size * 0.095;
    let center = rect.center();
    let radius = (size - width) / 2.0;
    let paint = ui.painter();
    let point = |angle: f32| center + vec2(angle.sin(), -angle.cos()) * radius;
    let track = if n == total {
        accent
    } else {
        ui.visuals().window_stroke.color
    };
    let circle = (0..96).map(|i| point(TAU * i as f32 / 96.0)).collect();
    paint.add(egui::Shape::closed_line(circle, Stroke::new(width, track)));
    if n > 0 && n < total {
        let sweep = TAU * n as f32 / total as f32;
        let steps = (sweep * 14.0).ceil() as usize;
        let points = (0..=steps)
            .map(|i| point(sweep * i as f32 / steps as f32))
            .collect();
        paint.add(egui::Shape::line(points, Stroke::new(width, accent)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rings_never_round_partial_work_to_complete_or_empty() {
        for (n, total, expected) in [
            (0, 3, "0%"),
            (2, 3, "67%"),
            (1, 2000, "<1%"),
            (1999, 2000, ">99%"),
            (3, 3, "100%"),
        ] {
            assert_eq!(percentage(n, total), expected);
        }
    }
}
