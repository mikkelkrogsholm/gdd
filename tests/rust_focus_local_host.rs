#![cfg(unix)]

use serde_json::{Value as Json, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const MODEL: &str = "examples/agent-native/model.gdd.json";

fn read(path: impl AsRef<Path>) -> Json {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn write(path: impl AsRef<Path>, data: &Json) {
    fs::write(path, serde_json::to_vec(data).unwrap()).unwrap();
}

fn checked(output: Output, code: i32) -> Json {
    assert_eq!(
        output.status.code(),
        Some(code),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

struct Test {
    dir: tempfile::TempDir,
}

impl Test {
    fn new() -> Self {
        Self::setup(false)
    }

    fn setup(missing_dependency: bool) -> Self {
        let t = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        for dir in ["source", "workers", "bin"] {
            fs::create_dir(t.path(dir)).unwrap();
        }
        fs::write(
            t.path("source/discount.rs"),
            "pub fn discount(n: u64) -> u64 { n / 5 }\n",
        )
        .unwrap();
        fs::write(
            t.path("source/quote.rs"),
            "pub fn quote(n: u64) -> u64 { n }\n",
        )
        .unwrap();
        let snapshot = checked(
            Command::new(env!("CARGO_BIN_EXE_gdd"))
                .args(["focus", "snapshot", "--root"])
                .arg(t.path("source"))
                .args(["discount.rs", "quote.rs"])
                .output()
                .unwrap(),
            0,
        );
        let mut request = read("examples/agent-native/workflow.request.json");
        request["base_code_revision"] = snapshot["revision"].clone();
        request["serialized"] = if missing_dependency {
            json!([])
        } else {
            json!([["package.discount", "package.quote"]])
        };
        let packets = request["packages"].as_array_mut().unwrap();
        packets.retain(|p| p["id"] != "package.tax");
        for packet in packets {
            let first = packet["id"] == "package.discount";
            let path = if first { "discount.rs" } else { "quote.rs" };
            packet["read_resources"] = if first {
                json!([])
            } else {
                json!(["discount.rs"])
            };
            packet["write_resources"] = json!([path]);
            packet["deliverables"] = json!([path]);
        }
        write(t.path("request.json"), &request);
        checked(
            t.workflow("plan")
                .arg("--request")
                .arg(t.path("request.json"))
                .arg("--output")
                .arg(t.path("plan.json"))
                .output()
                .unwrap(),
            0,
        );
        let plan = read(t.path("plan.json"));
        checked(
            t.workflow("create")
                .arg("--plan")
                .arg(t.path("plan.json"))
                .arg("--run")
                .arg(t.path("run"))
                .output()
                .unwrap(),
            0,
        );

        let mut contract = read("examples/focus/quote.json");
        contract["runner"] = json!("codex");
        contract["plan_revision"] = plan["revision"].clone();
        contract["agents"] =
            json!({"worker":{"model":"gpt-6.2-sol","instruction":"Edit this package only."}});
        contract["queue"] = json!([
            {"package":"package.discount","agent":"worker"},
            {"package":"package.quote","agent":"worker"}
        ]);
        if missing_dependency {
            contract["queue"].as_array_mut().unwrap().reverse();
            contract["limits"]["max_parallel"] = json!(1);
            contract["limits"]["max_attempts"] = json!(3);
            contract["limits"]["total_tokens"] = json!(150);
            contract["limits"]["tokens_per_attempt"] = json!(45);
        }
        write(t.path("contract.json"), &contract);
        write(
            t.path("host.json"),
            &json!({
                "format":"gdd-focus-local-host/0.1",
                "contract_revision":gdd::canonical_digest(&contract),
                "source":"source","workspace_root":"workers","files":["discount.rs","quote.rs"],
                "implementation_context":read("examples/agent-native/host.implementation.json"),
                "startup":[{"id":"toolchain","argv":["/bin/sh",t.path("check.sh"),"startup"],"timeout_seconds":10}],
                "retry_review":{"id":"writer-stopped","argv":["/bin/sh",t.path("check.sh"),"retry"],"timeout_seconds":10},
                "review":{
                    "package.discount":[{"id":"discount","argv":["/bin/sh",t.path("check.sh"),"discount"],"timeout_seconds":10}],
                    "package.quote":[{"id":"quote","argv":["/bin/sh",t.path("check.sh"),"quote"],"timeout_seconds":10}]
                }
            }),
        );
        fs::write(t.path("check.sh"), r#"
set -eu
case "$1" in
    startup)
        test "$GDD_TEST_MODE" != startup-fails
        rustc --version ;;
    retry)
        test "$2" = focus.1
        case "$GDD_TEST_MODE" in
            manual|manual-writer-active) test -f "$3/discount.rs" ;;
            *) test -f "$3/quote.rs" ;;
        esac
        case "$GDD_TEST_MODE" in writer-active|manual-writer-active) exit 1 ;; esac ;;
    discount)
        printf '%s\n' 'mod discount; fn main() { assert_eq!(discount::discount(100), 10); }' > assertion.rs
        rustc assertion.rs -o assertion
        ./assertion ;;
    quote)
        printf '%s\n' 'mod discount; mod quote; fn main() { assert_eq!(quote::quote(100), 90); }' > assertion.rs
        rustc assertion.rs -o assertion
        ./assertion ;;
