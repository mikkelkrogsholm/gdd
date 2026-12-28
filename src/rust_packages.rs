//! Observe normal, unconditional, non-optional Cargo path declarations.
//!
//! On a trusted, frozen workspace the host collects Cargo metadata with
//! [OPTIONS] and calls [prepare]. Review and pin those bytes independently.
//! [observe] compares the approved capture with a local candidate, which can
//! be a different checkout directory. Neither operation runs Cargo. The host
//! attests to Cargo's output and membership. Hashes alone cannot prove what
//! produced it. An error leaves the assessment UNKNOWN.

use crate::observation::{
    Capture, Context, Coverage, Direction, Endpoint, Evidence, Fact, Input, Producer, RUST_PROFILE,
    Relation, Source,
};
use crate::{canonical_digest, host, input};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

pub const FORMAT: &str = "gdd-cargo-capture/0.1";
pub const OPTIONS: [&str; 5] = [
    "--offline",
    "--locked",
    "--format-version",
    "1",
    "--no-deps",
];

#[derive(Debug, Serialize)]
pub struct Declarations {
    pub capture: Capture,
    pub cargo_version: String,
    pub options: Vec<String>,
    pub metadata_revision: String,
}

type Inventory = BTreeMap<String, String>;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    format: String,
    cargo_version: String,
    options: Vec<String>,
    source_root: String,
    inventory: Inventory,
    members: BTreeMap<String, String>,
    metadata: Value,
}

// Cargo can add fields to format 1. Require the fields used for this profile,
// including explicit nulls for resolve and workspace package source.
#[derive(Deserialize)]
struct Metadata {
    version: u64,
    workspace_root: String,
    workspace_members: Vec<String>,
    #[serde(default)]
    workspace_default_members: Vec<String>,
    packages: Vec<Package>,
    #[serde(rename = "resolve")]
    _resolve: (),
}

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    manifest_path: String,
    #[serde(rename = "source")]
    _source: (),
    dependencies: Vec<Value>,
}

#[derive(Deserialize)]
struct Dependency<'a> {
    name: &'a str,
    optional: bool,
    #[serde(deserialize_with = "Option::deserialize")]
    kind: Option<&'a str>,
    #[serde(deserialize_with = "Option::deserialize")]
    target: Option<&'a str>,
    #[serde(deserialize_with = "Option::deserialize")]
    source: Option<&'a str>,
    #[serde(deserialize_with = "Option::deserialize")]
    rename: Option<&'a str>,
    path: Option<&'a str>,
}

/// Trusted collection only. Preserve the executable name for rustup proxies.
/// A host importing external bytes with prepare must independently ensure freshness.
pub fn collect(root: &Path, cargo: &Path) -> Result<Vec<u8>, String> {
    use host::process::{Execution, collect_group};
    use std::{process::Command, time::Duration};
    if !cargo.is_absolute() {
        return Err("Select an absolute trusted Cargo executable.".into());
    }
    let root = checked_root(root)?;
    let before = inventory(&root)?;
    let run = |args: &[&str]| {
        let mut cmd = Command::new(cargo);
        cmd.current_dir(&root).args(args);
        match collect_group(cmd, Duration::from_secs(120)).map_err(|e| e.to_string())? {
            Execution::Completed(out) if out.status.success() => Ok(out.stdout),
            _ => Err(format!("Cargo {} did not complete successfully.", args[0])),
        }
    };
    let version = String::from_utf8(run(&["--version"])?).map_err(|e| e.to_string())?;
    let metadata = run(&[&["metadata"][..], &OPTIONS].concat())?;
    if inventory(&root)? != before {
        return Err("Workspace changed during Cargo collection. Discard this capture.".into());
    }
    seal(&root, &version, &metadata, before)
}

/// Wrap raw Cargo format 1 metadata and the output of `cargo --version`.
/// The inventory includes all Cargo.toml files, even for excluded packages
/// and virtual workspace roots, and the workspace Cargo.lock.
/// The scan skips .git and target directories, rejects symbolic links and
/// stops above 200,000 visited entries or 64 MiB of manifest and lock bytes.
pub fn prepare(root: &Path, cargo_version: &str, metadata: &[u8]) -> Result<Vec<u8>, String> {
    let root = checked_root(root)?;
    seal(&root, cargo_version, metadata, inventory(&root)?)
}

