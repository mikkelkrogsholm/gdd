//! Paint in screen space, using the same node bounds and edge paths as hit testing.
use super::{Pos2, Rect, Stroke, StrokeKind, TextFormat, Vec2, egui, work_color};
use crate::{
    design::{self, Kind},
    model::Node,
};
use egui::{Color32, TextStyle, Ui, vec2};
use gdd::work_overview::TargetState;

pub(super) fn grid(ui: &Ui, origin: Pos2) {
    let clip = ui.clip_rect();
    if !clip.is_positive() || !clip.is_finite() {
        return;
    }
    // Screen-space spacing keeps the canvas quiet at very low zoom.
    let step = 24.0_f32.max((clip.area() / 5_000.0).sqrt());
    let first = clip.min
        + vec2(
            (origin.x - clip.left()).rem_euclid(step),
            (origin.y - clip.top()).rem_euclid(step),
        );
    let ink = ui
        .visuals()
        .extreme_bg_color
        .lerp_to_gamma(design::muted(ui), 0.21);
    let mut y = first.y;
    while y < clip.bottom() {
        let mut x = first.x;
        while x < clip.right() {
            ui.painter().circle_filled(egui::pos2(x, y), 0.9, ink);
            x += step;
        }
        y += step;
    }
}

/// Keep route ports fixed and round community outlines all the way around.
/// The arc at a corner never consumes more than 40% of either adjoining line.
pub(super) fn soften(points: &[Pos2], closed: bool, radius: f32) -> Vec<Pos2> {
    let n = points.len();
    let mut path = Vec::with_capacity(n);
    for (index, &b) in points.iter().enumerate() {
        if !closed && (index == 0 || index + 1 == n) {
            path.push(b);
            continue;
        }
        let a = points[(index + n - 1) % n];
        let c = points[(index + 1) % n];
        let radius = radius.min(a.distance(b) * 0.4).min(b.distance(c) * 0.4);
        if radius < 1.0 {
            path.push(b);
            continue;
        }
        let start = b + (a - b).normalized() * radius;
        let end = b + (c - b).normalized() * radius;
        for i in 0..=5 {
            let t = i as f32 / 5.0;
            path.push(start.lerp(b, t).lerp(b.lerp(end, t), t));
        }
    }
    path
}

pub(super) struct Glyph<'a> {
    pub node: &'a Node,
    pub members: usize,
    pub state: Option<TargetState>,
    pub highlighted: bool,
}

