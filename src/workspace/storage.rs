use super::{Index, Locator, Member, Node, invalid, key, validate};
use crate::bundle::valid_hash;
use crate::{input::read_ordered_json, sha256};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::BTreeMap;
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

const MAX_OBJECT: usize = 64 * 1024 * 1024;
pub(super) type Catalog = BTreeMap<String, Entry>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub object: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binding: Option<Locator>,
}

#[derive(Debug, Serialize)]
pub struct Search {
    pub workspace: String,
    pub revision: String,
    pub graphs: BTreeMap<String, Member>,
    pub matches: BTreeMap<String, Entry>,
    pub truncated: bool,
    pub gaps: Vec<String>,
}

pub(super) fn write<T: Serialize>(path: &Path, value: &T, root: bool) -> io::Result<String> {
    let bytes = serde_json::to_vec(value)?;
    if bytes.len() > MAX_OBJECT {
        return Err(invalid("Workspace object exceeds 64 MiB."));
    }
    let digest = sha256(&bytes);
    let name = if root {
        "index.json".to_owned()
    } else {
        format!("objects/{digest}.json")
    };
    fs::write(path.join(name), bytes)?;
    Ok(digest)
}

enum Source {
    Directory(PathBuf),
    Https(ureq::Agent, String),
}

impl Source {
    fn get(&self, name: &str) -> io::Result<Vec<u8>> {
        match self {
            Self::Directory(dir) => {
                use io::Read;
                let mut bytes = Vec::new();
                crate::bundle::open_regular(dir, Path::new(name))?
                    .take(MAX_OBJECT as u64 + 1)
                    .read_to_end(&mut bytes)?;
                if bytes.len() > MAX_OBJECT {
                    return Err(invalid("Oversized workspace object."));
                }
                Ok(bytes)
            }
            Self::Https(agent, url) => {
                let mut response = agent
                    .get(format!("{url}/{name}"))
                    .call()
                    .map_err(io::Error::other)?;
                if response.status() != 200 {
                    return Err(invalid("Workspace object unavailable."));
                }
                response
                    .body_mut()
                    .with_config()
                    .limit(MAX_OBJECT as u64)
                    .read_to_vec()
                    .map_err(io::Error::other)
            }
        }
    }

    fn object<T: DeserializeOwned>(&self, digest: &str) -> io::Result<T> {
        if !valid_hash(digest) {
            return Err(invalid("Invalid workspace object name."));
        }
        let bytes = self
            .get(&format!("objects/{digest}.json"))
            .map_err(|e| invalid(format!("Cannot load {digest}. {e}")))?;
        if sha256(&bytes) != digest {
            return Err(invalid(format!(
                "Workspace object digest mismatch for {digest}."
            )));
        }
        Ok(serde_json::from_value(read_ordered_json(&bytes)?)?)
    }
}

/// A verified catalog and a lazy, per-reader cache. No repository discovery,
/// subprocesses, or source paths are used when evaluating a published query.
pub struct Reader {
    source: Source,
    pub index: Index,
    pub revision: String,
    catalogs: BTreeMap<String, Catalog>,
    nodes: BTreeMap<String, Node>,
}

impl Reader {
    pub fn open(path: &str, expected: Option<&str>) -> io::Result<Self> {
        if expected.is_some_and(|pin| !validate::revision(pin)) {
            return Err(invalid("Expected a sha256:… workspace revision."));
        }
        let source = if path.starts_with("https://") {
            if expected.is_none() {
                return Err(invalid(
                    "Pin the expected workspace revision for HTTPS reads.",
                ));
            }
            let url = url::Url::parse(path).map_err(invalid)?;
            if url.query().is_some()
                || url.fragment().is_some()
                || !url.username().is_empty()
                || url.password().is_some()
            {
                return Err(invalid(
                    "Supply an HTTPS directory without credentials, query or fragment.",
                ));
            }
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .https_only(true)
                .max_redirects(0)
                .timeout_global(Some(Duration::from_secs(30)))
                .build()
                .into();
            Source::Https(agent, path.trim_end_matches('/').into())
        } else {
            Source::Directory(Path::new(path).canonicalize()?)
        };
        let bytes = source.get("index.json")?;
        let revision = format!("sha256:{}", sha256(&bytes));
        if expected.is_some_and(|pin| pin != revision) {
            return Err(invalid("Unexpected workspace revision."));
        }
        let index: Index = serde_json::from_value(read_ordered_json(&bytes)?)?;
        index.validate()?;
        Ok(Self {
            source,
            index,
            revision,
            catalogs: BTreeMap::new(),
            nodes: BTreeMap::new(),
        })
    }

