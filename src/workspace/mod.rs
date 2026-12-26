//! Optional, versioned federation of independent GDD models.
//! Only the publisher opens repositories. Readers follow pinned object hashes.
mod build;
mod compare;
pub(crate) mod coverage;
mod query;
mod storage;
mod validate;

pub use build::build;
pub use compare::{Comparison, Conclusion, compare};
pub use query::{Direction, Hit, Options, Slice, Step, impact, query};
pub use storage::{Entry, Reader, Search};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io;

pub const FORMAT: &str = "gdd-workspace/0.1";
pub const INDEX: &str = "gdd-workspace-index/0.1";
pub const SLICE: &str = "gdd-workspace-slice/0.1";

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

fn key(id: &str) -> io::Result<(&str, &str)> {
    id.split_once("::")
        .filter(|(alias, local)| crate::valid_id(alias) && crate::valid_id(local))
        .ok_or_else(|| invalid(format!("Expected graph::node, found {id:?}.")))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: String,
    id: String,
    repositories: BTreeMap<String, Repository>,
    graphs: BTreeMap<String, Graph>,
    #[serde(default)]
    links: Vec<Link>,
    #[serde(default)]
    products: BTreeMap<String, Product>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Repository {
    path: String,
    revision: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Graph {
    repository: String,
    model: String,
    #[serde(default)]
    bindings: BTreeMap<String, Binding>,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
struct Binding {
    path: String,
    symbol: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Link {
    id: String,
    from: String,
    to: String,
    relation: String,
    basis: String,
    source: String,
    #[serde(default, deserialize_with = "pin")]
    from_revision: Option<String>,
    #[serde(default, deserialize_with = "pin")]
    to_revision: Option<String>,
}

// Omission is intentional. A null value from a failed lookup must not
// silently turn a version constraint into an unrestricted link.
fn pin<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    String::deserialize(input).map(Some)
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Product {
    pub title: String,
    pub roots: Vec<String>,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Index {
    pub format: String,
    pub workspace: String,
    pub manifest_revision: String,
    pub graphs: BTreeMap<String, Member>,
    pub products: BTreeMap<String, Product>,
    pub connections: Vec<Connection>,
    pub gaps: Vec<String>,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Connection {
    pub from: String,
    pub to: String,
    pub count: usize,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Member {
    pub repository: String,
    pub revision: String,
    pub model: String,
    pub project: String,
    pub title: String,
    pub spec_revision: String,
    pub records_revision: String,
    pub catalog: String,
    pub nodes: usize,
    pub omitted_records: BTreeMap<String, String>,
    pub unspecified_dependencies: Vec<String>,
    pub missing_files: Vec<String>,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
    pub id: String,
    pub from: String,
    pub to: String,
    pub relation: String,
    /// dependency (consumer to provider), review (check to subject) or context.
    pub role: String,
    pub basis: String,
    pub source: String,
    #[serde(
        default,
        deserialize_with = "pin",
        skip_serializing_if = "Option::is_none"
    )]
    pub from_revision: Option<String>,
    #[serde(
        default,
        deserialize_with = "pin",
        skip_serializing_if = "Option::is_none"
    )]
    pub to_revision: Option<String>,
    pub issue: Option<String>,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Node {
    pub id: String,
    pub kind: String,
    pub file: String,
    pub pointer: String,
    pub declaration: Value,
    pub sources: BTreeMap<String, Value>,
    pub binding: Option<Locator>,
    pub evidence: Option<Assessment>,
    pub edges: Vec<Edge>,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Locator {
    pub path: String,
    pub symbol: String,
    pub sha256: Option<String>,
    /// None denotes an older publication or a platform without Unix mode bits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execute_bits: Option<u32>,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Assessment {
    pub result: String,
    pub code_revision: String,
    pub context_revision: String,
    pub checks: Vec<Value>,
}
