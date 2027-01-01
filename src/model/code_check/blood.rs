//! Optional, versioned Blood evidence. Only the explicit host operation executes Blood.
mod calls;
mod tests;

use super::{bindings, inspection, semantics};
use crate::host::{
    VerificationInventory,
    process::{Execution, collect_group},
};
use crate::model::{flag, get, items, string};
use crate::{bundle, input, report::CheckResult};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{fs, io, path::Path, process::Command, time::Duration};

pub use crate::observation::BLOOD_PROFILE as PROFILE;
use crate::observation::BanCoverage;
pub const FORMAT: &str = "gdd-blood-capture/0.1";
pub const TOOLCHAINS: &[&str] = &[
    "blood 0.0.25 (#39b35b9a, store vintage #e480e909)",
    "blood 0.0.26 (#be87d287, store vintage #33f2e756)",
    "blood 0.0.27 (#ec1d035d, store vintage #b6a0044a)",
    "blood 0.0.28 (#cfa97bf2, store vintage #b6a0044a)",
    "blood 0.0.29 (#3a183ba2, store vintage #0a10e4f8)",
    "blood 0.0.30 (#a0f93d20, store vintage #0a10e4f8)",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    format: String,
    implementation: String,
    compiler_sha256: String,
    query: Query,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Query {
    Typecheck {},
    Test {
        name: String,
    },
    BanDirectCall {
        caller: String,
        file: String,
        callee: String,
    },
}
fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}

fn symbol(value: &str) -> bool {
    value.contains('.')
        && value.split('.').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
}

fn policy(path: &Path, id: &str, implementation: &str) -> io::Result<(Policy, String)> {
    let b = bundle::load_for_inspection(path);
    let inspected = inspection::inspect(&b);
    let revision = inspected
        .revision
        .ok_or_else(|| invalid("Missing Blood model revision."))?;
    if inspected
        .root
        .is_none_or(|m| m.kind != bundle::DocumentKind::Manifest03)
        || inspected
            .checks
            .iter()
            .any(|c| c.result != CheckResult::Pass)
    {
        return Err(invalid("Expected a valid GDD 0.3 model."));
    }
    let m = semantics(&b, b.manifest().unwrap(), &[]);
    let bad = || invalid("Select a blocking targeted rule with one pinned Blood JSON contract.");
    let node = m
        .nodes
        .get(id)
        .filter(|_| m.kind(id) == Some("rule"))
        .ok_or_else(bad)?;
    let rule = get(node, "rule").ok_or_else(bad)?;
    if m.checks.iter().any(|c| c.result != CheckResult::Pass)
        || !flag(rule, "blocking")
        || string(rule, "scope") != "targeted"
        || get(rule, "constraint").is_some()
        || !m
            .targets(id, "constrains")
            .iter()
            .any(|t| m.kind(t) == Some("action"))
    {
        return Err(bad());
    }
    let sources = get(&m.manifest.value, "sources").ok_or_else(bad)?;
    let mut refs = items(node, "source_refs").iter().filter(|r| {
        string(r, "purpose") == "contract"
            && get(sources, string(r, "source")).is_some_and(|s| {
                string(s, "role") == "input" && string(s, "format") == "application/json"
            })
    });
    let r = refs.next().ok_or_else(bad)?;
    if refs.next().is_some() || !bindings::whole_document(r) {
        return Err(bad());
    }
    let bytes = &b
        .normative_sources()
        .get(string(r, "source"))
        .ok_or_else(bad)?
        .bytes;
    let p: Policy = serde_json::from_value(input::read_ordered_json(bytes)?)?;
    let valid = match &p.query {
        Query::Typecheck {} => true,
        Query::Test { name } => symbol(name),
        Query::BanDirectCall {
            caller,
            file,
            callee,
        } => {
            symbol(caller)
                && symbol(callee)
                && file.ends_with(".blood")
                && crate::bundle::portable_path(Path::new(file)).as_deref() == Some(file)
        }
    };
    if !valid
        || p.format != "gdd-blood-policy/0.1"
        || !crate::valid_id(implementation)
        || p.implementation != implementation
        || p.compiler_sha256.len() != 64
        || !p
            .compiler_sha256
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(invalid(
            "Unsupported Blood query, implementation or compiler pin.",
        ));
    }
    Ok((p, revision))
}

