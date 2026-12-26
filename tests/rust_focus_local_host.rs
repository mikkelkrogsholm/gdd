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
        Self::configured(missing_dependency, false)
    }

    fn configured(missing_dependency: bool, decision: bool) -> Self {
        Self::fixture(missing_dependency, decision, false)
    }

    fn fixture(missing_dependency: bool, decision: bool, wide: bool) -> Self {
        let t = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        for dir in ["source", "workers", "bin", "codex-home"] {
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
        let mut files = vec!["discount.rs", "quote.rs"];
        if wide {
            fs::create_dir(t.path("source/review")).unwrap();
            fs::write(t.path("source/review/input"), "required").unwrap();
            files.push("review/input");
        }
        let snapshot = checked(
            Command::new(env!("CARGO_BIN_EXE_gdd"))
                .args(["focus", "snapshot", "--root"])
                .arg(t.path("source"))
                .args(&files)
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
            if !first && missing_dependency {
                // Initially approved against the dispatch snapshot. The independent
                // review discovers that this particular change needs the new version.
                packet["snapshot_reads"] = json!(["discount.rs"]);
            }
            packet["write_resources"] = json!([path]);
            packet["deliverables"] = json!([path]);
        }
        write(t.path("request.json"), &request);
        let mut context = read("examples/agent-native/host.implementation.json");
        if decision {
            let mut model = read(MODEL);
            model["questions"] = json!({"question.change":{"statement":"Adopt the revised design?",
                "status":"resolved","targets":["action.discount"],"blocks":["implementation"],
                "resolution":{"decision":"decision.design"}}});
            write(t.path("model.gdd.json"), &model);
            fs::copy(
                "examples/agent-native/REQUIREMENTS.md",
                t.path("REQUIREMENTS.md"),
            )
            .unwrap();
            let bundle = gdd::bundle::load_model_only(&t.model());
            let spec = &bundle.snapshot().unwrap().revision;
            let mut records = read("examples/agent-native/model.records.json");
            let mut check = records["records"]["check.demo.all"].clone();
            check["spec_revision"] = json!(spec);
            records["records"] = json!({"check.demo.all":check,"decision.design":{
                "kind":"decision","topic":"model_change","scope":["action.discount"],"spec_revision":spec,
                "policy_revision":"demo-policy-v1","actor":{"kind":"human","id":"actor.demo_lead"},
                "outcome":"accepted","rationale":"Reviewed the synthetic change."}});
            write(t.path("model.records.json"), &records);
            context["policy"]["spec_revision"] = json!(spec);
            context["trusted_decisions"] = json!(["decision.design"]);
            context["code_revision"] = snapshot["revision"].clone();
            write(t.path("context.json"), &context);
        }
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
                "source":"source","workspace_root":"workers","files":files,
                "implementation_context":context,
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
            manual|manual-writer-active|app-*) test -f "$3/discount.rs" ;;
            *) test -f "$3/quote.rs" ;;
        esac
        case "$GDD_TEST_MODE" in writer-active|manual-writer-active|app-writer-active) exit 1 ;; esac ;;
    checkpoint)
        grep -Fq 'reviewed partial' "$(dirname "$2")/files/discount.rs"
        revision=$(sed -n 's/^ *"checkpoint_revision": "\([^"]*\)".*/\1/p' "$2")
        test -n "$revision"
        case "$GDD_TEST_MODE" in
            app-unknown) exit 1 ;;
            app-deadline) tokens=750 ;;
            app-underreported) tokens=20000 ;;
            *) tokens=20080 ;;
        esac
        printf '{"attempt":"focus.1","checkpoint_revision":"%s","tokens_used":%s,"evidence":"fixture-response-meter"}\n' "$revision" "$tokens" ;;
    discount)
        if [ "$GDD_TEST_MODE" = wide ]; then test "$(cat review/input)" = required; fi
        if [ "$GDD_TEST_MODE" = drift ]; then touch review/added; fi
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
    sandbox)
        case " $* " in
            *' sandbox_mode="workspace-write" '*' sandbox_workspace_write.network_access=false '*' sandbox_workspace_write.exclude_tmpdir_env_var=true '*' sandbox_workspace_write.exclude_slash_tmp=true '*) ;;
            *) exit 37 ;;
        esac
        test "$CODEX_HOME" != "$GDD_TEST_CODEX_HOME"
        while [ "$1" != -- ]; do shift; done
        shift
        test "$1 $2" = "/bin/sh -c"
        test "$4" = gdd-sandbox-probe
        shift 4
        test "$1" = "$PWD/inside"
        case "$GDD_TEST_MODE" in
            sandbox-fails|files-no-sandbox)
                printf '%s\n' 'bwrap: loopback: Failed RTM_NEWADDR: Operation not permitted' 'private-sandbox-sentinel' >&2
                exit 1 ;;
            sandbox-no-write) exit 0 ;;
            sandbox-leak) printf '%s' "$3" > "$2" ;;
        esac
        printf '%s' "$3" > "$1"
        exit 0 ;;
    app-server)
        case " $* " in
            *" --print-startup-config "*)
                test "$GDD_TEST_MODE" != no-app-server
                printf '%s\n' '{"appServerVersion":"0.177.1"}'; exit 0 ;;
        esac
        test -z "${GDD_FOCUS_CODEX_REQUEST:-}"
        case " $* " in
            *' features.rollout_budget={enabled=true,enforce_limit=true,limit_tokens=20000,'*' --stdio '*) ;;
            *) exit 36 ;;
        esac
        case " $* " in
            *' sandbox_mode="read-only" '*)
                case "$GDD_TEST_MODE" in files-*) ;; *) exit 39 ;; esac
                case " $* " in
                    *' --disable shell_tool --disable unified_exec --disable shell_snapshot '*) ;;
                    *) exit 38 ;;
                esac
                case " $* " in
                    *' features.code_mode={enabled=false,direct_only_tool_namespaces=["gdd_focus"]} '*) ;;
                    *) exit 39 ;;
                esac
                case " $* " in *' agents.enabled=false '*) ;; *) exit 40 ;; esac ;;
        esac
        exec /bin/sh "$GDD_TEST_APP_SERVER" ;;
    -c)
        test "$3 $4" = 'features list'
        case "$2" in features.rollout_budget=*enforce_limit=true,limit_tokens=*) ;; *) exit 34 ;; esac
        if [ "$GDD_TEST_MODE" = no-budget ]; then
            printf '%s\n' 'rollout_budget under development false'
        else
            printf '%s\n' 'rollout_budget under development true'
        fi
        exit 0 ;;
