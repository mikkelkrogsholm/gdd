//! A reviewed package ban, its host capture and an independent behavior check.
//! The Git candidates are real. The host supplies literal Cargo format 1 data.
#![cfg(unix)]

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const GDD: &str = env!("CARGO_BIN_EXE_gdd");
const IMPLEMENTATION: &str = "implementation.gdd";
const PACKAGE: &str = "packages.rule.headless";
const CODE_FILES: &[&str] = &["Cargo.toml", "Cargo.lock", "actual"];
const MEMBERS: [(&str, &str); 5] = [
    ("core", ""),
    ("viewer", "crates/viewer"),
    ("conformance", "crates/conformance"),
    ("tutorial", "docs/tutorial/rust"),
    ("concert", "examples/concert-app"),
];

struct Repo {
    host: tempfile::TempDir,
    root: PathBuf,
    capture: PathBuf,
}

impl Repo {
    fn new() -> Self {
        let host = tempfile::tempdir().unwrap();
        let root = host.path().join("candidate");
        let capture = host.path().join("capture.json");
        fs::create_dir(&root).unwrap();
        let repo = Self {
            host,
            root,
            capture,
        };
        repo.git(&["init", "-q", "-b", "main"]);
        repo.git(&["config", "user.name", "Guard reviewer"]);
        repo.git(&["config", "user.email", "guard@example.invalid"]);
        for file in ["gdd.json", "records.json", "boundary.json"] {
            fs::copy(
                Path::new("verification/architecture/layers").join(file),
                repo.root.join(file),
            )
            .unwrap();
        }
        for file in ["expected", "actual"] {
            fs::write(repo.root.join(file), "ok").unwrap();
        }
        fs::write(&repo.capture, repo.workspace(false)).unwrap();
        repo.git(&["add", "."]);
        repo.git(&["commit", "-qm", "Independent core and viewer"]);
        repo.install(&repo.policy());
        repo
    }

    fn run(&self, program: &str, args: &[&str], code: i32) -> Output {
        let mut command = Command::new(program);
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("GIT_") {
                command.env_remove(key);
            }
        }
        let output = command
            .current_dir(&self.root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("PATH", "/usr/bin:/bin")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code), "{args:?} {output:?}");
        output
    }

    fn git(&self, args: &[&str]) {
        self.run("git", args, 0);
    }

    fn guard(&self, args: &[&str], code: i32) -> Value {
        let args = [&["guard"][..], args, &["--format", "json"]].concat();
        serde_json::from_slice(&self.run(GDD, &args, code).stdout).unwrap()
    }

    fn policy(&self) -> Value {
        json!({
            "format":"gdd-guard/0.2","model":"gdd.json","scope":["action.check"],
            "packages":{"root":".","implementation":IMPLEMENTATION,
                "rules":["rule.headless"],"capture":self.capture},
            "code_files":CODE_FILES,"protect":["expected"],
            "tests":[{"id":"test.behavior","argv":["git","diff","--no-index","expected","actual"],"cwd":"."}]
        })
    }

    fn install(&self, policy: &Value) {
        let file = self.host.path().join("policy.json");
        fs::write(&file, policy.to_string()).unwrap();
        self.run(
            GDD,
            &[
                "guard",
                "install",
                "--policy",
                file.to_str().unwrap(),
                "--replace-policy",
            ],
            0,
        );
    }

    // Both workspaces contain conformance → viewer. Only the second
    // declares core → conformance, completing the forbidden two-hop path.
    fn workspace(&self, forbidden: bool) -> Vec<u8> {
        let root = self.root.canonicalize().unwrap();
        let mut packages = vec![];
        let mut lock = String::from("version = 4\n");
        for (name, dir) in MEMBERS {
            let package = root.join(dir);
            fs::create_dir_all(package.join("src")).unwrap();
            fs::write(package.join("src/lib.rs"), "").unwrap();
            let mut manifest =
                format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n");
            if dir.is_empty() {
                manifest.push_str("[workspace]\nmembers=['crates/viewer','crates/conformance','docs/tutorial/rust','examples/concert-app']\n");
            }
            lock.push_str(&format!("[[package]]\nname='{name}'\nversion='0.1.0'\n"));
            let edge = match name {
                "core" if forbidden => {
                    Some(("conformance", "crates/conformance", "crates/conformance"))
                }
                "conformance" => Some(("viewer", "../viewer", "crates/viewer")),
                _ => None,
            };
            let mut dependencies = vec![];
            if let Some((target, relative, directory)) = edge {
                manifest.push_str(&format!("[dependencies]\n{target}={{path='{relative}'}}\n"));
                lock.push_str(&format!("dependencies=['{target}']\n"));
                dependencies.push(json!({"name":target,"path":root.join(directory),
                    "kind":null,"source":null,"optional":false,"target":null,"rename":null}));
            }
            let path = package.join("Cargo.toml");
            fs::write(&path, manifest).unwrap();
            packages.push(json!({"id":name,"name":name,"source":null,
                "manifest_path":path,"dependencies":dependencies}));
        }
        fs::write(root.join("Cargo.lock"), lock).unwrap();
        let metadata = json!({"version":1,"resolve":null,"workspace_root":root,
            "workspace_members":MEMBERS.map(|(name, _)|name),"packages":packages});
        gdd::rust_packages::prepare(&root, "cargo 1.94.0", metadata.to_string().as_bytes()).unwrap()
    }

    fn commit_records(&self, ledger: &Value) {
        fs::write(self.root.join("records.json"), ledger.to_string()).unwrap();
        self.git(&["commit", "-qm", "Update the ledger", "--", "records.json"]);
    }

    fn stale_status(&self) {
        let status = self.guard(&["status"], 2);
        assert_eq!(status["current"], false);
        assert_eq!(status["result"], "UNKNOWN");
        assert!(status["check"].is_null());
    }
}

