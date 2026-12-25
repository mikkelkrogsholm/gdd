//! A read-only view over one capture. Package filters never change the graph denominator.
use super::{
    Bundle, CheckResult, EvidenceAction, EvidenceHints, Value, WorkOverview, WorkPackage, capture,
    get, items, render_work_overview, string, strings,
};
use crate::focus::Meter;
use crate::workflow_run::Journal;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::io;
use std::path::Path;
use std::sync::Arc;

/// An additive wire extension. Old captures still load without progress.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkReport {
    #[serde(flatten)]
    pub overview: WorkOverview,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<Progress>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Progress {
    pub objective: String,
    pub packages: PackageCounts,
    pub graph: Option<GraphProgress>,
    pub event_count: usize,
    pub recent: Vec<Change>,
    pub focus: Option<Meter>,
    pub focus_error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub startup: Option<Startup>,
    #[serde(default)]
    pub acceptance_pending: bool,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    evidence_hints: EvidenceHints,
    // A report on disk cannot provide trusted inputs for a new assessment.
    #[serde(skip)]
    inspection: Option<Arc<Inspection>>,
}

struct Inspection {
    bundle: Bundle,
    context: Option<Value>,
}

impl std::fmt::Debug for Inspection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Inspection").finish_non_exhaustive()
    }
}

impl Progress {
    pub fn evidence_hint(&self, package: &WorkPackage, index: usize) -> Option<EvidenceAction> {
        self.evidence_hints
            .get(&package.id)?
            .get(index)
            .copied()
            .flatten()
    }

