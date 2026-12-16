//! Optional single-file Verus host. Only a trusted caller supplies the executable,
//! reviewed source digests and function set. No graph field becomes a command.
use super::{
    Attestation, CheckCommand, current_plan, document, execute_check, invalid, snapshot_code,
    verification_records,
};
use crate::{bundle, canonical_digest, validation::to_json};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io;
use std::path::Path;
use std::time::Duration;

/// An independent host decision on a specific model, plan and pair of sources.
/// Review the actual contracts, all assumptions and the negative fixture before
/// trusting these bytes. A function name alone cannot identify its postcondition.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub spec_revision: String,
    pub check_id: String,
    pub check_revision: String,
    pub implementation: String,
    pub version: String,
    pub functions: Vec<String>,
    pub source_sha256: String,
    pub negative_sha256: String,
    pub negative_control: String,
}

pub struct Request<'a> {
    pub model: &'a Path,
    pub source: &'a Path,
    pub negative: &'a Path,
    pub executable: &'a Path,
    pub output: &'a Path,
    pub binding_id: &'a str,
    pub evidence_id: &'a str,
}

fn require(condition: bool, message: &str) -> io::Result<()> {
    if condition {
        Ok(())
    } else {
        Err(invalid(message))
    }
}

struct Subject<'a> {
    root: &'a Path,
    name: &'a str,
    revision: String,
}

impl<'a> Subject<'a> {
    fn new(path: &'a Path, digest: &str) -> io::Result<Self> {
        let root = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|s| s.ends_with(".rs") && !s.starts_with(['-', '@']))
            .ok_or_else(|| invalid("Select a regular Rust source file."))?;
        let snap = snapshot_code(root, &[name])?;
        require(
            snap.files[name] == digest,
            "Source differs from the independently reviewed bytes.",
        )?;
        Ok(Self {
            root,
            name,
            revision: snap.revision,
        })
    }

    fn run(&self, executable: &str, path: &Path) -> io::Result<Value> {
        let command = CheckCommand {
            argv: &[
                executable,
                "--crate-name",
                "gdd_subject",
                "--crate-type=lib",
                "--no-cheating",
                "--output-json",
                self.name,
            ],
            env: &[],
        };
        let receipt = execute_check(
            self.root,
            &[self.name],
            path,
            command,
            Duration::from_secs(120),
        )?;
        require(
            receipt["executed"] == true
                && receipt["code_revision"] == self.revision
                && receipt["code_revision_after"] == self.revision
                && document(&mut File::open(path)?)? == receipt,
            "Incomplete Verus execution or changed source or receipt.",
        )?;
        Ok(receipt)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Verified,
    PostconditionFailed,
}

fn outcome(receipt: &Value, policy: &Policy) -> io::Result<Outcome> {
    let raw = receipt["stdout"]
        .as_str()
        .ok_or_else(|| invalid("Missing Verus output."))?;
    let report = to_json(&crate::input::parse(raw.as_bytes()).map_err(io::Error::other)?)?;
    let result = &report["verification-results"];
    let functions = report["func-details"]
        .as_object()
        .ok_or_else(|| invalid("Missing Verus function details."))?;
    let actual: BTreeSet<_> = functions
        .keys()
        .filter_map(|s| s.strip_prefix("gdd_subject::"))
        .collect();
    let expected: BTreeSet<_> = policy.functions.iter().map(String::as_str).collect();
    let count = expected.len() as u64;
    require(
        !expected.is_empty()
            && !expected.contains("")
            && expected.len() == policy.functions.len()
            && actual == expected
            && report["verus"]["version"] == policy.version
            && result["is-verifying-entire-crate"] == true
            && result["encountered-vir-error"] == false,
        "Verus version, verified scope or function set differs from policy.",
    )?;
    if receipt["result"] == "PASS"
        && receipt["exit_code"] == 0
        && result["success"] == true
        && result["encountered-error"] == false
        && result["verified"] == count
        && result["errors"] == 0
    {
        return Ok(Outcome::Verified);
    }
    if receipt["result"] == "FAIL"
        && receipt["exit_code"] == 1
        && result["success"] == false
        && result["encountered-error"] == true
        && result["verified"] == count - 1
        && result["errors"] == 1
        && receipt["stderr"]
            .as_str()
            .unwrap_or("")
            .lines()
            .any(|s| s.trim() == "error: postcondition not satisfied")
    {
        return Ok(Outcome::PostconditionFailed);
    }
    Err(invalid(
        "Unrecognized verification failure. No evidence can be attested.",
    ))
}

/// Run the isolated control, then the candidate. Returns an ordinary GDD
/// records fragment and host context. The caller decides where to append it.
/// On error retain any raw receipts, and do not trust a partial result.
pub fn verify(policy: &Policy, request: &Request<'_>) -> io::Result<Value> {
    let executable = request.executable.canonicalize()?;
    let executable = executable
        .to_str()
        .ok_or_else(|| invalid("Use a UTF-8 verifier path."))?;
    require(
        policy.source_sha256 != policy.negative_sha256
            && !policy.negative_control.trim().is_empty()
            && !policy.version.trim().is_empty(),
        "Supply distinct sources and a named negative control and version.",
    )?;
    let current = Subject::new(request.source, &policy.source_sha256)?;
    let negative = Subject::new(request.negative, &policy.negative_sha256)?;
    let environment = BTreeMap::from([
        ("verus".to_string(), policy.version.clone()),
        ("verus_policy".to_string(), canonical_digest(&json!(policy))),
    ]);
    let attestation = Attestation {
        root: current.root,
        implementation: &policy.implementation,
        binding_id: request.binding_id,
        evidence_id: request.evidence_id,
        test_resource: current.name,
        checker: &json!({"name":"verus","version":policy.version}),
        environment: &environment,
        verified_negative_controls: std::slice::from_ref(&policy.negative_control),
    };
    let bundle = bundle::load_for_inspection(request.model);
    let plan = current_plan(&bundle, &policy.check_id, &attestation)?;
    let record = to_json(plan.record)?;
    require(
        plan.spec_revision == policy.spec_revision
            && canonical_digest(&record) == policy.check_revision
            && record["method"] == "verus"
            && record["negative_controls"] == json!([policy.negative_control])
            && record["required_environment"]
                .as_array()
                .is_some_and(|env| {
                    env.iter().any(|e| e == "verus")
                        && env.iter().any(|e| e == "verus_policy")
                        && env.iter().all(|e| e == "verus" || e == "verus_policy")
                }),
        "Expected the reviewed current Verus plan, environment and control.",
    )?;
    fs::create_dir(request.output)?;
    let negative_run = negative.run(executable, &request.output.join("negative.receipt.json"))?;
    require(
        outcome(&negative_run, policy)? == Outcome::PostconditionFailed,
        "The isolated control did not fail its postcondition.",
    )?;
    let receipt_path = request.output.join("current.receipt.json");
    let run = current.run(executable, &receipt_path)?;
    let result = outcome(&run, policy)?;
    let fragment =
        verification_records(request.model, &policy.check_id, &receipt_path, &attestation)?;
    let evidence = &fragment["records"][request.evidence_id];
    let expected = if result == Outcome::Verified {
        "PASS"
    } else {
        "FAIL"
    };
    require(
        evidence["spec_revision"] == policy.spec_revision
            && evidence["check_revision"] == policy.check_revision
            && evidence["code_revision"] == current.revision
            && evidence["result"] == expected
            && document(&mut File::open(&receipt_path)?)? == run,
        "Plan, code or receipt changed during verification.",
    )?;
    Ok(fragment)
}
