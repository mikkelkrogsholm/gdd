//! Revisions of the execution order within one approved workplan.
use super::local_host::LocalHost;
use super::runner::stdin_bytes;
use super::{Job, Ledger, PackagePhase, Path, RunPhase, fs, invalid, io, json, now_ms, parse};
use crate::host::process::{Execution, collect_group};
use crate::model::{get, string};
use crate::workflow_run::{self, PackageState};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;
use std::time::Duration;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Continuation {
    pub lead_sha256: String,
    pub decisions: Vec<Decision>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Decision {
    pub attempt: String,
    package: String,
    based_on: String,
    pub tokens: Option<u64>,
    disposition: Option<Disposition>,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Disposition {
    AddDependency { before: String, reason: String },
    NeedsDecision { reason: String },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    attempt: String,
    tokens_used: u64,
    decision: Disposition,
}

impl Continuation {
    pub(super) fn bind(ledger: &mut Ledger, lead: &Path) -> io::Result<()> {
        let digest = crate::sha256(&fs::read(lead)?);
        if ledger
            .continuation
            .get_or_insert_with(|| Self {
                lead_sha256: digest.clone(),
                decisions: Vec::new(),
            })
            .lead_sha256
            != digest
        {
            return Err(invalid("The approved Focus lead executable changed."));
        }
        Ok(())
    }

    pub(super) fn validate(&self, ledger: &Ledger) -> bool {
        let mut seen = BTreeSet::new();
        self.decisions.iter().all(|decision| {
            seen.insert(&decision.attempt)
                && decision.tokens.is_some() == decision.disposition.is_some()
                && ledger.attempts.iter().any(|attempt| {
                    attempt.id == decision.attempt
                        && attempt.package == decision.package
                        && attempt.outcome == "completed"
                        && attempt.tokens.is_some()
                })
        })
    }

    pub(super) fn note(&self, packages: &BTreeMap<String, PackageState>) -> Option<&str> {
        self.decisions
            .iter()
            .rev()
            .filter(|decision| {
                packages[&decision.package].attempt.as_deref() == Some(&decision.attempt)
                    && packages[&decision.package].status == PackagePhase::Submitted
            })
            .find_map(|decision| match &decision.disposition {
                Some(Disposition::NeedsDecision { reason }) => Some(reason.as_str()),
                _ => None,
            })
    }
}

fn edges(ledger: &Ledger) -> impl Iterator<Item = (&str, &str)> {
    ledger
        .continuation
        .iter()
        .flat_map(|lead| lead.decisions.iter())
        .filter_map(|decision| match &decision.disposition {
            Some(Disposition::AddDependency { before, .. }) => {
                Some((before.as_str(), decision.package.as_str()))
            }
            _ => None,
        })
}

pub(super) fn waiting_for<'a>(
    ledger: &'a Ledger,
    packages: &BTreeMap<String, PackageState>,
    package: &str,
) -> Vec<&'a str> {
    edges(ledger)
        .filter(|(before, after)| {
            *after == package
                && !packages
                    .get(*before)
                    .is_some_and(|p| p.status == PackagePhase::Integrated)
        })
        .map(|(before, _)| before)
        .collect()
}

pub(super) fn reviewed(ledger: &Ledger, attempt: &str) -> bool {
    ledger
        .continuation
        .iter()
        .flat_map(|lead| &lead.decisions)
        .any(|decision| {
            decision.attempt == attempt
                && matches!(
                    decision.disposition,
                    Some(Disposition::AddDependency { .. })
                )
        })
}

fn predecessors<'a>(job: &'a Job<'_>, package: &'a str) -> BTreeSet<&'a str> {
    let serialized = job.plan["request"]["serialized"]
        .as_array()
        .into_iter()
        .flatten();
    let dependencies = serialized
        .map(|pair| (pair[0].as_str().unwrap(), pair[1].as_str().unwrap()))
        .chain(edges(&job.ledger))
        .collect::<Vec<_>>();
    let mut visited = BTreeSet::new();
    let mut pending = vec![package];
    while let Some(node) = pending.pop() {
        for &(before, after) in &dependencies {
            if after == node && visited.insert(before) {
                pending.push(before);
            }
        }
    }
    visited
}

/// A reviewed ordering repair can add prerequisites after plan capture.
/// Their readiness must still hold after their integrations.
pub(super) fn ready(job: &Job<'_>, package: &str) -> bool {
    workflow_run::package_ready(&job.status.report, package)
        && (job.ledger.continuation.is_none()
            || predecessors(job, package)
                .iter()
                .all(|id| workflow_run::package_ready(&job.status.report, id)))
}

