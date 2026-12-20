//! Observations only. Reading a meter never creates or resets a reservation.
use super::{Contract, Ledger, Path, continuation, fs, invalid, io, now_ms, parse};
use crate::model::string;
use crate::workflow_run::{Journal, PackagePhase};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Allocation {
    plan_revision: String,
    agents: BTreeMap<String, String>,
    total_tokens: u64,
    tokens_per_attempt: u64,
    max_attempts: usize,
}

impl Allocation {
    pub fn new(contract: &Contract) -> Self {
        Self {
            plan_revision: contract.plan_revision.clone(),
            agents: contract
                .queue
                .iter()
                .map(|q| (q.package.clone(), q.agent.clone()))
                .collect(),
            total_tokens: contract.limits.total_tokens,
            tokens_per_attempt: contract.limits.tokens_per_attempt,
            max_attempts: contract.limits.max_attempts,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meter {
    pub contract_revision: String,
    pub total_tokens: u64,
    pub settled_tokens: u64,
    pub held_tokens: u64,
    pub attempts: usize,
    pub max_attempts: usize,
    pub deadline_ms: u64,
    pub status: String,
    pub agents: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub waiting_for: BTreeMap<String, Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_decision: Option<String>,
}

impl Meter {
    pub(crate) fn read(dir: &Path, journal: &Journal) -> io::Result<Option<Self>> {
        let bytes = match fs::read(dir.join("focus.json")) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let ledger: Ledger = serde_json::from_value(parse(&bytes)?)?;
        let missing = || invalid("Focus accounting cannot be matched to this journal head.");
        let a = ledger.allocation.as_ref().ok_or_else(missing)?;
        if a.plan_revision != string(journal.plan(), "revision")
            || !ledger.matches_dispatches(journal, a.tokens_per_attempt, a.max_attempts)
            || ledger
                .attempts
                .iter()
                .any(|attempt| !a.agents.contains_key(&attempt.package))
        {
            return Err(missing());
        }
        let (mut settled, mut held) = (0u64, 0u64);
        let mut unknown = false;
        for attempt in &ledger.attempts {
            if let Some(tokens) = attempt.tokens {
                settled = settled.checked_add(tokens).ok_or_else(missing)?;
            } else {
                held = held.checked_add(attempt.reserved).ok_or_else(missing)?;
                unknown |= attempt.outcome != "reserved";
            }
        }
        let mut lead_decision = None;
        if let Some(lead) = &ledger.continuation {
            for decision in &lead.decisions {
                if let Some(tokens) = decision.tokens {
                    settled = settled.checked_add(tokens).ok_or_else(missing)?;
                } else {
                    held = held.checked_add(a.tokens_per_attempt).ok_or_else(missing)?;
                    unknown = true;
                }
            }
            lead_decision = lead.note(&journal.state().packages).map(str::to_owned);
        }
        let waiting_for = journal
            .state()
            .packages
            .keys()
            .filter_map(|package| {
                let waiting =
                    continuation::waiting_for(&ledger, &journal.state().packages, package);
                (!waiting.is_empty()).then(|| {
                    (
                        package.clone(),
                        waiting.into_iter().map(str::to_owned).collect(),
                    )
                })
            })
            .collect();
        let now = now_ms()?;
        let status = if unknown || now < ledger.started_ms {
            "reconcile"
        } else if held > 0 {
            "unsettled"
        } else if now >= ledger.deadline_ms {
            "deadline"
        } else if journal
            .state()
            .packages
            .values()
            .all(|package| package.status == PackagePhase::Integrated)
        {
            "settled"
        } else if ledger.attempts.len() >= a.max_attempts
            || a.total_tokens.saturating_sub(settled) < a.tokens_per_attempt
        {
            "budget"
        } else {
            "within_limits"
        };
        Ok(Some(Self {
            contract_revision: ledger.contract_revision,
            total_tokens: a.total_tokens,
            settled_tokens: settled,
            held_tokens: held,
            attempts: ledger.attempts.len(),
            max_attempts: a.max_attempts,
            deadline_ms: ledger.deadline_ms,
            status: status.to_owned(),
            agents: a.agents.clone(),
            waiting_for,
            lead_decision,
        }))
    }
}
