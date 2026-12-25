//! Index captured documents in declaration order. Reindexing never opens a file.

use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};
use std::io;

use super::{
    Asset, Bundle, Diagnostic, Document, DocumentKind, ExtensionAsset, LocatedRecord, Location,
    array, get, get_string, invalid, member_pointer, registry, shape,
};
use crate::input::Value;
use crate::sha256;

impl Bundle {
    /// Index a generated, single-document proposal with no external declarations.
    /// Its provenance source is advisory and is never opened for validation.
    pub(crate) fn proposal_candidate(model: &serde_json::Value) -> io::Result<Self> {
        let name = "candidate.gdd.json";
        let bytes = serde_json::to_vec(model)?;
        let asset = Asset {
            path: name.into(),
            sha256: sha256(&bytes),
            bytes,
        };
        let value = Value::from(model);
        let document = Document {
            kind: DocumentKind::from_value(&value),
            asset,
            value,
        };
        let mut bundle = Self {
            path: name.into(),
            documents: vec![document],
            ..Self::default()
        };
        index_model_document(&mut bundle, 0);
        Ok(bundle)
    }

    // Reindex the accepted graph when a partial capture contains rejected
    // fragments or extension definitions. This uses only captured documents.
    pub(crate) fn accepted_graph(&self, rejected: &BTreeSet<String>) -> Option<Self> {
        let graph_document = |d: &Document| {
            matches!(
                d.kind,
                DocumentKind::Manifest02
                    | DocumentKind::Manifest03
                    | DocumentKind::Fragment02
                    | DocumentKind::Fragment03
            )
        };
        if self
            .extension_assessments
            .iter()
            .all(|ext| matches!(ext.asset, ExtensionAsset::Pinned(_)) == ext.accepted())
            && !self
                .primary_documents()
                .iter()
                .any(|d| graph_document(d) && rejected.contains(&d.asset.path))
        {
            return None;
        }
        let mut graph = Self {
            path: self.path.clone(),
            fragment_declarations: self.fragment_declarations.clone(),
            ..Self::default()
        };
        for doc in self.primary_documents() {
            if graph_document(doc) && !rejected.contains(&doc.asset.path) {
                let index = graph.documents.len();
                graph.documents.push(doc.clone());
                index_model_document(&mut graph, index);
            }
        }
        for ext in self
            .extension_assessments
            .iter()
            .filter(|ext| ext.accepted())
        {
            let doc = match &ext.asset {
                ExtensionAsset::Pinned(i) => &self.documents[*i],
                ExtensionAsset::Unpinned(doc) => doc,
                _ => continue,
            };
            graph
                .extensions
                .insert(ext.namespace.clone(), graph.documents.len());
            graph.documents.push(doc.clone());
        }
        Some(graph)
    }

    /// Return the declared include path for a captured fragment's resolved path.
    /// Model locations use the declaration even when the include is a symlink.
    pub fn declared_fragment_path<'a>(&'a self, path: &'a str) -> &'a str {
        self.fragment_declarations
            .get(path)
            .map_or(path, String::as_str)
    }

    pub fn location(&self, id: &str) -> Option<&Location> {
        self.locations.get(id)
    }

    pub fn nodes(&self) -> impl ExactSizeIterator<Item = LocatedRecord<'_>> {
        self.nodes.iter().map(|(id, index)| LocatedRecord {
            id,
            value: &registry(&self.documents[*index].value, "nodes").expect("indexed nodes")[id],
            location: &self.locations[id],
        })
    }

    pub fn edges(&self) -> impl ExactSizeIterator<Item = LocatedRecord<'_>> {
        self.edges
            .iter()
            .map(|(id, document, index)| LocatedRecord {
                id,
                value: &array(get(&self.documents[*document].value, "edges"))
                    .expect("indexed edges")[*index],
                location: &self.locations[id],
            })
    }

    // Invalid global identities still have graph semantics. Retain their
    // occurrences for checks on other records and for ambiguity detection.
    pub(crate) fn model_edges(&self) -> impl Iterator<Item = LocatedRecord<'_>> {
        self.edges().chain(
            self.colliding_edges
                .iter()
                .map(|(id, doc, index, location)| LocatedRecord {
                    id,
                    value: &array(get(&self.documents[*doc].value, "edges"))
                        .expect("indexed edges")[*index],
                    location,
                }),
        )
    }

    pub fn records(&self) -> impl ExactSizeIterator<Item = LocatedRecord<'_>> {
        self.records
            .iter()
            .map(|(id, (index, location))| LocatedRecord {
                id,
                value: &registry(&self.documents[*index].value, "records")
                    .expect("indexed records")[id],
                location,
            })
    }
}

