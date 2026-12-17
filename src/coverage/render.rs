use super::{Change, Link, Report, Status};
use std::fmt::Write as _;

impl Report {
    /// Compact terminal output for larger catalogs.
    pub fn summary_text(&self, diff: bool) -> String {
        let mut out = self.header(diff);
        out.push_str(BOUNDARY);
        out
    }

    fn header(&self, diff: bool) -> String {
        let n = &self.summary;
        let mut out = format!(
            "{} · {} · {}\n{}\nSource: {}\n\n",
            self.title, self.version, self.project_id, self.scope, self.source
        );
        writeln!(
            out,
            "Decisions        {}/{}  {}  ({} applicable, {} justified exclusions)",
            n.assessed, n.total, self.assessment, n.applicable, n.excluded
        )
        .unwrap();
        writeln!(
            out,
            "Mapped           {}/{}  {}",
            n.mapped, n.applicable, self.mapping
        )
        .unwrap();
        writeln!(
            out,
            "PDD evidence     {}/{}  {}",
            n.verified, n.applicable, self.verification
        )
        .unwrap();
        let count = |s| self.items.iter().filter(|r| r.status == s).count();
        writeln!(
            out,
            "Open             {} missing, {} undecided, {} stale, {} invalid",
            count(Status::Missing),
            count(Status::Undecided),
            count(Status::Stale),
            count(Status::Invalid)
        )
        .unwrap();
        if diff {
            let changes = |c| self.items.iter().filter(|r| r.change == c).count();
            writeln!(
                out,
                "Profile changes  {} added, {} changed, {} removed",
                changes(Change::Added),
                changes(Change::Changed),
                self.removed.len()
            )
            .unwrap();
        }
        for note in &self.notes {
            writeln!(out, "{note}").unwrap();
        }
        out
    }

    pub fn text(&self, diff: bool) -> String {
        let mut out = self.header(diff);
        for r in self.items.iter().chain(&self.removed) {
            if diff && r.change == Change::Unchanged && r.status != Status::Stale {
                continue;
            }
            let q = &r.requirement;
            let prefix = match r.change {
                Change::Added => "ADDED  ",
                Change::Changed => "CHANGED  ",
                Change::Removed => "REMOVED  ",
                Change::Unchanged => "",
            };
            let status = match r.status {
                Status::Missing => "MISSING",
                Status::Applicable => "APPLICABLE",
                Status::NotApplicable => "NOT APPLICABLE",
                Status::Stale => "STALE",
                Status::Invalid => "INVALID",
                Status::Undecided => "UNDECIDED",
            };
            writeln!(
                out,
                "\n{prefix}{status}  {} · {}\n  {}",
                q.id, q.reference, q.question
            )
            .unwrap();
            if let Some(p) = &r.previous {
                writeln!(out, "  Previously: {} · {}", p.reference, p.question).unwrap();
                if q.allow_exclusion != p.allow_exclusion {
                    writeln!(
                        out,
                        "  Exclusion option changed from {} to {}.",
                        p.allow_exclusion, q.allow_exclusion
                    )
                    .unwrap();
                }
                if q.selector != p.selector {
                    writeln!(
                        out,
                        "  Source selector changed from {:?} to {:?}.",
                        p.selector, q.selector
                    )
                    .unwrap();
                }
            }
            if let Some(d) = &r.decision {
                if !d.rationale.trim().is_empty() {
                    writeln!(out, "  {}", d.rationale).unwrap();
                }
                for l in &d.links {
                    match l {
                        Link::Claim {
                            action,
                            rule,
                            postcondition,
                        } => writeln!(out, "  {action}[{postcondition}] · {rule}"),
                        Link::Source { source } => writeln!(out, "  Source {source}"),
                    }
                    .unwrap();
                }
            }
            for c in &r.checks {
                writeln!(
                    out,
                    "  {} · {} · {}",
                    c.method,
                    c.plan.as_deref().unwrap_or("no plan"),
                    c.assessment.result
                )
                .unwrap();
            }
            for note in &r.notes {
                writeln!(out, "  {note}").unwrap();
            }
        }
        if let Some(impact) = &self.impact {
            writeln!(out, "\n{}", crate::impact::impact_text(impact)).unwrap();
        }
        out.push_str(BOUNDARY);
        out
    }
}

const BOUNDARY: &str = "\nCoverage refers to this profile and recorded checks. Legal applicability and adequacy require independent review.\n";
