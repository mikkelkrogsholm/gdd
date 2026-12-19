//! Explicit local host for the GDD project's own two checks. Run from the
//! workspace root. Neither the model nor the policy supplies any command.
use clap::Parser;
use gdd::{bundle, canonical_digest, host, input, pdd, report::CheckResult, validation::to_json};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[derive(Parser)]
struct Args {
    /// Independently reviewed project policy. Do not regenerate on failure.
    #[arg(long)]
    policy: PathBuf,
    /// Path to a trusted Verus installation.
    #[arg(long)]
    verus: PathBuf,
    /// New directory for this run, outside the selected source trees.
    #[arg(long)]
    output: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    spec_revision: String,
    check_revisions: BTreeMap<String, String>,
    verus: String,
    reviewed_files: BTreeMap<String, String>,
}

const SOURCE: &str = "src/decision.rs";
const ACTIONS: [&str; 5] = [
    "action.authority",
    "action.conflict",
    "action.evidence",
    "action.gate",
    "action.impact",
];
const TESTS: &[&str] = &[
    "tests/rust_decisions.rs",
    "tests/rust_pdd.rs",
    "tests/rust_planning.rs",
    "tests/rust_records.rs",
];
const CONTROLS: &[(&str, &str, &str)] = &[
    (
        "empty-passes",
        "if values.is_empty() {\n        return Unknown;",
        "if values.is_empty() {\n        return Pass;",
    ),
    (
        "stale-passes",
        "&& f.implementation && f.code;",
        "&& f.implementation;",
    ),
    (
        "rejection-ignored",
        "if f.rejected {",
        "if f.rejected && f.approvals == 0 {",
    ),
    (
        "workspace-ignored",
        "    overlap || shared_workspace\n",
        "    overlap\n",
    ),
];
const ROUTES: &[(&str, &str)] = &[
    (
        "unmapped",
        "an_unlinked_postcondition_or_empty_rule_set_is_never_complete",
    ),
    (
        "stale",
        "actual_validator_rejects_stale_untrusted_and_incomplete_inputs",
    ),
    (
        "denied",
        "trusted_rejection_precedes_a_valid_approval_and_a_standing_mandate",
    ),
    (
        "overlap",
        "parallel_compares_logical_write_paths_and_resolved_workspaces_without_creating_them",
    ),
    (
        "cycle",
        "all_three_action_call_graphs_agree_with_transitive_closure",
    ),
];

fn require(valid: bool, why: &str) -> io::Result<()> {
    if valid {
        Ok(())
    } else {
        Err(io::Error::other(why.to_owned()))
    }
}

fn parse(bytes: &[u8]) -> io::Result<Value> {
    to_json(&input::parse(bytes).map_err(io::Error::other)?).map_err(Into::into)
}

fn save(path: &Path, value: &impl serde::Serialize) -> io::Result<()> {
    serde_json::to_writer_pretty(File::create_new(path)?, value)?;
    Ok(())
}

fn collect(path: &Path, files: &mut Vec<String>) -> io::Result<()> {
    let kind = fs::symlink_metadata(path)?.file_type();
    if kind.is_dir() {
        for entry in fs::read_dir(path)? {
            collect(&entry?.path(), files)?;
        }
    } else {
        require(kind.is_file(), "Expected an ordinary source file.")?;
        let path = path
            .to_str()
            .ok_or_else(|| io::Error::other("Expected a UTF-8 path."))?;
        files.push(path.replace(std::path::MAIN_SEPARATOR, "/"));
    }
    Ok(())
}

fn inputs() -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    for path in [
        "Cargo.toml",
        "Cargo.lock",
        "src",
        "schemas",
        "templates",
        "examples/agent-native",
        "examples/pdd",
        "examples/concert.gdd.yaml",
        "verification/gdd.json",
        "verification/policy.json",
        "verification/records.json",
        "verification/wiki/decisions.md",
        "verification/main.rs",
    ]
    .iter()
    .chain(TESTS)
    {
        collect(Path::new(path), &mut files)?;
    }
    files.sort();
    Ok(files)
}