fn insert_location(
    locations: &mut BTreeMap<String, Location>,
    diagnostics: &mut Vec<Diagnostic>,
    id: &str,
    file: &str,
    pointer: String,
) -> bool {
    match locations.entry(id.into()) {
        Entry::Vacant(entry) => {
            entry.insert(Location {
                file: file.into(),
                pointer,
            });
            true
        }
        Entry::Occupied(entry) => {
            let mut issue = collision(id, file, &pointer);
            // Including a fragment must not override a node. Other duplicate
            // model identifiers are graph identity errors.
            issue.semantic_only =
                !(pointer.starts_with("/nodes/") && entry.get().pointer.starts_with("/nodes/"));
            diagnostics.push(issue);
            false
        }
    }
}

fn collision(id: &str, file: &str, pointer: &str) -> Diagnostic {
    let mut diagnostic = invalid(
        "ID_COLLISION",
        file,
        pointer,
        format!("ID occurs more than once: {id}."),
    );
    diagnostic.related_ids = Box::new([id.into()]);
    diagnostic
}

pub(super) fn index_model_document(bundle: &mut Bundle, index: usize) {
    let doc = &bundle.documents[index];
    let manifest = doc.kind.is_manifest();
    if !manifest
        && !matches!(
            doc.kind,
            DocumentKind::Fragment02 | DocumentKind::Fragment03
        )
    {
        return;
    }
    let file = doc.asset.path.as_str();
    let fields = if manifest {
        &["nodes", "sources", "questions", "extensions"][..]
    } else {
        &["nodes"][..]
    };
    for &field in fields {
        let Some(entries) = registry(&doc.value, field) else {
            // The loader has already checked the two asset-declaring registries.
            if field == "nodes" || field == "questions" && get(&doc.value, field).is_some() {
                bundle
                    .diagnostics
                    .push(shape(file, &format!("/{field}"), "an object"));
            }
            continue;
        };
        for (id, value) in entries {
            let pointer = member_pointer(field, id);
            if field == "nodes" && !matches!(value, Value::Object(_)) {
                bundle
                    .diagnostics
                    .push(shape(file, &pointer, "a node object"));
                continue;
            }
            let inserted = insert_location(
                &mut bundle.locations,
                &mut bundle.diagnostics,
                id,
                file,
                pointer.clone(),
            );
            if field == "nodes" && !bundle.nodes.contains_key(id) {
                bundle.nodes.insert(id.clone(), index);
                if !inserted {
                    bundle.locations.insert(
                        id.clone(),
                        Location {
                            file: file.into(),
                            pointer,
                        },
                    );
                }
            }
        }
    }
    let Some(edges) = array(get(&doc.value, "edges")) else {
        bundle.diagnostics.push(shape(file, "/edges", "an array"));
        return;
    };
    for (edge_index, edge) in edges.iter().enumerate() {
        let pointer = format!("/edges/{edge_index}");
        let Some(id) = get_string(edge, "id") else {
            bundle
                .diagnostics
                .push(shape(file, &format!("{pointer}/id"), "an edge ID string"));
            continue;
        };
        if insert_location(
            &mut bundle.locations,
            &mut bundle.diagnostics,
            id,
            file,
            pointer.clone(),
        ) {
            bundle.edges.push((id.into(), index, edge_index));
        } else {
            bundle.colliding_edges.push((
                id.into(),
                index,
                edge_index,
                Location {
                    file: file.into(),
                    pointer,
                },
            ));
        }
    }
}

pub(super) fn index_records(bundle: &mut Bundle, index: usize, project_id: Option<&str>) {
    let doc = &bundle.documents[index];
    let file = doc.asset.path.as_str();
    let actual = get_string(&doc.value, "project_id");
    if actual.is_none() {
        bundle
            .diagnostics
            .push(shape(file, "/project_id", "a project ID string"));
    } else if project_id.is_some() && actual != project_id {
        bundle.diagnostics.push(invalid(
            "RECORD_INVALID",
            file,
            "/project_id",
            "Record project mismatch.",
        ));
    }
    let Some(records) = registry(&doc.value, "records") else {
        bundle
            .diagnostics
            .push(shape(file, "/records", "an object"));
        return;
    };
    for (id, value) in records {
        let pointer = member_pointer("records", id);
        if !matches!(value, Value::Object(_)) {
            bundle
                .diagnostics
                .push(shape(file, &pointer, "a record object"));
            continue;
        }
        match bundle.records.entry(id.clone()) {
            Entry::Vacant(entry) => {
                entry.insert((
                    index,
                    Location {
                        file: file.into(),
                        pointer,
                    },
                ));
            }
            Entry::Occupied(_) => bundle.diagnostics.push(collision(id, file, &pointer)),
        }
    }
}
