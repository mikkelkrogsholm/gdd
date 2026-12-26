//! Exercise Git's actual index and hooks. Only the external extractor is
//! substituted so the default tests also work on offline hosts.
#![cfg(unix)]
use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TAX: &str = "edge.calls.action.quote.action.tax";
const DISCOUNT: &str = "edge.calls.action.quote.action.discount";

fn graph() -> Value {
    let nodes:Vec<_> = ["quote","tax","discount"].iter().map(|name|
        json!({"id":name,"label":format!("{name}()"),"file_type":"code","source_file":format!("{name}.rs")})
    ).collect();
    json!({"graph":{"schema_version":1},"directed":true,"multigraph":false,"nodes":nodes,
        "links":[{"source":"quote","target":"tax","relation":"calls","confidence":"EXTRACTED"},
                 {"source":"quote","target":"discount","relation":"calls","confidence":"EXTRACTED"}]})
}

fn policy() -> Value {
    json!({"format":"gdd-guard/0.1","model":"model.gdd.json","scope":["action.quote"],
        "graphify":{"root":"src","mapping":"map.json","required":[TAX],
            "advisory":[DISCOUNT],"forbidden":[{"from":"action.discount","relation":"calls","to":"action.tax"}]},
        "tests":[{"id":"test.behavior","argv":["git","diff","--no-index","expected","actual"],"cwd":"."}],
        "protect":["expected"],
        "tasks":{"quote-tax":{"objective":"Change tax calculation","scope":["action.tax"],
            "base":"main","write_resources":["actual"]}}})
}

struct Repo {
    tmp: tempfile::TempDir,
    root: PathBuf,
}

impl Repo {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("repo with spaces");
        fs::create_dir_all(root.join("src")).unwrap();
        let repo = Self { tmp, root };
        let fake = repo.tmp.path().join("graphify");
        fs::write(&fake, "#!/bin/sh\nset -eu\ntest \"$*\" = 'update .'\nmkdir graphify-out\ncp input.json graphify-out/graph.json\n").unwrap();
        fs::set_permissions(fake, fs::Permissions::from_mode(0o755)).unwrap();
        repo.git(&["init", "-q", "-b", "main"]);
        repo.git(&["config", "user.name", "Guard test"]);
        repo.git(&["config", "user.email", "guard@example.invalid"]);
        repo.write(
            "model.gdd.json",
            include_bytes!("../examples/agent-native/model.gdd.json"),
        );
        repo.write(
            "model.records.json",
            include_bytes!("../examples/agent-native/model.records.json"),
        );
        repo.write(
            "REQUIREMENTS.md",
            include_bytes!("../examples/agent-native/REQUIREMENTS.md"),
        );
        repo.write(
            "map.json",
            include_bytes!("../examples/guard/alignment.json"),
        );
        repo.write("policy.json", policy().to_string());
        repo.write("src/input.json", graph().to_string());
        repo.write("actual", "1");
        repo.write("expected", "1");
        repo.git(&["add", "."]);
        repo.git(&["commit", "-qm", "base"]);
        repo
    }
    fn write(&self, file: &str, bytes: impl AsRef<[u8]>) {
        fs::write(self.root.join(file), bytes).unwrap();
    }
    fn command(&self, program: &str) -> Command {
        let mut cmd = Command::new(program);
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("GIT_") {
                cmd.env_remove(key);
            }
        }
        let bin = Path::new(env!("CARGO_BIN_EXE_gdd")).parent().unwrap();
        cmd.current_dir(&self.root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env(
                "PATH",
                std::env::join_paths([
                    self.tmp.path(),
                    bin,
                    Path::new("/usr/bin"),
                    Path::new("/bin"),
                ])
                .unwrap(),
            );
        cmd
    }
    fn git(&self, args: &[&str]) -> String {
        let out = self.command("git").args(args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap().trim().into()
    }
    fn guard(&self, args: &[&str], code: i32) -> Output {
        let out = self
            .command(env!("CARGO_BIN_EXE_gdd"))
            .arg("guard")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{args:?} {out:?}");
        out
    }
    fn json(&self, args: &[&str], code: i32) -> Value {
        serde_json::from_slice(
            &self
                .guard(&[args, &["--format", "json"]].concat(), code)
                .stdout,
        )
        .unwrap()
    }
    fn install(&self) {
        self.guard(&["install", "--policy", "policy.json"], 0);
    }
    fn staged(&self, graph: &Value, code: i32) -> Value {
        self.write("src/input.json", graph.to_string());
        self.git(&["add", "src/input.json"]);
        self.json(&["check", "--staged"], code)
    }
    fn stale_status(&self, previous: &Value) -> Value {
        let status = self.json(&["status"], 2);
        assert_eq!(status["candidate"], previous["candidate"]);
        assert_eq!(status["current"], false);
        assert_eq!(status["result"], "UNKNOWN");
        assert!(status["check"].is_null());
        status
    }
}

