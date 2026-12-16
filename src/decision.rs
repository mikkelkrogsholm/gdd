//! Pure decisions shared by the validator and the PDD report. Verus checks
//! this file directly. Its annotations disappear in an ordinary Rust build.
#![cfg_attr(verus_keep_ghost, feature(proc_macro_hygiene))]

#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Clone, Copy)]
#[cfg_attr(
    not(verus_keep_ghost),
    derive(
        Debug,
        Eq,
        Ord,
        PartialEq,
        PartialOrd,
        serde::Deserialize,
        serde::Serialize
    )
)]
#[cfg_attr(not(verus_keep_ghost), serde(rename_all = "UPPERCASE"))]
pub enum CheckResult {
    Pass,
    Granted,
    Unknown,
    Unresolved,
    Fail,
    Denied,
}

use CheckResult::*;

/// Generic reports combine both authorization and validation dimensions.
#[cfg_attr(verus_keep_ghost, verus_spec(out => ensures
    (out == Denied) == (a == Denied || b == Denied),
    (out == Fail || out == Denied) == (a == Fail || b == Fail || a == Denied || b == Denied),
    (out == Pass) == (a == Pass && b == Pass),
    (out == Pass || out == Granted) == ((a == Pass || a == Granted) && (b == Pass || b == Granted)),
    (out == Unresolved) == ((a == Unresolved || b == Unresolved) &&
        a != Fail && b != Fail && a != Denied && b != Denied),
))]
pub fn stronger(a: CheckResult, b: CheckResult) -> CheckResult {
    match (a, b) {
        (Denied, _) | (_, Denied) => Denied,
        (Fail, _) | (_, Fail) => Fail,
        (Unresolved, _) | (_, Unresolved) => Unresolved,
        (Unknown, _) | (_, Unknown) => Unknown,
        (Granted, _) | (_, Granted) => Granted,
        (Pass, Pass) => Pass,
    }
}

/// A strict check accepts only positive evidence. Permission to act is
/// independent of correctness and cannot stand in for a passing check.
#[cfg_attr(verus_keep_ghost, verus_spec(out => ensures
    (out == Pass) == (values.len() > 0 && forall|k: int| 0 <= k < values.len() ==> values[k] == Pass),
    (out == Fail) == (exists|k: int| 0 <= k < values.len() && (values[k] == Fail || values[k] == Denied)),
    out == Pass || out == Unknown || out == Fail,
))]
pub fn required(values: &[CheckResult]) -> CheckResult {
    if values.is_empty() {
        return Unknown;
    }
    let mut i = 0;
    let mut result = Pass;
    #[cfg_attr(verus_keep_ghost, verus_spec(
        invariant
            i <= values.len(),
            result == Pass || result == Unknown,
            forall|k: int| 0 <= k < i ==> values[k] != Fail && values[k] != Denied,
            (result == Pass) == (forall|k: int| 0 <= k < i ==> values[k] == Pass),
        decreases values.len() - i,
    ))]
    while i < values.len() {
        match values[i] {
            Fail | Denied => return Fail,
            Unknown | Unresolved | Granted => result = Unknown,
            Pass => {}
        }
        i += 1;
    }
    result
}

#[cfg_attr(verus_keep_ghost, verus_spec(out => ensures
    (out == Pass) == (model == Pass && ready == Pass && checks == Pass && !gap),
    (out == Fail) == (model == Fail || model == Denied || ready == Fail ||
        ready == Denied || checks == Fail || checks == Denied),
    out == Pass || out == Unknown || out == Fail,
))]
pub fn gate(model: CheckResult, ready: CheckResult, checks: CheckResult, gap: bool) -> CheckResult {
    required(&[model, ready, checks, if gap { Unknown } else { Pass }])
}

#[cfg_attr(verus_keep_ghost, verus_spec(out => ensures
    (out == 0) == (result == Pass || result == Granted),
    (out == 1) == (result == Fail || result == Denied),
    (out == 2) == (result == Unknown || result == Unresolved),
))]
pub fn exit_code(result: CheckResult) -> u8 {
    match result {
        Pass | Granted => 0,
        Fail | Denied => 1,
        Unknown | Unresolved => 2,
    }
}

/// Facts established by the records assessor before accepting an observation.
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct Evidence {
    pub model: bool,
    pub plan: bool,
    pub implementation: bool,
    pub code: bool,
    pub trusted: bool,
    pub valid_plan: bool,
    pub valid_record: bool,
    pub known_scope: bool,
    pub scope_covered: bool,
    pub controls: bool,
    pub binding: bool,
    pub environment: bool,
    pub unambiguous: bool,
}

#[cfg_attr(verus_keep_ghost, verus_spec(out => ensures
    (out == Pass) == (recorded == Pass && f.model && f.plan && f.implementation &&
        f.code && f.trusted && f.valid_plan && f.valid_record && f.known_scope &&
        f.scope_covered && f.controls && f.binding && f.environment && f.unambiguous),
    (out == Fail) == (recorded == Fail && f.model && f.plan && f.implementation &&
        f.code && f.trusted && f.valid_plan && f.valid_record && f.known_scope &&
        f.scope_covered && f.controls && f.binding && f.environment),
    out == Pass || out == Unknown || out == Fail,
))]
pub fn observation(recorded: CheckResult, f: &Evidence) -> CheckResult {
    let current = f.model && f.plan && f.implementation && f.code;
    let provenance = f.trusted && f.valid_plan && f.valid_record;
    let covered = f.known_scope && f.scope_covered && f.controls && f.binding && f.environment;
    if !current || !provenance || !covered {
        return Unknown;
    }
    match recorded {
        Fail => Fail,
        Pass if f.unambiguous => Pass,
        _ => Unknown,
    }
}

/// The caller resolves the actor, active receipts, scope and identity first.
#[cfg_attr(verus_keep_ghost, verus_verify)]
pub struct Authority {
    pub policy_current: bool,
    pub denied: bool,
    pub host_scope: bool,
    pub gate_scope: bool,
    pub eligible: bool,
    pub rejected: bool,
    pub explicit: bool,
    pub approvals: usize,
    pub ambiguous: bool,
}

#[cfg_attr(verus_keep_ghost, verus_spec(out => ensures
    (out == Granted) == (f.policy_current && !f.denied && f.host_scope && f.gate_scope &&
        f.eligible && !f.rejected && !f.ambiguous && (!f.explicit || f.approvals == 1)),
    (out == Denied) == (f.denied || (f.policy_current &&
        (!f.host_scope || !f.gate_scope || (f.eligible && f.rejected)))),
    out == Granted || out == Denied || out == Unresolved,
))]
pub fn authority(f: &Authority) -> CheckResult {
    if f.denied {
        return Denied;
    }
    if !f.policy_current {
        return Unresolved;
    }
    if !f.host_scope || !f.gate_scope {
        return Denied;
    }
    if !f.eligible {
        return Unresolved;
    }
    if f.rejected {
        return Denied;
    }
    if f.ambiguous || (f.explicit && f.approvals != 1) {
        return Unresolved;
    }
    Granted
}

#[cfg_attr(verus_keep_ghost, verus_spec(out => ensures
    out == (!same_package && !ordered && (overlap || shared_workspace)),
))]
pub fn conflict(overlap: bool, shared_workspace: bool, same_package: bool, ordered: bool) -> bool {
    if same_package || ordered {
        return false;
    }
    overlap || shared_workspace
}
