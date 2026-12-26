//! Compile the three real cross-check regressions outside the source checkout.
#![cfg(unix)]
use gdd::host::VerificationInventory;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
struct Fault {
    file: &'static str,
    diagnostic: &'static [&'static str],
    original: &'static str,
    replacement: &'static str,
    suite: &'static str,
    test: &'static str,
}

const PROFILE: Fault = Fault {
    diagnostic: &[
        "rust-package-declarations/9.9",
        "rust-package-declarations/0.1",
    ],
    file: "src/cli/check_code.rs",
    original: r#""profile": RUST_PROFILE,"#,
    replacement: r#""profile": "rust-package-declarations/9.9","#,
    suite: "code_check",
    test: "advertised_rust_observer_checks_reviewed_declarations_without_running_cargo",
};
const BRANCH: Fault = Fault {
    diagnostic: &[
        r#"["status", "--format", "json"]"#,
        "left: Some(0)",
        "right: Some(2)",
    ],
    file: "src/guard/git.rs",
    original: r#"line(&["rev-parse", "--abbrev-ref", "HEAD"])"#,
    replacement: r#"line(&["rev-parse", "--short", "HEAD"])"#,
    suite: "rust_guard",
    test: "changing_branch_or_resolved_task_base_requires_a_new_ownership_check",
};
const IMPORT: Fault = Fault {
    diagnostic: &["source_id must be a GDD identifier."],
    file: "src/graphify.rs",
    original: "if !crate::valid_id(options.source_id) {",
    replacement: "if crate::valid_id(options.source_id) {",
    suite: "rust_alignment",
    test: "reviewed_matches_follow_a_move_without_promoting_shared_or_private_code",
};
const FAULTS: &[Fault] = &[PROFILE, BRANCH, IMPORT];

// Reviewed separately from the schedule. Bind the injection site, edit,
// regression and diagnostic even if two defects trigger the same panic.
const REVIEWED_CASES: &str = "803f5a8f7c371d2f348dc102ec44b1724efff4df5f49924faf3978a3486e4325";

fn identity(cases: &[Fault]) -> String {
    gdd::sha256(&serde_json::to_vec(cases).unwrap())
}

fn complete(cases: &[Fault]) -> bool {
    identity(cases) == REVIEWED_CASES
}

#[test]
fn a_different_fault_with_the_same_diagnostic_is_rejected() {
    assert_eq!(identity(FAULTS), REVIEWED_CASES);
    let status = Fault {
        file: "src/guard/progress.rs",
        original: "Ok((progress, crate::decision::exit_code(result)))",
        replacement: "Ok((progress, 0))",
        ..BRANCH
    };
    assert!(!complete(&[PROFILE, status, IMPORT]));
    let mut changed = IMPORT;
    changed.replacement = "if true {";
    assert!(!complete(&[PROFILE, BRANCH, changed]));
}

#[test]
fn missing_or_repeated_mutations_cannot_be_attested() {
    assert!(complete(FAULTS));
    for (i, case) in FAULTS.iter().enumerate() {
        let mut missing = FAULTS.to_vec();
        missing.remove(i);
        assert!(!complete(&missing));
        missing.push(missing[0]);
        assert!(!complete(&missing));
        let mut unrelated = FAULTS.to_vec();
        unrelated[i].test = "another_regression";
        assert!(!complete(&unrelated));
        assert!(!detected(case, "FAILED: unrelated assertion"));
    }
}

fn detected(case: &Fault, log: &str) -> bool {
    log.contains(&format!("thread '{}'", case.test))
        && !case.diagnostic.is_empty()
        && case.diagnostic.iter().all(|text| log.contains(text))
}

#[test]
fn the_three_cross_check_faults_have_unique_injection_sites() {
    assert!(complete(FAULTS));
    for case in FAULTS {
        let source = fs::read_to_string(case.file).unwrap();
        assert_eq!(source.matches(case.original).count(), 1, "{}", case.file);
        assert_ne!(case.original, case.replacement);
    }
}

fn probe(dir: &Path, cases: &[Fault], pass: bool) {
    let mut cargo = Command::new(env!("CARGO"));
    cargo
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .args(["test", "--offline", "--locked", "-p", "gdd"]);
    for case in cases {
        cargo.args(["--test", case.suite]);
    }
    cargo.args(["--", "--exact", "--test-threads=1", "--format=pretty"]);
    for case in cases {
        cargo.arg(case.test);
    }
    let out = cargo.output().unwrap();
    let log = String::from_utf8_lossy(&out.stdout);
    let diagnostics = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(if pass { 0 } else { 101 }),
        "{log}\n{diagnostics}"
    );
    for case in cases {
        if !pass {
            assert!(
                detected(case, &log),
                "Unexpected failure for {}: {log}",
                case.file
            );
        }
        let outcome = if pass { "ok" } else { "FAILED" };
        let expected = format!("test {} ... {outcome}", case.test);
        // A compiler failure, skipped test or harness failure is not detection.
        assert_eq!(
            log.lines().filter(|line| *line == expected).count(),
            1,
            "{expected}\n{log}\n{diagnostics}"
        );
    }
}

// One isolated build tree per test process. Publish an outcome only after
// the named assertion fails for the expected reason and passes again.
fn run_mutations() -> Vec<Fault> {
    the_three_cross_check_faults_have_unique_injection_sites();
    let mut verified = Vec::new();
    let inventory: VerificationInventory = serde_json::from_slice(include_bytes!(
        "../verification/architecture/inventory.json"
    ))
    .unwrap();
    let root = Path::new(".");
    let original = inventory.snapshot(root).unwrap();
    let dir = tempfile::tempdir().unwrap();
    for file in original.files.keys() {
        let path = dir.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(file, path).unwrap();
    }
    assert_eq!(inventory.snapshot(dir.path()).unwrap(), original);
    for case in FAULTS {
        let selected = std::slice::from_ref(case);
        probe(dir.path(), selected, true);
        let path = dir.path().join(case.file);
        let source = fs::read_to_string(&path).unwrap();
        fs::write(&path, source.replace(case.original, case.replacement)).unwrap();
        probe(dir.path(), selected, false);
        fs::write(path, source).unwrap();
        assert_eq!(inventory.snapshot(dir.path()).unwrap(), original);
        probe(dir.path(), selected, true);
        assert_eq!(inventory.snapshot(dir.path()).unwrap(), original);
        verified.push(*case);
    }
    verified
}

fn require_outcome(case: Fault) {
    static RESULTS: std::sync::LazyLock<Vec<Fault>> = std::sync::LazyLock::new(run_mutations);
    assert!(complete(&RESULTS));
    assert!(RESULTS.contains(&case));
}

#[test]
#[ignore = "the strict host builds isolated mutations"]
fn wrong_advertised_profile_is_rejected_and_restored() {
    require_outcome(PROFILE);
}

#[test]
#[ignore = "the strict host builds isolated mutations"]
fn wrong_branch_identity_is_rejected_and_restored() {
    require_outcome(BRANCH);
}

#[test]
#[ignore = "the strict host builds isolated mutations"]
fn rejected_valid_import_is_detected_and_restored() {
    require_outcome(IMPORT);
}
