//! Execute reviewed controls on one frozen checkout. No attestation is shipped with the plans.
#![cfg(unix)]
#[path = "fixtures/architecture_build.rs"]
mod build;
use gdd::{bundle, host, input, pdd, report::CheckResult};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Discovery {
    independent_reviewer: String,
    review_session: String,
    skill_revision: String,
    candidate_revision: String,
    cli_digest: String,
    prompt: String,
    response: String,
    assessment: String,
    passed: bool,
}

fn snapshot<'a>(files: impl Iterator<Item = &'a String>) -> String {
    let names = files.map(String::as_str).collect::<Vec<_>>();
    host::snapshot_code(Path::new("."), &names)
        .unwrap()
        .revision
}

fn version(program: &str) -> String {
    let output = std::process::Command::new(program)
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn merge(ctx: &mut Value, next: &Value) {
    for field in [
        "implementation",
        "code_revision",
        "environment",
        "supported_methods",
    ] {
        assert_eq!(ctx[field], next[field]);
    }
    for field in ["verified_bindings", "trusted_evidence", "negative_controls"] {
        for entry in next[field].as_array().unwrap() {
            let values = ctx[field].as_array_mut().unwrap();
            if !values.contains(entry) {
                values.push(entry.clone());
            }
        }
    }
    for (id, value) in next["evidence_selection"].as_object().unwrap() {
        assert!(ctx["evidence_selection"].get(id).is_none());
        ctx["evidence_selection"][id] = value.clone();
    }
}

include!("fixtures/architecture_suites.rs");

// Independently reviewed target, plan, test and counterexample assignments.
const REVIEWED_SUITES: &str = "479554f3939f699b7352bc9b235ca3dc066848cecf48979bbd1813b9fa8918e7";
const MANIFEST: &str = include_str!("fixtures/architecture_suites.rs");

fn reviewed_manifest(source: &str) -> bool {
    gdd::sha256(source.as_bytes()) == REVIEWED_SUITES
}

#[test]
fn passing_subsets_duplicates_and_reassignments_are_not_reviewed() {
    let line = MANIFEST
        .lines()
        .find(|line| line.contains("protected_mode_is_checked_in_the_index_and_commit"))
        .unwrap();
    assert!(reviewed_manifest(MANIFEST));
    for replacement in [
        String::new(),
        line.repeat(2),
        line.replace("rust_guard_acceptance", "rust_guard"),
    ] {
        assert!(!reviewed_manifest(&MANIFEST.replace(line, &replacement)));
    }
    let moved = MANIFEST.replace(line, "").replace(
        "id: \"accept\",\n        tests: &[",
        &format!("id: \"accept\",\n        tests: &[{line}"),
    );
    assert_eq!(moved.matches(line).count(), 1);
    assert!(!reviewed_manifest(&moved));
}

type Environment = BTreeMap<String, String>;
// Pin the execution and restoration logic as well as the case manifest.
const MUTATION_HARNESS: &str = "662dca906fa042fc0cc0d2777ff424f0e29c1e8f56d683f043894c44ad5b37f3";
const PLANS: &str = "da576b3a939dde702e3e8b40dc0884003e7f38e7450ef76456f03f2a435d23fd";

#[test]
fn the_host_names_every_reviewed_plan_and_counterexample() {
    assert!(
        reviewed_manifest(MANIFEST),
        "Unreviewed architecture test assignments"
    );
    let mut names = BTreeSet::new();
    for &(path, name) in SUITES.iter().flat_map(|suite| suite.tests) {
        assert!(names.insert(name), "Repeated test {name}");
        let source = fs::read_to_string(path).unwrap();
        let signature = format!("fn {}(", name.rsplit("::").next().unwrap());
        assert_eq!(
            source
                .lines()
                .filter(|line| line.trim_start().starts_with(&signature))
                .count(),
            1,
            "{path} must define {name} exactly once"
        );
    }
    let bytes = include_bytes!("../verification/architecture/records.json");
    // A changed claim, method or environment requires independent review.
    assert_eq!(gdd::sha256(bytes), PLANS);
    assert_eq!(
        gdd::sha256(include_bytes!("rust_architecture_mutations.rs")),
        MUTATION_HARNESS
    );
    let doc: Value = serde_json::from_slice(bytes).unwrap();
    let mut checks = doc["records"].as_object().unwrap().clone();
    for suite in SUITES {
        let plan = checks.remove(&format!("check.{}", suite.id)).unwrap();
        assert_eq!(plan["negative_controls"], json!(suite.controls));
        assert!(!suite.tests.is_empty());
    }
    assert!(checks.is_empty());
    // Each real fault must have its own passing outcome in its owning plan.
    for (id, control, test) in [
        (
            "guard",
            "wrong-branch-identity",
            "wrong_branch_identity_is_rejected_and_restored",
        ),
        (
            "align",
            "reject-valid-import",
            "rejected_valid_import_is_detected_and_restored",
        ),
        (
            "discover",
            "wrong-advertised-profile",
            "wrong_advertised_profile_is_rejected_and_restored",
        ),
    ] {
        let suite = SUITES.iter().find(|suite| suite.id == id).unwrap();
        assert!(
            suite.controls.contains(&control) && suite.tests.iter().any(|&(_, name)| name == test)
        );
    }
}

fn matches_review(review: &Discovery, skill: &str, candidate: &str, cli: &str) -> bool {
    review.skill_revision == skill
        && review.candidate_revision == candidate
        && review.cli_digest == cli
}

#[test]
fn unchanged_skill_cannot_transfer_a_review_between_builds() {
    let review: Discovery = serde_json::from_value(json!({
        "skill_revision":"skill", "candidate_revision":"source", "cli_digest":"binary",
        "independent_reviewer":"fixture", "review_session":"session", "prompt":"question",
        "response":"answer", "assessment":"review", "passed":true
    }))
    .unwrap();
    assert!(matches_review(&review, "skill", "source", "binary"));
    assert!(!matches_review(&review, "skill", "other", "binary"));
    assert!(!matches_review(&review, "skill", "source", "other"));
    assert!(!matches_review(&review, "other", "source", "binary"));
}

fn cli_digest() -> String {
    format!(
        "sha256:{}",
        gdd::sha256(&fs::read(env!("CARGO_BIN_EXE_gdd")).unwrap())
    )
}

fn review_environment(review: &Path, out: &Path, files: &[String], candidate: &str) -> Environment {
    let skill = snapshot(files.iter().filter(|name| {
        name.as_str() == "skills/gdd/SKILL.md" || name.starts_with("skills/gdd/references/")
    }));

    let bytes = host::retained_file(review).unwrap();
    let discovery: Discovery = serde_json::from_slice(&bytes).unwrap();
    let cli = cli_digest();
    assert!(
        matches_review(&discovery, &skill, candidate, &cli),
        "Discovery review belongs to another distribution"
    );
    assert!(discovery.passed);
    for value in [
        &discovery.independent_reviewer,
        &discovery.review_session,
        &discovery.prompt,
        &discovery.response,
        &discovery.assessment,
    ] {
        assert!(!value.trim().is_empty());
    }
    fs::write(out.join("review.json"), &bytes).unwrap();
    BTreeMap::from([
        ("rustc".to_owned(), version("rustc")),
        ("tests".to_owned(), version("cargo")),
        (
            "independent_reviewer".to_owned(),
            discovery.independent_reviewer,
        ),
        ("review_session".to_owned(), discovery.review_session),
        ("skill_revision".to_owned(), skill),
        ("candidate_revision".to_owned(), candidate.to_owned()),
        ("cli_digest".to_owned(), cli),
        ("review_digest".to_owned(), gdd::sha256(&bytes)),
    ])
}

// Before any attestation, publish the complete workspace using the same
// reviewed inputs as the checker. A publication can be complete even
// though implementation evidence has not yet been issued.
fn require_publication(out: &Path, base: &host::CodeSnapshot, pin: &host::CodeSnapshot) {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    let manifest = Path::new("verification/workspace.json");
    let registry: Value = serde_json::from_slice(&fs::read(manifest).unwrap()).unwrap();
    let context = json!({"implementation":"implementation.gdd","code_revision":pin.revision});
    fs::write(root.join("context.json"), context.to_string()).unwrap();
    let publish = |name: &str, omit: Option<&str>| {
        let files = pin
            .files
            .keys()
            .filter(|p| Some(p.as_str()) != omit)
            .collect::<Vec<_>>();
        let selection = json!({"files":files,"context":"context.json"});
        let trust: BTreeMap<_, _> = registry["graphs"]
            .as_object()
            .unwrap()
            .keys()
            .map(|member| (member, &selection))
            .collect();
        let path = root.join("trust.json");
        fs::write(&path, serde_json::to_vec(&trust).unwrap()).unwrap();
        gdd::workspace::build(manifest, &root.join(name), Some(&path))
            .unwrap()
            .index
    };

    let full = publish("full", None);
    assert!(full.gaps.is_empty(), "{:?}", full.gaps);
    let changes = changed_inputs(base, pin);
    for (member, paths) in &changes {
        let dir = Path::new("verification").join(member);
        let report = gdd::gaps::check_implementation(
            &dir.join("gdd.json"),
            &dir.join("coverage.json"),
            root.join("full").to_str().unwrap(),
            paths,
        )
        .unwrap();
        assert_eq!(report.open_count(), 0, "{member}: {:?}", report.findings);
    }
    let omitted = "src/guard/git.rs";
    let narrow = publish("partial", Some(omitted));
    assert!(
        narrow
            .gaps
            .iter()
            .any(|gap| gap.contains(omitted) && gap.contains("outside the checked code snapshot")),
        "{:?}",
        narrow.gaps
    );
    let report = json!({"code_revision":pin.revision,"base_code_revision":base.revision,
        "reviewed_changes":changes,"members":full.graphs.keys().collect::<Vec<_>>(),
        "manifest_revision":full.manifest_revision,"gaps":full.gaps,"removed_input":omitted,"counterexample":narrow.gaps});
    fs::write(
        out.join("publication.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
}

// Route the actual diff independently of both expectation maps. An unlisted
// Rust input in src/ or tests/ must surface even when it has no binding.
fn changed_inputs(
    base: &host::CodeSnapshot,
    pin: &host::CodeSnapshot,
) -> BTreeMap<&'static str, Vec<String>> {
    let mut changes = BTreeMap::from([("architecture", Vec::new()), ("execution", Vec::new())]);
    let paths = base
        .files
        .keys()
        .chain(pin.files.keys())
        .collect::<BTreeSet<_>>();
    for path in paths {
        let build_input = matches!(
            path.as_str(),
            "Cargo.toml"
                | "Cargo.lock"
                | "skills/gdd/scripts/catalog.template"
                | "skills/gdd/scripts/src/sync.rs"
                | "skills/gdd/scripts/Cargo.lock"
                | "skills/gdd/scripts/Cargo.toml"
                | "skills/gdd/agents/openai.yaml"
                | "schemas/validator-inputs.schema.json"
                | "verification/architecture/inventory.json"
        );
        if !build_input
            && !(path.ends_with(".rs")
                && (path.starts_with("src/")
                    || path.starts_with("tests/")
                    || path.starts_with("verification/")))
        {
            continue;
        }
        if base.files.get(path) == pin.files.get(path)
            && base.execute_bits.get(path) == pin.execute_bits.get(path)
        {
            continue;
        }
        let focus = path.starts_with("src/focus/")
            || path.starts_with("tests/rust_focus")
            || path == "src/cli/focus.rs";
        if focus {
            changes.get_mut("execution").unwrap().push(path.clone());
        }
        if !focus
            || path == "src/focus/local_host.rs"
            || SUITES
                .iter()
                .flat_map(|s| s.tests)
                .any(|(file, _)| path == file)
        {
            changes.get_mut("architecture").unwrap().push(path.clone());
        }
    }
    changes
}

#[test]
fn coverage_diff_includes_new_deleted_and_mode_only_inputs() {
    let mut old = host::snapshot_code(Path::new("."), &[]).unwrap();
    old.files.insert("src/gone.rs".into(), "old".into());
    old.files
        .insert("tests/rust_focus_local_host.rs".into(), "same".into());
    let mut new = old.clone();
    new.files.remove("src/gone.rs");
    new.files.insert("src/new.rs".into(), "new".into());
    new.execute_bits
        .insert("tests/rust_focus_local_host.rs".into(), 0o100);
    let changed = changed_inputs(&old, &new);
    assert_eq!(
        changed["architecture"],
        [
            "src/gone.rs",
            "src/new.rs",
            "tests/rust_focus_local_host.rs"
        ]
    );
    assert_eq!(changed["execution"], ["tests/rust_focus_local_host.rs"]);
}

fn targets() -> BTreeMap<&'static str, BTreeSet<&'static str>> {
    let mut groups = BTreeMap::new();
    for &(path, name) in SUITES.iter().flat_map(|suite| suite.tests) {
        groups
            .entry(path)
            .or_insert_with(BTreeSet::new)
            .insert(name);
    }
    groups
}

// Parse only the output of one independently selected Cargo target.
fn target_outcomes(log: &str, expected: &BTreeSet<&str>) -> bool {
    let mut seen = BTreeSet::new();
    for line in log.lines().filter(|line| line.starts_with("test ")) {
        if line.starts_with("test result:") {
            continue;
        }
        let Some(name) = line[5..].strip_suffix(" ... ok") else {
            return false;
        };
        if !seen.insert(name) {
            return false;
        }
    }
    !seen.is_empty() && seen == *expected
}

#[test]
#[ignore = "child process for strict_architecture_receipts"]
fn run_reviewed_targets() {
    let artifacts: build::Artifacts =
        serde_json::from_slice(&fs::read(std::env::var_os("GDD_TEST_ARTIFACTS").unwrap()).unwrap())
            .unwrap();
    let cli = &artifacts["src/main.rs"];
    assert_eq!(cli_digest(), format!("sha256:{}", cli.sha256));
    for (path, names) in targets() {
        let source = if path.starts_with("tests/") {
            path
        } else {
            "src/lib.rs"
        };
        let artifact = &artifacts[source];
        artifact.check();
        cli.check();
        let output = std::process::Command::new(&artifact.executable)
            .args([
                "--exact",
                "--include-ignored",
                "--test-threads=1",
                "--format=pretty",
            ])
            .args(&names)
            .output()
            .unwrap();
        artifact.check();
        cli.check();
        println!("\nartifact\t{path}\t{}", artifact.sha256);
        let log = String::from_utf8(output.stdout).unwrap();
        assert!(
            output.status.success() && target_outcomes(&log, &names),
            "Wrong outcomes for {path}: {log} {}",
            String::from_utf8_lossy(&output.stderr)
        );
        println!("\n{path}\n{log}");
        for name in names {
            println!("verified\t{path}\t{name}");
        }
    }
}

fn run_controls(
    receipt_path: &Path,
    files: &[String],
    artifacts: &build::Artifacts,
    build_dir: &Path,
) -> Value {
    let binary = &artifacts["tests/rust_architecture_host.rs"];
    let executable = &binary.executable;
    let list = build_dir.join("artifacts.json");
    let bytes = serde_json::to_vec(artifacts).unwrap();
    fs::write(&list, &bytes).unwrap();
    binary.check();
    let receipt = host::execute_check(
        Path::new("."),
        &files.iter().map(String::as_str).collect::<Vec<_>>(),
        receipt_path,
        host::CheckCommand {
            argv: &[
                executable.to_str().unwrap(),
                "--exact",
                "run_reviewed_targets",
                "--ignored",
                "--nocapture",
            ],
            env: &[("GDD_TEST_ARTIFACTS".as_ref(), list.as_os_str())],
        },
        Duration::from_secs(600),
    )
    .unwrap();
    assert_eq!(
        receipt["result"], "PASS",
        "{} {}",
        receipt["stdout"], receipt["stderr"]
    );
    binary.check();
    assert_eq!(fs::read(list).unwrap(), bytes);
    for (path, _) in targets() {
        let key = if path.starts_with("tests/") {
            path
        } else {
            "src/lib.rs"
        };
        let line = format!("artifact\t{path}\t{}", artifacts[key].sha256);
        assert_eq!(
            receipt["stdout"]
                .as_str()
                .unwrap()
                .lines()
                .filter(|l| *l == line)
                .count(),
            1
        );
    }
    receipt
}

fn complete_log(log: &str) -> bool {
    let mut expected = SUITES
        .iter()
        .flat_map(|suite| suite.tests)
        .map(|(path, test)| format!("verified\t{path}\t{test}"))
        .collect::<BTreeSet<_>>();
    log.lines()
        .filter(|line| line.starts_with("verified\t"))
        .all(|line| expected.remove(line))
        && expected.is_empty()
}

#[test]
fn a_green_aggregate_cannot_replace_a_missing_mutation_result() {
    let all = SUITES
        .iter()
        .flat_map(|suite| suite.tests)
        .map(|(path, name)| format!("verified\t{path}\t{name}\n"))
        .collect::<String>();
    let case = "protected_mode_is_checked_in_the_index_and_commit";
    let guard = format!("verified\ttests/rust_guard_acceptance.rs\t{case}\n");
    assert!(complete_log(&all));
    assert!(!complete_log(&all.replace(&guard, "")));
    assert!(!complete_log(&all.replace(
        &guard,
        &guard.replace("rust_guard_acceptance", "rust_workspace_review")
    )));
    assert!(!complete_log(&(all + &guard)));
    let expected = BTreeSet::from([case]);
    let pass = format!("test {case} ... ok\n");
    assert!(target_outcomes(&pass, &expected));
    for bad in [
        String::new(),
        pass.repeat(2),
        pass.replace("ok", "ignored"),
        pass.replace(case, "other"),
    ] {
        assert!(!target_outcomes(&bad, &expected));
    }
}

fn attest(out: &Path, receipt: &Value, environment: &Environment) -> Value {
    let root = Path::new(".");
    let file = out.join("gdd.json");
    let ledger = out.join("records.json");
    let receipt_path = out.join("run.json");
    // Validate every named result before writing the first evidence record.
    assert!(
        complete_log(receipt["stdout"].as_str().unwrap()),
        "Missing or duplicate control outcome"
    );
    let checker = json!({"name":"cargo","version":environment["tests"]});
    let mut combined = None;
    for &Suite { id, controls, .. } in SUITES {
        let mut fragment = host::verification_records(
            &file,
            &format!("check.{id}"),
            &receipt_path,
            &host::Attestation {
                root,
                implementation: "implementation.gdd",
                binding_id: &format!("binding.{id}"),
                evidence_id: &format!("evidence.{id}"),
                test_resource: "tests",
                checker: &checker,
                environment,
                verified_negative_controls: &controls
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>(),
            },
        )
        .unwrap();
        fragment["records"][format!("evidence.{id}")]["evidence_uri"] = json!("run.json");
        host::append_records(&ledger, &fragment).unwrap();
        if let Some(ctx) = combined.as_mut() {
            merge(ctx, &fragment["host"])
        } else {
            combined = Some(fragment["host"].clone())
        }
    }

    combined.unwrap()
}

fn verify_gate(file: &Path, ctx: &Value) -> pdd::Plan {
    let scope = SUITES
        .iter()
        .map(|s| format!("action.{}", s.id))
        .collect::<Vec<_>>();
    let model = bundle::load_for_readiness(file, &scope);
    let assess =
        |context: &Value| pdd::plan(&model, &scope, Some(&input::Value::from(context))).unwrap();
    let report = assess(ctx);
    assert_eq!(report.exit_code(true), 0, "{}", report.text());
    assert_eq!(report.obligations.len(), 9);
    for key in [
        "review_session",
        "skill_revision",
        "independent_reviewer",
        "candidate_revision",
        "cli_digest",
        "review_digest",
    ] {
        let mut changed = ctx.clone();
        changed["environment"].as_object_mut().unwrap().remove(key);
        let reopened = assess(&changed);
        assert_eq!(reopened.exit_code(true), 2);
        let pending = reopened
            .obligations
            .iter()
            .filter(|o| o.assessment.result == CheckResult::Unknown)
            .map(|o| o.plan_id.as_deref().unwrap())
            .collect::<BTreeSet<_>>();
        assert_eq!(pending, BTreeSet::from(["check.discover"]));
    }
    let independent = tempfile::tempdir().unwrap();
    for field in ["verification_chain", "verification_receipt"] {
        let mut tampered = ctx.clone();
        let other = independent.path().join(field);
        fs::write(&other, b"{}").unwrap();
        tampered[field] = json!(other);
        let reopened = assess(&tampered);
        assert_eq!(reopened.exit_code(true), 2);
        assert!(
            reopened
                .obligations
                .iter()
                .all(|o| o.assessment.result == CheckResult::Unknown)
        );
    }
    let copy = independent.path().join("review.json");
    let mut replay = ctx.clone();
    replay["verification_review"] = json!(copy);
    assert_eq!(assess(&replay).exit_code(true), 2);
    fs::copy(ctx["verification_review"].as_str().unwrap(), &copy).unwrap();
    assert_eq!(assess(&replay).exit_code(true), 0);
    fs::write(&copy, b"changed").unwrap();
    assert_eq!(assess(&replay).exit_code(true), 2);
    let mut changed_skill = ctx.clone();
    changed_skill["environment"]["skill_revision"] = json!("changed");
    let reopened = assess(&changed_skill);
    assert_eq!(reopened.exit_code(true), 2);
    assert!(
        reopened
            .obligations
            .iter()
            .any(|o| o.plan_id.as_deref() == Some("check.discover")
                && o.assessment.result == CheckResult::Unknown)
    );
    let mut narrow = ctx.clone();
    narrow
        .as_object_mut()
        .unwrap()
        .remove("verification_inventory");
    let incomplete = assess(&narrow);
    assert_eq!(incomplete.exit_code(true), 2);
    assert!(
        incomplete
            .obligations
            .iter()
            .all(|o| o.assessment.result == CheckResult::Unknown)
    );
    let mut stale = ctx.clone();
    stale["code_revision"] = json!("changed");
    let reopened = assess(&stale);
    assert!(
        reopened
            .obligations
            .iter()
            .all(|o| o.assessment.result == CheckResult::Unknown)
    );
    assert_eq!(reopened.exit_code(true), 2);

    report
}

#[test]
#[ignore = "requires an independently reviewed discovery session and reruns the architecture checks"]
fn strict_architecture_receipts() {
    the_host_names_every_reviewed_plan_and_counterexample();
    passing_subsets_duplicates_and_reassignments_are_not_reviewed();
    unchanged_skill_cannot_transfer_a_review_between_builds();
    coverage_diff_includes_new_deleted_and_mode_only_inputs();
    a_green_aggregate_cannot_replace_a_missing_mutation_result();
    let out = PathBuf::from(std::env::var_os("GDD_ARCHITECTURE_OUTPUT").expect("fresh directory"));
    let review = PathBuf::from(std::env::var_os("GDD_ARCHITECTURE_REVIEW").expect("reviewed JSON"));
    let dest = std::path::absolute(out).unwrap();
    assert!(!dest.try_exists().unwrap(), "Select a new output directory");
    host::retained_file(&review).expect("Invalid review input");
    let stage = tempfile::tempdir_in(dest.parent().unwrap()).unwrap();
    let out = stage.path().canonicalize().unwrap();
    let assets = Path::new("verification/architecture");
    for name in ["gdd.json", "claims.md", "records.json"] {
        fs::copy(assets.join(name), out.join(name)).unwrap();
    }
    let file = out.join("gdd.json");

    let receipt_path = out.join("run.json");

    let inventory: host::VerificationInventory = serde_json::from_slice(include_bytes!(
        "../verification/architecture/inventory.json"
    ))
    .unwrap();
    let root = fs::canonicalize(".").unwrap();
    let pin = inventory.snapshot(&root).unwrap();
    assert_eq!(
        pin.files["tests/rust_architecture_mutations.rs"],
        MUTATION_HARNESS
    );
    assert_eq!(
        pin.files["tests/fixtures/architecture_suites.rs"],
        REVIEWED_SUITES
    );
    let files = pin.files.keys().cloned().collect::<Vec<_>>();
    let mut environment = review_environment(&review, &out, &files, &pin.revision);
    environment.insert("gdd_inventory".into(), inventory.identity());
    let baseline = PathBuf::from(
        std::env::var_os("GDD_ARCHITECTURE_BASE").expect("reviewed baseline checkout"),
    );
    assert_ne!(baseline.canonicalize().unwrap(), root);
    let base = inventory.snapshot(&baseline).unwrap();
    require_publication(&out, &base, &pin);
    let mut tests = targets()
        .keys()
        .copied()
        .filter(|p| p.starts_with("tests/"))
        .collect::<Vec<_>>();
    tests.push("tests/rust_architecture_host.rs");
    let (build_dir, artifacts) = build::compile(&root, &tests);
    assert_eq!(
        environment["cli_digest"],
        format!("sha256:{}", artifacts["src/main.rs"].sha256),
        "Rebuilt CLI differs from the reviewed CLI"
    );
    assert_eq!(inventory.snapshot(&root).unwrap(), pin);
    let receipt = run_controls(&receipt_path, &files, &artifacts, build_dir.path());
    assert_eq!(receipt["code_revision"], pin.revision);
    assert_eq!(inventory.snapshot(&root).unwrap(), pin);
    assert_eq!(cli_digest(), environment["cli_digest"]);
    let retained = out.join("review.json");
    assert_eq!(
        gdd::sha256(&host::retained_file(&retained).unwrap()),
        environment["review_digest"]
    );
    let receipt_digest = gdd::sha256(&host::retained_file(&receipt_path).unwrap());
    assert!(complete_log(receipt["stdout"].as_str().unwrap()));
    let chain = chain(&artifacts, &pin, &receipt_digest);
    let chain_path = out.join("chain.json");
    fs::write(&chain_path, serde_json::to_vec_pretty(&chain).unwrap()).unwrap();
    environment.insert(
        "chain_digest".into(),
        gdd::sha256(&host::retained_file(&chain_path).unwrap()),
    );
    environment.insert("receipt_digest".into(), receipt_digest);
    let mut ctx = attest(&out, &receipt, &environment);
    ctx["verification_review"] = json!(retained);
    ctx["verification_chain"] = json!(chain_path);
    ctx["verification_receipt"] = json!(receipt_path);
    ctx["verification_inventory"] = json!({"root":root,"policy":inventory});
    let report = verify_gate(&file, &ctx);
    fs::write(
        out.join("pdd.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
    for (field, file) in [
        ("verification_review", "review.json"),
        ("verification_chain", "chain.json"),
        ("verification_receipt", "run.json"),
    ] {
        ctx[field] = json!(dest.join(file));
    }
    fs::write(
        out.join("host.json"),
        serde_json::to_vec_pretty(&ctx).unwrap(),
    )
    .unwrap();
    assert_eq!(inventory.snapshot(&root).unwrap(), pin);
    assert!(!dest.try_exists().unwrap());
    fs::rename(&out, &dest).unwrap();
    println!(
        "{} plans PASS, stale UNKNOWN on {}",
        SUITES.len(),
        ctx["code_revision"]
    );
}

fn chain(artifacts: &build::Artifacts, pin: &host::CodeSnapshot, receipt_digest: &str) -> Value {
    let plans: Value =
        serde_json::from_slice(include_bytes!("../verification/architecture/records.json"))
            .unwrap();
    let mut verified = BTreeMap::new();
    for suite in SUITES {
        let id = format!("check.{}", suite.id);
        let plan = &plans["records"][&id];
        let cases = suite
            .tests
            .iter()
            .map(|&(source, name)| {
                let target = if source.starts_with("tests/") {
                    source
                } else {
                    "src/lib.rs"
                };
                json!({"source":source,"source_sha256":pin.files[source],"name":name,
                "artifact":target,"binary_sha256":artifacts[target].sha256,"result":"PASS"})
            })
            .collect::<Vec<_>>();
        verified.insert(
            id,
            json!({"scope":plan["scope"],"spec_revision":plan["spec_revision"],
            "check_revision":gdd::canonical_digest(plan),"controls":suite.controls,
            "evidence":format!("evidence.{}",suite.id),"tests":cases}),
        );
    }
    json!({"format":"gdd-architecture-chain/0.1","code_revision":pin.revision,
        "receipt_sha256":receipt_digest,"suite_sha256":REVIEWED_SUITES,
        "cargo":version("cargo"),"rustc":version("rustc"),
        "artifacts":artifacts,"plans":verified})
}

#[test]
fn oversized_review_stops_before_publishing_or_building() {
    let dir = tempfile::tempdir().unwrap();
    let review = dir.path().canonicalize().unwrap().join("oversized.json");
    let file = fs::File::create(&review).unwrap();
    file.set_len(8 * 1024 * 1024 + 1).unwrap();
    let output = dir.path().join("unpublished");
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .env("GDD_ARCHITECTURE_OUTPUT", &output)
        .env("GDD_ARCHITECTURE_REVIEW", &review)
        .args([
            "--exact",
            "strict_architecture_receipts",
            "--ignored",
            "--nocapture",
        ])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Retained evidence exceeds 8 MiB"));
    assert!(!output.exists());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}
