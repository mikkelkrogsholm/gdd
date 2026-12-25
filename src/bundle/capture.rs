//! Capture the normative revision before reading operational records and advisory sources.

use std::collections::{BTreeSet, btree_map::Entry};
use std::path::{Path, PathBuf};

use super::index::{index_model_document, index_records};
use super::reader::{Reader, decode_document, resolve_local};
use super::{
    Bundle, Diagnostic, Document, DocumentKind, ExtensionAssessment, ExtensionAsset, FormatIssue,
    Location, Snapshot, SnapshotAsset, array, escape_segment, get, get_string, invalid,
    member_pointer, registry, shape, unknown, valid_hash,
};
use crate::input::Value;
use crate::report::{Check, CheckResult};
use crate::snapshot_revision;

/// Load the model, records, and every referenced contract source so that any
/// subsequent validation scope can be assessed without reopening files.
pub fn load(path: &Path) -> Bundle {
    capture(path, None, Some(&[]))
}

/// Capture normative model inputs and records without opening advisory contracts.
/// Use `load_for_readiness` when advisory contract diagnostics are needed.
pub fn load_model_only(path: &Path) -> Bundle {
    capture(path, None, None)
}

// Impact admits the manifest before following its declarations and admits
// ledgers before indexing their records, just like paired-input validation.
pub(crate) fn load_for_inspection(path: &Path) -> Bundle {
    load_primary(path, None, true)
}

/// Capture the model and advisory contracts in the selected read context. An
/// empty scope captures all contract inputs for subsequent readiness queries.
pub fn load_for_readiness(path: &Path, scope: &[String]) -> Bundle {
    capture(path, None, Some(scope))
}

/// Freeze the declared local Markdown knowledge pages as well as scoped readiness inputs.
pub fn load_for_knowledge(path: &Path, scope: &[String]) -> Bundle {
    let mut bundle = load_for_readiness(path, scope);
    let Some(root) = bundle.path().parent() else {
        return bundle;
    };
    let reader = Reader::new(root, None);
    let Some(sources) = bundle
        .manifest()
        .and_then(|m| registry(&m.value, "sources"))
    else {
        return bundle;
    };
    let mut ids = BTreeSet::new();
    for (id, source) in sources
        .iter()
        .filter(|(_, s)| crate::knowledge::is_wiki_source(s))
    {
        ids.insert(id.as_str());
        ids.extend(
            crate::model::items(source, "derived_from")
                .iter()
                .filter_map(|origin| get_string(origin, "source")),
        );
    }
    let pages = ids
        .into_iter()
        .filter_map(|id| {
            let source = sources.get(id)?;
            if get(source, "normative") != Some(&Value::Boolean(false))
                || bundle.advisory_paths.contains_key(id)
            {
                return None;
            }
            Some((id.to_owned(), get_string(source, "uri")?.to_owned()))
        })
        .collect();
    capture_advisory_paths(&reader, &mut bundle, pages);
    bundle
}

/// Capture a primary model, its contract sources, and an explicit secondary
/// ledger. Reuse this bundle with any scope without reopening the input files.
pub fn load_with_records(model: &Path, secondary: &Path) -> Bundle {
    capture(model, Some(secondary), Some(&[]))
}

pub(crate) fn capture(model: &Path, secondary: Option<&Path>, scope: Option<&[String]>) -> Bundle {
    let mut bundle = load_primary(model, scope, secondary.is_some());
    if let Some(path) = secondary
        && let Err(mut issue) = add_record_input(&mut bundle, path)
    {
        issue.message = format!(
            "Secondary record input cannot be resolved: {}",
            issue.message
        )
        .into();
        bundle.diagnostics.push(issue);
    }
    bundle
}

/// Append an explicitly selected ledger, reusing any already captured declaration.
pub(crate) fn add_record_input(bundle: &mut Bundle, path: &Path) -> Result<(), Diagnostic> {
    let resolved = resolve_local(path)?;
    if !bundle.declared_record_paths.contains(&resolved) {
        let other = load_resolved(resolved, None, true, Some(bundle));
        merge_records(bundle, other);
    }
    Ok(())
}