fn seal(
    root: &Path,
    cargo_version: &str,
    metadata: &[u8],
    inventory: Inventory,
) -> Result<Vec<u8>, String> {
    let source_root = crate::receipt_path(root).map_err(|e| e.to_string())?;
    let cargo_version = cargo_version.trim().to_owned();
    let metadata = input::read_ordered_json(metadata).map_err(|e| e.to_string())?;
    let parsed = Metadata::read(&metadata, &source_root, &cargo_version)?;
    let members = member_ids(&parsed.members(&inventory)?);
    let envelope = Envelope {
        format: FORMAT.into(),
        cargo_version,
        options: OPTIONS.map(String::from).into(),
        source_root,
        inventory,
        members,
        metadata,
    };
    serde_json::to_vec(&envelope).map_err(|e| e.to_string())
}

/// Observe an independently approved [prepare] envelope against `root`.
/// Only complete coverage supports an absence claim. Unresolved individual
/// dependencies do not remove independent, current witnesses.
pub fn observe(root: &Path, implementation: &str, bytes: &[u8]) -> Result<Declarations, String> {
    let value = input::read_ordered_json(bytes).map_err(|e| e.to_string())?;
    let envelope: Envelope =
        serde_json::from_value(value).map_err(|e| format!("Invalid Cargo capture: {e}"))?;
    if envelope.format != FORMAT || envelope.options != OPTIONS {
        return Err("Unsupported Cargo capture format or options".into());
    }
    let metadata = Metadata::read(
        &envelope.metadata,
        &envelope.source_root,
        &envelope.cargo_version,
    )?;
    let current = inventory(root)?;
    if current != envelope.inventory {
        return Err("Cargo manifests or workspace lock differ from the approved inventory".into());
    }
    let members = metadata.members(&current)?;
    if member_ids(&members) != envelope.members {
        return Err("Cargo package identities differ from the approved workspace members".into());
    }
    let metadata_revision = canonical_digest(&envelope.metadata);
    let mut context = Context {
        source: Source {
            id: "source.cargo".into(),
            producer: Producer::Rust,
            version: envelope.cargo_version.clone(),
            profile: RUST_PROFILE.into(),
        },
        implementation: implementation.into(),
        source_root: envelope.source_root,
        configuration_revision: canonical_digest(&json!({
            "format": FORMAT, "options": OPTIONS, "metadata_revision": metadata_revision,
            "members": envelope.members, "excluded_directories": [".git", "target"],
        })),
        inventory: inputs(current),
    };
    let capture = declarations(&context, &members, &envelope.inventory)?;
    context.inventory = inputs(inventory(root)?);
    capture
        .validate_against(&context)
        .map_err(|e| e.to_string())?;
    Ok(Declarations {
        capture,
        cargo_version: envelope.cargo_version,
        options: envelope.options,
        metadata_revision,
    })
}

fn inputs(inventory: Inventory) -> Vec<Input> {
    inventory
        .into_iter()
        .map(|(resource, sha256)| Input { resource, sha256 })
        .collect()
}

fn checked_root(root: &Path) -> Result<PathBuf, String> {
    for part in root.ancestors().filter(|p| !p.as_os_str().is_empty()) {
        if part
            .symlink_metadata()
            .map_err(|e| e.to_string())?
            .is_symlink()
        {
            return Err("The inspected root cannot use symbolic links".into());
        }
    }
    root.canonicalize().map_err(|e| e.to_string())
}

