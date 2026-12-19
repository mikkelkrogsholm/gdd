use super::*;
use std::collections::{BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Dependencies,
    Consumers,
    Both,
    All,
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub direction: Direction,
    pub depth: Option<usize>,
    pub limit: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            direction: Direction::Dependencies,
            depth: None,
            limit: 1000,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Step {
    pub parent: String,
    pub edge: String,
    pub reverse: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hit {
    pub distance: usize,
    pub via: Option<Step>,
    pub node: Node,
}

/// Paths are a predecessor forest. Even a long chain has linear output size.
#[derive(Serialize, Deserialize, Debug)]
pub struct Slice {
    pub format: String,
    pub workspace: String,
    pub revision: String,
    pub operation: String,
    pub scope: Vec<String>,
    pub graphs: BTreeMap<String, Member>,
    pub nodes: BTreeMap<String, Hit>,
    pub edges: Vec<Edge>,
    pub products: BTreeMap<String, Product>,
    pub requirements: Vec<String>,
    pub scenarios: Vec<String>,
    pub checks: Vec<String>,
    pub frontier: BTreeMap<String, Step>,
    pub gaps: Vec<String>,
    pub complete: bool,
}

impl Slice {
    /// Encode a generated slice within the detached reader's input limits.
    pub fn document(&self) -> io::Result<Value> {
        let value = serde_json::to_value(self)?;
        crate::input::check_output_depth(&value).map_err(io::Error::other)?;
        Ok(value)
    }

    /// Validate a detached projection without following any embedded paths.
    /// The caller still needs to authenticate its publisher.
    pub fn read(bytes: &[u8]) -> io::Result<Self> {
        let slice: Self = serde_json::from_value(crate::input::read_ordered_json(bytes)?)?;
        let walk = match slice.operation.as_str() {
            "impact" => Walk::Impact,
            "dependencies" => Walk::Query(Direction::Dependencies),
            "consumers" => Walk::Query(Direction::Consumers),
            "both" => Walk::Query(Direction::Both),
            "all" => Walk::Query(Direction::All),
            _ => return Err(invalid("Unknown slice operation.")),
        };
        let roots: BTreeSet<_> = slice.scope.iter().cloned().collect();
        let mut subjects = roots.clone();
        let clean = slice.gaps.is_empty();
        if slice.format != SLICE
            || !crate::valid_id(&slice.workspace)
            || !validate::revision(&slice.revision)
            || roots.len() != slice.scope.len()
            || slice.scope.is_empty()
            || slice.scope.iter().any(|id| !slice.nodes.contains_key(id))
            || slice.complete != (slice.frontier.is_empty() && slice.gaps.is_empty())
        {
            return Err(invalid("Invalid workspace slice."));
        }
        validate::members(&slice.graphs, clean)?;
        validate::products(&slice.products, |id| slice.nodes.contains_key(id))?;
        let by_kind = |kind: &str| {
            slice
                .nodes
                .iter()
                .filter(|(_, hit)| hit.node.kind == kind)
                .map(|(id, _)| id.clone())
                .collect::<Vec<_>>()
        };
        if slice.requirements != by_kind("rule")
            || slice.scenarios != by_kind("scenario")
            || slice.checks != by_kind("check")
        {
            return Err(invalid("Slice summary disagrees with its records."));
        }
        let edges: BTreeMap<_, _> = slice.edges.iter().map(|edge| (&edge.id, edge)).collect();
        if edges.len() != slice.edges.len() {
            return Err(invalid("Duplicate slice edge."));
        }
        for edge in &slice.edges {
            extend_subjects(edge, &roots, &mut subjects);
        }
        let witnessed = |id: &str, step: &Step| {
            edges.get(&step.edge).is_some_and(|e| {
                if !walk.follows(e, step.reverse, &subjects) {
                    return false;
                }
                if step.reverse {
                    e.from == id && e.to == step.parent
                } else {
                    e.to == id && e.from == step.parent
                }
            })
        };
        let mut counts = BTreeMap::new();
        for (id, hit) in &slice.nodes {
            hit.node.validate(clean)?;
            *counts.entry(key(id)?.0).or_insert(0usize) += 1;
            let valid = match &hit.via {
                None => hit.distance == 0,
                Some(step) => {
                    slice
                        .nodes
                        .get(&step.parent)
                        .is_some_and(|h| h.distance.checked_add(1) == Some(hit.distance))
                        && witnessed(id, step)
                }
            };
            if !valid
                || roots.contains(id) != hit.via.is_none()
                || hit.node.id != *id
                || !slice.graphs.contains_key(key(id)?.0)
                || !hit.node.edges.is_empty()
            {
                return Err(invalid("Invalid slice node or witness."));
            }
        }
        if slice
            .graphs
            .iter()
            .any(|(id, m)| counts.get(id.as_str()).is_none_or(|n| *n > m.nodes))
        {
            return Err(invalid("Inconsistent member counts in slice."));
        }
        for (id, step) in &slice.frontier {
            if slice.nodes.contains_key(id)
                || !slice.nodes.contains_key(&step.parent)
                || !witnessed(id, step)
            {
                return Err(invalid("Invalid slice boundary."));
            }
        }
        let kind = |id: &str| slice.nodes.get(id).map(|h| h.node.kind.as_str());
        for e in &slice.edges {
            e.validate(clean, kind(&e.from), kind(&e.to))?;
            if clean {
                e.check_members(&slice.graphs, true)?;
            }
            let mut followed = false;
            for (from, to, reverse) in [(&e.from, &e.to, false), (&e.to, &e.from, true)] {
                if let Some(start) = slice.nodes.get(from)
                    && walk.follows(e, reverse, &subjects)
                {
                    followed = true;
                    if slice
                        .nodes
                        .get(to)
                        .is_some_and(|h| h.distance > start.distance.saturating_add(1))
                    {
                        return Err(invalid("A shorter slice witness exists."));
                    }
                }
            }
            if !followed {
                return Err(invalid("Edge contradicts slice direction."));
            }
            for id in [&e.from, &e.to] {
                if !slice.nodes.contains_key(id) && !slice.frontier.contains_key(id) {
                    return Err(invalid("Missing slice endpoint."));
                }
            }
        }
        Ok(slice)
    }

    pub fn path(&self, id: &str) -> io::Result<Vec<String>> {
        let mut path = vec![];
        let mut next = id;
        loop {
            let item = self
                .nodes
                .get(next)
                .ok_or_else(|| invalid("Invalid witness endpoint."))?;
            path.push(next.to_owned());
            if path.len() > self.nodes.len() {
                return Err(invalid("Cyclic witness."));
            }
            let Some(via) = &item.via else { break };
            next = &via.parent;
        }
        path.reverse();
        Ok(path)
    }
}

#[derive(Clone, Copy)]
enum Walk {
    Query(Direction),
    Impact,
    Basis,
}

impl Walk {
    fn follows(self, e: &Edge, reverse: bool, subjects: &BTreeSet<String>) -> bool {
        match self {
            Self::Query(Direction::All) => true,
            Self::Query(dir) => {
                e.role == "dependency"
                    && (dir == Direction::Both || reverse == (dir == Direction::Consumers))
            }
            Self::Impact | Self::Basis if e.role == "review" => {
                reverse || subjects.contains(&e.from)
            }
            Self::Impact => reverse && e.role == "dependency",
            Self::Basis => !reverse && e.role == "dependency",
        }
    }
}

// A selected plan can target rules and scenarios. Only walk from these
// explicit subjects to their targets. A rule reached from an affected action
// cannot make every other action that shares it a consumer.
fn extend_subjects(edge: &Edge, roots: &BTreeSet<String>, subjects: &mut BTreeSet<String>) {
    if roots.contains(&edge.from)
        && edge.role == "review"
        && matches!(edge.relation.as_str(), "checks" | "reports" | "binds")
    {
        subjects.insert(edge.to.clone());
    }
}

pub fn query(reader: &mut Reader, scope: &[String], options: Options) -> io::Result<Slice> {
    traverse(reader, scope, options, Walk::Query(options.direction))
}

pub fn impact(reader: &mut Reader, scope: &[String], options: Options) -> io::Result<Slice> {
    traverse(reader, scope, options, Walk::Impact)
}

pub(super) fn basis(reader: &mut Reader, root: &str) -> io::Result<Slice> {
    traverse(
        reader,
        &[root.into()],
        Options {
            limit: usize::MAX,
            ..Default::default()
        },
        Walk::Basis,
    )
}

fn traverse(
    reader: &mut Reader,
    scope: &[String],
    options: Options,
    walk: Walk,
) -> io::Result<Slice> {
    let roots: BTreeSet<_> = scope.iter().cloned().collect();
    if roots.is_empty() || roots.len() > options.limit {
        return Err(invalid(
            "Select at least one root and allow space for every root.",
        ));
    }
    let mut queue = VecDeque::new();
    for root in &roots {
        queue.push_back((root.clone(), 0usize, None));
    }
    let mut seen = roots.clone();
    let mut subjects = roots.clone();
    let mut nodes = BTreeMap::new();
    let mut graphs = BTreeMap::new();
    let mut edges = BTreeSet::new();
    let mut frontier = BTreeMap::new();
    let mut gaps = reader.index.gaps.clone();
    while let Some((id, distance, via)) = queue.pop_front() {
        let mut node = reader.node(&id)?.clone();
        let alias = key(&id)?.0;
        graphs
            .entry(alias.to_owned())
            .or_insert_with(|| reader.index.graphs[alias].clone());
        for edge in std::mem::take(&mut node.edges) {
            let reverse = edge.to == id;
            extend_subjects(&edge, &roots, &mut subjects);
            if !(walk.follows(&edge, reverse, &subjects)
                || edge.from == edge.to && walk.follows(&edge, false, &subjects))
            {
                continue;
            }
            let target = if reverse { &edge.from } else { &edge.to };
            let step = Step {
                parent: id.clone(),
                edge: edge.id.clone(),
                reverse,
            };
            if !seen.contains(target) {
                if options.depth.is_some_and(|depth| distance >= depth)
                    || seen.len() >= options.limit
                {
                    frontier.entry(target.clone()).or_insert(step);
                } else if !reader.contains(target)? {
                    if reader.index.gaps.is_empty() {
                        return Err(invalid(format!(
                            "Missing endpoint {target} for {}.",
                            edge.id
                        )));
                    }
                    gaps.push(format!("{} cannot resolve {target}.", edge.id));
                    frontier.entry(target.clone()).or_insert(step);
                } else {
                    seen.insert(target.clone());
                    queue.push_back((target.clone(), distance + 1, Some(step)));
                }
            }
            edges.insert(edge);
        }
        nodes.insert(
            id,
            Hit {
                distance,
                via,
                node,
            },
        );
    }
    gaps.sort();
    gaps.dedup();
    let mut products = BTreeMap::new();
    for (name, product) in &reader.index.products {
        let mut selected = product.clone();
        selected.roots.retain(|root| nodes.contains_key(root));
        if !selected.roots.is_empty() {
            products.insert(name.clone(), selected);
        }
    }
    let kind = |key: &str| {
        nodes
            .iter()
            .filter(|(_, hit)| hit.node.kind == key)
            .map(|(id, _)| id.clone())
            .collect::<Vec<_>>()
    };
    let operation = match walk {
        Walk::Impact => "impact".into(),
        Walk::Basis => "basis".into(),
        Walk::Query(dir) => format!("{dir:?}").to_lowercase(),
    };
    Ok(Slice {
        format: SLICE.into(),
        workspace: reader.index.workspace.clone(),
        revision: reader.revision.clone(),
        operation,
        scope: roots.into_iter().collect(),
        graphs,
        products,
        requirements: kind("rule"),
        scenarios: kind("scenario"),
        checks: kind("check"),
        nodes,
        edges: edges.into_iter().collect(),
        complete: gaps.is_empty() && frontier.is_empty(),
        frontier,
        gaps,
    })
}