fn merge_records(primary: &mut Bundle, mut secondary: Bundle) {
    let first_secondary = primary.documents.len();
    primary.diagnostics.extend(
        secondary
            .diagnostics
            .drain(..)
            .filter(|issue| !issue.semantic_only),
    );
    if let Some(document) = secondary.accepted_root() {
        if document.kind != DocumentKind::Records {
            primary.diagnostics.push(composition_issue(
                "SCHEMA_INVALID",
                "Secondary input must be gdd-records/0.2.",
            ));
        } else if let Some(project_id) = primary
            .accepted_root()
            .filter(|m| m.kind.is_manifest())
            .and_then(|m| get(&m.value, "project"))
            .and_then(|p| get_string(p, "id"))
            && Some(project_id) != get_string(&document.value, "project_id")
        {
            primary.diagnostics.push(composition_issue(
                "RECORD_INVALID",
                "Secondary records belong to another project.",
            ));
        }
    }
    for (id, (index, location)) in secondary.records {
        match primary.records.entry(id) {
            Entry::Vacant(entry) => {
                entry.insert((first_secondary + index, location));
            }
            Entry::Occupied(entry) => primary.diagnostics.push(composition_issue(
                "ID_COLLISION",
                format!("Record loaded twice: {}.", entry.key()),
            )),
        }
    }
    primary.secondary_extension_checks.extend(
        secondary
            .extension_assessments
            .iter()
            .flat_map(|ext| ext.checks(&[])),
    );
    primary.secondary_start = Some(first_secondary);
    primary.documents.extend(secondary.documents);
    primary.representation_checks.extend(
        secondary
            .representation_checks
            .into_iter()
            .map(|(index, check)| (first_secondary + index, check)),
    );
}

fn load_primary(path: &Path, scope: Option<&[String]>, paired: bool) -> Bundle {
    match resolve_local(path) {
        Ok(path) => load_resolved(path, scope, paired, None),
        Err(issue) => Bundle {
            path: path.to_owned(),
            diagnostics: vec![issue],
            ..Bundle::default()
        },
    }
}

fn load_resolved(
    path: PathBuf,
    scope: Option<&[String]>,
    paired: bool,
    primary: Option<&Bundle>,
) -> Bundle {
    let mut bundle = Bundle {
        path,
        ..Bundle::default()
    };
    let (Some(root), Some(name)) = (bundle.path.parent(), bundle.path.file_name()) else {
        bundle.diagnostics.push(invalid(
            "ASSET_PATH_INVALID",
            &bundle.path.display().to_string(),
            "",
            "Expected a manifest file.",
        ));
        return bundle;
    };
    let Some(name) = name.to_str() else {
        bundle.diagnostics.push(invalid(
            "ASSET_PATH_INVALID",
            &bundle.path.display().to_string(),
            "",
            "Asset paths must be valid Unicode.",
        ));
        return bundle;
    };
    let mut reader = Reader::new(root, primary);
    let document = match reader.document(name, None) {
        Ok(doc) => doc,
        Err(issue) => {
            bundle.diagnostics.push(issue);
            return bundle;
        }
    };
    let kind = document.kind;
    bundle.documents.push(document);
    // An unrecognised or invalid input contributes its own representation
    // result. Its fields cannot identify a project or declare other files.
    if paired && kind != DocumentKind::Other && !bundle.validate_document(0) {
        return bundle;
    }
    if kind.is_manifest() {
        load_model(&mut reader, &mut bundle, paired);
        if let Some(scope) = scope {
            capture_advisory_contracts(&reader, &mut bundle, scope);
        }
    } else if kind == DocumentKind::Records {
        index_records(&mut bundle, 0, None);
    } else if kind == DocumentKind::Other {
        let document = &bundle.documents[0];
        let issue = match get_string(&document.value, "format") {
            Some(format) => unknown(
                "FORMAT_UNSUPPORTED",
                &document.asset.path,
                "/format",
                format,
            ),
            None => Diagnostic {
                format_issue: Some(FormatIssue::Missing),
                ..shape(&document.asset.path, "/format", "a format string")
            },
        };
        bundle.diagnostics.push(issue);
    }
    bundle
}