fn inventory(root: &Path) -> Result<Inventory, String> {
    let root = checked_root(root)?;
    let mut pending = vec![root.clone()];
    let mut remaining = 200_000usize;
    let mut remaining_bytes = 64 * 1024 * 1024u64;
    let mut files = Vec::new();
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
            remaining = remaining
                .checked_sub(1)
                .ok_or("Cargo inventory exceeds 200000 entries")?;
            let entry = entry.map_err(|e| e.to_string())?;
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            let name = entry.file_name();
            if kind.is_symlink() {
                return Err(format!(
                    "Symbolic link in Cargo inventory: {}",
                    entry.path().display()
                ));
            }
            if name == "Cargo.toml" || (dir == root && name == "Cargo.lock") {
                if !kind.is_file() {
                    return Err("A Cargo inventory entry is not a regular file".into());
                }
                let size = entry.metadata().map_err(|e| e.to_string())?.len();
                remaining_bytes = remaining_bytes
                    .checked_sub(size)
                    .ok_or("Cargo inventory exceeds 64 MiB")?;
                files.push(resource(&root, &entry.path())?);
            } else if kind.is_dir() && name != ".git" && name != "target" {
                pending.push(entry.path());
            }
        }
    }
    let resources = files.iter().map(String::as_str).collect::<Vec<_>>();
    let snapshot = host::snapshot_code(&root, &resources).map_err(|e| e.to_string())?;
    if !snapshot.files.contains_key("Cargo.toml") || !snapshot.files.contains_key("Cargo.lock") {
        return Err("A captured workspace requires its root Cargo.toml and Cargo.lock".into());
    }
    Ok(snapshot.files)
}

// Path::strip_prefix alone silently normalizes repeated separators and dots.
// Check the literal spelling before translating to root-relative resources.
fn literal(path: &Path) -> bool {
    path.is_absolute()
        && !path
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
        && path.components().collect::<PathBuf>().as_os_str() == path.as_os_str()
        && path
            .to_str()
            .is_some_and(|s| !s.chars().any(char::is_control))
}

fn resource(root: &Path, path: &Path) -> Result<String, String> {
    if !literal(path) {
        return Err("Expected a literal absolute Cargo path".into());
    }
    let relative = path
        .strip_prefix(root)
        .map_err(|_| "Cargo path outside workspace")?;
    let name = relative.to_str().ok_or("Cargo paths must be Unicode")?;
    #[cfg(windows)]
    let name = name.replace('\\', "/");
    if name.contains(['\\', ':']) {
        return Err("Invalid Cargo resource name".into());
    }
    Ok(name.to_owned())
}

type Members<'a> = BTreeMap<String, &'a Package>;

fn member_ids(members: &Members<'_>) -> BTreeMap<String, String> {
    members
        .iter()
        .map(|(path, package)| (path.clone(), package.id.clone()))
        .collect()
}

impl Metadata {
    fn read(value: &Value, source_root: &str, version: &str) -> Result<Self, String> {
        let metadata =
            Self::deserialize(value).map_err(|e| format!("Invalid Cargo metadata: {e}"))?;
        if metadata.version != 1
            || metadata.workspace_root != source_root
            || !literal(Path::new(source_root))
        {
            return Err("Cargo metadata format or workspace root mismatch".into());
        }
        let release = version
            .strip_prefix("cargo ")
            .and_then(|s| s.split_ascii_whitespace().next())
            .and_then(|v| v.split('-').next())
            .unwrap_or_default();
        if version.chars().any(char::is_control)
            || release.split('.').count() != 3
            || !release.split('.').all(|n| n.parse::<u32>().is_ok())
        {
            return Err("Missing or invalid Cargo version".into());
        }
        Ok(metadata)
    }

    fn members(&self, inventory: &Inventory) -> Result<Members<'_>, String> {
        let mut ids = self.workspace_members.iter().collect::<BTreeSet<_>>();
        let defaults = self
            .workspace_default_members
            .iter()
            .collect::<BTreeSet<_>>();
        let mut names = BTreeSet::new();
        let mut members = BTreeMap::new();
        if ids.is_empty()
            || ids.len() != self.workspace_members.len()
            || ids.len() != self.packages.len()
            || defaults.len() != self.workspace_default_members.len()
            || !defaults.is_subset(&ids)
        {
            return Err("Missing or duplicate Cargo workspace member".into());
        }
        for package in &self.packages {
            let resource = resource(
                Path::new(&self.workspace_root),
                Path::new(&package.manifest_path),
            )?;
            if !ids.remove(&package.id)
                || package.id.trim().is_empty()
                || package.id.chars().any(char::is_control)
                || !package_name(&package.name)
                || !names.insert(&package.name)
                || !inventory.contains_key(&resource)
                || resource.rsplit('/').next() != Some("Cargo.toml")
                || members.insert(resource, package).is_some()
            {
                return Err("Ambiguous, missing or foreign Cargo workspace package".into());
            }
        }
        Ok(members)
    }
}

