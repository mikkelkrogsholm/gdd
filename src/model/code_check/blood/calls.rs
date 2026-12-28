use crate::host::CodeSnapshot;
use serde_json::{Value, json};

use super::{Capture, Run};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Coverage {
    traversal: Run,
    outline: Run,
}

fn traversal(callee: &str) -> Vec<String> {
    ["show", "--callers", "--all", "--kind", "calls", callee]
        .map(String::from)
        .into()
}

impl Coverage {
    pub(super) fn collect(
        callee: &str,
        run: impl Fn(Vec<String>) -> std::io::Result<Run>,
    ) -> std::io::Result<Self> {
        Ok(Self {
            traversal: run(traversal(callee))?,
            outline: run(vec!["map".into(), "--outline".into()])?,
        })
    }
}

#[derive(Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
struct Hit {
    name: String,
    binding: String,
    file: String,
    kind: String,
    line: u64,
    depth: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    target: String,
    binding: String,
    mode: String,
    edges: String,
    count: usize,
    callers: Vec<Hit>,
    #[serde(default)]
    truncated: bool,
}

fn direct_rows(data: Value, callee: &str, mode: &str, pin: &CodeSnapshot) -> Option<Vec<Hit>> {
    let mut r: Report = serde_json::from_value(data).ok()?;
    if r.target != callee
        || r.binding != callee
        || r.mode != mode
        || r.edges != "calls"
        || r.truncated
        || r.count != r.callers.len()
    {
        return None;
    }
    let mut names = std::collections::BTreeSet::new();
    let mut depths = std::collections::BTreeSet::new();
    for h in &r.callers {
        depths.insert(h.depth);
        if h.name.is_empty()
            || h.name != h.binding
            || h.kind.is_empty()
            || h.line == 0
            || !pin.files.contains_key(&h.file)
            || h.depth == 0
            || h.depth > r.count as u64
            || (mode == "direct" && h.depth != 1)
            || !names.insert(&h.name)
        {
            return None;
        }
    }
    if depths.last().copied().unwrap_or(0) != depths.len() as u64 {
        return None;
    }
    r.callers.retain(|h| h.depth == 1);
    r.callers.sort();
    Some(r.callers)
}

pub(super) struct Scope<'a> {
    pub caller: &'a str,
    pub callee: &'a str,
    pub file: &'a str,
    pub root: &'a Path,
    pub pin: &'a CodeSnapshot,
}

impl Scope<'_> {
    fn valid_location(&self, row: &Hit) -> bool {
        if row.kind != "fn" || row.file != self.file {
            return false;
        }
        let Ok(bytes) = std::fs::read(self.root.join(self.file)) else {
            return false;
        };
        self.pin.files.get(self.file) == Some(&crate::sha256(&bytes))
            && bytes.split_inclusive(|b| *b == b'\n').count() as u64 >= row.line
    }

    pub(super) fn evaluate(&self, c: &Capture, data: Value, check: &Value) -> Option<Value> {
        let Self {
            caller,
            callee,
            file,
            pin,
            ..
        } = *self;
        if c.query.as_ref()?.exit != 0 {
            return None;
        }
        let direct = direct_rows(data, callee, "direct", pin)?;
        let hit = direct.iter().find(|h| h.name == caller);
        // Full traversal visits the target first and omits recursive edges.
        if caller != callee
            && let Some(extra) = &c.coverage
        {
            if extra.traversal.exit != 0 || extra.traversal.args != traversal(callee) {
                return None;
            }
            let full = crate::input::read_ordered_json(extra.traversal.stdout.as_bytes()).ok()?;
            let first = direct_rows(full, callee, "all", pin)?;
            if hit != first.iter().find(|h| h.name == caller) || (hit.is_none() && direct != first)
            {
                return None;
            }
        }
        if let Some(row) = hit {
            return self
                .valid_location(row)
                .then(|| json!({"caller":caller,"callee":callee,"file":file,"line":row.line}));
        }
        let extra = c.coverage.as_ref()?;
        if caller == callee || extra.outline.exit != 0 || extra.outline.args != ["map", "--outline"]
        {
            return None;
        }
        let [package] = check["packages"].as_array()?.as_slice() else {
            return None;
        };
        let prefix = format!("{}.", package.as_str()?);
        if !caller.starts_with(&prefix) || !callee.starts_with(&prefix) {
            return None;
        }
        let map = crate::input::read_ordered_json(extra.outline.stdout.as_bytes()).ok()?;
        if map["skipped"] != 0
            || map.get("truncated").is_some_and(|v| v != false)
            || map.get("ok").is_some_and(|v| v != true)
        {
            return None;
        }
        let outline = map["outline"].as_array()?;
        for name in [caller, callee] {
            let mut matches = outline.iter().filter(|row| row["name"] == name);
            let row = matches.next()?;
            let path = row["file"].as_str()?;
            if matches.next().is_some()
                || row["kind"] != "fn"
                || !path.ends_with(".blood")
                || !pin.files.contains_key(path)
                || (name == caller && path != file)
            {
                return None;
            }
        }
        Some(Value::Null)
    }
}