fn load_model(reader: &mut Reader, bundle: &mut Bundle, paired: bool) {
    // Keep the original manifest intact while the other documents are loaded.
    let manifest = bundle.documents.pop().expect("a parsed manifest");
    let value = &manifest.value;
    let file = manifest.asset.path.as_str();
    let project_id = get(value, "project").and_then(|project| get_string(project, "id"));
    if project_id.is_none() {
        bundle
            .diagnostics
            .push(shape(file, "/project/id", "a project ID string"));
    }

    capture_fragments(reader, bundle, &manifest);
    capture_extensions(reader, bundle, &manifest);
    capture_normative_sources(reader, bundle, &manifest);

    // Record files have diagnostics of their own and do not affect this revision.
    bundle.documents.insert(0, manifest);
    for index in 0..bundle.documents.len() {
        index_model_document(bundle, index);
    }
    // These diagnostics leave all normative reads complete and pinned.
    if bundle.diagnostics.iter().all(|item| {
        item.semantic_only || matches!(item.code, "ID_COLLISION" | "EXTENSION_IDENTITY_MISMATCH")
    }) {
        build_snapshot(bundle);
    }

    capture_records(reader, bundle, paired);
}

fn capture_fragments(reader: &mut Reader, bundle: &mut Bundle, manifest: &Document) {
    let value = &manifest.value;
    let file = manifest.asset.path.as_str();
    let fragment_kind = if manifest.kind == DocumentKind::Manifest02 {
        DocumentKind::Fragment02
    } else {
        DocumentKind::Fragment03
    };
    for relative in paths(value, "includes", file, &mut bundle.diagnostics) {
        match reader.document(relative, Some(fragment_kind)) {
            Ok(document) => {
                if let Value::Object(fields) = &document.value
                    && let Some(field) = fields
                        .keys()
                        .find(|field| !matches!(field.as_str(), "format" | "nodes" | "edges"))
                {
                    bundle.diagnostics.push(invalid(
                        "SCHEMA_INVALID",
                        &document.asset.path,
                        &format!("/{}", escape_segment(field)),
                        "A fragment can contain only format, nodes and edges.",
                    ));
                }
                if relative != document.asset.path {
                    bundle
                        .fragment_declarations
                        .insert(document.asset.path.clone(), relative.to_owned());
                }
                bundle.documents.push(document);
            }
            Err(issue) => bundle.diagnostics.push(issue),
        }
    }
}

fn capture_extensions(reader: &mut Reader, bundle: &mut Bundle, manifest: &Document) {
    let value = &manifest.value;
    let file = manifest.asset.path.as_str();
    let mut namespaces = BTreeSet::new();
    for (id, declaration) in optional_registry(value, "extensions", file, &mut bundle.diagnostics) {
        let pointer = member_pointer("extensions", id);
        let (Some(path), Some(namespace), Some(version), Some(hash)) = (
            get_string(declaration, "path"),
            get_string(declaration, "namespace"),
            get_string(declaration, "version"),
            get_string(declaration, "sha256").filter(|hash| valid_hash(hash)),
        ) else {
            bundle.diagnostics.push(shape(
                file,
                &pointer,
                "an extension path, namespace, version and lowercase SHA-256 digest",
            ));
            continue;
        };
        if !namespaces.insert(namespace) {
            let mut issue = invalid(
                "EXTENSION_OVERRIDE",
                file,
                &pointer,
                "Multiple declarations for one extension namespace.",
            );
            issue.semantic_only = true;
            bundle.diagnostics.push(issue);
        }
        capture_extension(reader, bundle, id, path, namespace, version, hash);
    }
}

