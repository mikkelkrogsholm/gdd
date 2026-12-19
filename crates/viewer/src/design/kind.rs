//! One set of visual cues for the list, the canvas and the inspector.
use super::tint;
use eframe::egui::{self, Color32, Rect, Stroke, Ui, vec2};

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Component,
    Action,
    Actor,
    Screen,
    Rule,
    Scenario,
    Data,
    Group,
    Other,
}

impl Kind {
    pub(crate) fn of(kind: &str) -> Self {
        match kind {
            "component" | "product" => Self::Component,
            "action" | "gdd.product.journey_step" => Self::Action,
            "actor" | "gdd.product.actor" => Self::Actor,
            "screen" => Self::Screen,
            "rule" | "requirement" => Self::Rule,
            "scenario" | "check" => Self::Scenario,
            "entity" | "data" | "machine" => Self::Data,
            "community" | "graph" => Self::Group,
            _ => Self::Other,
        }
    }

    pub(crate) fn color(self, ui: &Ui) -> Color32 {
        let (light, dark) = match self {
            Self::Component => ([37, 91, 178], [137, 189, 255]),
            Self::Actor => ([144, 72, 21], [247, 185, 132]),
            Self::Screen => ([12, 104, 151], [125, 209, 250]),
            Self::Action => ([5, 116, 111], [88, 216, 200]),
            Self::Rule => ([111, 69, 173], [203, 174, 255]),
            Self::Scenario => ([149, 83, 12], [255, 195, 106]),
            Self::Data => ([166, 60, 106], [255, 158, 200]),
            Self::Group => ([68, 87, 181], [163, 177, 255]),
            Self::Other => ([79, 98, 120], [173, 189, 209]),
        };
        let [r, g, b] = if ui.visuals().dark_mode { dark } else { light };
        Color32::from_rgb(r, g, b)
    }

    pub(crate) fn icon(self, size: f32) -> egui::Atom<'static> {
        egui::Atom::paint(vec2(size, size), move |ui, args| self.paint(ui, args.rect))
    }

    pub(crate) fn paint(self, ui: &Ui, rect: Rect) {
        let paint = ui.painter();
        let fg = self.color(ui);
        let unit = rect.width() / 24.0;
        let at = |(x, y): (f32, f32)| rect.center() + vec2(x, y) * unit;
        let stroke = Stroke::new((1.45 * unit).max(1.0), fg);
        paint.rect_filled(rect, 5, tint(ui, fg));
        let path = |points: &[(f32, f32)]| {
            for pair in points.windows(2) {
                paint.line_segment([at(pair[0]), at(pair[1])], stroke);
            }
        };
        match self {
            Self::Component => {
                path(&[
                    (0., -7.),
                    (6., -3.5),
                    (6., 3.5),
                    (0., 7.),
                    (-6., 3.5),
                    (-6., -3.5),
                    (0., -7.),
                ]);
                path(&[(-6., -3.5), (0., 0.), (6., -3.5)]);
                path(&[(0., 0.), (0., 7.)]);
            }
            Self::Action => path(&[
                (1.5, -7.),
                (-5., 1.),
                (-0.5, 1.),
                (-1.5, 7.),
                (5., -1.),
                (0.5, -1.),
                (1.5, -7.),
            ]),
            Self::Actor => {
                paint.circle_stroke(at((0., -3.5)), 3.0 * unit, stroke);
                path(&[
                    (-5., 6.),
                    (-5., 4.),
                    (-3., 2.),
                    (3., 2.),
                    (5., 4.),
                    (5., 6.),
                ]);
            }
            Self::Screen => {
                path(&[(-7., -5.), (7., -5.), (7., 4.), (-7., 4.), (-7., -5.)]);
                path(&[(-3., 7.), (3., 7.)]);
            }
            Self::Rule => {
                path(&[(-5., -6.), (5., -6.), (5., 6.), (-5., 6.), (-5., -6.)]);
                path(&[(-2.6, 0.), (-0.7, 2.), (2.6, -2.)]);
            }
            Self::Scenario => path(&[(-4., -6.), (6., 0.), (-4., 6.), (-4., -6.)]),
            Self::Data => {
                for y in [-4., 0., 4.] {
                    path(&[(-6., y - 1.), (0., y + 1.5), (6., y - 1.)]);
                }
            }
            Self::Group => {
                let nodes = [(5., -5.), (-5., 0.), (5., 5.)];
                path(&nodes);
                for node in nodes {
                    paint.circle_filled(at(node), 2.3 * unit, fg);
                }
            }
            Self::Other => path(&[(0., -6.), (6., 0.), (0., 6.), (-6., 0.), (0., -6.)]),
        }
    }
}