fn receipt_path(job: &Job<'_>, attempt: &str) -> std::path::PathBuf {
    job.run.join("local-host").join(attempt).join("review.json")
}

fn candidate(job: &Job<'_>) -> io::Result<Option<(String, String, Vec<String>)>> {
    let journal = workflow_run::load_journal(job.run)?;
    let decisions = &job
        .ledger
        .continuation
        .as_ref()
        .expect("attached lead")
        .decisions;
    for attempt in &job.ledger.attempts {
        let state = &job.status.state.packages[&attempt.package];
        if !ready(job, &attempt.package)
            || state.status != PackagePhase::Submitted
            || state.attempt.as_deref() != Some(&attempt.id)
            || attempt.outcome != "completed"
            || attempt.tokens.is_none()
            || decisions.iter().any(|d| d.attempt == attempt.id)
        {
            continue;
        }
        let receipt = match fs::read(receipt_path(job, &attempt.id)) {
            Ok(raw) => parse(&raw)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        if receipt["attempt"] != attempt.id || receipt["package"] != attempt.package {
            return Err(invalid("The failed review does not identify this attempt."));
        }
        // Ordering repair cannot resolve a review hold, even alongside a failed test.
        if receipt["checks"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|check| {
                check
                    .get("disposition")
                    .is_some_and(|d| d != "clear" && d != "backlog")
            })
            || receipt["passed"] != false
            || !receipt["checks"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|check| check["result"]["status"] == "fail")
        {
            continue;
        }
        let packages = job.plan["packages"].as_array().expect("validated plan");
        let target = packages
            .iter()
            .find(|p| p["id"] == attempt.package)
            .unwrap();
        let reads = target["read_resources"].as_array().unwrap();
        let submit_index = journal
            .receipts()
            .iter()
            .position(|event| {
                let event = get(event, "event").expect("validated receipt");
                string(event, "type") == "submit" && string(event, "attempt") == attempt.id
            })
            .expect("submitted attempt");
        let prior = predecessors(job, &attempt.package);
        let allowed = packages
            .iter()
            .filter_map(|packet| {
                let before = packet["id"].as_str().unwrap();
                let state = &job.status.state.packages[before];
                let integrated_later = journal.receipts()[submit_index + 1..].iter().any(|event| {
                    let event = get(event, "event").expect("validated receipt");
                    string(event, "type") == "integrate" && string(event, "package") == before
                });
                (before != attempt.package
                    && !prior.contains(before)
                    && !predecessors(job, before).contains(attempt.package.as_str())
                    && (state.status == PackagePhase::Pending
                        || (state.status == PackagePhase::Integrated && integrated_later))
                    && packet["write_resources"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|path| reads.contains(path)))
                .then(|| before.to_owned())
            })
            .collect();
        return Ok(Some((attempt.id.clone(), attempt.package.clone(), allowed)));
    }
    Ok(None)
}

/// Publish an approved retry exactly once, including restart after the ledger commit.
pub(super) fn apply(job: &Job<'_>) -> io::Result<bool> {
    let Some(continuation) = &job.ledger.continuation else {
        return Ok(false);
    };
    if job.status.state.status != RunPhase::Active {
        return Ok(false);
    }
    let journal = workflow_run::load_journal(job.run)?;
    for decision in &continuation.decisions {
        let Some(Disposition::AddDependency { before, reason }) = &decision.disposition else {
            continue;
        };
        let key = format!("{}.lead-retry", decision.attempt);
        let retry_reason = format!("Wait for {before}. {reason}");
        if let Some(event) = journal
            .receipts()
            .iter()
            .filter_map(|r| get(r, "event"))
            .find(|event| string(event, "idempotency_key") == key)
        {
            if string(event, "type") != "retry"
                || string(event, "package") != decision.package
                || string(event, "expected_revision") != decision.based_on
                || string(event, "reason") != retry_reason
            {
                return Err(invalid(
                    "The published retry does not match the approved repair.",
                ));
            }
            continue;
        }
        let package = &job.status.state.packages[&decision.package];
        if !ready(job, &decision.package) {
            continue;
        }
        if journal.revision() != decision.based_on
            || package.status != PackagePhase::Submitted
            || package.attempt.as_deref() != Some(&decision.attempt)
        {
            return Err(invalid(
                "The workflow changed before applying the approved repair.",
            ));
        }
        let event = json!({
            "type": "retry", "idempotency_key": key, "expected_revision": decision.based_on,
            "package": decision.package, "reason": retry_reason
        });
        let event = crate::input::parse_json(&event.to_string()).map_err(invalid)?;
        return Ok(workflow_run::advance_run(
            job.model,
            job.run,
            &event,
            job.readiness_context.as_ref(),
        )?
        .applied);
    }
    Ok(false)
}

fn allocated_spend(job: &Job<'_>) -> io::Result<Option<u64>> {
    let budget = &job.contract.limits;
    let Some(spent) = job.ledger.spent()? else {
        return Ok(None);
    };
    Ok(
        (budget.total_tokens.saturating_sub(spent) >= budget.tokens_per_attempt
            && job.ledger.attempts.len() < budget.max_attempts
            && now_ms()? < job.ledger.deadline_ms)
            .then_some(spent),
    )
}

pub(super) fn may_call_lead(job: &Job<'_>) -> io::Result<bool> {
    Ok(allocated_spend(job)?.is_some() && candidate(job)?.is_some())
}

fn settle_lead(job: &mut Job<'_>, tokens: u64, disposition: Disposition) -> io::Result<bool> {
    let decision = job
        .ledger
        .continuation
        .as_mut()
        .unwrap()
        .decisions
        .last_mut()
        .unwrap();
    decision.tokens = Some(tokens);
    decision.disposition = Some(disposition);
    job.ledger.save(job.run)?;
    Ok(true)
}

/// Ask the lead only about an independently observed product check failure.
pub(super) fn consider(job: &mut Job<'_>, host: &LocalHost, lead: &Path) -> io::Result<bool> {
    let budget = &job.contract.limits;
    let Some(spent) = allocated_spend(job)? else {
        return Ok(false);
    };
    let reserve = budget.tokens_per_attempt;
    let Some((attempt, package, allowed)) = candidate(job)? else {
        return Ok(false);
    };
    Continuation::bind(&mut job.ledger, lead)?;
    let request = json!({
        "format": "gdd-focus-lead/0.1",
        "attempt": attempt, "package": package, "allowed_predecessors": allowed,
        "review": receipt_path(job, &attempt), "code_revision": job.status.state.code_revision,
        "workflow_revision": job.status.revision, "reserved_tokens": reserve
    });
    let mut command = Command::new(lead);
    command.stdin(stdin_bytes(&serde_json::to_vec(&request)?)?);
    job.ledger
        .continuation
        .as_mut()
        .unwrap()
        .decisions
        .push(Decision {
            attempt: attempt.clone(),
            package,
            based_on: job.status.revision.clone(),
            tokens: None,
            disposition: None,
        });
    job.ledger.save(job.run)?;
    let remaining = job.ledger.deadline_ms.saturating_sub(now_ms()?);
    let timeout = Duration::from_millis(remaining.min(budget.attempt_seconds.saturating_mul(1000)));
    let hold = |reason: &str| Disposition::NeedsDecision {
        reason: reason.into(),
    };
    if timeout.is_zero() {
        return settle_lead(
            job,
            0,
            hold("The deadline expired before the lead could start."),
        );
    }
    let reply = match collect_group(command, timeout)? {
        Execution::Completed(output) if output.status.success() => parse(&output.stdout)
            .and_then(|json| serde_json::from_value::<Reply>(json).map_err(Into::into))
            .ok(),
        Execution::NotStarted(error) => {
            return settle_lead(
                job,
                0,
                hold(&format!("The Focus lead could not start. {error}")),
            );
        }
        _ => None,
    };
    let Some(reply) = reply.filter(|reply| reply.attempt == attempt) else {
        return Ok(true);
    };
    let disposition = if reply.tokens_used > reserve
        || budget
            .total_tokens
            .saturating_sub(spent.saturating_add(reply.tokens_used))
            < reserve
        || now_ms()? >= job.ledger.deadline_ms
    {
        hold("The lead used the remaining capacity for this run.")
    } else {
        match reply.decision {
            Disposition::AddDependency { before, reason }
                if allowed.contains(&before)
                    && !reason.trim().is_empty()
                    && reason.len() <= 2048 =>
            {
                match host.confirm_retry(job, &attempt) {
                    Ok(true) => Disposition::AddDependency { before, reason },
                    Ok(false) => {
                        hold("The local host could not attest that the previous writer stopped.")
                    }
                    Err(error) => hold(&format!("The local retry review could not run. {error}")),
                }
            }
            Disposition::AddDependency { .. } => {
                hold("The proposed prerequisite is outside the approved execution graph.")
            }
            Disposition::NeedsDecision { reason }
                if !reason.trim().is_empty() && reason.len() <= 2048 =>
            {
                Disposition::NeedsDecision { reason }
            }
            Disposition::NeedsDecision { .. } => hold("The lead requested an operator decision."),
        }
    };
    settle_lead(job, reply.tokens_used, disposition)
}