// Assess what the consumer read before applying the pin or the declared identity.
// The archive keeps its original pin-first diagnostics and pinned registry.
fn capture_extension(
    reader: &mut Reader,
    bundle: &mut Bundle,
    id: &str,
    path: &str,
    namespace: &str,
    version: &str,
    hash: &str,
) {
    let mut checks = Vec::new();
    let (asset, mut representation, archive_issue) = match reader.asset(path) {
        Err(issue) => {
            let check = Check::from(&issue);
            (
                ExtensionAsset::Unreadable(issue.clone()),
                check,
                Some(issue),
            )
        }
        Ok(asset) => {
            let pin_error = (asset.sha256 != hash).then(|| {
                invalid(
                    "EXTENSION_DATA_INVALID",
                    &asset.path,
                    "",
                    "Extension bytehash mismatch.",
                )
            });
            match decode_document(&asset, Some(DocumentKind::Extension)) {
                Err(issue) => {
                    let mut check = Check::from(&issue);
                    if let Some(format) = issue.format_issue {
                        check.classify_format(format);
                    }
                    (
                        ExtensionAsset::Malformed(asset),
                        check,
                        pin_error.or(Some(issue)),
                    )
                }
                Ok((kind, value)) => {
                    let document = Document { kind, asset, value };
                    let schema = crate::validation::representation_check(&document)
                        .expect("extension schema");
                    let identity_error = (get_string(&document.value, "namespace")
                        != Some(namespace)
                        || get_string(&document.value, "version") != Some(version))
                    .then(|| {
                        invalid(
                            "EXTENSION_IDENTITY_MISMATCH",
                            &document.asset.path,
                            "",
                            "Extension namespace/version mismatch.",
                        )
                    });
                    if schema.result == CheckResult::Pass {
                        checks.extend(pin_error.iter().chain(&identity_error).map(Check::from));
                    }
                    let observed = if pin_error.is_some() {
                        ExtensionAsset::Unpinned(document)
                    } else {
                        // The manifest will return to index zero after its declarations are read.
                        let index = bundle.documents.len() + 1;
                        bundle.extensions.insert(namespace.to_owned(), index);
                        bundle.documents.push(document);
                        ExtensionAsset::Pinned(index)
                    };
                    (observed, schema, pin_error.or(identity_error))
                }
            }
        }
    };
    if let Some(issue) = archive_issue {
        bundle.diagnostics.push(Diagnostic {
            extension_capture: true,
            ..issue
        });
    }
    if representation.result != CheckResult::Pass {
        checks.push(Check::from(&unknown(
            "EXTENSION_UNSUPPORTED",
            path,
            "",
            format!("Unavailable extension {id}."),
        )));
    }
    // Reports identify the declaration's spelling, including a local symlink.
    for diagnostic in std::iter::once(&mut representation)
        .chain(&mut checks)
        .flat_map(|c| &mut c.diagnostics)
    {
        diagnostic.location.file = Some(path.to_owned());
    }
    bundle.extension_assessments.push(ExtensionAssessment {
        namespace: namespace.into(),
        path: path.into(),
        asset,
        representation,
        checks,
    });
}

fn capture_normative_sources(reader: &mut Reader, bundle: &mut Bundle, manifest: &Document) {
    let value = &manifest.value;
    let file = manifest.asset.path.as_str();
    for (id, source) in optional_registry(value, "sources", file, &mut bundle.diagnostics) {
        let pointer = member_pointer("sources", id);
        match get(source, "normative") {
            Some(Value::Boolean(false)) => continue,
            Some(Value::Boolean(true)) => {}
            _ => {
                bundle
                    .diagnostics
                    .push(shape(file, &pointer, "a source with a normative boolean"));
                continue;
            }
        }
        let Some(uri) = get_string(source, "uri") else {
            bundle
                .diagnostics
                .push(shape(file, &pointer, "a normative source URI string"));
            continue;
        };
        if is_external_uri(uri) {
            let mut issue = unknown(
                "SOURCE_UNAVAILABLE",
                file,
                &pointer,
                "Materialize the normative source within the bundle.",
            );
            issue.dimension = "integration";
            bundle.diagnostics.push(issue);
            continue;
        }
        let hash = get(source, "revision").and_then(|revision| get_string(revision, "sha256"));
        let Some(hash) = hash.filter(|hash| valid_hash(hash)) else {
            bundle.diagnostics.push(invalid(
                "CONTRACT_SOURCE_UNPINNED",
                file,
                &pointer,
                "Normative source requires a lowercase SHA-256 digest.",
            ));
            continue;
        };
        match reader.asset(uri) {
            Ok(asset) if asset.sha256 == hash => {
                bundle.normative_sources.insert(id.to_owned(), asset);
            }
            Ok(asset) => {
                bundle.source_mismatches.insert(id.into(), asset.sha256);
                bundle.diagnostics.push(invalid(
                    "CONTRACT_SOURCE_UNPINNED",
                    file,
                    &pointer,
                    "Normative source hash mismatch.",
                ));
            }
            Err(mut issue) => {
                issue.location = Location {
                    file: file.into(),
                    pointer,
                };
                issue.dimension = "integration";
                bundle.diagnostics.push(issue);
            }
        }
    }
}