esac
"#).unwrap();
        let worker = t.path("bin/codex");
        fs::write(&worker, r#"#!/bin/sh
set -eu
case "$1" in
    --version) printf '%s\n' 'codex-cli 0.177.1'; exit 0 ;;
    login) test "$2" = status; printf '%s\n' 'Logged in using ChatGPT'; exit 0 ;;
esac
case "$GDD_TEST_MODE" in
    harness*)
        test "$1" = exec
        case " $* " in
            *" --sandbox workspace-write "*" --model approved-codex "*" model_reasoning_effort=\"medium\" "*) ;;
            *) exit 30 ;;
        esac
        case " $* " in
            *" unexpected-upstream-flag "*|*" rejected-model "*) exit 31 ;;
        esac
        test -z "${GDD_FOCUS_CODEX_REQUEST:-}" ;;
esac
n=$(find "$GDD_TEST_RUN/events" -type f | wc -l)
if grep -q '"package":"package.discount"' < /dev/stdin; then
    case "$GDD_TEST_MODE" in normal|wrong|extra) test "$n" -eq 1 ;; esac
    printf 'discount\n' >> "$GDD_TEST_CALLS"
    printf '%s\n' 'pub fn discount(n: u64) -> u64 { n / 10 }' > discount.rs
    if [ "$GDD_TEST_MODE" = wrong ]; then printf '%s\n' 'pub fn discount(n: u64) -> u64 { n / 2 }' > discount.rs; fi
    if [ "$GDD_TEST_MODE" = extra ]; then printf 'extra\n' > extra.txt; fi
else
    if [ "$n" -ne 1 ]; then grep -q 'n / 10' discount.rs; fi
    printf 'quote\n' >> "$GDD_TEST_CALLS"
    printf '%s\n' 'pub fn quote(n: u64) -> u64 { n - super::discount::discount(n) }' > quote.rs
fi
printf '%s\n' '{"type":"turn.started"}' '{"type":"turn.completed","usage":{"input_tokens":38,"cached_input_tokens":24,"output_tokens":7}}'
"#).unwrap();
        fs::set_permissions(&worker, fs::Permissions::from_mode(0o700)).unwrap();
        let lead = t.path("bin/lead");
        fs::write(&lead, r#"#!/bin/sh
set -eu
request=$(cat)
printf '%s\n' "$request" >> "$GDD_TEST_LEAD_CALLS"
printf '%s\n' "$request" | grep -q '"allowed_predecessors":\["package.discount"\]'
case "$GDD_TEST_MODE" in
    scope-change) decision='{"action":"add_dependency","before":"package.outside","reason":"Expand the product."}' ;;
    cycle) decision='{"action":"add_dependency","before":"package.quote","reason":"Wait for the same package."}' ;;
    needs-decision) decision='{"action":"needs_decision","reason":"The product requirement needs clarification."}' ;;
    unknown-lead) exit 1 ;;
    *) decision='{"action":"add_dependency","before":"package.discount","reason":"Quote uses the discounted total."}' ;;
