//! Load model documents and compute a snapshot from the bytes read.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::input::Value;
use crate::report::{Check, CheckResult};

mod capture;
mod index;
mod reader;
pub(crate) mod repository;

pub(crate) use capture::{add_record_input, capture, load_for_inspection};
pub use capture::{
    load, load_for_knowledge, load_for_readiness, load_model_only, load_with_records,
};
pub(crate) use reader::{open_regular, portable_path, read_regular, resolve_local};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DocumentKind {
    Manifest02,
    Manifest03,
    Fragment02,
    Fragment03,
    Extension,
    Records,
    Report,
    Snapshot,
    Other,
}

impl DocumentKind {
    fn from_value(value: &Value) -> Self {
        match get_string(value, "format") {
            Some("gdd/0.2") => Self::Manifest02,
            Some("gdd/0.3") => Self::Manifest03,
            Some("gdd-fragment/0.2") => Self::Fragment02,
            Some("gdd-fragment/0.3") => Self::Fragment03,
            Some("gdd-extension/0.2") => Self::Extension,
            Some("gdd-records/0.2") => Self::Records,
            Some("gdd-report/0.2") => Self::Report,
            Some("gdd-snapshot/0.2") => Self::Snapshot,
            _ => Self::Other,
        }
    }

    pub fn format(self) -> &'static str {
        match self {
            Self::Manifest02 => "gdd/0.2",
            Self::Manifest03 => "gdd/0.3",
            Self::Fragment02 => "gdd-fragment/0.2",
            Self::Fragment03 => "gdd-fragment/0.3",
            Self::Extension => "gdd-extension/0.2",
            Self::Records => "gdd-records/0.2",
            Self::Report => "gdd-report/0.2",
            Self::Snapshot => "gdd-snapshot/0.2",
            Self::Other => "unknown",
        }
    }

    pub fn is_manifest(self) -> bool {
        matches!(self, Self::Manifest02 | Self::Manifest03)
    }
}

#[derive(Clone, Debug)]
pub struct Asset {
    /// Resolved path relative to the bundle root, with POSIX separators.
    pub path: String,
    pub sha256: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Document {
    pub kind: DocumentKind,
    pub asset: Asset,
    pub value: Value,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Outcome {
    Fail,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Location {
    pub file: String,
    pub pointer: String,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum FormatIssue {
    Missing,
    Expected(DocumentKind),
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub code: &'static str,
    pub outcome: Outcome,
    pub dimension: &'static str,
    pub message: Box<str>,
    pub location: Location,
    pub related_ids: Box<[String]>,
    pub(crate) semantic_only: bool,
    pub(crate) format_issue: Option<FormatIssue>,
    // Raw pin and read failures also serve the archive API. The declaration
    // assessment supplies their consumer-facing checks.
    pub(crate) extension_capture: bool,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}{}: {}: {}",
            self.location.file, self.location.pointer, self.code, self.message
        )
    }
}

#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub format: &'static str,
    pub revision: String,
    pub assets: Vec<SnapshotAsset>,
}

#[derive(Debug, Serialize)]
pub struct SnapshotAsset {
    pub path: String,
    pub sha256: String,
}

#[derive(Debug)]
pub struct LocatedRecord<'a> {
    pub id: &'a str,
    pub value: &'a Value,
    pub location: &'a Location,
}

/// Keep the original observation even when it cannot enter a pinned snapshot.
#[derive(Debug)]
enum ExtensionAsset {
    Pinned(usize),
    Unpinned(Document),
    Malformed(Asset),
    Unreadable(Diagnostic),
}

#[derive(Debug)]
struct ExtensionAssessment {
    namespace: String,
    path: String,
    asset: ExtensionAsset,
    representation: Check,
    checks: Vec<Check>,
}

impl ExtensionAssessment {
    fn accepted(&self) -> bool {
        self.representation.result == CheckResult::Pass
    }