fn expect(report: &Value, id: &str, result: &str) {
    let findings: Vec<_> = report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["id"] == id)
        .collect();
    assert_eq!(findings.len(), 1, "{id} in {report}");
    let check = findings[0];
    assert_eq!(check["result"], result, "{check}");
    assert_eq!(check["blocking"], true);
    assert!(!check["detail"].as_str().unwrap().trim().is_empty());
}

#[test]
fn start_exposes_the_rule_and_status_tracks_external_bytes_without_issuing_evidence() {
    let repo = Repo::new();
    let start = repo.guard(&["start"], 0);
    assert_eq!(start["packages"], repo.policy()["packages"]);
    assert!(start["graphify"].is_null());
    repo.stale_status();
    let mut capture = fs::read(&repo.capture).unwrap();
    let report = repo.guard(&["check"], 0);
    assert_eq!(report["result"], "PASS");
    assert_eq!(report["implementation"], IMPLEMENTATION);
    assert_eq!(
        report["capture_revision"],
        format!("sha256:{:x}", Sha256::digest(&capture))
    );
    expect(&report, PACKAGE, "PASS");
    expect(&report, "test.behavior", "PASS");
    assert_eq!(repo.guard(&["status"], 0)["check"], report);

    let pdd = repo.run(
        GDD,
        &[
            "pdd",
            "gdd.json",
            "--scope",
            "action.check",
            "--require-evidence",
        ],
        2,
    );
    let plan: Value = serde_json::from_slice(&pdd.stdout).unwrap();
    assert_eq!(plan["obligations"][0]["plan_id"], "check.headless");
    assert_eq!(plan["evidence_gate"], "UNKNOWN");

    // Even a semantically equivalent replacement invalidates the old report.
    capture.push(b'\n');
    fs::write(&repo.capture, &capture).unwrap();
    repo.stale_status();
    let fresh = repo.guard(&["check"], 0);
    assert_eq!(fresh["candidate"], report["candidate"]);
    assert_eq!(fresh["policy_revision"], report["policy_revision"]);
    assert_eq!(
        fresh["capture_revision"],
        format!("sha256:{:x}", Sha256::digest(&capture))
    );
    assert_eq!(repo.guard(&["status"], 0)["check"], fresh);
    fs::remove_file(&repo.capture).unwrap();
    repo.stale_status();
    let missing = repo.guard(&["check"], 2);
    assert_eq!(missing["result"], "UNKNOWN");
    expect(&missing, PACKAGE, "UNKNOWN");
    expect(&missing, "test.behavior", "PASS");
}

