//! Minimum verification depth per action postcondition. This is additive:
//! every blocking method still passes through the ordinary evidence assessor.

use super::{Model, get, implementation::Requirement, items, pdd, string, strings, text};
use crate::input::Value;
use crate::report::{Check, CheckResult, Diagnostic};
use clap::ValueEnum;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const FORMAT: &str = "gdd-verification/0.1";
pub(crate) const GAP_PREFIX: &str = "implementation.profile.";

/// The order is cumulative. A profile never authorizes an execution.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Standard,
    Defensive,
    Adversarial,
    HighAssurance,
}

impl Level {
    pub fn name(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Defensive => "defensive",
            Self::Adversarial => "adversarial",
            Self::HighAssurance => "high-assurance",
        }
    }

    pub fn requirements(self) -> &'static str {
        match self {
            Self::Standard => "Map each postcondition to a test or proof.",
            Self::Defensive => {
                "Include a negative control in a test or proof for each postcondition."
            }
            Self::Adversarial => {
                "Use two different controlled methods per postcondition, including a test and distinct controls."
            }
            Self::HighAssurance => {
                "Add an independent review of each postcondition to the adversarial level."
            }
        }
    }
}

pub(crate) fn profile(manifest: &Value) -> Option<&Value> {
    get(get(manifest, "project")?, "verification_profile")
}

/// Resolve the exact action override on a schema-validated manifest.
pub fn level(manifest: &Value, id: &str) -> Option<Level> {
    let profile = profile(manifest)?;
    let value = get(profile, "overrides")
        .and_then(|levels| get(levels, id))
        .or_else(|| get(profile, "default"))?;
    Level::from_str(text(value)?, false).ok()
}

#[derive(Default)]
struct Coverage<'a> {
    baseline: bool,
    controlled: bool,
    test: bool,
    methods: BTreeSet<&'a str>,
    controls: BTreeSet<&'a str>,
    reviews: BTreeSet<&'a str>,
}

impl<'a> Coverage<'a> {
    fn include(&mut self, kind: pdd::Kind, method: &'a str, plan: &'a Value) {
        use pdd::Kind::*;
        let method = method.trim();
        if method.is_empty() {
            return;
        }
        if matches!(kind, Review) {
            if strings(plan, "required_environment").any(|s| s == "independent_reviewer") {
                self.reviews.insert(method);
            }
            return;
        }
        let baseline = matches!(kind, Test | Proof);
        self.baseline |= baseline;
        let mut controls = strings(plan, "negative_controls")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .peekable();
        if controls.peek().is_some() {
            self.controlled |= baseline;
            self.test |= matches!(kind, Test);
            self.methods.insert(method);
            self.controls.extend(controls);
        }
    }

    fn missing(&self, level: Level) -> Option<&'static str> {
        if !self.baseline {
            Some(Level::Standard.requirements())
        } else if level >= Level::Defensive && !self.controlled {
            Some(Level::Defensive.requirements())
        } else if level >= Level::Adversarial
            && (!self.test || self.methods.len() < 2 || self.controls.len() < 2)
        {
            Some(Level::Adversarial.requirements())
        } else if level == Level::HighAssurance && self.reviews.is_subset(&self.methods) {
            Some(
                "Include a distinct review method requiring the independent_reviewer environment field.",
            )
        } else {
            None
        }
    }
}

fn gap(scope: &str, reason: String) -> Check {
    let mut check = Check::new(
        format!("{GAP_PREFIX}{scope}"),
        "implementation",
        CheckResult::Unknown,
        &reason,
    );
    check.scope.push(scope.to_owned());
    check.diagnostics.push(
        Diagnostic::new(
            "CHECK_PLAN_MISSING",
            CheckResult::Unknown,
            reason,
            None,
            "/project/verification_profile",
        )
        .with_related_ids([scope]),
    );
    check
}

/// Count only selected blocking plans with valid claim mappings. Evidence for
/// every such plan is assessed separately, including controls and environment.
pub(super) fn gaps(
    model: &Model<'_>,
    targets: Option<&BTreeSet<&str>>,
    requirements: &[Requirement<'_>],
) -> Vec<Check> {
    let mut coverage = BTreeMap::new();
    for (&id, node) in &model.nodes {
        if string(node, "kind") == "action" && targets.is_none_or(|ids| ids.contains(id)) {
            let count = get(node, "contract").map_or(0, |c| items(c, "postconditions").len());
            coverage.insert(
                id,
                (0..count).map(|_| Coverage::default()).collect::<Vec<_>>(),
            );
        }
    }
    if coverage.is_empty() {
        return vec![gap(
            "scope",
            "Select an action target for the verification profile.".into(),
        )];
    }
    let mut gaps = Vec::new();
    for req in requirements {
        let Ok(intent) = pdd::mapped_intent(model, req.rule, req.method) else {
            gaps.push(gap(
                req.rule,
                format!("{} / {} needs a valid PDD mapping.", req.rule, req.method),
            ));
            continue;
        };
        let Some((_, plan)) = req.plan else { continue };
        for (id, indices) in intent.claims {
            if let Some(claims) = coverage.get_mut(id.as_str()) {
                for index in indices {
                    claims[index].include(intent.kind, req.method, plan);
                }
            }
        }
    }
    for (id, claims) in coverage {
        let Some(level) = level(&model.manifest.value, id) else {
            gaps.push(gap(id, format!("{id} has no valid verification level.")));
            continue;
        };
        if claims.is_empty() {
            gaps.push(gap(
                id,
                format!("{id} needs postconditions for verification."),
            ));
        }
        for (n, claim) in claims.iter().enumerate() {
            if let Some(missing) = claim.missing(level) {
                gaps.push(gap(id, format!("{id}[{n}] ({}) · {missing}", level.name())));
            }
        }
    }
    for (index, check) in gaps.iter_mut().enumerate() {
        check.check_id.push_str(&format!(".{index}"));
    }
    gaps
}
