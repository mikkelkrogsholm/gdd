use super::{TargetState as State, Ui, egui};
use crate::design::{bold, color, divider, dot, muted, panel, tint};
use egui::{RichText, vec2};
use gdd::work_overview::{Progress, WorkOverview};

fn grouped(n: u64) -> String {
    let mut digits = n.to_string();
    for i in (1..digits.len().saturating_sub(2)).rev().step_by(3) {
        digits.insert(i, ',');
    }
    digits
}

fn heading(ui: &mut Ui, title: &str, detail: String) {
    let label = RichText::new(detail).size(13.0).color(muted(ui));
    if ui.available_width() >= 270.0 {
        ui.horizontal(|ui| {
            ui.heading(title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(label)
            });
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            ui.heading(title);
            ui.label(label);
        });
    }
}

pub(super) fn startup(ui: &mut Ui, p: &Progress) {
    let Some(startup) = &p.startup else {
        return;
    };
    if startup.blocked() {
        panel(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(bold(startup.label(), 16.0).color(color(ui, State::Blocked)));
            for check in startup.checks.iter().filter(|check| check.status != "pass") {
                ui.label(format!("{} · {}", check.id, check.reason));
            }
        });
    } else {
        ui.label(RichText::new(startup.label()).size(13.0).color(muted(ui)));
    }
}

pub(super) fn budget(ui: &mut Ui, p: &Progress) {
    if let Some(error) = &p.focus_error {
        ui.colored_label(
            ui.visuals().error_fg_color,
            format!("Focus status incomplete · {error}"),
        );
        ui.add_space(10.0);
    }
    let Some(m) = &p.focus else {
        return;
    };
    panel(ui).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let settled = color(ui, State::Assigned);
        let held = color(ui, State::Waiting);
        heading(
            ui,
            "Focus budget",
            format!("{} of {} attempts", m.attempts, m.max_attempts),
        );
        ui.add_space(5.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().interact_size.y = 28.0;
            ui.label(bold(grouped(m.settled_tokens), 23.0).color(settled));
            ui.label(
                RichText::new(format!("/ {} tokens settled", grouped(m.total_tokens)))
                    .size(15.0)
                    .color(muted(ui)),
            );
        });
        let (_, bar) = ui.allocate_space(vec2(ui.available_width(), 8.0));
        let paint = ui.painter();
        paint.rect_filled(bar, 4, ui.visuals().window_stroke.color);
        let committed = m.settled_tokens.saturating_add(m.held_tokens);
        for (n, accent) in [(committed, held), (m.settled_tokens, settled)] {
            if n > 0 && m.total_tokens > 0 {
                let fraction = n.min(m.total_tokens) as f32 / m.total_tokens as f32;
                let mut part = bar;
                part.set_width((bar.width() * fraction).max(1.0));
                paint.rect_filled(part, 4, accent);
            }
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().interact_size.y = 17.0;
            ui.spacing_mut().item_spacing.x = 5.0;

            dot(ui, held);
            ui.label(bold(format!("{} held", grouped(m.held_tokens)), 13.0).color(held));
            ui.add_space(6.0);
            if m.status != "reconcile" {
                let remaining = m.total_tokens.saturating_sub(committed);
                ui.label(
                    RichText::new(format!("{} left", grouped(remaining)))
                        .size(13.0)
                        .color(muted(ui)),
                );
            }
        });
        let status = match m.status.as_str() {
            "reconcile" => Some(("Unknown usage · review required", State::Blocked)),
            "unsettled" => Some(("Waiting for final usage", State::Waiting)),
            "deadline" => Some(("Deadline reached", State::Blocked)),
            "budget" => Some(("No further attempt fits", State::Waiting)),
            _ => None,
        };
        if let Some((msg, state)) = status {
            ui.label(RichText::new(msg).size(13.0).color(color(ui, state)));
        }
        if let Some(reason) = &m.lead_decision {
            ui.label(bold("Lead decision required", 13.0).color(color(ui, State::Review)));
            ui.label(reason);
        }
    });
    ui.add_space(12.0);
}

fn event(kind: &str) -> (&str, State) {
    match kind {
        "dispatch" => ("Assigned", State::Assigned),
        "integrate" => ("Integrated", State::Integrated),
        "submit" => ("Submitted", State::Review),
        "block" => ("Blocked", State::Blocked),
        "retry" => ("Retried", State::Waiting),
        "accept" => ("Run accepted", State::Verified),
        "cancel" => ("Run cancelled", State::Blocked),
        "resume" => ("Run resumed", State::Ready),
        other => (other, State::Unplanned),
    }
}

pub(super) fn history(ui: &mut Ui, p: &Progress, work: &WorkOverview) {
    panel(ui).show(ui, |ui| {
        ui.set_width(ui.available_width());
        heading(
            ui,
            "Recent activity",
            format!("{} journal events", p.event_count),
        );
        ui.add_space(10.0);
        let mut previous = None;
        for change in &p.recent {
            let (action, state) = event(&change.event);
            ui.horizontal_top(|ui| {
                let (_, space) = ui.allocate_space(vec2(16.0, 18.0));
                let point = space.center();
                let paint = ui.painter();
                if let Some(start) = previous {
                    paint.vline(point.x, start..=(point.y - 7.0), ui.visuals().window_stroke);
                }
                previous = Some(point.y + 7.0);
                let fg = color(ui, state);
                paint.circle_filled(point, 7.0, tint(ui, fg));
                paint.circle_filled(point, 3.5, fg);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.spacing_mut().interact_size.y = 18.0;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(bold(action, 14.0));
                        if let Some(id) = &change.package {
                            ui.label(RichText::new(id).size(14.0));
                        }
                    });
                    let mut detail = format!("#{}", change.sequence);
                    if let Some(attempt) = &change.attempt {
                        detail.push_str("  ·  ");
                        detail.push_str(attempt);
                    }
                    ui.label(RichText::new(detail).size(13.0).color(muted(ui)));
                });
            });
            ui.add_space(4.0);
        }
        if p.recent.is_empty() {
            ui.label("No events recorded yet.");
        }
        divider(ui);
        ui.collapsing("Revisions", |ui| {
            for (name, rev) in [
                ("Model", &work.plan_spec_revision),
                ("Code", &work.code_revision),
                ("Journal", &work.run_revision),
            ] {
                ui.label(bold(name, 14.0));
                ui.monospace(rev);
            }
        });
    });
}