esac
tokens=10
if [ "$GDD_TEST_MODE" = lead-overrun ]; then tokens=46; fi
printf '{"attempt":"focus.1","tokens_used":%s,"decision":%s}\n' "$tokens" "$decision"
"#).unwrap();
        fs::set_permissions(&lead, fs::Permissions::from_mode(0o700)).unwrap();
        t
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.dir.path().join(relative)
    }

    fn use_docker_harness(&self) {
        let mut contract = read(self.path("contract.json"));
        contract["runner"] = json!("docker");
        contract["agents"]["worker"] = json!({
            "instruction":"Edit this package only.",
            "harness":{"type":"codex","model":"approved-codex","effort":"medium"}
        });
        write(self.path("contract.json"), &contract);
        let mut host = read(self.path("host.json"));
        host["contract_revision"] = json!(gdd::canonical_digest(&contract));
        write(self.path("host.json"), &host);
        let docker = self.path("bin/docker");
        fs::write(&docker, r#"#!/bin/sh
set -eu
case "$1" in
  --version) printf '%s\n' 'Docker version 29.2.1, build fake'; exit 0 ;;
  info) printf '%s\n' '29.2.1'; exit 0 ;;
esac
test "$1" = agent
case "$2" in
  version) printf '%s\n' 'docker agent version v1.159.0' ;;
  doctor)
    test "$3" = --json
    if [ "$#" = 3 ]; then
      printf '%s\n' '{"auto_model":{"usable":false},"providers":[],"diagnostic":"private-probe-sentinel"}'
    else
      if [ "$GDD_TEST_MODE" = harness-rejected ]; then exit 1; fi
      grep -q '"type":"codex"' "$4"
      printf '{"agent_file":{"ref":"%s"},"providers":[]}\n' "$4"
    fi ;;
  run)
    grep -q '"harness":{"type":"codex","model":"approved-codex"}' "$3" ||
      grep -q '"harness":{"model":"approved-codex","type":"codex"}' "$3"
    if [ "$GDD_TEST_MODE" = harness-no-receipt ]; then exit 0; fi
    codex exec --json unexpected-upstream-flag -m rejected-model fake-prompt
    if [ "$GDD_TEST_MODE" = harness-repeat ]; then
        if codex exec --json fake-prompt; then exit 32; fi
    fi ;;
  *) exit 33 ;;
esac
"#).unwrap();
        fs::set_permissions(&docker, fs::Permissions::from_mode(0o700)).unwrap();
    }

    fn doctor(&self, mode: &str) -> Json {
        let paths = std::iter::once(self.path("bin"))
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()).collect::<Vec<_>>());
        checked(
            Command::new(env!("CARGO_BIN_EXE_gdd"))
                .env("PATH", std::env::join_paths(paths).unwrap())
                .env("GDD_TEST_MODE", mode)
                .args(["focus", "doctor", "--format", "json"])
                .output()
                .unwrap(),
            0,
        )
    }

    fn workflow(&self, stage: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_gdd"));
        command.args(["workflow", stage, MODEL]);
        command
    }

    fn work_text(&self) -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_gdd"))
            .args(["work", MODEL, "--run"])
            .arg(self.path("run"))
            .args(["--format", "text"])
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    }

    fn focus(&self, stage: &str, mode: &str, code: i32) -> Json {
        self.focus_with(stage, mode, code, false)
    }

    fn focus_with(&self, stage: &str, mode: &str, code: i32, lead: bool) -> Json {
        checked(
            self.focus_command(stage, mode, lead).output().unwrap(),
            code,
        )
    }

    fn focus_command(&self, stage: &str, mode: &str, lead: bool) -> Command {
        let mut paths = vec![self.path("bin")];
        paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        let mut command = Command::new(env!("CARGO_BIN_EXE_gdd"));
        command
            .env("PATH", std::env::join_paths(paths).unwrap())
            .env("GDD_TEST_MODE", mode)
            .env("GDD_TEST_RUN", self.path("run"))
            .env("GDD_TEST_CALLS", self.path("calls"))
            .env("GDD_TEST_LEAD_CALLS", self.path("lead-calls"))
            .args(["focus", stage, MODEL, "--run"])
            .arg(self.path("run"))
            .arg("--contract")
            .arg(self.path("contract.json"))
            .arg("--host-policy")
            .arg(self.path("host.json"));
        if lead {
            command.arg("--lead").arg(self.path("bin/lead"));
        }
        command
    }
}

