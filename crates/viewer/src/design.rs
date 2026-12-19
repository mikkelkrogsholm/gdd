//! Shared typography, colors and controls for every viewer entry point and popup.
mod kind;
use eframe::egui::{self, Ui};
use egui::{Color32, FontFamily, FontId, Frame, RichText, Stroke, TextStyle, vec2};
use gdd::work_overview::TargetState as State;
pub(crate) use kind::Kind;

const BODY: &str = "Lato";
const BOLD: &str = "Lato Bold";

pub(crate) fn install(context: &egui::Context) {
    context.all_styles_mut(configure);
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [
        (BODY, include_bytes!("../fonts/Lato-Regular.ttf").as_slice()),
        (BOLD, include_bytes!("../fonts/Lato-Bold.ttf").as_slice()),
    ] {
        let mut family = fonts.families[&FontFamily::Proportional].clone();
        family.insert(0, name.to_owned());
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_static(bytes).into());
        fonts.families.insert(FontFamily::Name(name.into()), family);
    }
    context.set_fonts(fonts);
}

pub(crate) fn bold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text)
        .size(size)
        .family(FontFamily::Name(BOLD.into()))
}

fn configure(style: &mut egui::Style) {
    for (role, size, face) in [
        (TextStyle::Body, 15.0, BODY),
        (TextStyle::Small, 13.0, BODY),
        (TextStyle::Button, 14.0, BOLD),
        (TextStyle::Heading, 19.0, BOLD),
    ] {
        style
            .text_styles
            .insert(role, FontId::new(size, FontFamily::Name(face.into())));
    }
    style.spacing.item_spacing = vec2(8.0, 5.0);
    style.spacing.interact_size.y = 26.0;
    style.spacing.button_padding = vec2(11.0, 5.0);
    let v = &mut style.visuals;
    let pair = |light, night| if v.dark_mode { night } else { light };
    let rgb = Color32::from_rgb;
    let ink = pair(rgb(21, 33, 55), rgb(238, 243, 250));
    v.widgets.noninteractive.fg_stroke.color = ink;
    v.widgets.active.fg_stroke.color = ink;
    v.weak_text_color = Some(pair(rgb(79, 98, 120), rgb(173, 189, 209)));
    v.faint_bg_color = pair(rgb(245, 248, 251), rgb(17, 24, 36));
    v.panel_fill = pair(Color32::WHITE, rgb(26, 36, 52));
    v.window_stroke = Stroke::new(1.0, pair(rgb(222, 229, 237), rgb(52, 67, 87)));
    v.hyperlink_color = pair(rgb(10, 87, 161), rgb(137, 196, 255));
    v.error_fg_color = crate::canvas::work_color(State::Blocked, v.dark_mode);
    v.selection.bg_fill = pair(rgb(219, 236, 255), rgb(40, 67, 100));
    v.selection.stroke.color = v.hyperlink_color;
    v.extreme_bg_color = v.faint_bg_color;
    v.window_fill = v.panel_fill;
    v.window_corner_radius = 14.into();
    v.menu_corner_radius = 9.into();
    v.widgets.noninteractive.bg_stroke = v.window_stroke;
    v.widgets.inactive.fg_stroke.color = ink;
    v.widgets.inactive.weak_bg_fill = v.panel_fill;
    v.widgets.inactive.bg_fill = v.faint_bg_color;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, pair(rgb(205, 216, 229), rgb(72, 90, 113)));
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, pair(rgb(93, 117, 146), rgb(149, 173, 201)));
    v.widgets.hovered.weak_bg_fill = v.faint_bg_color;
    v.widgets.hovered.fg_stroke.color = ink;
    v.widgets.open.weak_bg_fill = v.selection.bg_fill;
    v.widgets.active.weak_bg_fill = v.selection.bg_fill;
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = 8.into();
        w.expansion = 0.0;
    }
}

pub(crate) fn color(ui: &Ui, state: State) -> Color32 {
    let base = crate::canvas::work_color(state, ui.visuals().dark_mode);
    if ui.visuals().dark_mode {
        base
    } else {
        base.lerp_to_gamma(Color32::BLACK, 0.06)
    }
}

pub(crate) fn graph_spacing(ui: &mut Ui) {
    let style = ui.style_mut();
    style.spacing.button_padding = vec2(9.0, 5.0);
    style.spacing.item_spacing = vec2(8.0, 7.0);
    style.spacing.interact_size.y = 28.0;
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(14.0, FontFamily::Name(BODY.into())),
    );
}