#[test]
fn checked_index_needs_both_a_current_clean_boundary_and_passing_behavior() {
    let repo = Repo::new();
    let baseline = fs::read(&repo.capture).unwrap();
    let forbidden = repo.workspace(true);
    repo.git(&["add", "Cargo.toml", "Cargo.lock"]);
    repo.git(&[
        "restore",
        "--source=HEAD",
        "--worktree",
        "Cargo.toml",
        "Cargo.lock",
    ]);
    // The host still has the base capture and the working tree is clean of
    // violations. Neither can establish the contents of the selected index.
    let stale = repo.guard(&["check", "--staged"], 2);
    expect(&stale, PACKAGE, "UNKNOWN");
    expect(&stale, "test.behavior", "PASS");
    fs::write(&repo.capture, forbidden).unwrap();
    let bad = repo.guard(&["check", "--staged"], 1);
    assert_eq!(bad["candidate"], stale["candidate"]);
    assert_eq!(bad["result"], "FAIL");
    expect(&bad, PACKAGE, "FAIL");
    expect(&bad, "test.behavior", "PASS");
    let path = bad["packages"]["checks"][0]["path"].as_array().unwrap();
    assert_eq!(path.len(), 2);
    for (hop, (from, to, source)) in path.iter().zip([
        ("core", "conformance", "Cargo.toml"),
        ("conformance", "viewer", "crates/conformance/Cargo.toml"),
    ]) {
        assert_eq!(hop["from"], from);
        assert_eq!(hop["to"], to);
        assert_eq!(hop["relation"], "declares_package");
        assert_eq!(hop["evidence"]["resource"], source);
    }
    // An ambiguous tutorial binding must not erase the fully bound witness.
    let mut ledger: Value =
        serde_json::from_slice(&fs::read(repo.root.join("records.json")).unwrap()).unwrap();
    ledger["records"]["binding.other"] = ledger["records"]["binding.tutorial"].clone();
    ledger["records"]["binding.other"]["targets"] = json!(["component.core"]);
    fs::write(repo.root.join("records.json"), ledger.to_string()).unwrap();
    repo.git(&["add", "records.json"]);
    let mixed = repo.guard(&["check", "--staged"], 1);
    expect(&mixed, "guard.bindings", "UNKNOWN");
    expect(&mixed, PACKAGE, "FAIL");
    expect(&mixed, "test.behavior", "PASS");

    repo.git(&[
        "restore",
        "--staged",
        "--worktree",
        "Cargo.toml",
        "Cargo.lock",
        "records.json",
    ]);
    fs::write(&repo.capture, baseline).unwrap();
    fs::write(repo.root.join("actual"), "wrong").unwrap();
    repo.git(&["add", "actual"]);
    repo.git(&["restore", "--source=HEAD", "--worktree", "actual"]);
    let broken = repo.guard(&["check", "--staged"], 1);
    expect(&broken, PACKAGE, "PASS");
    expect(&broken, "test.behavior", "FAIL");
    fs::remove_file(&repo.capture).unwrap();
    let mixed = repo.guard(&["check", "--staged"], 1);
    assert_eq!(mixed["result"], "FAIL");
    expect(&mixed, PACKAGE, "UNKNOWN");
    expect(&mixed, "test.behavior", "FAIL");
}

