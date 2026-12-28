//! Typed architecture facts over frozen, caller-supplied inputs.
//!
//! An adapter starts with a [Context], binds each location to [Context::revision],
//! builds a [Capture], then calls [Capture::validate_against] on a second inventory.
//! Use [read] for serialized observations and supply current inputs independently.
//! A rejected input is UNKNOWN. Partial coverage cannot establish absence.
//! Policy, mapping and model revisions belong to the separate assessment.

use crate::{graphify, report::CheckResult};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fmt, sync::OnceLock};

pub const FORMAT: &str = "gdd-architecture-observation/0.1";
pub const PYTHON_PROFILE: &str = "python-imports/0.1";
pub const RUST_PROFILE: &str = "rust-package-declarations/0.1";

pub const BLOOD_PROFILE: &str = "blood/0.1";

/// Capabilities of a static ban. A named test or type check has no graph reach.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct BanProfile {
    pub relation: &'static str,
    pub traversal_unit: &'static str,
    pub reach: &'static [&'static str],
}

pub fn ban_profile(profile: &str) -> Option<BanProfile> {
    let paths = &["direct", "transitive"];
    Some(match profile {
        PYTHON_PROFILE => BanProfile {
            relation: "imports",
            traversal_unit: "component",
            reach: paths,
        },
        RUST_PROFILE => BanProfile {
            relation: "declares_package",
            traversal_unit: "package",
            reach: paths,
        },
        BLOOD_PROFILE => BanProfile {
            relation: "calls",
            traversal_unit: "function",
            reach: &["direct"],
        },
        _ => return None,
    })
}

/// Coverage for one selected rule, after checking input revisions and bindings.
/// Unrelated gaps do not invalidate a current witness. A stale input or a
/// contradiction about that witness makes the evidence unusable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BanCoverage {
    Unusable,
    Partial,
    Complete,
}

impl BanCoverage {
    pub fn current(complete: bool) -> Self {
        if complete {
            Self::Complete
        } else {
            Self::Partial
        }
    }