fn verify(
    verus: &str,
    policy: &Policy,
    files: &[&str],
    source: &str,
    receipt: &Path,
    negative: bool,
) -> io::Result<Value> {
    let argv = [
        verus,
        "--crate-name",
        "gdd_subject",
        "--crate-type=lib",
        "--no-external-by-default",
        "--no-cheating",
        "--output-json",
        source,
    ];
    let home = std::env::var_os("GDD_VERUS_RUSTUP_HOME");
    let env = home
        .as_deref()
        .map(|v| (std::ffi::OsStr::new("RUSTUP_HOME"), v));
    // The control is compiled in its own directory. Its receipt must identify
    // the mutated bytes, not attribute this failure to the production source.
    let control = [source];
    let (root, subjects) = if negative {
        (receipt.parent().unwrap(), control.as_slice())
    } else {
        (Path::new("."), files)
    };
    let run = host::execute_check(
        root,
        subjects,
        receipt,
        host::CheckCommand {
            argv: &argv,
            env: env.as_slice(),
        },
        Duration::from_secs(120),
    )?;
    let report = parse(run["stdout"].as_str().unwrap_or("").as_bytes())?;
    let result = &report["verification-results"];
    let details = report["func-details"]
        .as_object()
        .ok_or_else(|| io::Error::other("No Verus function details."))?;
    let local: BTreeSet<_> = details
        .keys()
        .filter_map(|s| s.strip_prefix("gdd_subject::"))
        .collect();
    let expected = BTreeSet::from([
        "authority",
        "conflict",
        "exit_code",
        "gate",
        "observation",
        "required",
        "stronger",
        "CheckResult::clone",
        "clone_clause_autoderived%",
    ]);
    require(
        report["verus"]["version"] == policy.verus
            && local == expected
            && result["is-verifying-entire-crate"] == true
            && result["encountered-vir-error"] == false
            && result["success"] == !negative
            && result["encountered-error"] == negative
            && result["verified"] == expected.len() - usize::from(negative)
            && result["errors"] == usize::from(negative)
            && run["exit_code"] == i32::from(negative)
            && run["result"] == if negative { "FAIL" } else { "PASS" },
        "Unexpected Verus version, coverage or result. Inspect the raw receipt.",
    )?;
    if negative {
        require(
            run["stderr"]
                .as_str()
                .unwrap_or("")
                .lines()
                .any(|l| l.trim() == "error: postcondition not satisfied"),
            "The mutant must fail its postcondition.",
        )?;
    }
    Ok(run)
}

fn proof(args: &Args, policy: &Policy, files: &[&str], receipt: &Path) -> io::Result<Value> {
    let verus = args.verus.canonicalize()?;
    let verus = verus
        .to_str()
        .ok_or_else(|| io::Error::other("Expected a UTF-8 verifier path."))?;
    let original = fs::read_to_string(SOURCE)?;
    for &(id, before, after) in CONTROLS {
        require(
            original.matches(before).count() == 1,
            "Review the isolated mutation sites.",
        )?;
        let name = format!("{id}.rs");
        let file = args.output.join(&name);
        let mutated = original.replacen(before, after, 1);
        fs::write(&file, &mutated)?;
        let run = verify(
            verus,
            policy,
            files,
            &name,
            &args.output.join(format!("{id}.json")),
            true,
        )?;
        require(
            fs::read_to_string(&file)? == mutated
                && run["code_revision"] == run["code_revision_after"],
            "Changed proof inputs.",
        )?;
        println!("Detected {id}");
    }
    verify(verus, policy, files, SOURCE, receipt, false)
}

fn tests(files: &[&str], receipt: &Path, compiler: &OsStr) -> io::Result<Value> {
    let argv = [
        "cargo",
        "test",
        "--locked",
        "--offline",
        "-p",
        "gdd",
        "--features",
        "verus",
        "--test",
        "rust_decisions",
        "--test",
        "rust_records",
        "--test",
        "rust_planning",
        "--test",
        "rust_pdd",
        "--",
        "--format",
        "pretty",
        "--color",
        "never",
    ];
    let run = host::execute_check(
        Path::new("."),
        files,
        receipt,
        host::CheckCommand {
            argv: &argv,
            env: &[
                (OsStr::new("RUSTC"), compiler),
                (OsStr::new("RUSTC_WRAPPER"), OsStr::new("")),
                (OsStr::new("RUSTC_WORKSPACE_WRAPPER"), OsStr::new("")),
            ],
        },
        Duration::from_secs(900),
    )?;
    let log = run["stdout"].as_str().unwrap_or("");
    require(
        run["result"] == "PASS" && log.matches("test result: ok.").count() == TESTS.len(),
        "Native checks did not complete successfully. Inspect the test receipt.",
    )?;
    for name in ROUTES.iter().map(|x| x.1).chain([
        "the_self_model_cannot_attest_itself",
        "reviewed_sources_match_even_without_verus",
        "independent_authority_and_writer_tables",
        "current_evidence_needs_every_fact",
        "verdicts_match_the_independent_table",
        "verus::rejects_changed_plan_weakened_contract_or_missing_entry_before_running_any_tool",
    ]) {
        let expected = format!("test {name} ... ok");
        require(
            log.lines().any(|line| line == expected),
            &format!("Missing test result for {name}."),
        )?;
    }
    Ok(run)
}