fn finding<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == id)
        .unwrap()
}

#[test]
fn branch_packet_carries_the_pinned_profile_and_rejects_a_downgrade() {
    let repo = Repo::new();
    let mut config = policy();
    config["model"] = json!("gdd.json");
    config["scope"] = json!(["action.pdd"]);
    config["tasks"] = json!({});
    config["graphify"] = json!({"root":"src","mapping":"map.json","required":["edge.owner.pdd"]});
    repo.write("policy.json", config.to_string());
    repo.write("map.json",json!({
        "format":"gdd-code-alignment/0.1","project":"project.gdd.cli","source_id":"source.graphify",
        "bindings":[{"id":"code.cli","targets":["action.pdd","component.cli"],
            "selectors":[{"symbol":{"file":"main.rs","label":"show()"}}]}],
        "relations":{"owned_by":"owned_by"}
    }).to_string());
    for file in ["gdd.json", "claims.md", "records.json"] {
        repo.write(
            file,
            fs::read(Path::new("verification/cli").join(file)).unwrap(),
        );
    }
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "Apply the CLI verification contract"]);
    repo.install();
    let packet = repo.json(&["start"], 0);
    assert_eq!(
        packet["verification_profile"]["overrides"]["action.pdd"],
        "defensive"
    );
    let mut model: Value =
        serde_json::from_slice(include_bytes!("../verification/cli/gdd.json")).unwrap();
    model["project"]["verification_profile"]["overrides"] = json!({});
    repo.write("gdd.json", model.to_string());
    repo.git(&["commit", "-qam", "Change the reviewed profile"]);
    let result = repo.json(&["start"], 1);
    assert_eq!(finding(&result, "guard.model")["result"], "FAIL");
}

#[test]
fn structural_failures_are_independent_of_behavior_and_unknown_blocks() {
    let repo = Repo::new();
    repo.install();
    let mut observation = graph();
    observation["links"].as_array_mut().unwrap().remove(0);
    let report = repo.staged(&observation, 1);
    assert_eq!(
        finding(&report, &format!("required.{TAX}"))["result"],
        "FAIL"
    );
    assert_eq!(finding(&report, "test.behavior")["result"], "PASS");
    let mut observation = graph();
    observation["links"][1]["source"] = "discount".into();
    observation["links"][1]["target"] = "tax".into();
    let report = repo.staged(&observation, 1);
    assert_eq!(
        finding(&report, "forbidden.action.discount.calls.action.tax")["result"],
        "FAIL"
    );
    observation["links"].as_array_mut().unwrap().pop();
    let report = repo.staged(&observation, 0);
    let advisory = finding(&report, &format!("advisory.{DISCOUNT}"));
    assert_eq!(report["result"], "PASS");
    assert_eq!(advisory["blocking"], false);
    assert_eq!(advisory["result"], "FAIL");
    assert!(
        advisory["detail"]
            .as_str()
            .unwrap()
            .contains("action.discount")
    );
    observation["links"][0]["confidence"] = "INFERRED".into();
    let report = repo.staged(&observation, 2);
    assert_eq!(
        finding(&report, &format!("required.{TAX}"))["result"],
        "UNKNOWN"
    );
    observation["nodes"][1]["label"] = "unmapped".into();
    let report = repo.staged(&observation, 2);
    assert_eq!(
        finding(&report, "forbidden.action.discount.calls.action.tax")["result"],
        "UNKNOWN"
    );
    observation["graph"]["schema_version"] = 999.into();
    assert_eq!(
        finding(&repo.staged(&observation, 2), "guard.graphify")["result"],
        "UNKNOWN"
    );
    assert!(!repo.root.join("src/graphify-out").exists());
}