fn snapshot(root: &Path) -> io::Result<crate::host::CodeSnapshot> {
    let mut inv = VerificationInventory {
        format: "gdd-inventory/0.1".into(),
        files: vec![],
        trees: vec![],
    };
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| invalid("Non-UTF8 Blood path."))?;
        if name == ".git" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            inv.trees.push(name)
        } else {
            inv.files.push(name)
        }
    }
    let pin = inv.snapshot(root)?;
    if !pin.files.contains_key("package.blood") {
        return Err(invalid("Select the frozen Blood package root."));
    }
    Ok(pin)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Run {
    args: Vec<String>,
    exit: i32,
    stdout: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Capture {
    format: String,
    version: String,
    compiler_sha256: String,
    spec_revision: String,
    implementation: String,
    rule: String,
    code_revision: String,
    check: Run,
    query: Option<Run>,
    #[serde(skip_serializing_if = "Option::is_none")]
    coverage: Option<calls::Coverage>,
}

impl Query {
    fn args(&self) -> Option<Vec<String>> {
        let args = match self {
            Self::Typecheck {} => return None,
            Self::Test { name } => vec!["test", "-k", name],
            Self::BanDirectCall { callee, .. } => {
                vec!["show", "--callers", "--kind", "calls", callee]
            }
        };
        Some(args.into_iter().map(String::from).collect())
    }
}

/// Trusted host only. Use an isolated frozen package and a reviewed compiler.
pub fn capture(
    model: &Path,
    root: &Path,
    implementation: &str,
    rule: &str,
    compiler: &Path,
) -> io::Result<Value> {
    let (p, spec_revision) = policy(model, rule, implementation)?;
    if !compiler.is_absolute() {
        return Err(invalid("Supply an absolute compiler path."));
    }
    let compiler = compiler.canonicalize()?;
    let root = root.canonicalize()?;
    let pin = snapshot(&root)?;
    let verify = || -> io::Result<()> {
        if crate::sha256(&fs::read(&compiler)?) != p.compiler_sha256 || snapshot(&root)? != pin {
            return Err(invalid(
                "Blood compiler or package differs from the frozen inputs.",
            ));
        }
        Ok(())
    };
    verify()?;
    let store = tempfile::tempdir()?;
    let run = |args: Vec<String>| -> io::Result<Run> {
        let mut cmd = Command::new(&compiler);
        cmd.current_dir(&root)
            .env("BLOOD_TOOLCHAIN", "local")
            .env("BLOOD_NO_VERDICT_CACHE", "1");
        if args != ["--version"] {
            cmd.arg("--db")
                .arg(store.path())
                .args(["--frozen", "--json"]);
        }
        cmd.args(&args);
        let Execution::Completed(out) = collect_group(cmd, Duration::from_secs(120))? else {
            return Err(invalid("Blood could not finish within the host allowance."));
        };
        verify()?;
        Ok(Run {
            args,
            exit: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8(out.stdout).map_err(|_| invalid("Invalid Blood output."))?,
        })
    };
    let version = run(vec!["--version".into()])?;
    if version.exit != 0 || !TOOLCHAINS.contains(&version.stdout.trim()) {
        return Err(invalid("Unsupported Blood toolchain."));
    }
    let check = run(vec!["check".into()])?;
    let query = if check.exit == 0 {
        p.query.args().map(run).transpose()?
    } else {
        None
    };
    let coverage = match &p.query {
        Query::BanDirectCall { callee, .. } if query.as_ref().is_some_and(|r| r.exit == 0) => {
            Some(calls::Coverage::collect(callee, run)?)
        }
        _ => None,
    };
    Ok(json!(Capture {
        coverage,
        format: FORMAT.into(),
        version: version.stdout.trim().into(),
        compiler_sha256: p.compiler_sha256,
        spec_revision,
        implementation: implementation.into(),
        rule: rule.into(),
        code_revision: pin.revision,
        check,
        query
    }))
}

/// Read host-approved observations without executing a tool or project code.
pub fn assess(
    model: &Path,
    root: &Path,
    implementation: &str,
    rule: &str,
    bytes: &[u8],
) -> io::Result<Value> {
    let (p, spec_revision) = policy(model, rule, implementation)?;
    let root = root.canonicalize()?;
    let pin = snapshot(&root)?;
    let c: Capture = serde_json::from_value(input::read_ordered_json(bytes)?)?;
    if c.format != FORMAT
        || !TOOLCHAINS.contains(&c.version.as_str())
        || c.compiler_sha256 != p.compiler_sha256
        || c.spec_revision != spec_revision
        || c.implementation != implementation
        || c.rule != rule
        || c.code_revision != pin.revision
        || c.check.args != ["check"]
    {
        return Err(invalid(
            "Blood capture does not match the selected tool, contract or revision.",
        ));
    }
    let check = input::read_ordered_json(c.check.stdout.as_bytes())?;
    let mut witness = Value::Null;
    let (result, reason) = if c.check.exit != 0
        || check["ok"] != true
        || check["stage"] != "check"
        || check["head"].as_str().is_none_or(|s| s.len() != 64)
        || check["head"] != check["evaluated"]
        || check["diagnostics"] != json!([])
        || check["packages"].as_array().is_none_or(Vec::is_empty)
    {
        ("UNKNOWN", "Missing successful Blood type check.")
    } else if c.query.as_ref().map(|r| &r.args) != p.query.args().as_ref() {
        ("UNKNOWN", "Missing or different Blood query.")
    } else if let Some(run) = &c.query {
        let data = input::read_ordered_json(run.stdout.as_bytes())?;
        match &p.query {
            Query::Test { .. }
                if data["head"] != check["head"] || data["evaluated"] != check["head"] =>
            {
                ("UNKNOWN", "Different Blood evaluation.")
            }
            Query::Test { name } => tests::assess(run.exit, &data, name),
            Query::BanDirectCall {
                caller,
                file,
                callee,
            } => {
                let scope = calls::Scope {
                    caller,
                    callee,
                    file,
                    pin: &pin,
                    root: &root,
                };
                let coverage = match scope.evaluate(&c, data, &check) {
                    None => BanCoverage::Unusable,
                    Some(Value::Null) => BanCoverage::Complete,
                    Some(hit) => {
                        witness = hit;
                        BanCoverage::Partial
                    }
                };
                match coverage.decide(!witness.is_null()) {
                    CheckResult::Pass => (
                        "PASS",
                        "No direct edge between the selected functions in Blood's static call graph.",
                    ),
                    CheckResult::Fail => ("FAIL", "Observed forbidden direct call."),
                    _ => (
                        "UNKNOWN",
                        "Missing or inconsistent evidence for this direct call.",
                    ),
                }
            }
            Query::Typecheck {} => unreachable!(),
        }
    } else {
        ("PASS", "Blood type check succeeded.")
    };
    Ok(
        json!({"format":"gdd-blood-observation/0.1","profile":PROFILE,"scope":[rule],
        "implementation":implementation,"spec_revision":spec_revision,"code_revision":pin.revision,
        "capture_revision":format!("sha256:{}",crate::sha256(bytes)),"result":result,
        "checks":[{"check_id":rule,"scope":[rule],"dimension":"integration","result":result,"reason":reason,"witness":witness}]}),
    )
}