    fn checks(&self, unsupported: &[String]) -> impl Iterator<Item = Check> {
        let consumer = (self.accepted() && unsupported.contains(&self.namespace)).then(|| {
            Check::from(&unknown(
                "EXTENSION_UNSUPPORTED",
                &self.path,
                "",
                "Extension explicitly unsupported by this consumer.",
            ))
        });
        std::iter::once(&self.representation)
            .chain(&self.checks)
            .cloned()
            .chain(consumer)
    }
}

#[derive(Debug, Default)]
pub struct Bundle {
    path: PathBuf,
    documents: Vec<Document>,
    secondary_start: Option<usize>,
    declared_record_paths: BTreeSet<PathBuf>,
    // A paired capture validates each contributing root before it can supply
    // a project identity or record declarations. Reuse these checks in reports.
    representation_checks: BTreeMap<usize, Check>,
    normative_sources: BTreeMap<String, Asset>,
    source_mismatches: BTreeMap<String, String>,
    fragment_declarations: BTreeMap<String, String>,
    advisory_paths: BTreeMap<String, Result<String, String>>,
    advisory_assets: BTreeMap<String, Asset>,
    extensions: BTreeMap<String, usize>,
    extension_assessments: Vec<ExtensionAssessment>,
    secondary_extension_checks: Vec<Check>,
    locations: BTreeMap<String, Location>,
    nodes: BTreeMap<String, usize>,
    edges: Vec<(String, usize, usize)>,
    colliding_edges: Vec<(String, usize, usize, Location)>,
    records: BTreeMap<String, (usize, Location)>,
    diagnostics: Vec<Diagnostic>,
    snapshot: Option<Snapshot>,
}

impl Bundle {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn root_document(&self) -> Option<&Document> {
        self.primary_documents().first()
    }

    pub fn manifest(&self) -> Option<&Document> {
        self.root_document().filter(|doc| doc.kind.is_manifest())
    }

    /// Documents read from the primary input, its fragments and declared assets.
    pub fn primary_documents(&self) -> &[Document] {
        &self.documents[..self.secondary_start.unwrap_or(self.documents.len())]
    }

    /// All captured documents, including an explicitly supplied secondary input.
    pub fn documents(&self) -> &[Document] {
        &self.documents
    }

    pub(crate) fn representation_check(&self, index: usize) -> Option<Check> {
        self.representation_checks
            .get(&index)
            .cloned()
            .or_else(|| crate::validation::representation_check(&self.documents[index]))
    }

    pub(crate) fn declared_extension(&self, index: usize) -> bool {
        self.documents[index].kind == DocumentKind::Extension
            && index != 0
            && Some(index) != self.secondary_start
    }

    pub(crate) fn primary_extensions_accepted(&self) -> bool {
        self.extension_assessments
            .iter()
            .all(ExtensionAssessment::accepted)
    }