fn package_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c == '-' || unicode_ident::is_xid_continue(c))
}

fn declarations(
    context: &Context,
    members: &Members<'_>,
    inventory: &Inventory,
) -> Result<Capture, String> {
    let revision = context.revision();
    let mut facts = BTreeSet::new();
    let mut endpoints = Vec::new();
    let mut limits = Vec::new();
    for (resource, package) in members {
        endpoints.push(Endpoint {
            id: package.id.clone(),
            resource: resource.clone(),
            pointer: None,
        });
        let mut dependencies = BTreeMap::new();
        for (index, value) in package.dependencies.iter().enumerate() {
            match declaration(value) {
                Ok(Some(dep)) => {
                    let key = dep.rename.unwrap_or(dep.name);
                    dependencies
                        .entry(key)
                        .and_modify(|id| *id = None)
                        .or_insert(Some((index, dep)));
                }
                Ok(None) => {}
                Err(reason) => limits.push(format!("{resource} dependency {index}: {reason}")),
            }
        }
        for (key, dependency) in dependencies {
            let Some((index, dep)) = dependency else {
                limits.push(format!(
                    "{resource} has an ambiguous dependency named {key}"
                ));
                continue;
            };
            let to = match resolve(dep, Path::new(&context.source_root), members, inventory) {
                Ok(Some(to)) => to,
                Ok(None) => continue,
                Err(reason) => {
                    limits.push(format!("{resource} dependency {index}: {reason}"));
                    continue;
                }
            };
            facts.insert(Fact {
                from: package.id.clone(),
                to: to.into(),
                relation: Relation::DeclaresPackage,
                direction: Direction::SourceToTarget,
                direction_basis: Some("Cargo package to declared path dependency".into()),
                graphify: None,
                evidence: Evidence {
                    context_revision: revision.clone(),
                    resource: resource.clone(),
                    pointer: None,
                    line: None,
                    column: None,
                },
            });
        }
    }
    let complete = limits.is_empty();
    limits.push(
        "Only normal, unconditional, non-optional path declarations between workspace members"
            .into(),
    );
    limits.push("Inventory excludes .git and target directories".into());
    Capture::new(
        context.clone(),
        endpoints,
        facts.into_iter().collect(),
        Coverage { complete, limits },
    )
    .map_err(|e| e.to_string())
}

fn declaration(value: &Value) -> Result<Option<Dependency<'_>>, String> {
    let dep = Dependency::deserialize(value).map_err(|_| "malformed dependency")?;
    let key = dep.rename.unwrap_or(dep.name);
    if !package_name(dep.name)
        || !package_name(key)
        || !matches!(dep.kind, None | Some("dev" | "build"))
        || dep.target.is_some_and(|t| t.trim().is_empty())
    {
        return Err("unsupported dependency name, kind or target".into());
    }
    Ok((dep.kind.is_none() && dep.target.is_none()).then_some(dep))
}

fn resolve<'a>(
    dep: Dependency<'_>,
    root: &Path,
    members: &Members<'a>,
    inventory: &Inventory,
) -> Result<Option<&'a str>, String> {
    if dep.optional {
        return Ok(None);
    }
    if let Some(source) = dep.source {
        if dep.path.is_some()
            || !["registry+", "sparse+", "git+"].iter().any(|prefix| {
                source
                    .strip_prefix(prefix)
                    .is_some_and(|url| url::Url::parse(url).is_ok())
            })
        {
            return Err("inconsistent dependency source".into());
        }
        return Ok(None);
    }
    let directory = Path::new(dep.path.ok_or("missing dependency path")?);
    let directory = resource(root, directory)?;
    let manifest = if directory.is_empty() {
        "Cargo.toml".into()
    } else {
        format!("{directory}/Cargo.toml")
    };
    match members.get(&manifest) {
        Some(target) if target.name == dep.name => Ok(Some(&target.id)),
        Some(_) => Err("package name disagrees with dependency path".into()),
        None if inventory.contains_key(&manifest) => Ok(None),
        None => Err("missing dependency manifest".into()),
    }
}