    fn catalog(&mut self, alias: &str) -> io::Result<&Catalog> {
        if !self.catalogs.contains_key(alias) {
            let member = self
                .index
                .graphs
                .get(alias)
                .ok_or_else(|| invalid(format!("Unknown workspace member {alias}.")))?;
            let catalog: Catalog = self.source.object(&member.catalog)?;
            if catalog.len() != member.nodes
                || catalog.iter().any(|(id, entry)| {
                    !crate::valid_id(id) || !valid_hash(&entry.object) || entry.kind.is_empty()
                })
            {
                return Err(invalid("Invalid graph catalog."));
            }
            for binding in catalog.values().filter_map(|entry| entry.binding.as_ref()) {
                binding.validate(self.index.gaps.is_empty())?;
            }
            if self.index.gaps.is_empty()
                && self
                    .index
                    .products
                    .values()
                    .flat_map(|p| &p.roots)
                    .any(|id| {
                        id.split_once("::").is_some_and(|(graph, local)| {
                            graph == alias && !catalog.contains_key(local)
                        })
                    })
            {
                return Err(invalid("Missing product root in catalog."));
            }
            self.catalogs.insert(alias.to_owned(), catalog);
        }
        Ok(&self.catalogs[alias])
    }

    pub fn ids(&mut self, alias: &str) -> io::Result<Vec<String>> {
        Ok(self
            .catalog(alias)?
            .keys()
            .map(|id| format!("{alias}::{id}"))
            .collect())
    }

    /// Search only the selected catalogs. No node payloads are needed.
    pub fn find(&mut self, text: &str, graph: Option<&str>, limit: usize) -> io::Result<Search> {
        let needle = text.trim().to_lowercase();
        if needle.is_empty() || limit == 0 {
            return Err(invalid("Supply search text and a positive limit."));
        }
        let mut result = Search {
            workspace: self.index.workspace.clone(),
            revision: self.revision.clone(),
            graphs: BTreeMap::new(),
            matches: BTreeMap::new(),
            truncated: false,
            gaps: self.index.gaps.clone(),
        };
        let aliases: Vec<_> = match graph {
            Some(id) => vec![id.to_owned()],
            None => self.index.graphs.keys().cloned().collect(),
        };
        for alias in aliases {
            let member = self
                .index
                .graphs
                .get(&alias)
                .ok_or_else(|| invalid(format!("Unknown workspace member {alias}.")))?
                .clone();
            for (local, item) in self.catalog(&alias)? {
                let id = format!("{alias}::{local}");
                let hit = item.binding.as_ref().is_some_and(|b| {
                    b.symbol.to_lowercase().contains(&needle)
                        || b.path.to_lowercase().contains(&needle)
                });
                if hit || id.to_lowercase().contains(&needle) {
                    if result.matches.len() == limit {
                        result.truncated = true;
                        return Ok(result);
                    }
                    result
                        .graphs
                        .entry(alias.clone())
                        .or_insert_with(|| member.clone());
                    result.matches.insert(id, item.clone());
                }
            }
        }
        Ok(result)
    }

    pub fn contains(&mut self, id: &str) -> io::Result<bool> {
        let (alias, local) = key(id)?;
        Ok(self.index.graphs.contains_key(alias) && self.catalog(alias)?.contains_key(local))
    }

    pub fn node(&mut self, id: &str) -> io::Result<&Node> {
        let (alias, local) = key(id)?;
        if !self.nodes.contains_key(id) {
            let entry = self
                .catalog(alias)?
                .get(local)
                .ok_or_else(|| invalid(format!("Unknown workspace node {id}.")))?
                .clone();
            let node: Node = self.source.object(&entry.object)?;
            node.validate(self.index.gaps.is_empty())?;
            if self.index.gaps.is_empty() {
                for e in &node.edges {
                    e.check_members(&self.index.graphs, false)?;
                }
            }
            if node.id != id || node.kind != entry.kind || node.binding != entry.binding {
                return Err(invalid(format!("Mismatched node identity for {id}.")));
            }
            self.nodes.insert(id.into(), node);
        }
        Ok(&self.nodes[id])
    }

    pub fn loaded(&self) -> (usize, usize) {
        (self.catalogs.len(), self.nodes.len())
    }
}