#[test]
fn discover_codex_login_and_harness_without_native_credentials_or_execution() {
    let t = Test::new();
    t.use_docker_harness();
    let report = t.doctor("harness");
    assert_eq!(report["preferred_docker_route"], "docker-codex");
    assert_eq!(report["tools"]["codex"]["login"], "authenticated");
    assert_eq!(
        report["tools"]["docker_agent"]["native_provider_detected"],
        false
    );
    assert!(!report.to_string().contains("private-probe-sentinel"));
    let rejected = t.doctor("harness-rejected");
    assert_eq!(
        rejected["tools"]["docker_agent"]["codex_harness_configuration"],
        "unconfirmed"
    );
    assert_eq!(rejected["routes"][1]["status"], "prerequisites_observed");
    let blocked = t.focus("run", "harness-rejected", 2);
    assert_eq!(blocked["status"], "preflight_blocked");
    assert_eq!(blocked["attempts"], json!([]));
    assert!(!t.path("calls").exists());
    assert!(!t.path("run/focus.json").exists());
}

#[test]
fn docker_harness_uses_pinned_cli_and_requires_guarded_usage_before_integration() {
    for (mode, expected_state) in [
        ("harness", "integrated"),
        ("harness-no-receipt", "blocked"),
        ("harness-repeat", "blocked"),
    ] {
        let t = Test::new();
        t.use_docker_harness();
        let preflight = t.focus("preflight", mode, 0);
        assert_eq!(preflight["execution"]["worker"]["mode"], "docker-codex");
        let result = t.focus("run", mode, 2);
        assert_eq!(
            result["packages"]["package.discount"]["state"], expected_state,
            "{result}"
        );
        let (expected, tokens) = match mode {
            "harness" => ("discount\nquote\n", json!(90)),
            "harness-repeat" => ("discount\n", json!(45)),
            _ => ("", Json::Null),
        };
        assert_eq!(
            fs::read_to_string(t.path("calls")).unwrap_or_default(),
            expected
        );
        assert_eq!(result["spent_tokens"], tokens);
        assert_eq!(t.focus("run", mode, 2)["spent_tokens"], tokens);
        assert_eq!(
            fs::read_to_string(t.path("calls")).unwrap_or_default(),
            expected
        );
    }
}

#[test]
fn resuming_reuses_only_an_unchanged_unreserved_workspace() {
    for prepared_copy in [None, Some("unchanged"), Some("modified")] {
        let t = Test::new();
        let state = t.path("run/local-host/focus.1");
        fs::create_dir_all(&state).unwrap();
        let workspace = t.path("workers/gdd-worker-interrupted");
        if let Some(copy) = prepared_copy {
            fs::create_dir(&workspace).unwrap();
            fs::copy(t.path("source/discount.rs"), workspace.join("discount.rs")).unwrap();
            if copy == "modified" {
                fs::write(workspace.join("discount.rs"), "// Unreserved stale copy.").unwrap();
            }
            write(
                state.join("prepared.json"),
                &json!({
                    "base":read(t.path("request.json"))["base_code_revision"],
                    "workspace":workspace.canonicalize().unwrap(),
                    "files":["discount.rs"], "writes":["discount.rs"]
                }),
            );
        }
        let result = t.focus("run", "normal", 2);
        assert_eq!(result["status"], "needs_acceptance");
        assert_eq!(result["spent_tokens"], 90);
        assert_eq!(
            fs::read_to_string(t.path("calls")).unwrap(),
            "discount\nquote\n"
        );
        if prepared_copy.is_some() {
            let reused = read(state.join("prepared.json"))["workspace"]
                == json!(workspace.canonicalize().unwrap());
            assert_eq!(reused, prepared_copy == Some("unchanged"));
        }
    }
}