fn build_snapshot(bundle: &mut Bundle) {
    let mut assets: Vec<_> = bundle
        .documents
        .iter()
        .map(|doc| &doc.asset)
        .chain(bundle.normative_sources.values())
        .collect();
    assets.sort_unstable_by_key(|asset| asset.path.as_str());
    let pairs: Vec<_> = assets
        .iter()
        .map(|asset| (asset.path.as_str(), asset.sha256.as_str()))
        .collect();
    match snapshot_revision(&pairs) {
        Ok(revision) => {
            bundle.snapshot = Some(Snapshot {
                format: "gdd-snapshot/0.2",
                revision,
                assets: assets
                    .into_iter()
                    .map(|asset| SnapshotAsset {
                        path: asset.path.clone(),
                        sha256: asset.sha256.clone(),
                    })
                    .collect(),
            });
        }
        Err(error) => bundle.diagnostics.push(invalid(
            "ASSET_PATH_INVALID",
            &bundle.documents[0].asset.path,
            "",
            error.to_string(),
        )),
    }
}

fn capture_records(reader: &mut Reader, bundle: &mut Bundle, paired: bool) {
    let manifest = &bundle.documents[0];
    let mut record_issues = Vec::new();
    let record_paths = paths(
        &manifest.value,
        "record_files",
        &manifest.asset.path,
        &mut record_issues,
    );
    let project_id = get(&manifest.value, "project")
        .and_then(|project| get_string(project, "id"))
        .map(str::to_owned);
    let record_documents: Vec<_> = record_paths
        .into_iter()
        .filter_map(|relative| {
            let record = reader.record_document(
                relative,
                paired.then_some(&mut bundle.declared_record_paths),
            );
            match record {
                Ok(document) => Some(document),
                Err(issue) => {
                    record_issues.push(issue);
                    None
                }
            }
        })
        .collect();
    bundle.documents.extend(record_documents);
    bundle.diagnostics.extend(record_issues);
    for index in 1..bundle.documents.len() {
        if bundle.documents[index].kind == DocumentKind::Records
            && (!paired || bundle.validate_document(index))
        {
            index_records(bundle, index, project_id.as_deref());
        }
    }
}

// Capture advisory bytes only when a contract explicitly refers to them. They
// remain outside the snapshot and cannot establish readiness on their own.
fn capture_advisory_contracts(reader: &Reader, bundle: &mut Bundle, scope: &[String]) {
    let declarations = registry(&bundle.documents[0].value, "sources");
    if declarations.is_none_or(|sources| {
        !sources
            .values()
            .any(|s| get(s, "normative") == Some(&Value::Boolean(false)))
    }) {
        return;
    }
    let graph = (!scope.is_empty()).then(|| crate::context::ContextGraph::new(bundle));
    let context = graph
        .as_ref()
        .map(|g| g.scope(scope.iter().map(String::as_str)));
    let mut references = BTreeSet::new();
    let nodes = bundle
        .nodes()
        .filter(|item| context.as_ref().is_none_or(|c| c.contains(item.id)));
    let edges = bundle.model_edges().filter(|item| {
        context.as_ref().is_none_or(|c| {
            ["from", "to"]
                .iter()
                .all(|key| get_string(item.value, key).is_some_and(|id| c.contains(id)))
        })
    });
    for item in nodes.chain(edges) {
        for field in ["source_refs", "design_refs"] {
            for reference in array(get(item.value, field)).into_iter().flatten() {
                if (field == "design_refs" || get_string(reference, "purpose") == Some("contract"))
                    && let Some(id) = get_string(reference, "source")
                {
                    references.insert(id);
                }
            }
        }
    }
    let advisory: Vec<_> = references
        .into_iter()
        .filter_map(|id| {
            let source = declarations?.get(id)?;
            if get(source, "normative") != Some(&Value::Boolean(false)) {
                return None;
            }
            Some((id.to_owned(), get_string(source, "uri")?.to_owned()))
        })
        .collect();
    capture_advisory_paths(reader, bundle, advisory);
}