fn assess(model: &Path, context: Option<&Value>) -> io::Result<pdd::Plan> {
    let scope = ACTIONS.map(String::from);
    let b = bundle::load_for_readiness(model, &scope);
    let host = context.map(input::Value::from);
    pdd::plan(&b, &scope, host.as_ref())
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    let root = Path::new(".");
    let trusted = parse(&fs::read(&args.policy)?)?;
    let policy: Policy = serde_json::from_value(trusted.clone())?;
    let names = inputs()?;
    let files: Vec<_> = names.iter().map(String::as_str).collect();
    let snapshot = host::snapshot_code(root, &files)?;
    let reviewed = host::snapshot_code(
        root,
        &[&[SOURCE, "verification/main.rs"][..], TESTS].concat(),
    )?;
    require(
        reviewed.files == policy.reviewed_files,
        "Decision code, checks or local host differ from the reviewed policy.",
    )?;
    let out = &args.output;
    fs::create_dir(out)?;
    fs::create_dir(out.join("wiki"))?;
    for file in [
        "gdd.json",
        "records.json",
        "wiki/decisions.md",
        "gdd-graph.md",
    ] {
        fs::copy(Path::new("verification").join(file), out.join(file))?;
    }
    save(&out.join("policy.json"), &trusted)?;
    let model = out.join("gdd.json");
    let before = assess(&model, None)?;
    save(&out.join("before.json"), &before)?;
    require(
        before.spec_revision.as_ref() == Some(&policy.spec_revision)
            && before.model == CheckResult::Pass
            && before.readiness == CheckResult::Pass
            && before.gaps.is_empty()
            && before.evidence_gate == CheckResult::Unknown
            && before.obligations.len() == 2
            && policy.check_revisions.len() == 2
            && before.obligations.iter().all(|o| {
                o.plan_id
                    .as_ref()
                    .and_then(|id| policy.check_revisions.get(id))
                    .is_some_and(|digest| Some(digest) == o.check_revision.as_ref())
            }),
        "Expected the reviewed self-model and both outstanding check plans.",
    )?;
    let compiler = std::env::var_os("RUSTC")
        .filter(|compiler| !compiler.is_empty())
        .unwrap_or_else(|| OsString::from("rustc"));
    let rustc = Command::new(&compiler).arg("--version").output()?;
    require(rustc.status.success(), "Missing Rust compiler.")?;
    let rustc = String::from_utf8_lossy(&rustc.stdout).trim().to_string();
    let environment = BTreeMap::from([
        ("verus".to_owned(), policy.verus.clone()),
        ("contract".to_owned(), canonical_digest(&trusted)),
        ("rustc".to_owned(), rustc.clone()),
        ("tests".to_owned(), reviewed.revision.clone()),
    ]);
    let mut context = json!({"implementation":"implementation.gdd","code_revision":snapshot.revision,
        "environment":environment,"supported_methods":[],"negative_controls":[],
        "verified_bindings":[],"trusted_evidence":[],"evidence_selection":{}});
    for id in ["kernel", "routes"] {
        let receipt = out.join(format!("{id}.receipt.json"));
        let (run, checker, resource, controls): (Value, Value, &str, Vec<String>) =
            if id == "kernel" {
                (
                    proof(&args, &policy, &files, &receipt)?,
                    json!({"name":"verus","version":policy.verus}),
                    SOURCE,
                    CONTROLS.iter().map(|x| x.0.to_owned()).collect(),
                )
            } else {
                (
                    tests(&files, &receipt, &compiler)?,
                    json!({"name":"cargo-test","version":rustc}),
                    TESTS[0],
                    ROUTES.iter().map(|x| x.0.to_owned()).collect(),
                )
            };
        require(
            run["code_revision"] == snapshot.revision
                && run["code_revision_after"] == snapshot.revision
                && parse(&fs::read(&receipt)?)? == run,
            "Changed inputs or receipt.",
        )?;
        let check = format!("check.{id}");
        let mut fragment = host::verification_records(
            &model,
            &check,
            &receipt,
            &host::Attestation {
                root,
                implementation: "implementation.gdd",
                binding_id: &format!("binding.{id}"),
                evidence_id: &format!("evidence.{id}"),
                test_resource: resource,
                checker: &checker,
                environment: &environment,
                verified_negative_controls: &controls,
            },
        )?;
        // The two immutable receipts travel beside this run's ledger.
        fragment["records"][format!("evidence.{id}")]["evidence_uri"] =
            json!(format!("{id}.receipt.json"));
        host::append_records(&out.join("records.json"), &fragment)?;
        let host = &fragment["host"];
        for field in [
            "supported_methods",
            "negative_controls",
            "verified_bindings",
            "trusted_evidence",
        ] {
            context[field]
                .as_array_mut()
                .unwrap()
                .extend_from_slice(host[field].as_array().unwrap());
        }
        context["evidence_selection"][&check] = host["evidence_selection"][&check].clone();
        println!("Passed {check}");
    }
    require(
        inputs()? == names && host::snapshot_code(root, &files)? == snapshot,
        "Inputs changed during verification.",
    )?;
    let after = assess(&model, Some(&context))?;
    require(
        after.spec_revision == before.spec_revision
            && after.evidence_gate == CheckResult::Pass
            && after.exit_code(true) == 0
            && after.obligations.len() == 2
            && after
                .obligations
                .iter()
                .all(|o| o.assessment.result == CheckResult::Pass),
        "The combined evidence gate did not pass.",
    )?;
    let mut stale = context.clone();
    stale["code_revision"] = json!("changed");
    require(
        assess(&model, Some(&stale))?.evidence_gate == CheckResult::Unknown,
        "A changed source revision must invalidate the result.",
    )?;
    save(&out.join("after.json"), &after)?;
    save(&out.join("host-context.json"), &context)?;
    println!("Strict evidence gate PASS for {}", snapshot.revision);
    Ok(())
}
