use crate::{canonical_digest, input, valid_id, validation};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io;

pub const CRA: &[u8] = include_bytes!("eu-cra.json");

/// Independently supplied catalog. An assessment cannot define the current requirements.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub format: String,
    pub id: String,
    pub version: String,
    pub title: String,
    pub scope: String,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sha256: Option<String>,
    pub requirements: Vec<Requirement>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Requirement {
    pub id: String,
    pub reference: String,
    pub question: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_exclusion: bool,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Assessment {
    pub format: String,
    pub project_id: String,
    pub spec_revision: String,
    /// Preserve the reviewed questions for a comparison even after a profile update.
    pub profile: Profile,
    pub decisions: BTreeMap<String, Decision>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub status: Disposition,
    #[serde(default)]
    pub rationale: String,
    #[serde(default)]
    pub links: Vec<Link>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Disposition {
    Applicable,
    NotApplicable,
    #[default]
    Undecided,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(untagged, deny_unknown_fields)]
pub enum Link {
    Claim {
        action: String,
        rule: String,
        postcondition: usize,
    },
    Source {
        source: String,
    },
}

fn parse<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> io::Result<T> {
    let v = input::parse(bytes).map_err(io::Error::other)?;
    Ok(serde_json::from_value(validation::to_json(&v)?)?)
}

fn hex_digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

impl Profile {
    pub fn parse(bytes: &[u8]) -> io::Result<Self> {
        let profile: Self = parse(bytes)?;
        profile.validate()?;
        Ok(profile)
    }

    pub fn revision(&self) -> String {
        canonical_digest(&serde_json::to_value(self).expect("profile contains only JSON data"))
    }

    pub(super) fn validate(&self) -> io::Result<()> {
        if self.format != "gdd-coverage-profile/0.1"
            || !valid_id(&self.id)
            || [&self.title, &self.version, &self.scope, &self.source]
                .iter()
                .any(|s| s.trim().is_empty())
            || self.requirements.is_empty()
            || self
                .source_sha256
                .as_deref()
                .is_some_and(|s| !hex_digest(s))
        {
            return Err(io::Error::other(
                "Expected a complete, nonempty gdd-coverage-profile/0.1.",
            ));
        }
        let mut ids = BTreeSet::new();
        for r in &self.requirements {
            if !valid_id(&r.id)
                || !ids.insert(&r.id)
                || r.reference.trim().is_empty()
                || r.question.trim().is_empty()
                || r.selector.as_ref().is_some_and(|s| s.trim().is_empty())
            {
                return Err(io::Error::other(format!(
                    "Invalid or duplicate requirement {:?}.",
                    r.id
                )));
            }
        }
        Ok(())
    }
}

impl Assessment {
    pub fn parse(bytes: &[u8]) -> io::Result<Self> {
        let a: Self = parse(bytes)?;
        a.validate()?;
        Ok(a)
    }

    pub(super) fn validate(&self) -> io::Result<()> {
        self.profile.validate()?;
        if self.format != "gdd-assessment/0.1"
            || !valid_id(&self.project_id)
            || !self
                .spec_revision
                .strip_prefix("sha256:")
                .is_some_and(hex_digest)
        {
            return Err(io::Error::other(
                "Invalid assessment format, project or spec revision.",
            ));
        }
        let ids: BTreeSet<_> = self.profile.requirements.iter().map(|r| &r.id).collect();
        for (id, d) in &self.decisions {
            let invalid = d.links.iter().any(|link| match link {
                Link::Claim { action, rule, .. } => !valid_id(action) || !valid_id(rule),
                Link::Source { source } => !valid_id(source),
            });
            if invalid
                || !ids.contains(id)
                || d.links.iter().collect::<BTreeSet<_>>().len() != d.links.len()
            {
                return Err(io::Error::other(format!(
                    "Unknown decision, invalid ID or duplicate link for {id}."
                )));
            }
        }
        Ok(())
    }
}