#[test]
fn a_forbidden_call_fails_even_when_a_required_mapping_is_ambiguous() {
    let repo = Repo::new();
    repo.install();
    let mut observation = graph();
    let mut duplicate = observation["nodes"][0].clone();
    duplicate["id"] = "other-quote".into();
    observation["nodes"].as_array_mut().unwrap().push(duplicate);
    let ambiguous = repo.staged(&observation, 2);
    let required = finding(&ambiguous, &format!("required.{TAX}"));
    assert_eq!(required["result"], "UNKNOWN");
    assert!(required["detail"].as_str().unwrap().contains("ambiguous"));

    observation["links"].as_array_mut().unwrap().push(json!({
        "source":"discount","target":"tax","relation":"calls","confidence":"EXTRACTED"
    }));
    let report = repo.staged(&observation, 1);
    assert_eq!(report["result"], "FAIL");
    assert_eq!(finding(&report, "test.behavior")["result"], "PASS");
    assert_eq!(
        finding(&report, &format!("required.{TAX}"))["result"],
        "UNKNOWN"
    );
    assert_eq!(
        finding(&report, "forbidden.action.discount.calls.action.tax")["result"],
        "FAIL"
    );
}

#[test]
fn inferred_confidence_and_unexpected_dependencies_have_independent_switches() {
    let mut observation = graph();
    observation["links"][0]["confidence"] = "INFERRED".into();
    observation["links"].as_array_mut().unwrap().push(json!({
        "source":"tax","target":"quote","relation":"calls","confidence":"INFERRED"
    }));
    for (allow, deny, code) in [
        (false, false, 2),
        (false, true, 2),
        (true, false, 0),
        (true, true, 1),
    ] {
        let repo = Repo::new();
        let mut config = policy();
        config["graphify"]["allow_inferred"] = allow.into();
        config["graphify"]["deny_unexpected"] = deny.into();
        repo.write("policy.json", config.to_string());
        repo.install();
        let report = repo.staged(&observation, code);
        let required = finding(&report, &format!("required.{TAX}"));
        assert_eq!(required["result"], if allow { "PASS" } else { "UNKNOWN" });
        assert!(required["detail"].as_str().unwrap().contains("INFERRED"));
        if deny {
            let unexpected = finding(&report, "guard.unexpected");
            assert_eq!(unexpected["result"], if allow { "FAIL" } else { "UNKNOWN" });
            assert_eq!(unexpected["blocking"], true);
            assert!(unexpected["detail"].as_str().unwrap().contains("INFERRED"));
        } else {
            assert!(
                report["checks"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|c| c["id"] != "guard.unexpected")
            );
        }
    }
}

#[test]
fn actual_hooks_block_bad_index_and_bad_push_even_when_workspace_is_fixed() {
    let repo = Repo::new();
    repo.guard(&["install", "--policy", "policy.json", "--git-hooks"], 0);
    repo.write("actual", "wrong");
    repo.git(&["add", "actual"]);
    repo.write("actual", "1");
    let out = repo
        .command("git")
        .args(["commit", "-qm", "bad staged code"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("FAIL test.behavior"),
        "{out:?}"
    );
    assert_eq!(repo.json(&["status"], 2)["current"], false);
    repo.git(&["commit", "--no-verify", "-qm", "deliberate bypass"]);
    let bad = repo.git(&["rev-parse", "HEAD"]);
    repo.git(&["add", "actual"]);
    repo.write("actual", "unstaged");
    repo.git(&["commit", "-qm", "repair"]);
    assert_eq!(
        fs::read_to_string(repo.root.join("actual")).unwrap(),
        "unstaged"
    );
    let remote = repo.tmp.path().join("remote.git");
    repo.git(&["init", "--bare", remote.to_str().unwrap()]);
    let out = repo
        .command("git")
        .args([
            "push",
            remote.to_str().unwrap(),
            &format!("{bad}:refs/heads/bad"),
        ])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("FAIL test.behavior")
            || String::from_utf8_lossy(&out.stderr).contains("FAIL test.behavior"),
        "{out:?}"
    );
    assert_eq!(
        repo.json(&["check", "--revision", &bad], 1)["candidate"]["commit"],
        bad
    );
    assert_eq!(repo.json(&["check"], 0)["result"], "PASS");
    assert_eq!(repo.json(&["status", "--record"], 0)["current"], true);
    assert!(repo.root.join(".git/gdd-guard-progress.json").is_file());
    repo.git(&[
        "commit",
        "--allow-empty",
        "--no-verify",
        "-qm",
        "new identity",
    ]);
    assert_eq!(repo.json(&["status"], 2)["current"], false);
}