#[test]
fn a_manual_retry_requires_and_uses_the_local_host_review() {
    let t = Test::new();
    let result = t.focus("run", "extra", 2);
    assert_eq!(result["packages"]["package.discount"]["state"], "blocked");
    write(
        t.path("retry.json"),
        &json!({
            "type":"retry", "package":"package.discount", "expected_revision":result["workflow_revision"],
            "idempotency_key":"operator.retry", "reason":"The original worker has stopped and the operator approved a fresh attempt."
        }),
    );
    let event = checked(
        t.workflow("event")
            .arg("--run")
            .arg(t.path("run"))
            .arg("--event")
            .arg(t.path("retry.json"))
            .output()
            .unwrap(),
        0,
    );
    assert_eq!(event["applied"], true);
    let output = t
        .focus_command("run", "manual-writer-active", false)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(fs::read_to_string(t.path("calls")).unwrap(), "discount\n");
    let recovered = t.focus("run", "manual", 2);
    assert_eq!(recovered["status"], "needs_acceptance");
    assert_eq!(recovered["spent_tokens"], 135);
    assert_eq!(
        fs::read_to_string(t.path("calls")).unwrap(),
        "discount\ndiscount\nquote\n"
    );
    assert!(t.path("run/local-host/focus.1/retry-review.json").is_file());
}

#[test]
fn the_executor_and_monitor_reject_the_same_mismatched_accounting() {
    let t = Test::new();
    assert_eq!(t.focus("run", "normal", 2)["spent_tokens"], 90);
    let path = t.path("run/focus.json");
    let mut stale = read(&path);
    stale["attempts"][0]["package"] = json!("package.quote");
    write(&path, &stale);
    assert!(
        t.work_text()
            .contains("cannot be matched to this journal head")
    );
    let result = gdd::focus::preview(Path::new(MODEL), &t.path("run"), &t.path("contract.json"));
    assert!(
        result
            .unwrap_err()
            .to_string()
            .contains("Journal and token reservations disagree")
    );
}

#[test]
fn an_unavailable_lead_does_not_hold_tokens_or_independent_packages() {
    let t = Test::setup(true);
    fs::write(t.path("bin/lead"), "#!/missing-gdd-lead-interpreter\n").unwrap();
    let result = t.focus_with("run", "heal", 2, true);
    assert_eq!(result["status"], "needs_decision");
    assert_eq!(result["spent_tokens"], 90);
    assert_eq!(result["decisions"][0]["tokens"], 0);
    assert_eq!(
        fs::read_to_string(t.path("calls")).unwrap(),
        "quote\ndiscount\n"
    );
    assert!(!t.path("lead-calls").exists());
    assert_eq!(
        t.focus_with("run", "heal", 2, true)["decisions"],
        result["decisions"]
    );
}