#[test]
fn reviewed_bindings_distinguish_new_evidence_ambiguity_and_a_valid_rebind() {
    let repo = Repo::new();
    let initial = repo.guard(&["check"], 0);
    assert!(
        initial["binding_revision"]
            .as_str()
            .unwrap()
            .starts_with("sha256:")
    );
    let mut ledger: Value =
        serde_json::from_slice(&fs::read(repo.root.join("records.json")).unwrap()).unwrap();
    let plan = &ledger["records"]["check.headless"];
    ledger["records"]["evidence.pending"] = json!({
        "kind":"evidence","check":"check.headless","check_revision":gdd::canonical_digest(plan),
        "implementation":IMPLEMENTATION,"spec_revision":plan["spec_revision"],"code_revision":null,
        "scope":plan["scope"],"checker":{"name":"rust-tests","version":"fixture"},
        "result":"UNKNOWN","executed":false,"reason":"Host tests pending.",
        "environment":{},"evidence_uri":"fixtures/pending"
    });
    repo.commit_records(&ledger);
    let appended = repo.guard(&["check"], 0);
    assert_ne!(appended["candidate"], initial["candidate"]);
    assert_eq!(appended["binding_revision"], initial["binding_revision"]);
    expect(&appended, PACKAGE, "PASS");

    let mut conflict = ledger.clone();
    conflict["records"]["binding.other"] = ledger["records"]["binding.viewer"].clone();
    conflict["records"]["binding.other"]["targets"] = json!(["component.core"]);
    repo.commit_records(&conflict);
    let ambiguous = repo.guard(&["check"], 2);
    expect(&ambiguous, PACKAGE, "UNKNOWN");
    assert!(
        ambiguous["packages"]["checks"][0]["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "CODE_BINDING_AMBIGUOUS")
    );

    // Both bindings are valid. The new one leaves the ban satisfied,
    // so only an independent mapping pin can prevent silent replacement.
    ledger["records"]["binding.tutorial"]["targets"] = json!(["component.viewer"]);
    repo.commit_records(&ledger);
    let changed = repo.guard(&["check"], 1);
    for field in [
        "spec_revision",
        "evidence_revision",
        "capture_revision",
        "policy_revision",
    ] {
        assert_eq!(changed[field], initial[field], "{field}");
    }
    expect(&changed, "guard.bindings", "FAIL");
    repo.install(&repo.policy());
    repo.stale_status();
    let reviewed = repo.guard(&["check"], 0);
    assert_eq!(reviewed["candidate"], changed["candidate"]);
    assert_ne!(reviewed["binding_revision"], initial["binding_revision"]);
    expect(&reviewed, PACKAGE, "PASS");

    // The tutorial now keeps the viewer component bound. Moving the viewer
    // manifest to clients would hide a real violation at the same code revision.
    fs::write(&repo.capture, repo.workspace(true)).unwrap();
    repo.git(&["add", "Cargo.toml", "Cargo.lock"]);
    let violation = repo.guard(&["check", "--staged"], 1);
    expect(&violation, PACKAGE, "FAIL");
    ledger["records"]["binding.viewer"]["targets"] = json!(["component.clients"]);
    fs::write(repo.root.join("records.json"), ledger.to_string()).unwrap();
    repo.git(&["add", "records.json"]);
    let disguised = repo.guard(&["check", "--staged"], 1);
    assert_eq!(
        disguised["evidence_revision"],
        violation["evidence_revision"]
    );
    assert_eq!(disguised["spec_revision"], violation["spec_revision"]);
    assert_eq!(disguised["capture_revision"], violation["capture_revision"]);
    expect(&disguised, PACKAGE, "PASS");
    expect(&disguised, "guard.bindings", "FAIL");
}

#[test]
fn a_capture_changed_during_a_check_cannot_publish_success() {
    let repo = Repo::new();
    let replacement = repo.host.path().join("replacement.json");
    let mut bytes = fs::read(&repo.capture).unwrap();
    bytes.push(b'\n');
    fs::write(&replacement, bytes).unwrap();
    let mut policy = repo.policy();
    policy["tests"].as_array_mut().unwrap().push(json!({
        "id":"test.replace","argv":["cp",replacement,repo.capture],"cwd":"."
    }));
    repo.install(&policy);
    let drift = repo.guard(&["check"], 2);
    expect(&drift, PACKAGE, "PASS");
    expect(&drift, "test.replace", "PASS");
    expect(&drift, "guard.drift", "UNKNOWN");
    assert_eq!(repo.guard(&["status"], 2)["result"], "UNKNOWN");
}

#[test]
fn guarded_acceptance_rechecks_the_host_implementation_and_capture() {
    use gdd::input::Value as Input;
    use gdd::{workflow, workflow_run};

    let repo = Repo::new();
    let candidate = repo.guard(&["check"], 0);
    let model = repo.root.join("gdd.json");
    let run = repo.root.join("run");
    let code = gdd::host::snapshot_code(&repo.root, CODE_FILES)
        .unwrap()
        .revision;
    assert_eq!(candidate["evidence_revision"], code);
    let request = json!({
        "format":"gdd-work-request/0.1","id":"work.layers","objective":"Keep the core independent.",
        "implementation":IMPLEMENTATION,"base_code_revision":code,
        "packages":[{"id":"package.check","scope":["action.check"],"read_resources":["boundary.json"],
            "write_resources":["actual"],"workspace":"worker","deliverables":["Keep the viewer optional."],
            "integration_plan":"Run check.headless."}],
        "serialized":[],"integration":{"owner":"actor.lead","checks":["check.headless"]}
    });
    let draft = workflow::prepare_workflow(&model, &Input::from(&request), None).unwrap();
    let head = workflow_run::create_run(&model, &Input::from(&draft.artifact), &run, None)
        .unwrap()
        .revision;
    let event = json!({"type":"accept","expected_revision":head,"idempotency_key":"accept.once"});
    fs::write(repo.root.join("event.json"), event.to_string()).unwrap();

    // Failures must come from Guard before the ordinary workflow gates.
    // The integrated approval and evidence controls live in rust_guard_acceptance.
    let attempt = |implementation: &str, exit| {
        let host = json!({"implementation":implementation,"code_revision":code});
        fs::write(repo.root.join("host.json"), host.to_string()).unwrap();
        let output = repo.run(
            GDD,
            &[
                "workflow",
                "event",
                "gdd.json",
                "--run",
                "run",
                "--event",
                "event.json",
                "--host-context",
                "host.json",
                "--require-guard",
            ],
            exit,
        );
        assert_eq!(workflow_run::load_journal(&run).unwrap().revision(), head);
        serde_json::from_slice::<Value>(&output.stderr).unwrap()
    };
    let wrong = attempt("implementation.other", 1);
    expect(&wrong, PACKAGE, "PASS");
    expect(&wrong, "guard.implementation", "FAIL");
    expect(&wrong, "guard.evidence", "PASS");
    assert_eq!(wrong["evidence_revision"], code);
    fs::remove_file(&repo.capture).unwrap();
    let missing = attempt(IMPLEMENTATION, 2);
    expect(&missing, PACKAGE, "UNKNOWN");
    expect(&missing, "test.behavior", "PASS");
    let mixed = attempt("implementation.other", 1);
    assert_eq!(mixed["result"], "FAIL");
    expect(&mixed, PACKAGE, "UNKNOWN");
    expect(&mixed, "guard.implementation", "FAIL");
}

#[path = "blood/fixture.rs"]
mod blood;

#[test]
fn guard_requires_current_blood_evidence() {
    let repo = Repo::new();
    let d = &repo.root;
    let capture = repo.host.path().join("approved.json");
    let mut policy = repo.policy();
    policy["code_files"] = json!([
        "Cargo.toml",
        "Cargo.lock",
        "actual",
        "pricing/main.blood",
        "pricing/package.blood",
        "pricing/price.blood"
    ]);
    policy["tests"].as_array_mut().unwrap().push(json!({"id":"test.blood","argv":[GDD,"check-code","model.json","--implementation","implementation.app","--scope","rule.headless","--root","pricing","--profile","blood/0.1","--capture",capture],"cwd":"."}));
    let c = blood::sample(d, json!({"kind":"test","name":blood::NAME}), blood::named());
    fs::write(&capture, c.to_string()).unwrap();
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "Pricing"]);
    repo.install(&policy);
    repo.guard(&["check"], 0);
    blood::price(d, 41);
    repo.git(&["add", "."]);
    repo.guard(&["check", "--staged"], 1);
    blood::price(d, 42);
    repo.git(&["add", "."]);
    repo.guard(&["check"], 0);
    let c = blood::sample(d, blood::ban(), blood::calls());
    blood::read(d, &c, 1);
    fs::write(capture, c.to_string()).unwrap();
    repo.git(&["add", "."]);
    repo.guard(&["check", "--staged"], 1);
}