    pub(crate) fn extension_checks<'a>(
        &'a self,
        unsupported: &'a [String],
    ) -> impl Iterator<Item = Check> + 'a {
        self.extension_assessments
            .iter()
            .flat_map(|ext| ext.checks(unsupported))
            .chain(self.secondary_extension_checks.iter().cloned())
    }

    fn validate_document(&mut self, index: usize) -> bool {
        let Some(check) = crate::validation::representation_check(&self.documents[index]) else {
            return false;
        };
        let valid = check.result == CheckResult::Pass;
        self.representation_checks.insert(index, check);
        valid
    }

    fn accepted_root(&self) -> Option<&Document> {
        self.representation_checks
            .get(&0)
            .filter(|c| c.result == CheckResult::Pass)
            .and_then(|_| self.root_document())
    }

    pub fn normative_sources(&self) -> &BTreeMap<String, Asset> {
        &self.normative_sources
    }

    pub(crate) fn source_mismatch(&self, id: &str) -> Option<&str> {
        self.source_mismatches.get(id).map(String::as_str)
    }

    pub(crate) fn contract_asset(&self, id: &str) -> Result<&Asset, &str> {
        if let Some(asset) = self.normative_sources.get(id) {
            return Ok(asset);
        }
        let path = self
            .advisory_paths
            .get(id)
            .ok_or("The source could not be loaded")?
            .as_deref()
            .map_err(String::as_str)?;
        self.captured_asset(path)
            .ok_or("The source could not be loaded")?
            .map_err(|issue| issue.message.as_ref())
    }

    fn captured_asset(&self, path: &str) -> Option<Result<&Asset, &Diagnostic>> {
        self.advisory_assets
            .get(path)
            .or_else(|| self.normative_sources.values().find(|a| a.path == path))
            .or_else(|| {
                self.primary_documents()
                    .iter()
                    .map(|d| &d.asset)
                    .find(|a| a.path == path)
            })
            .map(Ok)
            .or_else(|| {
                self.extension_assessments
                    .iter()
                    .find_map(|ext| match &ext.asset {
                        ExtensionAsset::Unpinned(doc) if doc.asset.path == path => {
                            Some(Ok(&doc.asset))
                        }
                        ExtensionAsset::Malformed(asset) if asset.path == path => Some(Ok(asset)),
                        ExtensionAsset::Unreadable(issue)
                            if issue.code == "SOURCE_UNAVAILABLE"
                                && issue.location.file == path =>
                        {
                            Some(Err(issue))
                        }
                        _ => None,
                    })
            })
    }

    pub fn extensions(&self) -> impl Iterator<Item = (&str, &Document)> {
        self.extensions
            .iter()
            .map(|(namespace, index)| (namespace.as_str(), &self.documents[*index]))
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.snapshot.as_ref()
    }

    pub fn exit_code(&self) -> u8 {
        let schema_results = self
            .representation_checks
            .values()
            .map(|check| check.result);
        if self
            .diagnostics
            .iter()
            .any(|issue| issue.outcome == Outcome::Fail)
            || schema_results
                .clone()
                .any(|result| result == CheckResult::Fail)
        {
            1
        } else if self.diagnostics.is_empty()
            && schema_results
                .into_iter()
                .all(|result| result == CheckResult::Pass)
        {
            0
        } else {
            2
        }
    }
}

fn get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Object(values) => values.get(key),
        _ => None,
    }
}

fn get_string<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    match get(value, key)? {
        Value::String(value) => Some(value),
        _ => None,
    }
}

fn array(value: Option<&Value>) -> Option<&[Value]> {
    match value? {
        Value::Array(values) => Some(values),
        _ => None,
    }
}

fn registry<'a>(value: &'a Value, key: &str) -> Option<&'a BTreeMap<String, Value>> {
    match get(value, key)? {
        Value::Object(values) => Some(values),
        _ => None,
    }
}

pub(crate) fn valid_hash(hash: &str) -> bool {
    hash.len() == 64
        && hash
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn member_pointer(registry: &str, id: &str) -> String {
    format!("/{registry}/{}", escape_segment(id))
}

fn escape_segment(segment: &str) -> String {
    segment.replace('~', "~0").replace('/', "~1")
}

fn shape(file: &str, pointer: &str, expected: &str) -> Diagnostic {
    invalid(
        "SCHEMA_INVALID",
        file,
        pointer,
        format!("Expected {expected}."),
    )
}

fn invalid(
    code: &'static str,
    file: &str,
    pointer: &str,
    message: impl Into<String>,
) -> Diagnostic {
    Diagnostic {
        code,
        outcome: Outcome::Fail,
        dimension: "model",
        message: message.into().into_boxed_str(),
        location: Location {
            file: file.into(),
            pointer: pointer.into(),
        },
        related_ids: Box::new([]),
        semantic_only: false,
        format_issue: None,
        extension_capture: false,
    }
}

fn unknown(
    code: &'static str,
    file: &str,
    pointer: &str,
    message: impl Into<String>,
) -> Diagnostic {
    Diagnostic {
        outcome: Outcome::Unknown,
        ..invalid(code, file, pointer, message)
    }
}
