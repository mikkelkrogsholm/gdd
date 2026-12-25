//! Keep live work separate from the layout so updates never reset navigation.
use super::{Arc, Graph, Ui, Viewer, egui, mpsc};
use crate::design;
use gdd::work_overview::{GraphProgress, TargetState, WorkReport};
use std::path::Path;
use std::time::Duration;

mod activity;
mod board;
mod packages;

type Update = Result<WorkReport, String>;

pub(super) struct Tracker {
    pub(super) report: Option<Arc<WorkReport>>,
    pub(super) open: bool,
    pub(super) updates: Option<mpsc::Receiver<Update>>,
    error: Option<String>,
    filter: Option<TargetState>,
}

impl Tracker {
    pub(super) fn new(report: Option<WorkReport>) -> Self {
        Self {
            report: report.map(Arc::new),
            open: false,
            updates: None,
            error: None,
            filter: None,
        }
    }

    pub(super) fn graph(&self) -> Option<&GraphProgress> {
        self.report.as_ref()?.progress.as_ref()?.graph.as_ref()
    }

    pub(super) fn has_progress(&self) -> bool {
        self.report.as_ref().is_some_and(|r| r.progress.is_some()) || self.error.is_some()
    }

    pub(super) fn poll(&mut self, graph: &Graph) -> bool {
        let Some(rx) = &self.updates else {
            return false;
        };
        let update = match rx.try_recv() {
            Ok(update) => update,
            Err(mpsc::TryRecvError::Empty) => return false,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.updates = None;
                Err("The monitor stopped. Reopen this run to resume.".into())
            }
        };
        match update.and_then(|report| graph.check_work_report(&report).map(|()| report)) {
            Ok(report) => {
                self.report = Some(Arc::new(report));
                self.error = None;
            }
            Err(error) => {
                self.report = None;
                self.error = Some(error);
            }
        }
        true
    }

    pub(super) fn source(&self) -> &'static str {
        if self.updates.is_some() {
            "Live"
        } else {
            "Saved report"
        }
    }

    pub(super) fn header(&self, ui: &mut Ui, compact: bool) {
        if let Some(error) = &self.error {
            ui.colored_label(
                ui.visuals().error_fg_color,
                format!("Progress unavailable · {error}"),
            );
            return;
        }
        let Some(p) = self.report.as_ref().and_then(|r| r.progress.as_ref()) else {
            return;
        };
        ui.horizontal_wrapped(|ui| {
            if let Some(g) = self.graph() {
                ui.label(design::bold(
                    format!("{}/{} integrated", g.integrated, g.total),
                    14.0,
                ));
                ui.label(
                    design::bold(format!("{} verified", g.verified), 14.0).color(design::muted(ui)),
                );
            } else {
                ui.label("Historical workplan");
            }
            if !compact {
                let c = &p.packages;
                for (state, n) in [
                    (TargetState::Assigned, c.assigned),
                    (TargetState::Review, c.review),
                    (TargetState::Ready, c.ready),
                    (TargetState::Waiting, c.waiting),
                    (TargetState::Blocked, c.blocked),
                ] {
                    if n > 0 {
                        design::badge(ui, &format!("{} {n}", state.label()), state);
                    }
                }
            }
        });
    }
}

impl Viewer {
    pub(crate) fn watch_work(
        &mut self,
        model: &Path,
        run: &Path,
        host: Option<&Path>,
        context: egui::Context,
    ) -> std::io::Result<()> {
        let (model, run, host) = (model.to_owned(), run.to_owned(), host.map(Path::to_owned));
        let (send, recv) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("work-monitor".into())
            .spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_secs(2));
                    let report = WorkReport::read_for_inspection(&model, &run, host.as_deref())
                        .map_err(|e| e.to_string());
                    if send.send(report).is_err() {
                        break;
                    }
                    context.request_repaint();
                }
            })?;
        self.work.updates = Some(recv);
        self.work.open = true;
        Ok(())
    }
}