#[test]
fn pins_policy_model_and_assertions_and_rejects_stale_reports() {
    let repo = Repo::new();
    repo.install();
    let checked = repo.json(&["check"], 0);
    let mut new = policy();
    new["tests"][0]["argv"] = json!(["missing-guard-test-command"]);
    repo.write("policy.json", new.to_string());
    repo.guard(&["install", "--policy", "policy.json"], 1);
    repo.git(&["add", "policy.json"]);
    repo.json(&["check", "--staged"], 0);
    for path in ["expected", "map.json", "model.gdd.json"] {
        repo.write(path, "changed");
        repo.git(&["add", path]);
        let report = repo.json(&["check", "--staged"], 1);
        assert!(
            report["checks"]
                .as_array()
                .unwrap()
                .iter()
                .all(|c| c["id"] != "test.behavior")
        );
        repo.git(&["restore", "--source=HEAD", "--staged", "--worktree", path]);
    }
    assert_eq!(repo.json(&["status"], 0)["current"], true);
    repo.guard(
        &["install", "--policy", "policy.json", "--replace-policy"],
        0,
    );
    let stale = repo.stale_status(&checked);
    assert_ne!(stale["policy_revision"], checked["policy_revision"]);
    assert_eq!(
        finding(&repo.json(&["check"], 2), "test.behavior")["result"],
        "UNKNOWN"
    );
}

#[test]
fn interrupting_a_recheck_during_extraction_invalidates_the_stored_pass() {
    let repo = Repo::new();
    repo.install();
    let checked = repo.json(&["check"], 0);
    let status = repo.json(&["status"], 0);
    let receipt = Path::new(status["receipt"].as_str().unwrap());
    let stored = || serde_json::from_slice::<Value>(&fs::read(receipt).unwrap()).unwrap();
    assert_eq!(stored(), checked);

    // Interrupt the invoking Guard process on entry to the extractor. Keep
    // the materialization under the fixture so a killed process leaves no files.
    let fake = repo.tmp.path().join("graphify");
    let extractor = fs::read(&fake).unwrap();
    fs::write(&fake, "#!/bin/sh\nkill -TERM \"$PPID\"\n").unwrap();
    let interrupted = repo
        .command(env!("CARGO_BIN_EXE_gdd"))
        .args(["guard", "check"])
        .env("TMPDIR", repo.tmp.path())
        .output()
        .unwrap();
    assert!(interrupted.status.signal().is_some(), "{interrupted:?}");
    assert_eq!(stored()["result"], "UNKNOWN");
    repo.stale_status(&checked);
    fs::write(fake, extractor).unwrap();
    repo.json(&["check"], 0);
    assert_eq!(repo.json(&["status"], 0)["current"], true);
}

#[test]
fn a_stored_pass_without_comparison_metadata_is_not_current() {
    let repo = Repo::new();
    repo.install();
    let checked = repo.json(&["check"], 0);
    let status = repo.json(&["status"], 0);
    let receipt = status["receipt"].as_str().unwrap();
    // Missing data in older reports cannot establish that no base was used.
    for key in ["branch", "task_base", "integration_target"] {
        let mut incomplete = checked.clone();
        incomplete.as_object_mut().unwrap().remove(key).unwrap();
        fs::write(receipt, incomplete.to_string()).unwrap();
        repo.stale_status(&checked);
    }
}

#[test]
fn changing_branch_or_resolved_task_base_requires_a_new_ownership_check() {
    let repo = Repo::new();
    repo.install();
    repo.git(&["switch", "-qc", "unrestricted"]);
    repo.write("outside", "not assigned to quote-tax");
    repo.git(&["add", "outside"]);
    repo.git(&["commit", "-qm", "outside write"]);
    let check = || repo.json(&["check"], 0);
    let denied = || {
        let report = repo.json(&["check"], 1);
        let ownership = finding(&report, "guard.ownership");
        assert_eq!(ownership["result"], "FAIL");
        assert!(ownership["detail"].as_str().unwrap().contains("outside"));
    };

    let unrestricted = check();
    assert_eq!(repo.json(&["status"], 0)["current"], true);
    repo.git(&["switch", "-qc", "quote-tax"]);
    assert_eq!(repo.stale_status(&unrestricted)["branch"], "quote-tax");
    denied();

    // Include the write in the base, then move only the base back one commit.
    repo.git(&["branch", "-f", "main", "HEAD"]);
    let allowed = check();
    assert_eq!(allowed["task_base"], repo.git(&["rev-parse", "main"]));
    assert_eq!(finding(&allowed, "guard.ownership")["result"], "PASS");
    assert_eq!(repo.json(&["status"], 0)["current"], true);
    repo.git(&["branch", "-f", "main", "HEAD^"]);
    repo.stale_status(&allowed);
    denied();
}