    pub fn decide(self, witnessed: bool) -> CheckResult {
        match (self, witnessed) {
            (Self::Unusable, _) => CheckResult::Unknown,
            (_, true) => CheckResult::Fail,
            (Self::Complete, false) => CheckResult::Pass,
            (Self::Partial, false) => CheckResult::Unknown,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Producer {
    Python,
    Rust,
    Graphify,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub producer: Producer,
    pub version: String,
    /// Versioned observation profile, such as `python-imports/0.1`.
    pub profile: String,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub resource: String,
    pub sha256: String,
}

impl Input {
    pub fn from_bytes(resource: impl Into<String>, bytes: &[u8]) -> Self {
        Self {
            resource: resource.into(),
            sha256: crate::sha256(bytes),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Context {
    pub source: Source,
    pub implementation: String,
    pub source_root: String,
    /// Fingerprint of the effective adapter configuration, including exclusions.
    pub configuration_revision: String,
    /// Root-relative resources and byte hashes, including any input artifacts.
    pub inventory: Vec<Input>,
}

impl Context {
    /// Canonical JSON digest after ordering the inventory by resource.
    pub fn revision(&self) -> String {
        if self.inventory.is_sorted() {
            return digest(self);
        }
        let mut canonical = self.clone();
        canonical.inventory.sort_unstable();
        digest(&canonical)
    }

    fn relation(&self) -> Result<Relation, CaptureError> {
        use CaptureError as Error;
        let source = &self.source;
        let expected_relation = match (source.producer, source.profile.as_str()) {
            (Producer::Python, PYTHON_PROFILE) => Relation::Imports,
            (Producer::Rust, RUST_PROFILE) => Relation::DeclaresPackage,
            (Producer::Graphify, graphify::SCHEMA_V1_PROFILE) => Relation::MappedGraphify,
            (Producer::Graphify, graphify::AST_PROFILE | graphify::NODE_LINK_PROFILE)
                if source.version == "0.9.75" =>
            {
                Relation::MappedGraphify
            }
            _ => return Err(Error::Context),
        };
        if !crate::valid_id(&source.id)
            || !text(&source.version)
            || !crate::valid_id(&self.implementation)
            || !text(&self.source_root)
            || !self
                .configuration_revision
                .strip_prefix("sha256:")
                .is_some_and(hex_hash)
        {
            return Err(Error::Context);
        }
        Ok(expected_relation)
    }
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Endpoint {
    /// Adapter-local identity, such as a package ID or an observation record ID.
    pub id: String,
    pub resource: String,
    /// Optional selector into a shared resource, such as a Graphify node pointer.
    pub pointer: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Imports,
    DeclaresPackage,
    MappedGraphify,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    SourceToTarget,
    Unknown,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GraphifyRelation {
    pub producer_relation: String,
    pub mapped_relation: String,
    /// The producer's confidence label, when present.
    pub confidence: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub context_revision: String,
    pub resource: String,
    pub pointer: Option<String>,
    /// One-based line number, when known.
    pub line: Option<u64>,
    /// Zero-based column number, when known.
    pub column: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    pub from: String,
    pub to: String,
    pub relation: Relation,
    /// Unknown direction preserves producer order for review only.
    pub direction: Direction,
    pub direction_basis: Option<String>,
    pub graphify: Option<GraphifyRelation>,
    pub evidence: Evidence,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    /// Completeness within the selected profile and configuration.
    pub complete: bool,
    /// Scope limits and unresolved inputs. Incomplete coverage requires a reason.
    pub limits: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Capture {
    pub format: String,
    pub context: Context,
    /// Bind the whole result, including captures with no edges.
    pub context_revision: String,
    pub endpoints: Vec<Endpoint>,
    pub facts: Vec<Fact>,
    pub coverage: Coverage,
}

/// A rejected input supplies no facts for this assessment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaptureError {
    Format,
    Context,
    Inventory,
    Endpoint,
    DuplicateEndpoint,
    Relation,
    Direction,
    Evidence,
    Coverage,
    Order,
    ContextMismatch,
}

impl fmt::Display for CaptureError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::Format => "Malformed or unsupported observation format",
            Self::Context => "Invalid observation context or profile",
            Self::Inventory => "Missing, invalid or duplicate inventory resource",
            Self::Endpoint => "Invalid or unresolved observation endpoint",
            Self::DuplicateEndpoint => "Duplicate observation endpoint identity",
            Self::Relation => "Relation does not match the producing adapter",
            Self::Direction => "Missing or conflicting direction basis",
            Self::Evidence => "Invalid evidence location or foreign context revision",
            Self::Coverage => "Invalid observation coverage or missing limit",
            Self::Order => "Capture entries are out of order or repeated",
            Self::ContextMismatch => "Capture inputs differ from current inputs",
        };
        out.write_str(message)
    }
}

impl std::error::Error for CaptureError {}

impl CaptureError {
    pub fn result(self) -> CheckResult {
        CheckResult::Unknown
    }
}

/// Read one input without running a producer or accepting a verdict.
/// The caller selects the source and profile through the independent context.
pub fn read(bytes: &[u8], current: &Context) -> Result<Capture, CaptureError> {
    static SCHEMA: OnceLock<jsonschema::Validator> = OnceLock::new();
    let schema = SCHEMA.get_or_init(|| {
        let value = serde_json::from_str(include_str!(
            "../schemas/architecture-observation.schema.json"
        ))
        .expect("embedded architecture observation schema");
        crate::validation::build_schema(&value).expect("observation schema compiles offline")
    });
    let value = crate::input::read_ordered_json(bytes).map_err(|_| CaptureError::Format)?;
    if !schema.is_valid(&value) {
        return Err(CaptureError::Format);
    }
    let capture: Capture = serde_json::from_value(value).map_err(|_| CaptureError::Format)?;
    capture.validate_against(current)?;
    Ok(capture)
}

impl Fact {
    fn validate_relation(&self, expected: Relation, complete: bool) -> Result<(), CaptureError> {
        use CaptureError as Error;
        let valid_mapping = match (&self.graphify, self.relation) {
            (Some(mapping), Relation::MappedGraphify) => {
                text(&mapping.producer_relation)
                    && text(&mapping.mapped_relation)
                    && mapping.confidence.as_deref().is_none_or(text)
            }
            (None, Relation::Imports | Relation::DeclaresPackage) => true,
            _ => false,
        };
        if self.relation != expected || !valid_mapping {
            return Err(Error::Relation);
        }
        let direction_valid = match self.direction {
            Direction::SourceToTarget => self.direction_basis.as_deref().is_some_and(text),
            Direction::Unknown => {
                self.relation == Relation::MappedGraphify
                    && self.direction_basis.is_none()
                    && !complete
            }
        };
        if !direction_valid {
            return Err(Error::Direction);
        }
        Ok(())
    }
}

impl Capture {
    /// Sort and validate observations from the supplied context.
    pub fn new(
        context: Context,
        endpoints: Vec<Endpoint>,
        facts: Vec<Fact>,
        coverage: Coverage,
    ) -> Result<Self, CaptureError> {
        let mut capture = Self {
            format: FORMAT.into(),
            context_revision: context.revision(),
            context,
            endpoints,
            facts,
            coverage,
        };
        capture.context.inventory.sort_unstable();
        capture.endpoints.sort_unstable();
        capture.facts.sort_unstable();
        capture.coverage.limits.sort_unstable();
        capture.validate()?;
        Ok(capture)
    }

    /// Check internal consistency. Freshness requires [Self::validate_against].
    pub fn validate(&self) -> Result<(), CaptureError> {
        use CaptureError as Error;

        if self.format != FORMAT {
            return Err(Error::Format);
        }
        let context = &self.context;
        let expected_relation = context.relation()?;
        if context.inventory.is_empty() && self.coverage.complete {
            return Err(Error::Inventory);
        }
        let mut resources = BTreeSet::new();
        for input in &context.inventory {
            if !resource(&input.resource)
                || !hex_hash(&input.sha256)
                || !resources.insert(input.resource.as_str())
            {
                return Err(Error::Inventory);
            }
        }
        let mut ids = BTreeSet::new();
        let mut locations = BTreeSet::new();
        for endpoint in &self.endpoints {
            if !text(&endpoint.id)
                || !resources.contains(endpoint.resource.as_str())
                || !endpoint.pointer.as_deref().is_none_or(pointer)
            {
                return Err(Error::Endpoint);
            }
            let location = (
                &endpoint.resource,
                endpoint.pointer.as_deref().unwrap_or(""),
            );
            if !ids.insert(endpoint.id.as_str()) || !locations.insert(location) {
                return Err(Error::DuplicateEndpoint);
            }
        }
        let revision = context.revision();
        if self.context_revision != revision {
            return Err(Error::ContextMismatch);
        }
        for fact in &self.facts {
            fact.validate_relation(expected_relation, self.coverage.complete)?;
            if !ids.contains(fact.from.as_str()) || !ids.contains(fact.to.as_str()) {
                return Err(Error::Endpoint);
            }
            let evidence = &fact.evidence;
            if evidence.context_revision != revision
                || !resources.contains(evidence.resource.as_str())
                || !evidence.pointer.as_deref().is_none_or(pointer)
                || evidence.line == Some(0)
                || (evidence.column.is_some() && evidence.line.is_none())
            {
                return Err(Error::Evidence);
            }
        }
        if (!self.coverage.complete && self.coverage.limits.is_empty())
            || self.coverage.limits.iter().any(|limit| !text(limit))
        {
            return Err(Error::Coverage);
        }
        // Repeated facts can represent distinct locations, which compare separately.
        if !sorted(&context.inventory)
            || !sorted(&self.endpoints)
            || !sorted(&self.facts)
            || !sorted(&self.coverage.limits)
        {
            return Err(Error::Order);
        }
        Ok(())
    }

    /// Check freshness against a current context, such as one from a second inventory read.
    pub fn validate_against(&self, current: &Context) -> Result<(), CaptureError> {
        self.validate()?;
        if self.context_revision != current.revision() {
            return Err(CaptureError::ContextMismatch);
        }
        Ok(())
    }

    /// Stable content identity of a valid capture, including facts and coverage.
    pub fn identity(&self) -> Result<String, CaptureError> {
        self.validate()?;
        Ok(digest(self))
    }
}

fn text(value: &str) -> bool {
    !value.trim().is_empty() && !value.chars().any(char::is_control)
}

fn resource(path: &str) -> bool {
    text(path)
        && !path.contains('\\')
        && !matches!(path.as_bytes(), [b'a'..=b'z' | b'A'..=b'Z', b':', ..])
        && path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

fn pointer(value: &str) -> bool {
    (value.is_empty() || value.starts_with('/'))
        && value
            .split('~')
            .skip(1)
            .all(|part| part.starts_with(['0', '1']))
}

fn hex_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn sorted<T: Ord>(entries: &[T]) -> bool {
    entries.windows(2).all(|pair| pair[0] < pair[1])
}

fn digest(value: &impl Serialize) -> String {
    crate::canonical_digest(
        &serde_json::to_value(value).expect("observation types serialize to JSON"),
    )
}
