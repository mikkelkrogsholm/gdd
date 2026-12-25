//! Change the question in the inspector while keeping the selected graph record and run.
use super::{Ui, Viewer, egui};
use crate::{design, model::ActionVerification};
use gdd::{pdd::Plan, report::CheckResult};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Tab {
    #[default]
    Model,
    Verify,
    Coordinate,
}

#[derive(Default)]
pub(super) struct Inspector {
    tab: Tab,
    // Check records can change without changing the model revision.
    verification: Option<(usize, ActionVerification)>,
}

impl Inspector {
    pub(super) fn invalidate_verification(&mut self) {
        self.verification = None;
    }

    pub(super) fn tabs(&mut self, ui: &mut Ui) -> bool {
        let previous = self.tab;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (tab, label, hint) in [
                (Tab::Model, "Model", "Inspect the contract and connections"),
                (
                    Tab::Verify,
                    "Verify",
                    "Inspect required checks and recorded evidence",
                ),
                (
                    Tab::Coordinate,
                    "Coordinate",
                    "Follow packages and blockers",
                ),
            ] {
                ui.selectable_value(&mut self.tab, tab, label)
                    .on_hover_text(hint);
            }
        });
        self.tab != previous
    }
}

impl Viewer {
    /// Return true when this tab replaces the usual model details.
    pub(super) fn show_action(&mut self, ui: &mut Ui, index: usize) -> bool {
        match self.action.tab {
            Tab::Model => return false,
            Tab::Verify => self.show_verification(ui, index),
            Tab::Coordinate if self.work.report.is_some() => self.show_work(ui, Some(index)),
            Tab::Coordinate if self.work.has_progress() => self.work.header(ui, true),
            Tab::Coordinate => {
                design::section(ui, "No run attached");
                if self.graph.input.artifact().is_some() {
                    ui.label("Open this view with --work REPORT.json to inspect saved progress.");
                } else {
                    ui.label("Open the model with --run DIR to follow a run or --work REPORT.json to inspect saved progress.");
                }
            }
        }
        true
    }

    fn show_verification(&mut self, ui: &mut Ui, index: usize) {
        let input = &self.graph.input;
        let id = &self.graph.nodes[index].id;
        let overview = input.overview();
        if self
            .action
            .verification
            .as_ref()
            .is_none_or(|(i, _)| *i != index)
        {
            self.action.verification =
                Some((index, input.verification(id, self.work.report.as_deref())));
        }
        let (_, verification) = self.action.verification.as_ref().unwrap();
        let profile = overview.project.get("verification_profile");
        if let Some(level) = verification.level {
            let origin = if profile.is_some_and(|p| p["overrides"].get(id).is_some()) {
                "Action override"
            } else {
                "Project default"
            };
            design::section(ui, format!("{origin} · {}", level.name()));
            ui.label(level.requirements());
        } else if profile.is_some() {
            ui.label("Verification level unavailable");
        }
        let gate = verification
            .plan
            .as_ref()
            .and_then(|p| p.as_ref().ok())
            .map_or(CheckResult::Unknown, |plan| plan.evidence_gate);
        design::section(ui, format!("Action PDD · {gate}"));
        if self.work.report.is_some() && self.work.updates.is_none() {
            ui.label("Saved package results are in Coordinate. They cannot verify current checks.");
        } else if let Some(work) = self.work.report.as_ref().map(|r| &r.overview)
            && work.plan_current
            && work.evidence_revision.as_ref() == Some(&work.code_revision)
            && work.packages.iter().any(|p| p.nodes.contains(id))
        {
            ui.label("Assessed code revision");
            ui.monospace(&work.code_revision);
        } else if verification.plan.is_some() {
            ui.label("No current host assessment for this action.");
        }
        ui.separator();
        design::section(ui, "Required methods");
        match &verification.plan {
            Some(Ok(plan)) => show_plan(ui, plan),
            Some(Err(error)) => {
                ui.label(format!("Check plans unavailable · {error}"));
            }
            None => {
                ui.label("Open the source model to see check plans. Saved views omit the records.");
            }
        }
        design::section(ui, "Model revision");
        ui.monospace(
            overview
                .snapshot
                .and_then(|s| s["revision"].as_str())
                .unwrap_or("Unresolved"),
        );
    }
}

fn show_plan(ui: &mut Ui, plan: &Plan) {
    if plan.model != CheckResult::Pass && plan.obligations.is_empty() {
        ui.label(format!("Model {} · check plans unavailable", plan.model));
        return;
    }
    if plan.obligations.is_empty() {
        ui.label("No blocking methods declared for this scope.");
    }
    for obligation in &plan.obligations {
        let title = format!("{} · {}", obligation.rule, obligation.method);
        egui::CollapsingHeader::new(title)
            .id_salt(("method", &plan.scope, &obligation.rule, &obligation.method))
            .show(ui, |ui| {
                ui.label(format!("Method result · {}", obligation.assessment.result));
                ui.label(&obligation.statement);
                if let Some(id) = &obligation.plan_id {
                    ui.monospace(id);
                } else {
                    ui.label("No unique current plan without host selection.");
                }
                if let Some(revision) = &obligation.check_revision {
                    ui.label("Check revision");
                    ui.monospace(revision);
                }
                if let Some(plan) = &obligation.plan
                    && let Some(controls) = plan["negative_controls"].as_array()
                {
                    for control in controls.iter().filter_map(|v| v.as_str()) {
                        ui.label(format!("Negative control · {control}"));
                    }
                }
            });
    }
    if !plan.gaps.is_empty() {
        ui.collapsing(format!("Planning gaps ({})", plan.gaps.len()), |ui| {
            for gap in &plan.gaps {
                ui.label(gap);
            }
        });
    }
}