#[test]
fn moving_an_integration_target_invalidates_status_even_if_it_remains_an_ancestor() {
    let repo = Repo::new();
    repo.install();
    repo.git(&["branch", "integration"]);
    repo.git(&["commit", "--allow-empty", "-qm", "next commit"]);
    let check = || repo.json(&["check", "--base", "integration"], 0);
    let initial = check();
    assert_eq!(
        initial["integration_target"],
        json!({
            "reference":"integration", "commit":repo.git(&["rev-parse", "integration"])
        })
    );
    assert_eq!(repo.json(&["status"], 0)["current"], true);
    repo.git(&["branch", "-f", "integration", "HEAD"]);
    repo.stale_status(&initial);
    let refreshed = check();
    assert_eq!(
        refreshed["integration_target"]["commit"],
        initial["candidate"]["commit"]
    );
    assert_eq!(repo.json(&["status"], 0)["current"], true);
}

#[test]
fn refs_moving_during_a_passing_test_block_publication_of_a_pass() {
    for (branch, change) in [
        ("unrestricted", ["symbolic-ref", "HEAD", "refs/heads/peer"]),
        ("quote-tax", ["update-ref", "refs/heads/main", "HEAD"]),
        (
            "quote-tax",
            ["update-ref", "refs/heads/integration", "HEAD"],
        ),
    ] {
        let repo = Repo::new();
        repo.git(&["branch", "integration"]);
        repo.git(&["switch", "-qc", branch]);
        repo.git(&["commit", "--allow-empty", "-qm", "candidate"]);
        repo.git(&["branch", "peer"]);
        // Move exactly one ref in the host fixture while Guard checks its copy.
        let mut argv = vec!["git", "-C", repo.root.to_str().unwrap()];
        argv.extend(change);
        let mut config = policy();
        config["tests"].as_array_mut().unwrap().push(json!({
            "id":"test.move","cwd":".","argv":argv
        }));
        repo.write("policy.json", config.to_string());
        repo.install();
        let report = repo.json(&["check", "--base", "integration"], 2);
        assert_eq!(report["result"], "UNKNOWN");
        assert_eq!(finding(&report, "test.behavior")["result"], "PASS");
        assert_eq!(finding(&report, "test.move")["result"], "PASS");
        assert_eq!(finding(&report, "guard.drift")["result"], "UNKNOWN");
        repo.stale_status(&report);
    }
}

#[test]
fn worktrunk_template_is_opt_in_and_distributes_local_tasks_across_worktrees() {
    let mut repo = Repo::new();
    repo.install();
    assert!(!repo.root.join(".config").exists());
    for _ in 0..2 {
        repo.guard(&["install", "--policy", "policy.json", "--worktrunk"], 0);
    }
    assert_eq!(
        fs::read_to_string(repo.root.join(".config/wt.toml")).unwrap(),
        gdd::guard::WORKTRUNK
    );
    let worker = repo.tmp.path().join("worker");
    repo.git(&[
        "worktree",
        "add",
        "-qb",
        "quote-tax",
        worker.to_str().unwrap(),
    ]);
    repo.write("main-only", "next");
    repo.git(&["add", "main-only"]);
    repo.git(&["commit", "-qm", "advance main"]);
    repo.root = worker;
    let packet = repo.json(&["start"], 0);
    assert_eq!(packet["context"]["scope"], json!(["action.tax"]));
    assert!(packet["nodes"]["action.tax"].is_object());
    assert!(Path::new(packet["path"].as_str().unwrap()).is_file());
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert_eq!(
        finding(&repo.json(&["check", "--base", "main"], 1), "guard.base")["result"],
        "FAIL"
    );
    repo.write("outside", "no");
    repo.git(&["add", "outside"]);
    assert_eq!(
        finding(&repo.json(&["check", "--staged"], 1), "guard.ownership")["result"],
        "FAIL"
    );
}