#[test]
fn preflight_failure_never_reserves_or_launches_and_success_releases_the_next_package() {
    let t = Test::new();
    assert_eq!(t.focus("preflight", "normal", 0)["status"], "ready");
    assert!(!t.path("run/local-host").exists());
    let missing = t.path("missing");
    fs::rename(t.path("source/discount.rs"), &missing).unwrap();
    let blocked = t.focus("run", "normal", 2);
    assert_eq!(blocked["status"], "preflight_blocked");
    assert_eq!(blocked["preflight"]["checks"][0]["status"], "fail");
    assert!(
        blocked["preflight"]["checks"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("discount.rs")
    );
    assert!(!t.path("calls").exists());
    assert!(!t.path("run/focus.json").exists());
    assert_eq!(fs::read_dir(t.path("run/events")).unwrap().count(), 0);
    let status = t.work_text();
    assert!(status.contains("Focus startup blocked"));
    assert!(status.contains("Input 'discount.rs' is unavailable"));
    fs::rename(missing, t.path("source/discount.rs")).unwrap();

    let result = t.focus("run", "normal", 2);
    assert_eq!(result["status"], "needs_acceptance");
    assert_eq!(result["spent_tokens"], 90);
    assert_eq!(
        result["packages"]["package.discount"]["state"],
        "integrated"
    );
    assert_eq!(result["packages"]["package.quote"]["state"], "integrated");
    assert_eq!(
        fs::read_to_string(t.path("calls")).unwrap(),
        "discount\nquote\n"
    );
    assert_eq!(fs::read_dir(t.path("run/events")).unwrap().count(), 6);
    let status = t.work_text();
    assert!(status.contains("Awaiting acceptance"));
    assert!(status.contains("Host attestation needed"));
    assert!(!status.contains("Focus startup blocked"));
    let rev = result["code_revision"]
        .as_str()
        .unwrap()
        .strip_prefix("sha256:")
        .unwrap();
    assert!(
        fs::read_to_string(t.path(&format!("run/local-host/snapshots/{rev}/quote.rs")))
            .unwrap()
            .contains("super::discount")
    );
    assert!(
        fs::read_to_string(t.path("source/discount.rs"))
            .unwrap()
            .contains("n / 5")
    );
    assert_eq!(t.focus("run", "normal", 2)["spent_tokens"], 90);
    assert_eq!(
        fs::read_to_string(t.path("calls")).unwrap(),
        "discount\nquote\n"
    );
}

#[test]
fn missing_approved_executable_stops_before_agent_start() {
    let t = Test::new();
    let mut policy = read(t.path("host.json"));
    policy["review"]["package.quote"][0]["argv"][0] = json!(t.path("bin/missing"));
    write(t.path("host.json"), &policy);
    let report = t.focus("run", "normal", 2);
    assert_eq!(report["status"], "preflight_blocked");
    assert!(
        report["preflight"]["checks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|check| check["id"] == "quote" && check["status"] == "fail")
    );
    assert!(!t.path("calls").exists());
    assert!(!t.path("run/focus.json").exists());
}

#[test]
fn a_failed_check_or_unapproved_write_never_releases_the_successor() {
    for (mode, phase) in [("wrong", "submitted"), ("extra", "blocked")] {
        let t = Test::new();
        let result = t.focus("run", mode, 2);
        assert_eq!(result["status"], "waiting");
        assert_eq!(result["packages"]["package.discount"]["state"], phase);
        assert_eq!(result["packages"]["package.quote"]["state"], "pending");
        assert_eq!(fs::read_to_string(t.path("calls")).unwrap(), "discount\n");
        let record = if mode == "wrong" {
            "review.json"
        } else {
            "inspection.json"
        };
        assert!(
            t.path(&format!("run/local-host/focus.1/{record}"))
                .is_file()
        );
    }
}

#[test]
fn the_lead_repairs_a_dependency_and_recovery_keeps_the_same_budget() {
    let t = Test::setup(true);
    let result = t.focus_with("run", "heal", 2, true);
    assert_eq!(result["status"], "needs_acceptance", "{result}");
    assert_eq!(result["spent_tokens"], 145);
    assert_eq!(result["remaining_tokens"], 5);
    let accounting = fs::read(t.path("run/focus.json")).unwrap();
    let head = fs::read(t.path("run/events/000009.json")).unwrap();
    assert!(t.work_text().contains("145/150 tokens settled"));
    assert_eq!(fs::read(t.path("run/focus.json")).unwrap(), accounting);
    assert_eq!(fs::read(t.path("run/events/000009.json")).unwrap(), head);
    assert_eq!(fs::read_dir(t.path("run/events")).unwrap().count(), 9);
    assert_eq!(
        result["decisions"][0]["disposition"]["before"],
        "package.discount"
    );
    assert_eq!(
        fs::read_to_string(t.path("calls")).unwrap(),
        "quote\ndiscount\nquote\n"
    );
    assert_eq!(
        fs::read_to_string(t.path("lead-calls"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    let retry = read(t.path("run/events/000003.json"));
    assert_eq!(retry["event"]["type"], "retry");
    assert_eq!(retry["event"]["package"], "package.quote");
    assert!(t.path("run/local-host/focus.1/retry-review.json").is_file());

    // Reconstruct the durable cut after committing the repair and before
    // publishing the retry. Later outputs belong to the discarded suffix.
    let mut ledger = read(t.path("run/focus.json"));
    ledger["attempts"].as_array_mut().unwrap().truncate(1);
    write(t.path("run/focus.json"), &ledger);
    for number in 3..=9 {
        fs::remove_file(t.path(&format!("run/events/{number:06}.json"))).unwrap();
    }
    for id in ["focus.2", "focus.3"] {
        fs::remove_dir_all(t.path(&format!("run/local-host/{id}"))).unwrap();
    }
    fs::write(t.path("calls"), "quote\n").unwrap();
    let resumed = t.focus_with("run", "heal", 2, true);
    assert_eq!(resumed["status"], "needs_acceptance");
    assert_eq!(resumed["spent_tokens"], 145);
    assert_eq!(read(t.path("run/events/000003.json")), retry);
    assert_eq!(
        fs::read_to_string(t.path("calls")).unwrap(),
        "quote\ndiscount\nquote\n"
    );
    assert_eq!(
        fs::read_to_string(t.path("lead-calls"))
            .unwrap()
            .lines()
            .count(),
        1
    );
    assert_eq!(t.focus_with("run", "heal", 2, true)["spent_tokens"], 145);
}

#[test]
fn resuming_a_waiting_run_checks_startup_before_calling_the_lead() {
    let t = Test::setup(true);
    let waiting = t.focus("run", "heal", 2);
    assert_eq!(waiting["status"], "waiting");
    assert_eq!(waiting["spent_tokens"], 90);
    let ledger = fs::read(t.path("run/focus.json")).unwrap();
    let events = fs::read_dir(t.path("run/events")).unwrap().count();
    let blocked = t.focus_with("run", "startup-fails", 2, true);
    assert_eq!(blocked["status"], "preflight_blocked");
    assert_eq!(fs::read(t.path("run/focus.json")).unwrap(), ledger);
    assert_eq!(fs::read_dir(t.path("run/events")).unwrap().count(), events);
    assert!(!t.path("lead-calls").exists());
    assert_eq!(
        fs::read_to_string(t.path("calls")).unwrap(),
        "quote\ndiscount\n"
    );
    let resumed = t.focus_with("run", "heal", 2, true);
    assert_eq!(resumed["status"], "needs_acceptance");
    assert_eq!(resumed["spent_tokens"], 145);
    assert_eq!(
        fs::read_to_string(t.path("calls")).unwrap(),
        "quote\ndiscount\nquote\n"
    );
}

#[test]
fn the_lead_cannot_expand_scope_or_retry_an_unconfirmed_writer() {
    for mode in [
        "scope-change",
        "cycle",
        "needs-decision",
        "writer-active",
        "unknown-lead",
        "lead-overrun",
    ] {
        let t = Test::setup(true);
        let result = t.focus_with("run", mode, 2, true);
        let unknown = mode == "unknown-lead";
        assert_eq!(
            result["status"],
            match mode {
                "unknown-lead" => "reconcile",
                "lead-overrun" => "budget",
                _ => "needs_decision",
            }
        );
        assert_eq!(result["packages"]["package.quote"]["state"], "submitted");
        assert_eq!(
            fs::read_to_string(t.path("calls")).unwrap(),
            if unknown {
                "quote\n"
            } else {
                "quote\ndiscount\n"
            }
        );
        assert_eq!(result["decisions"].as_array().unwrap().len(), 1);
        assert!(
            fs::read_dir(t.path("run/events"))
                .unwrap()
                .all(|entry| read(entry.unwrap().path())["event"]["type"] != "retry")
        );
        let again = t.focus_with("run", mode, 2, true);
        assert_eq!(again["status"], result["status"]);
        if unknown {
            assert!(t.work_text().contains("45/150 tokens settled · 45 held"));
        } else {
            assert!(t.work_text().contains("Lead decision required"));
        }
        if mode == "lead-overrun" {
            assert_eq!(again["spent_tokens"], 136);
        }
        assert_eq!(
            fs::read_to_string(t.path("lead-calls"))
                .unwrap()
                .lines()
                .count(),
            1
        );
    }
}