    pub fn evidence_actions(&self, package: &WorkPackage) -> BTreeSet<EvidenceAction> {
        if package.phase == "integrated" && package.verification.is_none() {
            return [EvidenceAction::AttestEvidence].into();
        }
        self.evidence_hints
            .get(&package.id)
            .into_iter()
            .flatten()
            .flatten()
            .copied()
            .collect()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Startup {
    format: String,
    pub workflow_revision: String,
    pub code_revision: String,
    pub status: String,
    pub checks: Vec<StartupCheck>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StartupCheck {
    pub id: String,
    pub status: String,
    #[serde(default)]
    pub reason: String,
}

impl Startup {
    fn read(run: &Path, work: &WorkOverview) -> io::Result<Option<Self>> {
        let raw = match std::fs::read(run.join("local-host/preflight.json")) {
            Ok(raw) => raw,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let startup: Self = serde_json::from_slice(&raw)?;
        Ok((startup.format == "gdd-focus-preflight/0.1"
            && matches!(startup.status.as_str(), "ready" | "preflight_blocked")
            && work.plan_current
            && startup.workflow_revision == work.run_revision
            && startup.code_revision == work.code_revision)
            .then_some(startup))
    }

    pub fn blocked(&self) -> bool {
        self.status == "preflight_blocked"
    }

    pub fn label(&self) -> &'static str {
        if self.blocked() {
            "Focus startup blocked"
        } else {
            "Last Focus startup check passed"
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Change {
    pub sequence: usize,
    pub event: String,
    pub package: Option<String>,
    pub attempt: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct PackageCounts {
    pub total: usize,
    pub ready: usize,
    pub waiting: usize,
    pub assigned: usize,
    pub blocked: usize,
    pub review: usize,
    pub integrated: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GraphProgress {
    pub total: usize,
    pub planned: usize,
    pub integrated: usize,
    pub verified: usize,
    pub targets: BTreeMap<String, TargetState>,
}

// The earliest state wins across packages for the same target. In particular
// one integration cannot mask another assignment that still needs attention.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TargetState {
    Blocked,
    Assigned,
    Review,
    Ready,
    Waiting,
    Integrated,
    Verified,
    Unplanned,
}

impl TargetState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Blocked => "Blocked",
            Self::Assigned => "Assigned",
            Self::Review => "In review",
            Self::Ready => "Ready",
            Self::Waiting => "Waiting",
            Self::Integrated => "Integrated",
            Self::Verified => "Verified",
            Self::Unplanned => "Unplanned",
        }
    }

    pub fn package(p: &WorkPackage) -> Self {
        match p.phase.as_str() {
            "dispatched" => Self::Assigned,
            "submitted" => Self::Review,
            "integrated" if p.verification == Some(CheckResult::Pass) => Self::Verified,
            "integrated" => Self::Integrated,
            "blocked" => Self::Blocked,
            "pending" if p.available => Self::Ready,
            _ => Self::Waiting,
        }
    }
}

impl PackageCounts {
    fn new(report: &WorkOverview) -> Self {
        let mut counts = Self {
            total: report.packages.len(),
            ..Default::default()
        };
        for package in &report.packages {
            match TargetState::package(package) {
                TargetState::Assigned => counts.assigned += 1,
                TargetState::Review => counts.review += 1,
                TargetState::Integrated | TargetState::Verified => counts.integrated += 1,
                TargetState::Blocked => counts.blocked += 1,
                TargetState::Ready => counts.ready += 1,
                _ => counts.waiting += 1,
            }
        }
        counts
    }
}

impl GraphProgress {
    fn new(bundle: &Bundle, overview: &WorkOverview, plan: &Value) -> Self {
        let mut targets: BTreeMap<_, _> = bundle
            .nodes()
            .filter(|n| !matches!(string(n.value, "kind"), "scenario" | "rule" | "community"))
            .map(|n| (n.id.to_owned(), TargetState::Unplanned))
            .collect();
        // Owners group their contents. An empty component remains an explicit goal.
        let owners: BTreeSet<_> = bundle
            .model_edges()
            .filter(|edge| {
                string(edge.value, "relation") == "owned_by"
                    && targets.contains_key(string(edge.value, "from"))
            })
            .map(|edge| string(edge.value, "to"))
            .collect();
        for n in bundle.nodes() {
            if string(n.value, "kind") == "component" && owners.contains(n.id) {
                targets.remove(n.id);
            }
        }
        let packages: BTreeMap<_, _> = overview
            .packages
            .iter()
            .map(|p| (p.id.as_str(), TargetState::package(p)))
            .collect();
        for packet in items(plan, "packages") {
            let state = packages[string(packet, "id")];
            for target in strings(packet, "implementation_targets") {
                if let Some(slot) = targets.get_mut(target) {
                    *slot = (*slot).min(state);
                }
            }
        }
        let verified = targets
            .values()
            .filter(|&&s| s == TargetState::Verified)
            .count();
        let integrated = verified
            + targets
                .values()
                .filter(|&&s| s == TargetState::Integrated)
                .count();
        Self {
            total: targets.len(),
            planned: targets
                .values()
                .filter(|&&s| s != TargetState::Unplanned)
                .count(),
            integrated,
            verified,
            targets,
        }
    }
}

fn changes(journal: &Journal) -> Vec<Change> {
    journal
        .receipts()
        .iter()
        .enumerate()
        .rev()
        .take(6)
        .map(|(index, receipt)| {
            let event = get(receipt, "event").expect("validated event");
            Change {
                sequence: index + 1,
                event: string(event, "type").into(),
                package: get(event, "package").map(|_| string(event, "package").to_owned()),
                attempt: get(event, "attempt").map(|_| string(event, "attempt").to_owned()),
            }
        })
        .collect()
}

pub fn work_report(model: &Path, run: &Path, host: Option<&Value>) -> io::Result<WorkReport> {
    report(model, run, host, false)
}

fn report(model: &Path, run: &Path, host: Option<&Value>, inspect: bool) -> io::Result<WorkReport> {
    let (mut overview, journal, bundle, evidence_hints) = capture(model, run, host)?;
    let plan = journal.plan();
    let (focus, mut focus_error) = match Meter::read(run, &journal) {
        Ok(meter) => (meter, None),
        Err(e) => (None, Some(e.to_string())),
    };
    if let Some(meter) = &focus {
        for package in &mut overview.packages {
            if package.phase == "pending"
                && let Some(prerequisites) = meter.waiting_for.get(&package.id)
            {
                package.available = false;
                package.blockers.extend(prerequisites.iter().map(|before| {
                    format!("Waiting for {before} to be integrated (Focus repair).")
                }));
            }
        }
    }
    let startup = match Startup::read(run, &overview) {
        Ok(startup) => startup,
        Err(error) => {
            let summary = focus_error.get_or_insert_with(String::new);
            if !summary.is_empty() {
                summary.push(' ');
            }
            write!(summary, "Startup report unavailable. {error}").unwrap();
            None
        }
    };
    let packages = PackageCounts::new(&overview);
    let progress = Progress {
        objective: string(
            get(plan, "request").expect("validated request"),
            "objective",
        )
        .into(),
        acceptance_pending: overview.plan_current
            && overview.run_phase == "active"
            && packages.total > 0
            && packages.total == packages.integrated,
        packages,
        graph: overview
            .plan_current
            .then(|| GraphProgress::new(&bundle, &overview, plan)),
        event_count: journal.receipts().len(),
        recent: changes(&journal),
        focus,
        focus_error,
        startup,
        evidence_hints,
        inspection: inspect.then(|| {
            let context = host
                .filter(|_| overview.evidence_revision.is_some())
                .map(|host| crate::workflow_run::evidence_context(plan, host).0);
            Arc::new(Inspection { bundle, context })
        }),
    };
    Ok(WorkReport {
        overview,
        progress: Some(progress),
    })
}

impl WorkReport {
    pub fn read(model: &Path, run: &Path, host_path: Option<&Path>) -> io::Result<Self> {
        Self::load(model, run, host_path, false)
    }

    /// Retain the same model, ledger and bound host in memory for on-demand
    /// action inspection. Serializing the report drops these inputs.
    pub fn read_for_inspection(
        model: &Path,
        run: &Path,
        host_path: Option<&Path>,
    ) -> io::Result<Self> {
        Self::load(model, run, host_path, true)
    }

    fn load(model: &Path, run: &Path, host_path: Option<&Path>, inspect: bool) -> io::Result<Self> {
        let host = host_path
            .map(|path| crate::input::parse(&std::fs::read(path)?).map_err(io::Error::other))
            .transpose()?;
        report(model, run, host.as_ref(), inspect)
    }

    /// A package verdict alone does not establish a scoped PDD gate.
    pub fn action_plan(&self, action: &str) -> Option<io::Result<crate::pdd::Plan>> {
        let capture = self.progress.as_ref()?.inspection.as_ref()?;
        let context = capture.context.as_ref().filter(|_| {
            self.overview.plan_current
                && self.overview.evidence_revision.as_ref() == Some(&self.overview.code_revision)
                && self
                    .overview
                    .packages
                    .iter()
                    .any(|p| p.nodes.iter().any(|id| id == action))
        });
        Some(crate::pdd::plan(
            &capture.bundle,
            &[action.to_owned()],
            context,
        ))
    }

    pub fn retain_scope(&mut self, scope: &[String]) -> io::Result<()> {
        self.overview.retain_scope(scope)?;
        if let Some(progress) = &mut self.progress {
            progress.packages = PackageCounts::new(&self.overview);
            progress.evidence_hints.retain(|id, _| {
                self.overview
                    .packages
                    .iter()
                    .any(|package| &package.id == id)
            });
        }
        Ok(())
    }

    pub fn text(&self) -> String {
        let mut lines = String::new();
        if let Some(p) = &self.progress {
            writeln!(lines, "{} · {} events", p.objective, p.event_count).unwrap();
            match &p.graph {
                Some(g) if g.total > 0 => {
                    writeln!(
                        lines,
                        "Whole graph   {}/{} integrated ({}%) · {} verified · {} unplanned",
                        g.integrated,
                        g.total,
                        g.integrated as u128 * 100 / g.total as u128,
                        g.verified,
                        g.total.saturating_sub(g.planned)
                    )
                    .unwrap();
                    let unplanned = g
                        .targets
                        .iter()
                        .filter(|(_, s)| **s == TargetState::Unplanned)
                        .take(6)
                        .map(|(id, _)| id.as_str())
                        .collect::<Vec<_>>();
                    if !unplanned.is_empty() {
                        let suffix = if g.total.saturating_sub(g.planned) > unplanned.len() {
                            " …"
                        } else {
                            ""
                        };
                        writeln!(
                            lines,
                            "Outside this plan   {}{suffix}",
                            unplanned.join(", ")
                        )
                        .unwrap();
                    }
                }
                Some(_) => lines.push_str("No implementation targets.\n"),
                None => lines
                    .push_str("Current graph progress unavailable. The workplan is historical.\n"),
            }
            let c = &p.packages;
            writeln!(lines,"Packages   {}/{} integrated · {} assigned · {} in review · {} ready · {} waiting · {} blocked",
                c.integrated,c.total,c.assigned,c.review,c.ready,c.waiting,c.blocked).unwrap();
            if p.acceptance_pending {
                lines.push_str("Awaiting acceptance\n");
            }
            if let Some(startup) = &p.startup {
                writeln!(lines, "{}", startup.label()).unwrap();
                for check in startup.checks.iter().filter(|check| check.status != "pass") {
                    writeln!(lines, "  {} · {}", check.id, check.reason).unwrap();
                }
            }
            if let Some(m) = &p.focus {
                writeln!(
                    lines,
                    "Focus   {}/{} tokens settled · {} held · {}/{} attempts · {}",
                    m.settled_tokens,
                    m.total_tokens,
                    m.held_tokens,
                    m.attempts,
                    m.max_attempts,
                    m.status
                )
                .unwrap();
                if let Some(reason) = &m.lead_decision {
                    writeln!(lines, "Lead decision required · {reason}").unwrap();
                }
            }
            if let Some(error) = &p.focus_error {
                writeln!(lines, "Focus status incomplete. {error}").unwrap();
            }
            for pkg in &self.overview.packages {
                if matches!(pkg.phase.as_str(), "dispatched" | "submitted") {
                    let agent = p.focus.as_ref().and_then(|m| m.agents.get(&pkg.id));
                    writeln!(
                        lines,
                        "{}   {} · {} · {}",
                        TargetState::package(pkg).label(),
                        pkg.id,
                        pkg.attempt.as_deref().unwrap_or("no attempt"),
                        agent.map_or("worker unreported", String::as_str)
                    )
                    .unwrap();
                }
            }
            for event in &p.recent {
                writeln!(
                    lines,
                    "  #{}  {}  {}",
                    event.sequence,
                    event.event,
                    event.package.as_deref().unwrap_or("")
                )
                .unwrap();
            }
        }
        lines.push_str(&render_work_overview(
            &self.overview,
            &[],
            self.progress.as_ref(),
        ));
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_package_cannot_finish_a_target_shared_with_another() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/agent-native");
        let (mut overview, journal, bundle, _) =
            capture(&root.join("model.gdd.json"), &root.join("native-run"), None).unwrap();
        let mut plan = crate::validation::to_json(journal.plan()).unwrap();
        plan["packages"][1]["implementation_targets"] = serde_json::json!(["action.discount"]);
        let id = plan["packages"][1]["id"].as_str().unwrap();
        let second = overview.packages.iter_mut().find(|p| p.id == id).unwrap();
        second.phase = "submitted".into();
        let progress = GraphProgress::new(&bundle, &overview, &Value::from(&plan));
        assert_eq!(progress.targets["action.discount"], TargetState::Review);
        assert_eq!(
            (progress.integrated, progress.planned, progress.total),
            (1, 2, 3)
        );
    }
}