#[test]
fn fails_closed_on_invalid_policy_and_preserves_existing_hooks() {
    let repo = Repo::new();
    fs::create_dir(repo.root.join(".config")).unwrap();
    repo.write(".config/wt.toml", "custom");
    repo.guard(
        &[
            "install",
            "--policy",
            "policy.json",
            "--worktrunk",
            "--git-hooks",
        ],
        1,
    );
    assert!(!repo.root.join(".git/hooks/pre-commit").exists());
    assert_eq!(
        fs::read_to_string(repo.root.join(".config/wt.toml")).unwrap(),
        "custom"
    );
    repo.write(".git/hooks/pre-push", "custom");
    repo.guard(&["install", "--policy", "policy.json", "--git-hooks"], 1);
    assert_eq!(
        fs::read_to_string(repo.root.join(".git/hooks/pre-push")).unwrap(),
        "custom"
    );
    for value in [
        json!({"required":["no.such.edge"]}),
        json!({"required":[],"forbidden":[]}),
        json!({"root":"../outside"}),
        json!({"required":[TAX,TAX]}),
        json!({"require":[TAX]}),
    ] {
        let mut config = policy();
        for (k, v) in value.as_object().unwrap() {
            config["graphify"][k] = v.clone();
        }
        repo.write("policy.json", config.to_string());
        repo.guard(&["install", "--policy", "policy.json"], 1);
    }
    assert!(!repo.root.join(".git/gdd-guard").exists());
}

#[test]
fn guarded_acceptance_rechecks_the_integrated_commit_before_the_normal_workflow_gates() {
    let repo = Repo::new();
    let mut config = policy();
    config["code_files"] = json!(["actual"]);
    repo.write("policy.json", config.to_string());
    repo.git(&["commit", "-qam", "select integration files"]);
    repo.install();
    let report = repo.json(&["check"], 0);
    let code = gdd::host::snapshot_code(&repo.root, &["actual"]).unwrap();
    assert_eq!(report["evidence_revision"], code.revision);
    repo.write("accept.json", r#"{"type":"accept"}"#);
    let accept = |revision: &str| {
        repo.write("host.json", json!({"code_revision":revision}).to_string());
        repo.command(env!("CARGO_BIN_EXE_gdd"))
            .args([
                "workflow",
                "event",
                "model.gdd.json",
                "--event",
                "accept.json",
                "--host-context",
                "host.json",
                "--run",
                "not-a-real-journal",
                "--require-guard",
            ])
            .output()
            .unwrap()
    };
    let stale = accept("old-code");
    assert_eq!(stale.status.code(), Some(1), "{stale:?}");
    assert!(
        String::from_utf8_lossy(&stale.stderr).contains("guard.evidence"),
        "{stale:?}"
    );
    assert_eq!(repo.json(&["status"], 1)["result"], "FAIL");
    repo.write("actual", "uncommitted");
    let dirty = accept(&code.revision);
    assert_eq!(dirty.status.code(), Some(2), "{dirty:?}");
    assert!(String::from_utf8_lossy(&dirty.stderr).contains("guard.acceptance"));
    repo.git(&["restore", "actual"]);
    let unapproved = accept(&code.revision);
    assert!(
        !unapproved.status.success(),
        "Guard must not replace normal acceptance checks"
    );
    let status = repo.json(&["status"], 0);
    assert_eq!(
        finding(&status["check"], "guard.evidence")["result"],
        "PASS"
    );
    repo.write("actual", "wrong");
    repo.git(&["commit", "--no-verify", "-qam", "bypass local hooks"]);
    let bypass = accept(&code.revision);
    assert_eq!(bypass.status.code(), Some(1), "{bypass:?}");
    assert!(String::from_utf8_lossy(&bypass.stderr).contains("test.behavior"));
    assert!(!repo.root.join("not-a-real-journal").exists());
}

#[test]
fn rejects_new_mapped_dependencies_and_stale_exports() {
    let repo = Repo::new();
    let mut config = policy();
    config["graphify"]["deny_unexpected"] = true.into();
    config["graphify"]["advisory"] = json!([]);
    config["graphify"]["optional"] = json!([DISCOUNT]);
    repo.write("policy.json", config.to_string());
    repo.install();
    let mut observation = graph();
    observation["links"].as_array_mut().unwrap().pop();
    let report = repo.staged(&observation, 0);
    assert_eq!(
        finding(&report, &format!("optional.{DISCOUNT}"))["result"],
        "PASS"
    );
    observation["links"].as_array_mut().unwrap().push(json!({
        "source":"tax","target":"quote","relation":"calls","confidence":"EXTRACTED"
    }));
    assert_eq!(
        finding(&repo.staged(&observation, 1), "guard.unexpected")["result"],
        "FAIL"
    );
    fs::create_dir(repo.root.join("src/graphify-out")).unwrap();
    repo.write("src/graphify-out/graph.json", graph().to_string());
    repo.git(&["add", "src/graphify-out"]);
    assert_eq!(
        finding(&repo.staged(&graph(), 2), "guard.graphify")["result"],
        "UNKNOWN"
    );
}