impl Glyph<'_> {
    pub fn draw(&self, ui: &Ui, rect: Rect, zoom: f32) {
        let v = ui.visuals();
        let kind = Kind::of(&self.node.kind);
        let fg = kind.color(ui);
        let state = self.state.map(|s| work_color(s, v.dark_mode));
        let paint = ui.painter();
        let accent = v.selection.stroke.color;
        let stroke = if self.highlighted {
            Stroke::new(2.0, accent)
        } else {
            Stroke::new(
                1.0,
                v.panel_fill
                    .lerp_to_gamma(fg, if v.dark_mode { 0.52 } else { 0.32 }),
            )
        };
        let fill = if self.highlighted {
            v.selection.bg_fill
        } else if rect.height() < 15.0 {
            state
                .unwrap_or(fg)
                .lerp_to_gamma(v.panel_fill, (zoom * 1.6).min(0.55))
        } else {
            v.panel_fill
        };
        if zoom >= 0.4 {
            let shadow = if v.dark_mode {
                Color32::from_black_alpha(54)
            } else {
                Color32::from_rgba_unmultiplied(35, 52, 84, 17)
            };
            paint.rect_filled(rect.translate(vec2(0.0, 2.0)), 8, shadow);
        }
        paint.rect(rect, super::NODE_RADIUS, fill, stroke, StrokeKind::Inside);
        if zoom < 0.4 {
            if rect.height() >= 15.0 {
                kind.paint(
                    ui,
                    Rect::from_center_size(rect.center(), Vec2::splat(rect.height() - 2.0)),
                );
                if let Some(color) = state {
                    paint.circle_filled(rect.right_center() - vec2(7.0, 0.0), 2.5, color);
                }
            }
            return;
        }
        if let Some(color) = state {
            paint.rect_filled(
                Rect::from_center_size(
                    rect.left_center() + vec2(2.0, 0.0),
                    vec2(3.0, rect.height() * 0.54),
                ),
                2,
                color,
            );
        }
        if self.node.open_gaps > 0 {
            paint.circle(
                rect.right_top() + vec2(-3.0, 3.0),
                4.0,
                work_color(TargetState::Waiting, v.dark_mode),
                Stroke::new(1.25, v.panel_fill),
            );
        }
        let detailed = rect.height() >= 38.0;
        // In a short card the icon can stand in for an ID's type prefix.
        // Leave declared titles and unfamiliar prefixes intact.
        let short = self.node.id.split_once('.').filter(|(prefix, name)| {
            zoom < 0.7
                && !self.node.has_label
                && self.members == 1
                && !name.is_empty()
                && (*prefix == self.node.kind
                    || matches!(
                        (*prefix, self.node.kind.as_str()),
                        ("step", "gdd.product.journey_step") | ("actor", "gdd.product.actor")
                    ))
        });
        let inset = if detailed { 12.0 * zoom } else { 6.0 };
        let icon = if detailed { 30.0 * zoom } else { 17.0 };
        let mut left = rect.left() + inset;
        let with_icon = detailed || short.is_some();
        if with_icon {
            kind.paint(
                ui,
                Rect::from_center_size(
                    egui::pos2(left + icon / 2.0, rect.center().y),
                    Vec2::splat(icon),
                ),
            );
            left += icon + 9.0 * zoom;
        }
        let width = (rect.right() - left - inset * 0.72).max(1.0);
        let layout = |value: &str, size: f32, weight: TextStyle, ink, rows| {
            let mut font = weight.resolve(ui.style());
            font.size = size;
            let mut job = egui::text::LayoutJob::single_section(
                value.to_owned(),
                TextFormat::simple(font, ink),
            );
            job.wrap.max_width = width;
            job.wrap.max_rows = rows;
            job.wrap.break_anywhere = rows == 1;
            paint.layout_job(job)
        };
        let draw = |label: std::sync::Arc<egui::Galley>, y: f32, ink| {
            let x = if with_icon {
                left
            } else {
                rect.center().x - label.size().x / 2.0
            };
            paint.galley(egui::pos2(x, y - label.size().y * 0.5), label, ink);
        };
        let mid = rect.center().y;
        // A long declared title can use the caption row. Keep counts and
        // progress when those are present, including on folded figures.
        let wrap = self.members == 1 && self.state.is_none() && self.node.has_label;
        let title = layout(
            short.map_or(self.node.label.as_str(), |(_, name)| name),
            (16.0 * zoom).max(11.0),
            TextStyle::Heading,
            v.strong_text_color(),
            if wrap { 2 } else { 1 },
        );
        let caption = (detailed || self.members > 1) && title.rows.len() == 1;
        let dy = if caption { (9.5 * zoom).max(6.4) } else { 0.0 };
        draw(title, mid - dy, v.strong_text_color());
        if caption {
            let detail = if self.members > 1 {
                format!("{} nodes", self.members)
            } else if let Some(s) = self.state {
                s.label().to_owned()
            } else {
                let kind = self.node.kind.rsplit('.').next().unwrap_or_default();
                let mut chars = kind.chars();
                chars
                    .next()
                    .map(|c| format!("{}{}", c.to_uppercase(), chars.as_str().replace('_', " ")))
                    .unwrap_or_default()
            };
            let ink = state.unwrap_or(fg);
            draw(
                layout(&detail, (13.0 * zoom).max(10.0), TextStyle::Button, ink, 1),
                mid + dy,
                ink,
            );
        }
    }
}