fn capture_advisory_paths(reader: &Reader, bundle: &mut Bundle, advisory: Vec<(String, String)>) {
    for (id, uri) in advisory {
        let result = reader.relative_path(&uri).and_then(|path| {
            if let Some(observed) = bundle.captured_asset(&path) {
                observed.map_err(Clone::clone)?;
            } else {
                let asset = reader.read_asset(path.clone())?;
                bundle.advisory_assets.insert(path.clone(), asset);
            }
            Ok(path)
        });
        bundle
            .advisory_paths
            .insert(id, result.map_err(|issue| issue.message.into_string()));
    }
}

fn paths<'a>(
    value: &'a Value,
    field: &str,
    file: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<&'a str> {
    let Some(value) = get(value, field) else {
        return Vec::new();
    };
    let Some(items) = array(Some(value)) else {
        diagnostics.push(shape(
            file,
            &format!("/{field}"),
            "an array of local file paths",
        ));
        return Vec::new();
    };
    items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| match item {
            Value::String(path) => Some(path.as_str()),
            _ => {
                diagnostics.push(shape(
                    file,
                    &format!("/{field}/{index}"),
                    "a local file path string",
                ));
                None
            }
        })
        .collect()
}

fn optional_registry<'a>(
    value: &'a Value,
    field: &str,
    file: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> impl Iterator<Item = (&'a String, &'a Value)> + use<'a> {
    let entries = registry(value, field);
    if entries.is_none() && get(value, field).is_some() {
        diagnostics.push(shape(file, &format!("/{field}"), "an object"));
    }
    entries.into_iter().flatten()
}

fn is_external_uri(uri: &str) -> bool {
    // A single-letter prefix followed by a colon can denote a drive path.
    uri.split_once(':').is_some_and(|(scheme, _)| {
        scheme.len() > 1
            && scheme.as_bytes()[0].is_ascii_alphabetic()
            && scheme
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
    })
}

fn composition_issue(code: &'static str, message: impl Into<String>) -> Diagnostic {
    invalid(code, "", "", message)
}

#[cfg(test)]
mod secondary_capture_tests {
    use super::*;
    use crate::sha256;
    use serde_json::json;
    use std::fs;

    #[test]
    fn secondary_reads_previously_captured_source_bytes() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("observations.json");
        let manifest = directory.path().join("model.json");
        let original = br#"{"format":"gdd-records/0.2","project_id":"demo","records":{}}"#;
        fs::write(&source, original).unwrap();
        let model = json!({"format":"gdd/0.2","project":{"id":"demo","title":"Demo","goal":"Review."},"nodes":{},"edges":[],
            "sources":{"source.observations":{"role":"input","title":"Recorded observations","uri":"observations.json",
                "format":"json","normative":true,"revision":{"sha256":sha256(original)}}}});
        fs::write(&manifest, serde_json::to_vec(&model).unwrap()).unwrap();
        let mut primary = load_primary(&manifest, None, true);
        assert!(primary.snapshot().is_some());
        fs::write(&source, b"{}").unwrap();
        let secondary = load_resolved(source, None, true, Some(&primary));
        assert_eq!(secondary.root_document().unwrap().asset.bytes, original);
        merge_records(&mut primary, secondary);
        assert_eq!(
            crate::validation::validate(&primary, crate::validation::Profile::Model).exit_code(),
            0
        );
    }
}
