//! Offline coverage of independent requirement catalogs. Technical evidence
//! comes from GDD's PDD checks. No report grants legal approval.
mod graph;
pub mod law;
mod profile;
mod render;

use crate::{
    bundle::Bundle,
    canonical_digest, decision, impact,
    input::Value,
    report::{
        Check,
        CheckResult::{self, Fail, Pass, Unknown},
    },
};
use graph::Graph;
pub use profile::{Assessment, CRA, Decision, Disposition, Link, Profile, Requirement};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::io;

#[derive(Debug, Serialize)]
pub struct MethodCheck {
    pub action: String,
    pub rule: String,
    pub postcondition: usize,
    pub method: String,
    pub plan: Option<String>,
    pub check_revision: Option<String>,
    pub assessment: Check,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Missing,
    Undecided,
    Applicable,
    NotApplicable,
    Stale,
    Invalid,
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Change {
    Added,
    Changed,
    Removed,
    Unchanged,
}

#[derive(Debug, Serialize)]
pub struct Item {
    #[serde(flatten)]
    pub requirement: Requirement,
    pub change: Change,
    pub previous: Option<Requirement>,
    pub decision: Option<Decision>,
    pub status: Status,
    pub mapping: Option<CheckResult>,
    pub evidence: Option<CheckResult>,
    pub checks: Vec<MethodCheck>,
    pub notes: Vec<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct Summary {
    pub total: usize,
    pub assessed: usize,
    pub applicable: usize,
    pub excluded: usize,
    pub mapped: usize,
    pub verified: usize,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub format: &'static str,
    pub project_id: String,
    pub spec_revision: String,
    pub assessed_spec_revision: Option<String>,
    pub profile_id: String,
    pub title: String,
    pub version: String,
    pub scope: String,
    pub source: String,
    pub source_sha256: Option<String>,
    pub profile_revision: String,
    pub assessed_profile_revision: Option<String>,
    pub assessment_revision: Option<String>,
    pub assessment: CheckResult,
    pub mapping: CheckResult,
    pub verification: CheckResult,
    pub summary: Summary,
    pub items: Vec<Item>,
    pub removed: Vec<Item>,
    pub impact: Option<impact::ImpactReport>,
    pub notes: Vec<String>,
}

#[derive(Clone, Copy)]
pub enum Gate {
    Inspect,
    Assessment,
    Mapping,
    Evidence,
}

impl Report {
    pub fn exit_code(&self, gate: Gate) -> u8 {
        decision::exit_code(match gate {
            Gate::Inspect => Pass,
            Gate::Assessment => self.assessment,
            Gate::Mapping => self.mapping,
            Gate::Evidence => self.verification,
        })
    }
}

/// Produce an editable, unassessed baseline. Store it separately from the graph
/// to avoid a circular model revision and to allow multiple independent catalogs.
pub fn draft(bundle: &Bundle, profile: &Profile) -> io::Result<Assessment> {
    profile.validate()?;
    let graph = Graph::new(bundle, None)?;
    Ok(Assessment {
        format: "gdd-assessment/0.1".into(),
        project_id: graph.project.into(),
        spec_revision: graph.revision,
        profile: profile.clone(),
        decisions: profile
            .requirements
            .iter()
            .map(|r| (r.id.clone(), Decision::default()))
            .collect(),
    })
}

fn classify(d: &Decision, r: &Requirement, notes: &mut Vec<String>) -> Status {
    use Disposition::*;
    if d.status == Undecided {
        return Status::Undecided;
    }
    if d.rationale.trim().is_empty() {
        notes.push("Explain the decision for this product.".into());
        return Status::Invalid;
    }
    if d.status == Applicable {
        return Status::Applicable;
    }
    if !r.allow_exclusion || !d.links.is_empty() {
        notes
            .push("Exclusion requires an eligible requirement and no implementation links.".into());
        return Status::Invalid;
    }
    Status::NotApplicable
}

fn item(
    r: &Requirement,
    decision: Option<&Decision>,
    change: Change,
    previous: Option<&Requirement>,
    stale: bool,
) -> Item {
    let mut notes = Vec::new();
    let status = match decision {
        None => Status::Missing,
        Some(_) if stale || change == Change::Removed => Status::Stale,
        Some(d) => classify(d, r, &mut notes),
    };
    Item {
        requirement: r.clone(),
        change,
        previous: previous.cloned(),
        decision: decision.cloned(),
        status,
        mapping: None,
        evidence: None,
        checks: vec![],
        notes,
    }
}

/// Evaluate every current profile item against the same captured graph and
/// caller-supplied host. The stored profile serves only as a review baseline.
pub fn assess(
    bundle: &Bundle,
    profile: &Profile,
    assessment: Option<&Assessment>,
    host: Option<&Value>,
    diff: bool,
) -> io::Result<Report> {
    profile.validate()?;
    let mut graph = Graph::new(bundle, host)?;
    if let Some(a) = assessment {
        a.validate()?;
        if a.project_id != graph.project || a.profile.id != profile.id {
            return Err(io::Error::other(
                "Assessment belongs to another project or profile.",
            ));
        }
    } else if diff {
        return Err(io::Error::other(
            "A diff needs a saved assessment baseline.",
        ));
    }
    let old = assessment.map(|a| &a.profile);
    let mut by_id: BTreeMap<_, _> = old
        .into_iter()
        .flat_map(|p| &p.requirements)
        .map(|r| (&r.id, r))
        .collect();
    let revision = profile.revision();
    let old_revision = old.map(Profile::revision);
    let profile_changed = old_revision.as_ref().is_some_and(|p| *p != revision);
    let model_changed = assessment.is_some_and(|a| a.spec_revision != graph.revision);
    let basis_changed = old.is_some_and(|p| {
        p.scope != profile.scope
            || p.source != profile.source
            || p.source_sha256 != profile.source_sha256
    });
    let mut notes = std::mem::take(&mut graph.notes);
    if assessment.is_none() {
        notes.push("No assessment found. Use --init to create a review file.".into());
    }
    if model_changed {
        notes
            .push("The model changed. Reassess the decisions against its current revision.".into());
    }
    if profile_changed {
        notes.push("Profile revision changed. Review the diff and adopt a fresh baseline.".into());
    }
    if basis_changed {
        notes.push("The source or scope changed. Reassess every retained decision.".into());
    }
    let mut items = Vec::new();
    let mut removed = Vec::new();
    let mut decisions = vec![graph.model];
    let mut mappings = Vec::new();
    let mut evidence = Vec::new();
    let mut summary = Summary {
        total: profile.requirements.len(),
        ..Default::default()
    };
    for r in &profile.requirements {
        let prior = by_id.remove(&r.id);
        let change = match prior {
            None if assessment.is_some() => Change::Added,
            Some(p) if p != r => Change::Changed,
            _ => Change::Unchanged,
        };
        let d = assessment.and_then(|a| a.decisions.get(&r.id));
        let mut row = item(
            r,
            d,
            change,
            prior.filter(|_| change == Change::Changed),
            model_changed || basis_changed || change == Change::Changed,
        );
        decisions.push(match row.status {
            Status::Applicable => {
                graph.map(&mut row, &d.expect("applicable decision").links)?;
                let m = row.mapping.expect("mapping");
                let v = row.evidence.expect("evidence");
                mappings.push(m);
                evidence.push(v);
                summary.applicable += 1;
                summary.mapped += usize::from(m == Pass);
                summary.verified += usize::from(m == Pass && v == Pass);
                Pass
            }
            Status::NotApplicable => {
                summary.excluded += 1;
                Pass
            }
            Status::Invalid => Fail,
            _ => Unknown,
        });
        items.push(row);
    }
    summary.assessed = summary.applicable + summary.excluded;
    for (_, r) in by_id {
        let d = assessment.and_then(|a| a.decisions.get(&r.id));
        removed.push(item(r, d, Change::Removed, None, true));
    }
    if profile_changed || model_changed {
        decisions.push(Unknown);
    }
    let reviewed = decision::required(&decisions);
    let mapped = decision::required(&[reviewed, decision::required(&mappings)]);
    let verified = decision::required(&[mapped, decision::required(&evidence)]);
    let impact = if diff {
        let roots: BTreeSet<_> = items
            .iter()
            .chain(&removed)
            .filter(|r| r.change != Change::Unchanged || r.status == Status::Stale)
            .filter_map(|r| r.decision.as_ref())
            .flat_map(|d| &d.links)
            .filter_map(|l| match l {
                Link::Claim { action, .. } if graph.actions.contains(action.as_str()) => {
                    Some(action.clone())
                }
                _ => None,
            })
            .collect();
        if roots.is_empty() {
            None
        } else {
            Some(impact::analyze_impact_from_bundle(
                bundle,
                &roots.into_iter().collect::<Vec<_>>(),
                None,
            )?)
        }
    } else {
        None
    };
    Ok(Report {
        format: "gdd-coverage/0.1",
        project_id: graph.project.into(),
        spec_revision: graph.revision,
        assessed_spec_revision: assessment.map(|a| a.spec_revision.clone()),
        profile_id: profile.id.clone(),
        title: profile.title.clone(),
        version: profile.version.clone(),
        scope: profile.scope.clone(),
        source: profile.source.clone(),
        source_sha256: profile.source_sha256.clone(),
        profile_revision: revision,
        assessed_profile_revision: old_revision,
        assessment_revision: assessment
            .map(|a| serde_json::to_value(a).map(|v| canonical_digest(&v)))
            .transpose()?,
        assessment: reviewed,
        mapping: mapped,
        verification: verified,
        summary,
        items,
        removed,
        impact,
        notes,
    })
}
