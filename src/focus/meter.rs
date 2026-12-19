//! Observations only. Reading a meter never creates or resets a reservation.
use super::{Contract, Ledger, Path, fs, invalid, io, now_ms, parse};
use crate::model::{get, string};
use crate::workflow_run::Journal;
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
        let a = ledger.allocation.ok_or_else(missing)?;
        if a.plan_revision != string(journal.plan(), "revision")
            || a.tokens_per_attempt == 0
            || ledger.attempts.len() > a.max_attempts
            || ledger.attempts.len() < journal.state().attempts.len()
        {
            return Err(missing());
        }
        let mut dispatches = journal
            .receipts()
            .iter()
            .filter_map(|r| get(r, "event"))
            .filter(|e| string(e, "type") == "dispatch");
        let (mut settled, mut held) = (0u64, 0u64);
        let mut unknown = false;
        for (index, attempt) in ledger.attempts.iter().enumerate() {
            if attempt.reserved != a.tokens_per_attempt || !a.agents.contains_key(&attempt.package)
            {
                return Err(missing());
            }
            match dispatches.next() {
                Some(event)
                    if string(event, "attempt") == attempt.id
                        && string(event, "package") == attempt.package => {}
                None if index + 1 == ledger.attempts.len()
                    && attempt.tokens.is_none()
                    && attempt.outcome == "reserved" => {}
                _ => return Err(missing()),
            }
            if let Some(tokens) = attempt.tokens {
                settled = settled.checked_add(tokens).ok_or_else(missing)?;
            } else {
                held = held.checked_add(attempt.reserved).ok_or_else(missing)?;
                unknown |= attempt.outcome != "reserved";
            }
        }
        let now = now_ms()?;
        let status = if unknown || now < ledger.started_ms {
            "reconcile"
        } else if held > 0 {
            "unsettled"
        } else if now >= ledger.deadline_ms {
            "deadline"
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
            agents: a.agents,
        }))
    }
}