esac
case " $* " in *" features.rollout_budget={enabled=true,enforce_limit=true,limit_tokens="*) ;; *) exit 35 ;; esac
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
test ! -e review/input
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
printf '%s\n' '{"type":"turn.started"}'
case "$GDD_TEST_MODE" in
    harness-budget-stop)
        printf '%s\n' '{"type":"error","message":"budget reached"}' '{"type":"turn.failed","error":{"message":"budget reached"}}'
        exit 1 ;;
    harness-cached-overrun)
        printf '%s\n' '{"type":"turn.completed","usage":{"input_tokens":1690000,"cached_input_tokens":1680000,"output_tokens":6253}}' ;;
    deadline) exec sleep 15 ;;
    *) printf '%s\n' '{"type":"turn.completed","usage":{"input_tokens":38,"cached_input_tokens":24,"output_tokens":7}}' ;;
esac
"#).unwrap();
        fs::set_permissions(&worker, fs::Permissions::from_mode(0o700)).unwrap();
        fs::write(
            t.path("app-server.sh"),
            include_str!("fixtures/focus/app-server.sh"),
        )
        .unwrap();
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

    fn use_checkpoint(&self, docker: bool, attempt_seconds: u64) {
        if docker {
            self.use_docker_harness();
        }
        let mut contract = read(self.path("contract.json"));
        contract["codex_transport"] = json!("app-server");
        contract["limits"]["attempt_seconds"] = json!(attempt_seconds);
        write(self.path("contract.json"), &contract);
        let mut host = read(self.path("host.json"));
        host["contract_revision"] = json!(gdd::canonical_digest(&contract));
        host["checkpoint_review"] = json!({"id":"review-partial","argv":["/bin/sh",self.path("check.sh"),"checkpoint"],"timeout_seconds":3});
        write(self.path("host.json"), &host);
    }

    fn use_file_transport(&self, docker: bool) {
        if docker {
            self.use_docker_harness();
        }
        let mut contract = read(self.path("contract.json"));
        contract["codex_transport"] = json!("app-server-files");
        contract["limits"]["max_attempts"] = json!(2);
        write(self.path("contract.json"), &contract);
        let mut host = read(self.path("host.json"));
        host["contract_revision"] = json!(gdd::canonical_digest(&contract));
        write(self.path("host.json"), &host);
    }

    fn doctor(&self, mode: &str) -> Json {
        let paths = std::iter::once(self.path("bin"))
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()).collect::<Vec<_>>());
        checked(
            Command::new(env!("CARGO_BIN_EXE_gdd"))
                .env("PATH", std::env::join_paths(paths).unwrap())
                .env("CODEX_HOME", self.path("codex-home"))
                .env("GDD_TEST_CODEX_HOME", self.path("codex-home"))
                .env("GDD_TEST_APP_SERVER", self.path("app-server.sh"))
                .env("GDD_TEST_MODE", mode)
                .args(["focus", "doctor", "--format", "json"])
                .output()
                .unwrap(),
            0,
        )
    }

    fn model(&self) -> PathBuf {
        let local = self.path("model.gdd.json");
        if local.exists() { local } else { MODEL.into() }
    }

    fn workflow(&self, stage: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_gdd"));
        command.args(["workflow", stage]).arg(self.model());
        if self.path("context.json").exists() {
            command.arg("--host-context").arg(self.path("context.json"));
        }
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
            .env("CODEX_HOME", self.path("codex-home"))
            .env("GDD_TEST_CODEX_HOME", self.path("codex-home"))
            .env("GDD_TEST_APP_SERVER", self.path("app-server.sh"))
            .env("GDD_TEST_MODE", mode)
            .env("GDD_TEST_RUN", self.path("run"))
            .env("GDD_TEST_CALLS", self.path("calls"))
            .env("GDD_TEST_LEAD_CALLS", self.path("lead-calls"))
            .args(["focus", stage])
            .arg(self.model())
            .arg("--run")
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
        report["tools"]["codex"]["rollout_budget_configuration"],
        "verified"
    );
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
fn codex_budget_support_is_required_before_either_route_reserves_tokens() {
    for docker in [false, true] {
        let t = Test::new();
        if docker {
            t.use_docker_harness();
        }
        let discovery = t.doctor("no-budget");
        assert_eq!(discovery["tools"]["codex"]["login"], "authenticated");
        assert_eq!(
            discovery["tools"]["codex"]["rollout_budget_configuration"],
            "unconfirmed"
        );
        assert_eq!(discovery["routes"][1]["status"], "needs_setup");
        let blocked = t.focus("run", "no-budget", 2);
        assert_eq!(blocked["status"], "preflight_blocked");
        assert!(
            blocked["preflight"]["checks"]
                .as_array()
                .unwrap()
                .iter()
                .any(|check| { check["id"] == "runner.codex_budget" && check["status"] == "fail" })
        );
        assert_eq!(blocked["attempts"], json!([]));
        assert!(!t.path("calls").exists());
        assert!(!t.path("run/focus.json").exists());
        assert_eq!(fs::read_dir(t.path("run/events")).unwrap().count(), 0);

        t.use_checkpoint(docker, 6);
        assert!(t.doctor("no-app-server")["available_codex_transport"].is_null());
        let blocked = t.focus("run", "no-app-server", 2);
        assert_eq!(blocked["status"], "preflight_blocked");
        assert_eq!(blocked["attempts"], json!([]));
        assert!(!t.path("calls").exists());
        assert!(!t.path("run/focus.json").exists());
        assert_eq!(fs::read_dir(t.path("run/events")).unwrap().count(), 0);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn codex_sandbox_startup_and_the_workspace_boundary_are_required_before_dispatch() {
    for docker in [false, true] {
        let t = Test::new();
        t.use_checkpoint(docker, 6);
        let discovery = t.doctor("sandbox-fails");
        let codex = &discovery["tools"]["codex"];
        assert_eq!(codex["login"], "authenticated");
        assert_eq!(codex["app_server_configuration"], "verified");
        assert_eq!(codex["sandbox_workspace_write"], "blocked");
        assert!(discovery["preferred_docker_route"].is_null());
        assert!(discovery["available_codex_transport"].is_null());
        assert!(!discovery.to_string().contains("private-sandbox-sentinel"));

        for mode in ["sandbox-fails", "sandbox-no-write", "sandbox-leak"] {
            let result = t.focus_with("run", mode, 2, true);
            assert_eq!(result["status"], "preflight_blocked");
            let checks = result["preflight"]["checks"].as_array().unwrap();
            let sandbox = checks
                .iter()
                .find(|check| check["id"] == "runner.codex_sandbox")
                .unwrap();
            assert_eq!(sandbox["status"], "fail");
            assert!(!result.to_string().contains("private-sandbox-sentinel"));
            assert_eq!(result["attempts"], json!([]));
            assert!(!t.path("run/focus.json").exists());
            assert!(!t.path("calls").exists());
            assert!(!t.path("lead-calls").exists());
            assert_eq!(fs::read_dir(t.path("run/events")).unwrap().count(), 0);
        }
        let preflight = t.focus("preflight", "app-budget", 0);
        assert_eq!(preflight["status"], "ready");
        assert!(
            preflight["checks"]
                .as_array()
                .unwrap()
                .iter()
                .any(|check| check["id"] == "runner.codex_sandbox" && check["status"] == "pass")
        );
    }
}

#[test]
fn exhausted_codex_attempt_keeps_partial_files_for_review_without_a_lead_takeover() {
    for (mode, outcome, tokens) in [
        ("harness-budget-stop", "budget", Json::Null),
        ("harness-cached-overrun", "budget", json!(1_696_253)),
        ("deadline", "deadline", Json::Null),
    ] {
        let t = Test::new();
        if mode.starts_with("harness") {
            t.use_docker_harness();
        } else {
            let mut contract = read(t.path("contract.json"));
            contract["limits"]["attempt_seconds"] = json!(1);
            write(t.path("contract.json"), &contract);
            let mut host = read(t.path("host.json"));
            host["contract_revision"] = json!(gdd::canonical_digest(&contract));
            write(t.path("host.json"), &host);
        }
        let result = t.focus_with("run", mode, 2, true);
        let attempt = &result["attempts"][0];
        assert_eq!(attempt["outcome"], outcome);
        assert_eq!(attempt["tokens"], tokens);
        if tokens.is_null() {
            assert_eq!(result["status"], "reconcile");
        } else {
            assert_eq!(result["status"], "budget");
            assert_eq!(result["spent_tokens"], 1_696_253);
            assert!(t.work_text().contains("attempts · budget"));
            assert_eq!(
                attempt["codex_usage"],
                json!({
                    "uncached_input_tokens":10000,"cached_input_tokens":1680000,"output_tokens":6253
                })
            );
        }
        assert_eq!(result["packages"]["package.discount"]["state"], "blocked");
        assert_eq!(result["packages"]["package.quote"]["state"], "pending");
        let preparation = read(t.path("run/local-host/focus.1/prepared.json"));
        let worker = Path::new(preparation["workspace"].as_str().unwrap());
        assert!(
            fs::read_to_string(worker.join("discount.rs"))
                .unwrap()
                .contains("n / 10")
        );
        assert!(
            fs::read_to_string(t.path("source/discount.rs"))
                .unwrap()
                .contains("n / 5")
        );
        assert!(!t.path("run/local-host/focus.1/submission").exists());
        assert_eq!(
            t.focus_with("run", mode, 2, true)["attempts"],
            result["attempts"]
        );
        assert!(!t.path("lead-calls").exists());
        assert_eq!(fs::read_to_string(t.path("calls")).unwrap(), "discount\n");
    }
}

#[test]
fn app_server_stops_and_resumes_the_same_package_on_both_routes() {
    for (mode, outcome, charge) in [
        ("app-budget", "budget", 20_080),
        ("app-deadline", "deadline", 750),
    ] {
        for docker in [false, true] {
            let t = Test::new();
            t.use_checkpoint(docker, if mode == "app-deadline" { 1 } else { 6 });
            let checked = t.focus("preflight", mode, 0);
            assert_eq!(
                checked["execution"]["worker"]["codex_transport"],
                "app-server"
            );
            let result = t.focus_with("run", mode, 2, true);
            assert_eq!(
                result["status"], "needs_acceptance",
                "{mode}, Docker {docker}: {result}"
            );
            assert_eq!(result["attempts"][0]["outcome"], outcome);
            assert_eq!(result["attempts"][0]["tokens"], charge);
            assert!(result["attempts"][0]["checkpoint"]["revision"].is_string());
            assert_eq!(result["attempts"][1]["package"], "package.discount");
            assert_eq!(result["attempts"][2]["package"], "package.quote");
            assert_eq!(result["spent_tokens"], charge + 80);
            if outcome == "budget" {
                assert_eq!(
                    result["attempts"][0]["observed_codex_usage"],
                    json!({
                        "uncached_input_tokens":100,"cached_input_tokens":19900,"output_tokens":50
                    })
                );
                assert_eq!(
                    fs::read_to_string(t.path("run/interrupts")).unwrap(),
                    "interrupt\n"
                );
            }
            let last = read(t.path("run/events/000007.json"));
            assert_eq!(last["event"]["type"], "dispatch");
            assert_eq!(last["event"]["package"], "package.quote");
            assert_eq!(
                read(t.path("run/events/000006.json"))["event"]["type"],
                "integrate"
            );
            assert_ne!(
                read(t.path("run/local-host/focus.1/prepared.json"))["workspace"],
                read(t.path("run/local-host/focus.2/prepared.json"))["workspace"]
            );
            assert!(!t.path("lead-calls").exists());
            assert_eq!(
                t.focus_with("run", mode, 2, true)["attempts"],
                result["attempts"]
            );
            assert_eq!(
                fs::read_to_string(t.path("calls")).unwrap(),
                "discount\ndiscount\nquote\n"
            );
        }
    }
}

#[test]
fn file_transport_edits_and_integrates_both_packages_without_a_worker_shell() {
    for docker in [false, true] {
        let t = Test::new();
        t.use_file_transport(docker);
        let discovery = t.doctor("files-no-sandbox");
        #[cfg(target_os = "linux")]
        {
            assert_eq!(
                discovery["tools"]["codex"]["sandbox_workspace_write"],
                "blocked"
            );
            assert_eq!(discovery["available_codex_transport"], "app-server-files");
        }
        assert_eq!(
            discovery["tools"]["codex"]["app_server_files_configuration"],
            "verified"
        );
        assert_eq!(discovery["preferred_docker_route"], "docker-codex");
        let blocked = t.focus("run", "files-writable", 2);
        assert_eq!(blocked["status"], "preflight_blocked");
        assert!(!t.path("run/focus.json").exists());
        let ready = t.focus("preflight", "files-no-sandbox", 0);
        assert_eq!(ready["status"], "ready");
        assert_eq!(
            ready["execution"]["worker"]["workspace_access"],
            "package-file-tools"
        );
        assert!(!t.path("calls").exists());
        let result = t.focus("run", "files-no-sandbox", 2);
        assert_eq!(result["status"], "needs_acceptance", "{result}");
        assert_eq!(
            result["packages"]["package.discount"]["state"],
            "integrated"
        );
        assert_eq!(result["packages"]["package.quote"]["state"], "integrated");
        assert_eq!(result["spent_tokens"], 80);
        let progress = t.work_text();
        assert!(progress.contains("Awaiting acceptance"));
        assert!(progress.contains("2/2 attempts · settled"), "{progress}");
        assert_eq!(
            fs::read_to_string(t.path("calls")).unwrap(),
            "discount\nquote\n"
        );
    }
}

#[test]
fn file_transport_denies_foreign_turns_and_edits_after_the_budget_stop() {
    for (mode, outcome) in [("files-foreign", "unconfirmed"), ("files-budget", "budget")] {
        let t = Test::new();
        t.use_file_transport(false);
        let result = t.focus("run", mode, 2);
        assert_eq!(result["status"], "reconcile");
        assert_eq!(result["attempts"][0]["outcome"], outcome);
        assert!(result["attempts"][0]["tokens"].is_null());
        assert_eq!(result["packages"]["package.quote"]["state"], "pending");
        let prepared = read(t.path("run/local-host/focus.1/prepared.json"));
        let worker = Path::new(prepared["workspace"].as_str().unwrap());
        assert_eq!(
            fs::read(worker.join("discount.rs")).unwrap(),
            fs::read(t.path("source/discount.rs")).unwrap()
        );
    }
}

#[test]
fn app_server_refuses_an_unapproved_effort_before_sending_the_brief() {
    let t = Test::new();
    t.use_checkpoint(true, 6);
    let result = t.focus("run", "app-effort-mismatch", 2);
    assert_eq!(result["attempts"][0]["outcome"], "unavailable");
    assert_eq!(result["attempts"][0]["tokens"], 0);
    assert_eq!(result["packages"]["package.quote"]["state"], "pending");
    assert!(!t.path("calls").exists());
}

#[test]
fn checkpoint_needs_independent_usage_and_approved_files() {
    for mode in [
        "app-unknown",
        "app-underreported",
        "app-extra",
        "app-writer-active",
        "app-repeat",
        "app-no-ack",
    ] {
        let t = Test::new();
        t.use_checkpoint(false, 6);
        let result = t.focus_with("run", mode, 2, true);
        if mode == "app-no-ack" {
            assert_eq!(result["status"], "needs_acceptance");
            assert_eq!(
                fs::read_to_string(t.path("run/interrupts")).unwrap(),
                "interrupt\n"
            );
            continue;
        }
        let launches = if mode == "app-repeat" { 2 } else { 1 };
        assert_eq!(result["status"], "reconcile", "{mode}: {result}");
        assert_eq!(result["packages"]["package.quote"]["state"], "pending");
        assert_eq!(result["attempts"].as_array().unwrap().len(), launches);
        assert_eq!(result["attempts"][launches - 1]["tokens"], Json::Null);
        assert!(!t.path("lead-calls").exists());
        assert_eq!(
            t.focus_with("run", mode, 2, true)["attempts"],
            result["attempts"]
        );
        assert_eq!(
            fs::read_to_string(t.path("calls")).unwrap(),
            "discount\n".repeat(launches)
        );
    }
}

#[test]
fn checkpoint_retry_replays_after_commit_and_rejects_modified_bytes() {
    let t = Test::new();
    t.use_checkpoint(false, 6);
    let first = t.focus("run", "app-budget", 2);
    let hash = first["attempts"][0]["checkpoint"]["revision"]
        .as_str()
        .unwrap()
        .strip_prefix("sha256:")
        .unwrap();
    let retained = t.path(&format!(
        "run/local-host/focus.1/checkpoint-{hash}/files/discount.rs"
    ));
    let original = fs::read(&retained).unwrap();
    let mut ledger = read(t.path("run/focus.json"));
    ledger["attempts"].as_array_mut().unwrap().truncate(1);
    write(t.path("run/focus.json"), &ledger);
    for number in 3..=9 {
        fs::remove_file(t.path(&format!("run/events/{number:06}.json"))).unwrap();
    }
    for attempt in ["focus.2", "focus.3"] {
        fs::remove_dir_all(t.path(&format!("run/local-host/{attempt}"))).unwrap();
    }
    fs::write(t.path("calls"), "discount\n").unwrap();
    assert_eq!(
        t.focus("run", "startup-fails", 2)["status"],
        "preflight_blocked"
    );
    assert!(!t.path("run/events/000003.json").exists());
    fs::write(&retained, "changed after review\n").unwrap();
    assert_eq!(t.focus("run", "app-budget", 2)["status"], "waiting");
    assert_eq!(fs::read_to_string(t.path("calls")).unwrap(), "discount\n");
    fs::write(&retained, original).unwrap();
    let prepared = t.path("run/local-host/focus.1/prepared.json");
    let original = read(&prepared);
    let mut stale = original.clone();
    stale["files"] = json!(["discount.rs", "quote.rs"]);
    write(&prepared, &stale);
    assert_eq!(t.focus("run", "app-budget", 2)["status"], "waiting");
    assert!(!t.path("run/events/000003.json").exists());
    write(&prepared, &original);
    let recovered = t.focus("run", "app-budget", 2);
    assert_eq!(recovered["status"], "needs_acceptance");
    assert_eq!(recovered["spent_tokens"], first["spent_tokens"]);
    assert_eq!(
        read(t.path("run/events/000003.json"))["event"]["idempotency_key"],
        "focus.1.checkpoint-retry"
    );
    assert_eq!(
        fs::read_to_string(t.path("calls")).unwrap(),
        "discount\ndiscount\nquote\n"
    );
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
fn trusted_question_survives_focus_batches_and_withdrawal_stops_resume() {
    let t = Test::configured(false, true);
    let preview = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_gdd"));
        cmd.args(["focus", "preview"])
            .arg(t.model())
            .arg("--run")
            .arg(t.path("run"))
            .arg("--contract")
            .arg(t.path("contract.json"));
        cmd
    };
    assert!(!preview().output().unwrap().status.success());
    let context = t.path("context.json");
    let report = checked(
        preview()
            .arg("--host-context")
            .arg(&context)
            .output()
            .unwrap(),
        0,
    );
    assert_eq!(report["batch"][0]["brief"]["package"], "package.discount");
    assert_eq!(t.focus("preflight", "normal", 0)["status"], "ready");
    let policy = read(t.path("host.json"));
    let mut withdrawn = policy.clone();
    withdrawn["implementation_context"]["trusted_decisions"] = json!([]);
    write(t.path("host.json"), &withdrawn);
    for stage in ["preflight", "run"] {
        assert!(
            !t.focus_command(stage, "normal", false)
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    assert!(!t.path("calls").exists());
    assert!(!t.path("run/focus.json").exists());
    write(t.path("host.json"), &policy);
    let result = t.focus("run", "extra", 2);
    assert_eq!(result["packages"]["package.discount"]["state"], "blocked");
    write(
        t.path("retry.json"),
        &json!({"type":"retry","package":"package.discount",
        "expected_revision":result["workflow_revision"], "idempotency_key":"operator.retry",
        "reason":"The original worker has stopped."}),
    );
    checked(
        t.workflow("event")
            .arg("--run")
            .arg(t.path("run"))
            .arg("--event")
            .arg(t.path("retry.json"))
            .output()
            .unwrap(),
        0,
    );
    let records = read(t.path("model.records.json"));
    let mut revoked = records.clone();
    revoked["records"]["decision.design"]["outcome"] = json!("rejected");
    write(t.path("model.records.json"), &revoked);
    assert!(
        !t.focus_command("run", "manual", false)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(fs::read_to_string(t.path("calls")).unwrap(), "discount\n");
    write(t.path("model.records.json"), &records);
    let resumed = t.focus("run", "manual", 2);
    assert_eq!(resumed["status"], "needs_acceptance");
    assert_eq!(resumed["spent_tokens"], 135);
    assert_eq!(
        fs::read_to_string(t.path("calls")).unwrap(),
        "discount\ndiscount\nquote\n"
    );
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
    let preflight = t.focus("preflight", "normal", 0);
    assert_eq!(preflight["status"], "ready");
    assert_eq!(preflight["completion"]["minimum_attempts"], 2);
    assert_eq!(preflight["completion"]["status"], "no_known_blocker");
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
    assert_eq!(result["completion"]["minimum_attempts"], 0);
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

#[test]
fn review_inputs_stay_private_and_tree_drift_blocks_integration() {
    fn wide() -> Test {
        let t = Test::fixture(false, false, true);
        let mut config = read(t.path("host.json"));
        config["verification_inventory"] = json!({
            "format":"gdd-inventory/0.1","files":["discount.rs","quote.rs"],"trees":["review"]
        });
        write(t.path("host.json"), &config);
        t
    }
    let t = wide();
    fs::write(t.path("source/review/new"), "unreviewed").unwrap();
    let blocked = t.focus("run", "wide", 2);
    assert_eq!(blocked["status"], "preflight_blocked");
    assert!(!t.path("calls").exists());
    fs::remove_file(t.path("source/review/new")).unwrap();
    let result = t.focus("run", "wide", 2);
    assert_eq!(result["status"], "needs_acceptance", "{result}");
    let rev = result["code_revision"]
        .as_str()
        .unwrap()
        .strip_prefix("sha256:")
        .unwrap();
    assert_eq!(
        fs::read_to_string(t.path(&format!("run/local-host/snapshots/{rev}/review/input")))
            .unwrap(),
        "required"
    );
    let t = wide();
    let result = t.focus("run", "drift", 2);
    assert_eq!(
        read(t.path("run/local-host/focus.1/review.json"))["passed"],
        false
    );
    assert_eq!(result["packages"]["package.quote"]["state"], "pending");
    assert_eq!(
        result["packages"]["package.discount"]["state"], "submitted",
        "{result}"
    );
}

#[test]
fn selected_empty_tree_survives_preflight_review_and_integration() {
    let t = Test::new();
    let mut cfg = read(t.path("host.json"));
    cfg["verification_inventory"] = json!({"format":"gdd-inventory/0.1",
        "files":["discount.rs","quote.rs"],"trees":["expected"]});
    write(t.path("host.json"), &cfg);
    assert_eq!(
        t.focus("preflight", "normal", 2)["status"],
        "preflight_blocked"
    );
    assert!(!t.path("calls").exists());
    fs::create_dir(t.path("source/expected")).unwrap();
    assert_eq!(t.focus("preflight", "normal", 0)["status"], "ready");
    let result = t.focus("run", "normal", 2);
    assert_eq!(result["status"], "needs_acceptance", "{result}");
    let rev = result["code_revision"]
        .as_str()
        .unwrap()
        .strip_prefix("sha256:")
        .unwrap();
    assert!(
        t.path(&format!("run/local-host/snapshots/{rev}/expected"))
            .is_dir()
    );
}

#[test]
fn changed_review_input_cannot_be_restored_by_a_later_command() {
    let t = Test::new();
    let mut cfg = read(t.path("host.json"));
    cfg["verification_inventory"] = json!({"format":"gdd-inventory/0.1",
        "files":["discount.rs","quote.rs"],"trees":[]});
    let original = cfg["review"]["package.discount"][0].clone();
    cfg["review"]["package.discount"] = json!([
        {"id":"prepare","argv":["/bin/sh","-c","cp discount.rs saved && sed 's|n / 2 |n / 10 |g' saved > discount.rs"],"timeout_seconds":10},
        original,
        {"id":"cleanup","argv":["/bin/sh","-c","mv saved discount.rs"],"timeout_seconds":10}
    ]);
    write(t.path("host.json"), &cfg);
    let result = t.focus("run", "wrong", 2);
    let record = read(t.path("run/local-host/focus.1/review.json"));
    assert_eq!(record["passed"], false);
    assert_eq!(record["checks"].as_array().unwrap().len(), 1);
    assert_eq!(record["checks"][0]["input_unchanged"], false);
    assert_eq!(result["packages"]["package.discount"]["state"], "submitted");
    assert_eq!(result["packages"]["package.quote"]["state"], "pending");
}

#[test]
fn startup_drift_stops_the_next_probe_before_any_reservation() {
    for command in [
        "echo substituted > discount.rs",
        "chmod +x discount.rs",
        "rm discount.rs",
    ] {
        let t = Test::new();
        let mut cfg = read(t.path("host.json"));
        cfg["verification_inventory"] =
            json!({"format":"gdd-inventory/0.1","files":["discount.rs","quote.rs"],"trees":[]});
        cfg["startup"] = json!([
            {"id":"setup","argv":["/bin/sh","-c",command],"timeout_seconds":10},
            {"id":"check","argv":["/bin/sh","-c","touch \"$1\"","probe",t.path("second")],"timeout_seconds":10}
        ]);
        write(t.path("host.json"), &cfg);
        let response = t.focus("run", "normal", 2);
        assert_eq!(response["status"], "preflight_blocked");
        let probe = response["preflight"]["checks"]
            .as_array()
            .unwrap()
            .last()
            .unwrap();
        assert_eq!(probe["id"], "setup");
        assert_eq!(probe["status"], "fail");
        assert!(!t.path("second").exists());
        assert!(!t.path("calls").exists());
        assert!(!t.path("run/focus.json").exists());
        assert_eq!(fs::read_dir(t.path("run/events")).unwrap().count(), 0);
    }
}

fn with_findings(items: Json) -> Test {
    let t = Test::new();
    let mut policy = read(t.path("host.json"));
    policy["review"]["package.discount"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id":"review","findings":true,"timeout_seconds":10,
            "argv":["/usr/bin/printf","%s",items.to_string()]
        }));
    write(t.path("host.json"), &policy);
    t
}

#[test]
fn five_improvements_and_a_feature_proposal_stay_in_the_receipt() {
    let improvements: Vec<_> = (0..5)
        .map(|i| json!({"kind":"improvement","summary":format!("Idea {i}")}))
        .collect();
    for items in [
        json!(improvements),
        json!([{"kind":"proposal","summary":"Add shipping"}]),
    ] {
        let t = with_findings(items.clone());
        let result = t.focus("run", "normal", 2);
        assert_eq!(result["status"], "needs_acceptance");
        assert_eq!(result["packages"].as_object().unwrap().len(), 2);
        assert_eq!(
            fs::read_to_string(t.path("calls")).unwrap(),
            "discount\nquote\n"
        );
        let receipt = read(t.path("run/local-host/focus.1/review.json"));
        assert_eq!(receipt["checks"][1]["disposition"], "backlog");
        assert_eq!(receipt["checks"][1]["result"]["stdout"], items.to_string());
    }
}

#[test]
fn repeated_blockers_risks_and_waivers_cannot_start_more_work() {
    for (item, expected) in [
        (
            json!({"kind":"blocker","check":"check.demo.all","observation":"Wrong total","consequence":"Overcharge"}),
            "blocked",
        ),
        (
            json!({"kind":"risk","summary":"Rounding policy unresolved"}),
            "decision",
        ),
        (
            json!({"kind":"proposal","summary":"Skip checks","waive":"check.demo.all"}),
            "invalid",
        ),
        (
            json!({"kind":"blocker","check":"other","observation":"A","consequence":"B"}),
            "invalid",
        ),
    ] {
        let t = with_findings(json!([item]));
        for _ in 0..2 {
            let r = t.focus_with("run", "normal", 2, true);
            assert_eq!(r["packages"]["package.discount"]["state"], "submitted");
            assert_eq!(r["packages"]["package.quote"]["state"], "pending");
            assert_eq!(r["attempts"].as_array().unwrap().len(), 1);
            assert!(!t.path("lead-calls").exists());
        }
        let receipt = read(t.path("run/local-host/focus.1/review.json"));
        assert_eq!(receipt["checks"][1]["disposition"], expected);
        assert_eq!(receipt["passed"], false);
    }
}

#[test]
fn advice_cannot_waive_a_failed_required_check() {
    let t = with_findings(json!([{"kind":"improvement","summary":"Ship anyway"}]));
    let r = t.focus("run", "wrong", 2);
    assert_eq!(r["packages"]["package.quote"]["state"], "pending");
    assert_eq!(
        read(t.path("run/local-host/focus.1/review.json"))["passed"],
        false
    );
}
