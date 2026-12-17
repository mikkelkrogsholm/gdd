//! Reviewed EU sources. Coverage assessments stay offline and independent of
//! source freshness. Only explicit calls to download() or check_live() use HTTP.
mod formex;
mod publications;

use super::{CRA, Profile};
use crate::sha256;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};

const MAX_BYTES: usize = 8 * 1024 * 1024;
type Hashes = BTreeMap<String, String>;

fn section_hashes(profile: &str) -> io::Result<Hashes> {
    let mut index: BTreeMap<String, Hashes> =
        serde_json::from_str(include_str!("law-sections.json"))?;
    index
        .remove(profile)
        .ok_or_else(|| io::Error::other("Missing reviewed section index."))
}

pub struct Law {
    id: &'static str,
    celex: &'static str,
    archive: &'static str,
    catalog: &'static [u8],
}

pub const BUILTINS: &[Law] = &[
    Law {
        id: "eu-cra",
        celex: "02024R2847-20241120",
        archive: "https://publications.europa.eu/resource/cellar/343ab8c4-d80e-11ef-be2a-01aa75ed71a1.0001.01/zip",
        catalog: CRA,
    },
    Law {
        id: "eu-gdpr",
        celex: "02016R0679-20160504",
        archive: "https://publications.europa.eu/resource/cellar/5f2552c2-cc45-11e6-ad7c-01aa75ed71a1.0022.01/zip",
        catalog: include_bytes!("eu-gdpr.json"),
    },
    Law {
        id: "eu-nis2",
        celex: "02022L2555-20221227",
        archive: "https://publications.europa.eu/resource/cellar/2910a5ae-0a8c-11ee-b12e-01aa75ed71a1.0005.01/zip",
        catalog: include_bytes!("eu-nis2.json"),
    },
    Law {
        id: "eu-ai-act",
        celex: "02024R1689-20260727",
        archive: "https://publications.europa.eu/resource/cellar/b1730fb2-8f1c-11f1-9262-01aa75ed71a1.0001.01/zip",
        catalog: include_bytes!("eu-ai-act.json"),
    },
];

pub fn find(id: &str) -> Option<&'static Law> {
    BUILTINS.iter().find(|law| law.id == id)
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Status {
    Match,
    Changed,
    Unknown,
}

#[derive(Debug, Serialize)]
pub struct SourceCheck {
    pub profile: &'static str,
    pub status: Status,
    pub live: bool,
    pub expected_celex: &'static str,
    pub observed_celex: Option<String>,
    pub expected_sha256: String,
    pub observed_sha256: Option<String>,
    pub section_sha256: Hashes,
    pub changed: Vec<String>,
    pub unresolved: Vec<String>,
    pub error: Option<String>,
}

