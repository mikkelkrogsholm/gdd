//! Forecast the remaining queue without spending a reservation or running a worker.
use super::{Job, Json, PackagePhase, RunPhase, contract, io, json};
use crate::report::CheckResult;

impl Job<'_> {
    pub(super) fn completion(&self, remaining: Option<u64>, now: u64) -> io::Result<Json> {
        let limits = &self.contract.limits;
        let state = &self.status.state;
        let used = self.ledger.attempts.len();
        let available = limits.max_attempts.saturating_sub(used);
        // Later bases and attempt numbers can change. Measure the smallest
        // next attempt ID against the current revision, then recheck on dispatch.
        let id = format!("focus.{}", used + 1);
        let mut minimum = 0u64;
        let mut oversized = vec![];
        let mut unsettled = vec![];
        for packet in self.plan["packages"].as_array().expect("verified plan") {
            let name = packet["id"].as_str().expect("verified package");
            match state.packages[name].status {
                PackagePhase::Integrated => continue,
                PackagePhase::Pending => (),
                _ => {
                    // A host can still recover an interrupted attempt or
                    // integrate a submitted result without another worker.
                    unsettled.push(name);
                    continue;
                }
            }
            minimum += 1;
            let brief = contract::payload(&self.plan, packet, &state.code_revision, &id)?;
            let bytes = serde_json::to_vec(&brief)?.len();
            if bytes > limits.brief_bytes {
                oversized.push(json!({"package":name,"bytes":bytes,"limit":limits.brief_bytes}));
            }
        }
        let attempts = minimum.saturating_sub(available as u64);
        // A reservation is released on settlement. A shortfall against all
        // full reservations is a risk, not proof of actual future spend.
        let tokens = remaining.map(|n| {
            (u128::from(minimum) * u128::from(limits.tokens_per_attempt))
                .saturating_sub(u128::from(n))
        });
        let deadline = now >= self.ledger.deadline_ms;
        let readiness = self.status.report.result("readiness");
        let status = if state.status == RunPhase::Cancelled
            || readiness != CheckResult::Pass
            || !oversized.is_empty()
            || attempts > 0
            || minimum > 0 && (deadline || remaining.is_some_and(|n| n < limits.tokens_per_attempt))
        {
            "blocked"
        } else if remaining.is_none() || !unsettled.is_empty() {
            "unknown"
        } else if tokens.is_some_and(|n| n > 0) {
            "at_risk"
        } else {
            "no_known_blocker"
        };
        Ok(
            json!({"status":status,"minimum_attempts":minimum,"remaining_attempts":available,
            "attempt_shortfall":attempts,"reservation_shortfall_tokens":tokens,
            "oversized_briefs":oversized,"unsettled_packages":unsettled,
            "deadline_reached":deadline,"readiness":readiness}),
        )
    }
}
