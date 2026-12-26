//! Optional, host-controlled execution of one approved workplan.
//! Workflow events still own authority, file ownership and final acceptance.
mod codex;
mod completion;
mod continuation;
mod contract;
mod discovery;
mod docker;
mod local_host;
mod meter;
mod runner;
pub use meter::Meter;

use crate::workflow_run::{self, PackagePhase, RunPhase};
use crate::{input, validation};
use contract::Contract;
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub use discovery::{capabilities, doctor, doctor_text};
#[doc(hidden)]
pub use docker::codex_entrypoint;
pub use runner::{preflight, run, run_local, run_local_with_lead, run_with_context};

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.to_string())
}

fn now_ms() -> io::Result<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(invalid)?
        .as_millis()
        .try_into()
        .map_err(invalid)
}

fn parse(raw: &[u8]) -> io::Result<Json> {
    let value = input::parse_json(std::str::from_utf8(raw).map_err(invalid)?).map_err(invalid)?;
    Ok(validation::to_json(&value)?)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Attempt {
    id: String,
    package: String,
    reserved: u64,
    tokens: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    codex_usage: Option<codex::Usage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    observed_codex_usage: Option<codex::Usage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    checkpoint: Option<local_host::Checkpoint>,
    outcome: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Ledger {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    allocation: Option<meter::Allocation>,
    contract_revision: String,
    host_sha256: Option<String>,
    started_ms: u64,
    deadline_ms: u64,
    attempts: Vec<Attempt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    continuation: Option<continuation::Continuation>,
}

impl Ledger {
    fn open(
        run: &Path,
        contract: &Contract,
        revision: String,
        journal: &workflow_run::Journal,
    ) -> io::Result<Self> {
        let ledger: Self = match fs::read(run.join("focus.json")) {
            Ok(bytes) => serde_json::from_value(parse(&bytes)?)?,
            Err(err)
                if err.kind() == io::ErrorKind::NotFound && journal.state().attempts.is_empty() =>
            {
                let start = now_ms()?;
                Self {
                    allocation: Some(meter::Allocation::new(contract)),
                    contract_revision: revision.clone(),
                    host_sha256: None,
                    started_ms: start,
                    deadline_ms: start
                        .checked_add(
                            contract
                                .limits
                                .total_seconds
                                .checked_mul(1000)
                                .ok_or_else(|| invalid("Invalid deadline."))?,
                        )
                        .ok_or_else(|| invalid("Invalid deadline."))?,
                    attempts: vec![],
                    continuation: None,
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                return Err(invalid(
                    "Missing focus accounting for an existing run. Reconcile attempts before continuing.",
                ));
            }
            Err(err) => return Err(err),
        };
        if ledger.contract_revision != revision
            || ledger
                .allocation
                .as_ref()
                .is_some_and(|a| a != &meter::Allocation::new(contract))
        {
            return Err(invalid(
                "The approved execution contract changed. Review a new run.",
            ));
        }
        if ledger.deadline_ms.checked_sub(ledger.started_ms)
            != contract.limits.total_seconds.checked_mul(1000)
            || !ledger.matches_dispatches(
                journal,
                contract.limits.tokens_per_attempt,
                contract.limits.max_attempts,
            )
        {
            return Err(invalid(
                "Journal and token reservations disagree. Reconcile this run.",
            ));
        }
        Ok(ledger)
    }

    fn matches_dispatches(
        &self,
        journal: &workflow_run::Journal,
        tokens_per_attempt: u64,
        max_attempts: usize,
    ) -> bool {
        use crate::model::{get, string};
        let mut dispatches = journal
            .receipts()
            .iter()
            .filter_map(|receipt| get(receipt, "event"))
            .filter(|event| string(event, "type") == "dispatch");
        tokens_per_attempt > 0
            && self.attempts.len() <= max_attempts
            && self.attempts.iter().enumerate().all(|(index, attempt)| {
                attempt.id == format!("focus.{}", index + 1)
                    && attempt.reserved == tokens_per_attempt
                    && attempt.codex_usage.is_none_or(|usage| {
                        usage
                            .total()
                            .is_some_and(|tokens| attempt.tokens == Some(tokens))
                    })
                    && attempt.observed_codex_usage.is_none_or(|usage| {
                        usage.total().is_some_and(|tokens| {
                            attempt.tokens.is_none_or(|actual| actual >= tokens)
                        })
                    })
                    && (attempt.checkpoint.is_none()
                        || (attempt.tokens.is_some()
                            && matches!(attempt.outcome.as_str(), "budget" | "deadline")))
                    && journal.state().packages.contains_key(&attempt.package)
                    && match dispatches.next() {
                        Some(event) => {
                            string(event, "attempt") == attempt.id
                                && string(event, "package") == attempt.package
                        }
                        // A crash between reservation and dispatch leaves at most one final hold.
                        None => {
                            index + 1 == self.attempts.len()
                                && attempt.tokens.is_none()
                                && attempt.outcome == "reserved"
                        }
                    }
            })
            && dispatches.next().is_none()
            && self
                .continuation
                .as_ref()
                .is_none_or(|lead| lead.validate(self))
    }

    fn save(&self, run: &Path) -> io::Result<()> {
        let mut file = tempfile::NamedTempFile::new_in(run)?;
        serde_json::to_writer(&mut file, self)?;
        file.flush()?;
        file.as_file().sync_all()?;
        file.persist(run.join("focus.json"))?;
        #[cfg(unix)]
        fs::File::open(run)?.sync_all()?;
        Ok(())
    }

    fn spent(&self) -> io::Result<Option<u64>> {
        let mut total = 0u64;
        for a in &self.attempts {
            let Some(n) = a.tokens else { return Ok(None) };
            total = total
                .checked_add(n)
                .ok_or_else(|| invalid("Token total is out of range."))?;
        }
        if let Some(continuation) = &self.continuation {
            for decision in &continuation.decisions {
                let Some(tokens) = decision.tokens else {
                    return Ok(None);
                };
                total = total
                    .checked_add(tokens)
                    .ok_or_else(|| invalid("Token total is out of range."))?;
            }
        }
        Ok(Some(total))
    }
}

/// Read-only prediction. It does not invoke Docker, a model or the host.
pub fn preview(model: &Path, run: &Path, contract: &Path) -> io::Result<Json> {
    preview_with_context(model, run, contract, None)
}

/// Read a bounded assignment from a host-supervised workflow. This never
/// dispatches, transfers an attempt, settles a charge or starts a worker.
pub fn supervised_brief(
    model: &Path,
    run: &Path,
    package: &str,
    attempt: &str,
    limit: usize,
    context: Option<&input::Value>,
) -> io::Result<Json> {
    let journal = workflow_run::load_journal(run)?;
    let status = workflow_run::run_status(model, run, context)?;
    if status.revision != journal.revision()
        || status.state.status != RunPhase::Active
        || !workflow_run::package_ready(&status.report, package)
    {
        return Err(invalid(
            "Check the active workflow and current model before reading a brief.",
        ));
    }
    let base = status
        .state
        .packages
        .get(package)
        .filter(|p| p.status == PackagePhase::Dispatched && p.attempt.as_deref() == Some(attempt))
        .and_then(|p| p.base_code_revision.as_deref())
        .ok_or_else(|| invalid("Expected a live dispatch for this package and attempt."))?;
    // A Focus-owned run must keep its own reservation and recovery path.
    match fs::symlink_metadata(run.join("focus.json")) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
        Ok(_) => {
            return Err(invalid(
                "Focus owns this run. Inspect its ledger and recovery status.",
            ));
        }
    }
    let plan = validation::to_json(journal.plan())?;
    contract::brief(&plan, base, package, attempt, limit)
}

/// Reconcile the frozen plan with the same trusted context as workflow status.
pub fn preview_with_context(
    model: &Path,
    run: &Path,
    contract: &Path,
    context: Option<&input::Value>,
) -> io::Result<Json> {
    Job::open(model, run, contract, |_| context.cloned())?.report()
}

struct Job<'a> {
    model: &'a Path,
    run: &'a Path,
    plan: Json,
    contract: Contract,
    ledger: Ledger,
    status: workflow_run::RunStatus,
    readiness_context: Option<input::Value>,
}

impl<'a> Job<'a> {
    fn open(
        model: &'a Path,
        run: &'a Path,
        path: &Path,
        context: impl FnOnce(&str) -> Option<input::Value>,
    ) -> io::Result<Self> {
        let journal = workflow_run::load_journal(run)?;
        let plan = validation::to_json(journal.plan())?;
        let data = parse(&fs::read(path)?)?;
        let contract = Contract::read(&data, &plan)?;
        let ledger = Ledger::open(run, &contract, crate::canonical_digest(&data), &journal)?;
        let readiness_context = context(&journal.state().code_revision);
        let status = workflow_run::run_status(model, run, readiness_context.as_ref())?;
        if status.revision != journal.revision()
            || !status
                .state
                .packages
                .keys()
                .any(|id| workflow_run::package_ready(&status.report, id))
        {
            return Err(invalid(
                "The workflow changed or its frozen plan is no longer ready. Check workflow status with the current trusted host context.",
            ));
        }
        Ok(Self {
            model,
            run,
            plan,
            contract,
            ledger,
            status,
            readiness_context,
        })
    }

    fn report(&self) -> io::Result<Json> {
        let limits = &self.contract.limits;
        let spent = self.ledger.spent()?;
        let remaining = spent.map(|n| limits.total_tokens.saturating_sub(n));
        let state = &self.status.state;
        let mut batch = vec![];
        let now = now_ms()?;
        let mut status = if spent.is_none() || now < self.ledger.started_ms {
            "reconcile"
        } else if state.status == RunPhase::Cancelled {
            "cancelled"
        } else if state.status == RunPhase::Accepted {
            "accepted_recorded"
        } else if now >= self.ledger.deadline_ms {
            "deadline"
        } else if state
            .packages
            .values()
            .all(|p| p.status == PackagePhase::Integrated)
            && self.status.report.result("readiness") == crate::report::CheckResult::Pass
        {
            "needs_acceptance"
        } else {
            let capacity = limits
                .max_parallel
                .min(
                    limits
                        .max_attempts
                        .saturating_sub(self.ledger.attempts.len()),
                )
                .min(
                    usize::try_from(remaining.unwrap_or(0) / limits.tokens_per_attempt)
                        .unwrap_or(usize::MAX),
                );
            for item in &self.contract.queue {
                if batch.len() >= capacity {
                    break;
                }
                if self.status.available_packages.contains(&item.package)
                    && continuation::ready(self, &item.package)
                    && continuation::waiting_for(&self.ledger, &state.packages, &item.package)
                        .is_empty()
                {
                    let id = format!("focus.{}", self.ledger.attempts.len() + batch.len() + 1);
                    let brief = contract::brief(
                        &self.plan,
                        &state.code_revision,
                        &item.package,
                        &id,
                        limits.brief_bytes,
                    )?;
                    batch.push(json!({"agent":item.agent,"brief":brief,"reserved_tokens":limits.tokens_per_attempt}));
                }
            }
            if capacity == 0 {
                "budget"
            } else if batch.is_empty() {
                "waiting"
            } else {
                "ready"
            }
        };
        let packages: serde_json::Map<_, _> = state
            .packages
            .iter()
            .map(|(id, p)| {
                let gates: Vec<_> = workflow_run::blockers(&self.status.report, id)
                    .map(|c| &c.check_id)
                    .collect();
                (
                    id.clone(),
                    json!({"state":p.status,"block":p.block,"readiness_blockers":gates}),
                )
            })
            .collect();
        let mut report = json!({"format":"gdd-focus-report/0.1","status":status,"packages":packages,"execution":self.contract.execution(),
            "contract_revision":self.ledger.contract_revision,"plan_revision":self.plan["revision"],
            "workflow_revision":self.status.revision,"code_revision":state.code_revision,
            "acceptance_current":self.status.acceptance_current,
            "deadline_ms":self.ledger.deadline_ms,"spent_tokens":spent,"remaining_tokens":remaining,
            "overrun_tokens":spent.map(|n|n.saturating_sub(limits.total_tokens)),
            "completion":self.completion(remaining, now)?,
            "attempts":self.ledger.attempts,"batch":batch});
        if let Some(continuation) = &self.ledger.continuation {
            if status == "waiting"
                && let Some(reason) = continuation.note(&state.packages)
            {
                status = "needs_decision";
                report["status"] = json!(status);
                report["reason"] = json!(reason);
            }
            report["decisions"] = json!(continuation.decisions);
        }
        Ok(report)
    }
}