impl SourceCheck {
    pub fn exit_code(&self) -> u8 {
        match self.status {
            Status::Match => 0,
            Status::Changed => 1,
            Status::Unknown => 2,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Passage {
    pub format: &'static str,
    pub profile: &'static str,
    pub id: String,
    pub question: String,
    pub reference: String,
    pub source: String,
    pub archive: &'static str,
    pub celex: &'static str,
    pub source_sha256: String,
    pub selector: String,
    pub text: String,
    pub xml: String,
}

/// Bound the size of both local XML and each data stream from the Office.
pub fn read_xml(reader: impl Read) -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    reader.take((MAX_BYTES + 1) as u64).read_to_end(&mut data)?;
    if data.len() > MAX_BYTES {
        return Err(io::Error::other("EU source exceeds the 8 MiB limit."));
    }
    Ok(data)
}

impl Law {
    pub fn id(&self) -> &'static str {
        self.id
    }
    pub fn celex(&self) -> &'static str {
        self.celex
    }
    pub fn archive(&self) -> &'static str {
        self.archive
    }
    fn act(&self) -> &'static str {
        &self.celex[1..10]
    }

    pub fn profile(&self) -> io::Result<Profile> {
        let p = Profile::parse(self.catalog)?;
        if p.id != self.id
            || p.source_sha256.is_none()
            || p.requirements.iter().any(|r| r.selector.is_none())
        {
            return Err(io::Error::other("Incomplete built-in source metadata."));
        }
        Ok(p)
    }

    /// Download the reviewed version only. Never return substitute text.
    pub fn download(&self) -> io::Result<Vec<u8>> {
        let bytes = publications::pinned(self)?;
        self.verify(&bytes)?;
        Ok(bytes)
    }

    fn verify(&self, bytes: &[u8]) -> io::Result<Profile> {
        let profile = self.profile()?;
        if bytes.len() > MAX_BYTES || profile.source_sha256.as_ref() != Some(&sha256(bytes)) {
            return Err(io::Error::other(
                "XML does not match the reviewed SHA-256. Run gdd law check and review the source.",
            ));
        }
        Ok(profile)
    }

    /// Look up a single catalog entry. Text from a different release must
    /// never appear under the reviewed citation.
    pub fn show(&self, id: &str, bytes: &[u8]) -> io::Result<Passage> {
        let profile = self.verify(bytes)?;
        let r = profile
            .requirements
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(|| {
                io::Error::other(format!("Unknown requirement {id} for {}.", self.id))
            })?;
        let selector = r.selector.unwrap();
        let xml = std::str::from_utf8(bytes).map_err(io::Error::other)?;
        let doc = formex::parse(xml)?;
        let node = formex::select(doc.root_element(), &selector).ok_or_else(|| {
            io::Error::other("Expected exactly one XML element for the requirement.")
        })?;
        let element = &xml[node.range()];
        if section_hashes(self.id)?.get(id) != Some(&sha256(element.as_bytes())) {
            return Err(io::Error::other(
                "Selected XML element differs from its reviewed digest.",
            ));
        }
        Ok(Passage {
            format: "gdd-law-passage/0.1",
            profile: self.id,
            id: r.id,
            reference: r.reference,
            question: r.question,
            celex: self.celex,
            source: profile.source,
            archive: self.archive,
            source_sha256: profile.source_sha256.unwrap(),
            selector,
            text: formex::text(node),
            xml: element.to_owned(),
        })
    }

    /// Compare a local file only. A matching local digest says nothing about
    /// subsequent publications.
    pub fn check_xml(&self, bytes: &[u8]) -> io::Result<SourceCheck> {
        let profile = self.profile()?;
        let mut check = self.report(&profile, false);
        if let Err(e) = self.compare(&profile, bytes, &mut check) {
            check.error = Some(e.to_string());
        }
        Ok(check)
    }

    /// Discover new consolidations, then recheck the actual bytes even when
    /// the CELEX date has not changed. An outage cannot give a positive result.
    pub fn check_live(&self) -> io::Result<SourceCheck> {
        let profile = self.profile()?;
        let mut check = self.report(&profile, true);
        let result = publications::discover(self).and_then(|current| {
            if current != self.celex {
                check.status = Status::Changed;
            }
            check.observed_celex = Some(current.clone());
            let bytes = publications::fetch(self, &current)?;
            self.compare(&profile, &bytes, &mut check)
        });
        if let Err(e) = result {
            check.error = Some(e.to_string());
        }
        Ok(check)
    }

    fn report(&self, profile: &Profile, live: bool) -> SourceCheck {
        SourceCheck {
            profile: self.id,
            status: Status::Unknown,
            live,
            expected_celex: self.celex,
            observed_celex: None,
            expected_sha256: profile.source_sha256.clone().unwrap(),
            observed_sha256: None,
            section_sha256: Hashes::new(),
            changed: vec![],
            unresolved: vec![],
            error: None,
        }
    }

    fn compare(&self, profile: &Profile, bytes: &[u8], check: &mut SourceCheck) -> io::Result<()> {
        if bytes.len() > MAX_BYTES {
            return Err(io::Error::other("Oversized FORMEX source."));
        }
        let doc = formex::parse(std::str::from_utf8(bytes).map_err(io::Error::other)?)?;
        let root = doc.root_element();
        let id = formex::identity(root, self.act())?;
        if check
            .observed_celex
            .as_ref()
            .is_some_and(|expected| *expected != id)
        {
            return Err(io::Error::other("XML date does not match the EU index."));
        }
        let digest = sha256(bytes);
        let changed = digest != check.expected_sha256 || id != self.celex;
        check.observed_celex = Some(id);
        check.observed_sha256 = Some(digest);
        let reviewed = section_hashes(self.id)?;
        let mut seen = BTreeSet::new();
        for r in &profile.requirements {
            let Some(node) = formex::select(root, r.selector.as_deref().unwrap()).filter(|n| {
                seen.insert(n.range().start)
                    && n.descendants().any(|child| {
                        child.is_text() && child.text().is_some_and(|t| !t.trim().is_empty())
                    })
            }) else {
                check.unresolved.push(r.id.clone());
                continue;
            };
            let hash = sha256(&bytes[node.range()]);
            if reviewed.get(&r.id) != Some(&hash) {
                check.changed.push(r.id.clone());
            }
            check.section_sha256.insert(r.id.clone(), hash);
        }
        if changed {
            check.status = Status::Changed;
        } else if check.changed.is_empty()
            && check.unresolved.is_empty()
            && reviewed.len() == profile.requirements.len()
        {
            check.status = Status::Match;
        } else {
            check.error = Some("Reviewed XML and selector index disagree.".into());
        }
        Ok(())
    }
}