pub(crate) fn primary(ui: &Ui, name: &str, width: f32) -> egui::Button<'static> {
    egui::Button::new(bold(name, 14.0).color(ui.visuals().panel_fill))
        .fill(ui.visuals().text_color())
        .corner_radius(8)
        .min_size(vec2(width, 36.0))
}

pub(crate) fn focus_ring(ui: &Ui, button: &egui::Response) {
    if button.has_focus() || button.hovered() {
        ui.painter().rect_stroke(
            button.rect.expand(3.0),
            10,
            Stroke::new(2.0, ui.visuals().hyperlink_color),
            egui::StrokeKind::Inside,
        );
    }
}

pub(crate) fn muted(ui: &Ui) -> Color32 {
    ui.visuals().weak_text_color()
}

pub(crate) fn tint(ui: &Ui, accent: Color32) -> Color32 {
    ui.visuals()
        .panel_fill
        .lerp_to_gamma(accent, if ui.visuals().dark_mode { 0.15 } else { 0.09 })
}

pub(crate) fn panel(ui: &Ui) -> Frame {
    Frame::new()
        .fill(ui.visuals().panel_fill)
        .stroke(ui.visuals().window_stroke)
        .corner_radius(14)
        .inner_margin(if ui.available_width() < 320.0 { 15 } else { 20 })
}

pub(crate) fn section(ui: &mut Ui, title: impl Into<String>) {
    ui.label(bold(title, 15.0));
}

pub(crate) fn divider(ui: &mut Ui) {
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), 1.0));
    ui.painter()
        .hline(rect.x_range(), rect.center().y, ui.visuals().window_stroke);
}

pub(crate) fn dot(ui: &mut Ui, accent: Color32) {
    let (_, space) = ui.allocate_space(vec2(8.0, 8.0));
    ui.painter().circle_filled(space.center(), 3.5, accent);
}

pub(crate) fn badge(ui: &mut Ui, text: &str, state: State) {
    let fg = color(ui, state);
    let text = egui::WidgetText::from(bold(text, 13.0).color(fg)).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        TextStyle::Body,
    );
    let size = text.size() + vec2(34.0, 8.0);
    ui.allocate_ui_with_layout(
        size,
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_size(size);
            ui.painter().rect_filled(ui.max_rect(), 14, tint(ui, fg));
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add_space(10.0);
            dot(ui, fg);
            ui.label(text);
        },
    );
}

/// Center the working area on wide monitors while keeping the scroll bar at the window edge.
pub(crate) fn content(ui: &mut Ui, render: impl FnOnce(&mut Ui)) {
    let width = ui.available_width();
    let inset = if width < 600.0 {
        14.0
    } else {
        32.0_f32.max((width - 1320.0) * 0.5)
    };
    let rect = ui.available_rect_before_wrap().shrink2(vec2(inset, 0.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        ui.set_width(rect.width());
        render(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Color32) -> f32 {
        let c = egui::Rgba::from(color);
        0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
    }

    fn check_contrast(text: Color32, background: Color32) {
        let (a, b) = (luminance(text), luminance(background));
        let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
        assert!(
            ratio >= 4.5,
            "{text:?} against {background:?} has contrast {ratio:.2}"
        );
    }

    #[test]
    fn graph_labels_and_progress_badges_are_legible_in_both_themes() {
        let ctx = egui::Context::default();
        install(&ctx);
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            ctx.set_theme(theme);
            let mut frame = ctx.run_ui(Default::default(), |ui| {
                let v = ui.visuals();
                assert_eq!(v.dark_mode, theme == egui::Theme::Dark);
                for bg in [v.panel_fill, v.faint_bg_color] {
                    for fg in [v.text_color(), muted(ui), v.hyperlink_color] {
                        check_contrast(fg, bg);
                    }
                }
                for kind in [
                    Kind::Component,
                    Kind::Action,
                    Kind::Actor,
                    Kind::Screen,
                    Kind::Rule,
                    Kind::Scenario,
                    Kind::Data,
                    Kind::Group,
                    Kind::Other,
                ] {
                    check_contrast(kind.color(ui), v.panel_fill);
                }
                for state in [
                    State::Assigned,
                    State::Review,
                    State::Blocked,
                    State::Waiting,
                    State::Ready,
                    State::Integrated,
                    State::Verified,
                    State::Unplanned,
                ] {
                    let fg = color(ui, state);
                    check_contrast(fg, tint(ui, fg));
                }
            });
            frame.textures_delta.clear();
        }
    }
}
