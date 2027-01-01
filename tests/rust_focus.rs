//! Run the real CLI against a verified workflow. No provider or Docker daemon required.
use serde_json::{Value as Json, json};
use std::path::Path;
use std::process::{Command, Output};
use std::{ffi::OsStr, fs};

const FIXTURE: &str = "examples/agent-native";

fn policy() -> Json {
    serde_json::from_str(include_str!("../examples/focus/quote.json")).unwrap()
}

fn run_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .current_dir(FIXTURE)
        .args([
            "workflow",
            "create",
            "model.gdd.json",
            "--plan",
            "workflow.plan.json",
            "--run",
        ])
        .arg(dir.path().join("run"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    dir
}

fn focus(dir: &Path, policy: &Json, command: &str) -> Command {
    let p = dir.join("policy.json");
    fs::write(&p, policy.to_string()).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_gdd"));
    c.current_dir(FIXTURE)
        .args(["focus", command, "model.gdd.json", "--run"])
        .arg(dir.join("run"))
        .arg("--contract")
        .arg(p);
    c
}

fn report(result: Output) -> Json {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).unwrap()
}

#[test]
fn the_portable_skill_preview_matches_the_current_cli() {
    let scratch = tempfile::tempdir().unwrap();
    let standalone = Path::new("skills/gdd/references/gdd");
    // The Rust source archive contains the canonical example and guide.
    let assets = if Path::new("Cargo.toml.orig").is_file() {
        Path::new(".")
    } else {
        standalone
    };
    let guide = fs::read_to_string(assets.join("docs/focus.md")).unwrap();
    assert_eq!(
        guide,
        fs::read_to_string("docs/focus.md").unwrap(),
        "Regenerate the bundled Focus guide after changing its source."
    );
    for path in [
        "examples/agent-native/REQUIREMENTS.md",
        "examples/agent-native/model.gdd.json",
        "examples/agent-native/model.records.json",
        "examples/agent-native/workflow.plan.json",
        "examples/focus/quote-docker-codex.json",
    ] {
        let destination = scratch.path().join(path);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(assets.join(path), destination).unwrap();
    }

    let guide = guide.replace("\r\n", "\n");
    let example = guide
        .split_once("<!-- focus-preview-example -->")
        .and_then(|(_, text)| text.split_once("```sh\n"))
        .and_then(|(_, text)| text.split_once("\n```"))
        .expect("The Focus guide needs a runnable preview example.")
        .0;
    let run = scratch.path().join("run");
    let invoke = |line: &str, allowed: [&str; 3]| {
        let args: Vec<_> = line.split_ascii_whitespace().collect();
        assert!(
            args.starts_with(&allowed),
            "Unexpected example command: {line}"
        );
        report(
            Command::new(env!("CARGO_BIN_EXE_gdd"))
                .current_dir(scratch.path().join(FIXTURE))
                .env("PATH", scratch.path())
                .args(args[1..].iter().map(|arg| match *arg {
                    "\"$scratch/run\"" => run.as_os_str(),
                    literal => OsStr::new(literal),
                }))
                .output()
                .unwrap(),
        )
    };
    let steps: Vec<_> = example.lines().collect();
    let [verify, create, preview, work] = steps.as_slice() else {
        panic!("Expected verify, create, preview and work commands in the Focus guide.");
    };
    invoke(verify, ["gdd", "workflow", "verify"]);
    invoke(create, ["gdd", "workflow", "create"]);
    let result = invoke(preview, ["gdd", "focus", "preview"]);
    assert_eq!(result["status"], "ready");
    assert_eq!(result["execution"]["coder"]["mode"], "docker-codex");
    assert_eq!(
        result["execution"]["coder"]["codex_transport"],
        "app-server"
    );
    assert_eq!(result["batch"][0]["brief"]["package"], "package.discount");
    assert_eq!(result["batch"][1]["brief"]["package"], "package.tax");
    assert_eq!(result["packages"]["package.quote"]["state"], "pending");
    assert_eq!(result["attempts"], json!([]));
    let overview = invoke(work, ["gdd", "work", "model.gdd.json"]);
    assert_eq!(overview["format"], "gdd-work-overview/0.1");
    assert_eq!(fs::read_dir(run.join("events")).unwrap().count(), 0);
    assert!(!run.join("focus.json").exists());
}

#[test]
fn preview_keeps_target_and_controls_but_does_not_dispatch() {
    let tmp = run_dir();
    let dir = tmp.path();
    let plan = report(focus(dir, &policy(), "preview").output().unwrap());
    assert_eq!(plan["status"], "ready");
    assert_eq!(plan["batch"].as_array().unwrap().len(), 2);
    let brief = &plan["batch"][0]["brief"];
    assert_eq!(brief["package"], "package.discount");
    assert!(brief["targets"]["action.discount"].is_object());
    assert!(brief["targets"]["action.tax"].is_null());
    assert!(brief["check_plans"]["check.demo.all"]["negative_controls"].is_array());
    let instructions = brief["instructions"].as_str().unwrap();
    assert!(instructions.contains("UNKNOWN"));
    assert!(instructions.contains("simpler"));
    assert_eq!(brief["omitted_nodes"], 15);
    assert!(brief["rules"]["rule.discount_floor"]["rule"]["statement"].is_string());
    assert_eq!(plan["batch"][1]["brief"]["package"], "package.tax");
    assert_eq!(fs::read_dir(dir.join("run/events")).unwrap().count(), 0);
    assert!(!dir.join("run/focus.json").exists());
}

fn read(path: impl AsRef<Path>) -> Json {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn write(path: impl AsRef<Path>, data: &Json) {
    fs::write(path, serde_json::to_vec(data).unwrap()).unwrap()
}

fn stopped(result: Output) -> Json {
    assert_eq!(
        result.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).unwrap()
}

#[test]
fn no_extra_authority_and_no_silent_truncation() {
    let tmp = run_dir();
    let dir = tmp.path();
    let mut p = policy();
    let preview = report(focus(dir, &p, "preview").output().unwrap());
    let bytes = serde_json::to_vec(&preview["batch"][0]["brief"])
        .unwrap()
        .len();
    p["limits"]["max_parallel"] = json!(1);
    p["limits"]["brief_bytes"] = json!(bytes);
    report(focus(dir, &p, "preview").output().unwrap());
    p["limits"]["brief_bytes"] = json!(bytes - 1);
    let mut bad = vec![p];
    let mut p = policy();
    p["queue"].as_array_mut().unwrap().remove(0);
    bad.push(p);
    let mut p = policy();
    p["queue"][0]["package"] = json!("package.quote");
    bad.push(p);
    let mut p = policy();
    p["plan_revision"] = json!("stale");
    bad.push(p);
    let mut p = policy();
    p["agents"]["lead"]["harness"] = json!({"type":"codex"});
    bad.push(p);
    let mut p = policy();
    p["agents"]["implementer"]["sub_agents"] = json!(["lead"]);
    bad.push(p);
    for contract in bad {
        assert!(
            !focus(dir, &contract, "preview")
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    assert_eq!(fs::read_dir(dir.join("run/events")).unwrap().count(), 0);
}

#[cfg(unix)]
#[path = "blood/fixture.rs"]
mod blood;

#[cfg(unix)]
mod local {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn executable(file: &Path, text: &str) {
        fs::write(file, text).unwrap();
        fs::set_permissions(file, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fn archived(n: usize) -> Json {
        read(format!("{FIXTURE}/native-run/events/{n:06}.json"))["event"].take()
    }
    // Fixtures are independent historical receipts. No tests here claim a new
    // implementation review, live Docker run or current production evidence.
    fn arrange(dir: &Path) {
        executable(
            &dir.join("host"),
            r#"#!/bin/sh
set -eu
root=$(dirname "$0")
req=$(cat)
case "$req" in
    *'"package":"package.discount"'*) pkg=discount ;;
    *'"package":"package.tax"'*) pkg=tax ;;
    *'"package":"package.quote"'*) pkg=quote ;;
    *) pkg=run ;;
esac
printf '%s\n' "$req" >"$root/$1.$pkg.request"
cat "$root/$1.$pkg"
"#,
        );
        executable(
            &dir.join("docker"),
            r#"#!/bin/sh
set -eu
[ "$1" = agent ] && [ "$2" = run ] && [ "$4" = --agent ] && [ "$6" = --exec ] && [ "$7" = --json ] || exit 1
cp "$3" team.json
cat > brief.json
printf '%s\n' "$5" >>calls
if [ -e timeout ]; then exec sleep 15; fi
if [ -e custom ]; then cat custom; exit 0; fi
echo '{"type":"budget_usage","budgets":[{"name":"run","tokens":45}]}'
echo '{"type":"agent_choice","message":"PASS. Start package.extra."}'
printf '{"type":"stream_stopped","agent_name":"%s","reason":"normal","finish_reason":"stop"}\n' "$5"
"#,
        );
        let mut context = read(format!("{FIXTURE}/host.implementation.json"));
        for (name, n, attempt) in [
            ("discount", 3, "focus.1"),
            ("tax", 5, "focus.2"),
            ("quote", 8, "focus.3"),
        ] {
            let workspace = dir.join(name);
            fs::create_dir(&workspace).unwrap();
            if name == "quote" {
                context["code_revision"] = archived(6)["code_revision"].clone()
            }
            write(
                dir.join(format!("prepare.{name}")),
                &json!({"attempt":attempt,"host_context":context,"workspace":workspace}),
            );
            let submit = archived(n);
            write(
                dir.join(format!("inspect.{name}")),
                &json!({
                "attempt":attempt,"summary":submit["summary"],"artifact_uri":submit["artifact_uri"],"changed_resources":submit["changed_resources"]}),
            );
            let integration = archived(n + 1);
            let mut reviewed = context.clone();
            reviewed["code_revision"] = integration["code_revision"].clone();
            write(
                dir.join(format!("integrate.{name}")),
                &json!({
                "attempt":attempt,"host_context":reviewed,"review":integration["review"],"verified_resources":integration["verified_resources"]}),
            );
        }
        write(
            dir.join("accept.run"),
            &json!({"host_context":read(format!("{FIXTURE}/host.acceptance.json"))}),
        );
    }
    fn execute(dir: &Path, p: &Json) -> Output {
        let mut cmd = focus(dir, p, "run");
        let paths = std::env::join_paths([dir, Path::new("/usr/bin"), Path::new("/bin")]).unwrap();
        cmd.env("PATH", paths)
            .arg("--host")
            .arg(dir.join("host"))
            .output()
            .unwrap()
    }

    fn codex_contract() -> Json {
        let mut contract = policy();
        contract["runner"] = json!("codex");
        for agent in contract["agents"].as_object_mut().unwrap().values_mut() {
            let agent = agent.as_object_mut().unwrap();
            agent.remove("tools");
            agent.remove("sub_agents");
            agent.insert("model".into(), json!("gpt-6.2-sol"));
            agent.insert("thinking_budget".into(), json!("medium"));
        }
        contract
    }

    #[test]
    fn codex_uses_its_own_meter_and_retains_a_hold_on_restart() {
        for interrupted in [false, true] {
            let tmp = run_dir();
            let d = tmp.path();
            arrange(d);
            fs::remove_file(d.join("docker")).unwrap();
            executable(
                &d.join("codex"),
                r#"#!/bin/sh
set -eu
if [ "$1" = -c ]; then
    case "$2" in features.rollout_budget=*limit_tokens=20000,*) ;; *) exit 70 ;; esac
    test "$3 $4" = 'features list'
    printf '%s\n' 'rollout_budget under development true'
    exit 0
fi
if [ "$1" = sandbox ]; then
    while [ "$1" != -- ]; do shift; done
    shift 5
    printf '%s' "$3" > "$1"
    exit 0
fi
[ "$1" = exec ]
printf '%s\n' "$@" >args
cat >brief.json
printf '%s\n' codex >>calls
printf '%s\n' '{"type":"turn.started"}'
[ "$(basename "$PWD")" != discount ] || [ ! -f ../stop ] || exec sleep 15
printf '%s\n' '{"type":"turn.completed","usage":{"input_tokens":38,"cached_input_tokens":24,"output_tokens":7}}'
"#,
            );
            let mut contract = codex_contract();
            if interrupted {
                fs::write(d.join("stop"), "").unwrap();
                contract["limits"]["attempt_seconds"] = json!(1);
            }
            let result = if interrupted {
                stopped(execute(d, &contract))
            } else {
                report(execute(d, &contract))
            };
            let args = fs::read_to_string(d.join("discount/args")).unwrap();
            for line in [
                "--ephemeral",
                "--json",
                "workspace-write",
                "gpt-6.2-sol",
                "model_reasoning_effort=\"medium\"",
            ] {
                assert!(args.lines().any(|arg| arg == line), "missing {line}");
            }
            assert!(args.lines().any(|arg| {
                arg.starts_with(
                    "features.rollout_budget={enabled=true,enforce_limit=true,limit_tokens=20000,",
                )
            }));
            let meter = monitor(d).focus.unwrap();
            if interrupted {
                assert_eq!(result["status"], "reconcile");
                assert_eq!((meter.settled_tokens, meter.held_tokens), (45, 20000));
                assert_eq!(result["packages"]["package.discount"]["state"], "blocked");
                assert_eq!(result["packages"]["package.tax"]["state"], "integrated");
                assert_eq!(result["packages"]["package.quote"]["state"], "pending");
                assert_eq!(stopped(execute(d, &contract))["status"], "reconcile");
                assert_eq!(calls(d), 2);
            } else {
                assert_eq!(result["status"], "accepted");
                assert_eq!(meter.settled_tokens, 135);
                assert_eq!(
                    result["attempts"][0]["codex_usage"],
                    json!({
                        "uncached_input_tokens":14,"cached_input_tokens":24,"output_tokens":7
                    })
                );
                assert_eq!(calls(d), 3);
                assert_eq!(
                    stopped(execute(d, &contract))["status"],
                    "accepted_recorded"
                );
                assert_eq!(calls(d), 3);
            }
        }
    }
    fn calls(dir: &Path) -> usize {
        ["discount", "tax", "quote"]
            .iter()
            .map(|name| {
                fs::read_to_string(dir.join(name).join("calls"))
                    .unwrap_or_default()
                    .lines()
                    .count()
            })
            .sum()
    }

    fn monitor(dir: &Path) -> gdd::work_overview::Progress {
        gdd::work_overview::work_report(
            &Path::new(FIXTURE).join("model.gdd.json"),
            &dir.join("run"),
            None,
        )
        .unwrap()
        .progress
        .unwrap()
    }
    #[test]
    fn two_writers_then_one_dependent_and_no_replay() {
        let tmp = run_dir();
        let d = tmp.path();
        arrange(d);
        let mut policy = policy();
        policy["agents"]["lead"]["model"] = json!("chatgpt/gpt-6.2-sol");
        policy["agents"]["lead"]["thinking_budget"] = json!("medium");
        let r = report(execute(d, &policy));
        assert_eq!(r["status"], "accepted");
        assert_eq!(r["acceptance_current"], true);
        assert_eq!(r["spent_tokens"], 135);
        let meter = monitor(d).focus.unwrap();
        assert_eq!(
            (meter.settled_tokens, meter.total_tokens, meter.held_tokens),
            (135, 90000, 0)
        );
        assert_eq!(meter.agents["package.quote"], "lead");
        assert_eq!(calls(d), 3);
        assert_eq!(fs::read_dir(d.join("run/events")).unwrap().count(), 10);
        let discount = read(d.join("discount/brief.json"));
        let tax = read(d.join("tax/brief.json"));
        assert_eq!(discount["base_code_revision"], tax["base_code_revision"]);
        assert_eq!(
            read(d.join("integrate.tax.request"))["code_revision"],
            archived(4)["code_revision"]
        );
        assert_eq!(
            read(d.join("quote/brief.json"))["base_code_revision"],
            archived(6)["code_revision"]
        );
        let team = read(d.join("quote/team.json"));
        assert_eq!(team["agents"]["lead"]["model"], "gdd-lead");
        assert_eq!(
            team["models"],
            json!({"gdd-lead": {
                "provider": "chatgpt", "model": "gpt-6.2-sol", "thinking_budget": "medium"
            }})
        );
        let permissions = team["permissions"]["allow"].as_array().unwrap();
        assert!(permissions.contains(&json!("transfer_task")));
        assert!(permissions.contains(&json!("edit_file:path=quote_demo/quote.py")));
        assert!(!permissions.contains(&json!("write_file:path=quote_demo/tax.py")));
        let worker = read(d.join("discount/team.json"));
        assert!(worker.get("models").is_none());
        assert_eq!(worker["agents"].as_object().unwrap().len(), 1);
        assert_eq!(
            worker["agents"]["implementer"]["toolsets"],
            json!([{"type":"file","allow_list":["."]}])
        );
        assert_eq!(team["budget"]["max_tokens"], 20000);
        assert_eq!(team["agents"]["lead"]["sub_agents"], json!(["implementer"]));
        assert_eq!(team["agents"]["lead"]["max_iterations"], 8);
        let replay = stopped(execute(d, &policy));
        assert_eq!(replay["status"], "accepted_recorded");
        assert_eq!(replay["batch"], json!([]));
        assert_eq!(fs::read_dir(d.join("run/events")).unwrap().count(), 10);
        assert_eq!(calls(d), 3);
    }

    #[test]
    fn blood_witness_holds_only_dependent_work() {
        let tmp = run_dir();
        let d = tmp.path();
        arrange(d);
        let approved = blood::sample(d, json!({"kind":"test","name":blood::NAME}), blood::named());
        blood::read(d, &approved, 0);
        let c = blood::sample(d, blood::ban(), blood::calls());
        let report = blood::read(d, &c, 1);
        if report["result"] != "PASS" {
            write(
                d.join("inspect.discount"),
                &json!({"attempt":"focus.1","block":"policy"}),
            );
        }
        let r = stopped(execute(d, &policy()));
        assert_eq!(
            r["packages"]["package.discount"]["block"]["reason"],
            "policy"
        );
        assert_eq!(r["packages"]["package.tax"]["state"], "integrated");
        assert_eq!(r["packages"]["package.quote"]["state"], "pending");
        blood::price(d, 41);
        blood::read(d, &c, 2);
        assert_eq!(stopped(execute(d, &policy()))["status"], "waiting");
        assert_eq!(calls(d), 2);
    }

    #[test]
    fn a_policy_block_preserves_independent_progress_and_cannot_repeat() {
        let tmp = run_dir();
        let d = tmp.path();
        arrange(d);
        write(
            d.join("inspect.discount"),
            &json!({"attempt":"focus.1","block":"policy"}),
        );
        let r = stopped(execute(d, &policy()));
        assert_eq!(r["status"], "waiting");
        assert_eq!(
            r["packages"]["package.discount"]["block"]["reason"],
            "policy"
        );
        assert_eq!(r["packages"]["package.tax"]["state"], "integrated");
        assert_eq!(r["packages"]["package.quote"]["state"], "pending");
        let counts = monitor(d).packages;
        assert_eq!(
            (counts.blocked, counts.waiting, counts.integrated),
            (1, 1, 1)
        );
        assert_eq!(stopped(execute(d, &policy()))["status"], "waiting");
        assert_eq!(calls(d), 2);
        let mut p = policy();
        p["limits"]["total_tokens"] = json!(100000);
        assert!(!execute(d, &p).status.success());
        fs::remove_file(d.join("run/focus.json")).unwrap();
        assert!(!execute(d, &policy()).status.success());
        assert_eq!(calls(d), 2);
    }

    #[test]
    fn a_reviewed_retry_needs_new_authority_and_cannot_reuse_an_old_result() {
        let tmp = run_dir();
        let d = tmp.path();
        arrange(d);
        write(
            d.join("inspect.discount"),
            &json!({"attempt":"focus.1","block":"needs-review"}),
        );
        let r = stopped(execute(d, &policy()));
        let retry = json!({"type":"retry","expected_revision":r["workflow_revision"],"idempotency_key":"retry.discount",
            "package":"package.discount","reason":"The host reviewed the previous result and repaired the fixture."});
        let event = gdd::input::parse_json(&retry.to_string()).unwrap();
        let m = Path::new(FIXTURE).join("model.gdd.json");
        assert!(
            gdd::workflow_run::advance_run(&m, &d.join("run"), &event, None)
                .unwrap()
                .applied
        );
        let mut next = read(d.join("prepare.discount"));
        next["attempt"] = json!("focus.3");
        next["host_context"]["code_revision"] = r["code_revision"].clone();
        write(d.join("prepare.discount"), &next);
        assert!(!execute(d, &policy()).status.success());
        assert_eq!(calls(d), 2);
        next["reviewed_attempt"] = json!("focus.1");
        write(d.join("prepare.discount"), &next);
        let output = execute(d, &policy());
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("stale host response"));
        assert_eq!(calls(d), 3);
        assert!(!d.join("integrate.discount.request").exists());
        assert_eq!(stopped(execute(d, &policy()))["status"], "waiting");
        assert_eq!(calls(d), 3);
    }

    #[test]
    fn shared_budget_survives_restart_and_charges_the_full_overrun() {
        for (charged, remaining, over) in [(45, 55, 0), (110, 0, 10)] {
            let tmp = run_dir();
            let d = tmp.path();
            arrange(d);
            let mut p = policy();
            p["limits"]["total_tokens"] = json!(100);
            p["limits"]["tokens_per_attempt"] = json!(60);
            let preview = report(focus(d, &p, "preview").output().unwrap());
            assert_eq!(preview["batch"].as_array().unwrap().len(), 1);
            let usage = json!({"type":"budget_usage","budgets":[{"name":"run","tokens":charged}]});
            let end = json!({"type":"stream_stopped","agent_name":"implementer","reason":"normal","finish_reason":"stop"});
            fs::write(d.join("discount/custom"), format!("{usage}\n{end}")).unwrap();
            for _ in 0..2 {
                let r = stopped(execute(d, &p));
                assert_eq!(r["status"], "budget");
                assert_eq!(r["acceptance_current"], false);
                assert_eq!(r["batch"], json!([]));
                assert_eq!(r["remaining_tokens"], remaining);
                assert_eq!(r["overrun_tokens"], over);
            }
            assert_eq!(calls(d), 1);
            assert_eq!(d.join("inspect.discount.request").exists(), over == 0);
        }
    }

    #[test]
    fn crash_on_either_side_of_dispatch_keeps_the_reservation() {
        let tmp = run_dir();
        let d = tmp.path();
        arrange(d);
        let p = policy();
        let first = report(focus(d, &p, "preview").output().unwrap());
        let assigned = &first["batch"][0]["brief"];
        let deadline = first["deadline_ms"].as_u64().unwrap();
        let dir = d.join("run");
        // Model the last durable write before dispatch and then the first
        // published receipt. Both states must inhibit a replacement process.
        let ledger = json!({
            "contract_revision":first["contract_revision"],
            "host_sha256":gdd::sha256(&fs::read(d.join("host")).unwrap()),
            "started_ms":deadline-p["limits"]["total_seconds"].as_u64().unwrap()*1000,
            "deadline_ms":deadline,
            "attempts":[{"id":assigned["attempt"],"package":assigned["package"],
                "reserved":p["limits"]["tokens_per_attempt"],"tokens":null,"outcome":"reserved"}]
        });
        write(dir.join("focus.json"), &ledger);
        assert_eq!(stopped(execute(d, &p))["status"], "reconcile");
        let dispatch = json!({"type":"dispatch","package":assigned["package"],
            "attempt":assigned["attempt"],"idempotency_key":"focus.1.dispatch",
            "expected_revision":first["workflow_revision"]});
        let event = gdd::input::parse_json(&dispatch.to_string()).unwrap();
        let host = gdd::input::parse_json(include_str!(
            "../examples/agent-native/host.implementation.json"
        ))
        .unwrap();
        let model = Path::new(FIXTURE).join("model.gdd.json");
        assert!(
            gdd::workflow_run::advance_run(&model, &dir, &event, Some(&host))
                .unwrap()
                .applied
        );
        assert_eq!(stopped(execute(d, &p))["status"], "reconcile");
        assert_eq!(calls(d), 0);
        assert_eq!(read(dir.join("focus.json")), ledger);
    }

    #[test]
    fn no_replacement_after_a_timeout_or_unknown_usage() {
        for file in ["timeout", "custom"] {
            let tmp = run_dir();
            let d = tmp.path();
            arrange(d);
            let mut p = policy();
            p["limits"]["max_parallel"] = json!(1);
            p["limits"]["attempt_seconds"] = json!(1);
            write(
                d.join("discount").join(file),
                &json!({"type":"stream_stopped","agent_name":"implementer","reason":"normal"}),
            );
            for _ in 0..2 {
                let r = stopped(execute(d, &p));
                assert_eq!(r["status"], "reconcile");
                assert_eq!(r["spent_tokens"], Json::Null);
                assert_eq!(r["remaining_tokens"], Json::Null);
            }
            assert_eq!(calls(d), 1);
            assert!(!d.join("inspect.discount.request").exists());
            let meter = monitor(d).focus.unwrap();
            assert_eq!(meter.status, "reconcile");
            assert_eq!(meter.held_tokens, 20000);
            let mut ledger = read(d.join("run/focus.json"));
            ledger["allocation"]["plan_revision"] = json!("foreign");
            write(d.join("run/focus.json"), &ledger);
            let p = monitor(d);
            assert!(p.focus.is_none() && p.focus_error.is_some());
        }
    }

    #[test]
    fn concurrent_owners_and_shared_workspaces_cannot_dispatch() {
        let tmp = run_dir();
        let d = tmp.path();
        arrange(d);
        let lock = fs::File::create(d.join("run/.focus.lock")).unwrap();
        lock.try_lock().unwrap();
        assert!(!execute(d, &policy()).status.success());
        drop(lock);
        let mut tax = read(d.join("prepare.tax"));
        tax["workspace"] = json!(d.join("discount"));
        write(d.join("prepare.tax"), &tax);
        assert!(!execute(d, &policy()).status.success());
        tax["workspace"] = json!(d.join("tax"));
        tax["host_context"] = Json::Null;
        write(d.join("prepare.tax"), &tax);
        // Even a valid inspection context cannot replace a missing prepare reply.
        let paths = std::env::join_paths([d, Path::new("/usr/bin"), Path::new("/bin")]).unwrap();
        let failed = focus(d, &policy(), "run")
            .env("PATH", paths)
            .arg("--host")
            .arg(d.join("host"))
            .args(["--host-context", "host.implementation.json"])
            .output()
            .unwrap();
        assert!(!failed.status.success());
        assert!(String::from_utf8_lossy(&failed.stderr).contains("did not authorize dispatch"));
        assert_eq!(calls(d), 0);
    }

    #[test]
    fn an_unreviewed_submission_does_not_release_successors() {
        let tmp = run_dir();
        let d = tmp.path();
        arrange(d);
        write(
            d.join("integrate.discount"),
            &json!({"attempt":"focus.1","review":{"verdict":"UNKNOWN"}}),
        );
        let r = stopped(execute(d, &policy()));
        assert_eq!(r["packages"]["package.discount"]["state"], "submitted");
        assert_eq!(r["packages"]["package.quote"]["state"], "pending");
        assert_eq!(calls(d), 2);
    }

    #[test]
    fn changed_paths_and_current_evidence_are_independent_gates() {
        let tmp = run_dir();
        let d = tmp.path();
        arrange(d);
        let mut observation = read(d.join("inspect.discount"));
        observation["changed_resources"] = json!(["quote_demo/tax.py"]);
        write(d.join("inspect.discount"), &observation);
        assert!(!execute(d, &policy()).status.success());
        assert!(!d.join("integrate.discount.request").exists());
        let tmp = run_dir();
        let d = tmp.path();
        arrange(d);
        let mut evidence = read(d.join("accept.run"));
        evidence["host_context"]["code_revision"] = archived(4)["code_revision"].clone();
        write(d.join("accept.run"), &evidence);
        assert_eq!(stopped(execute(d, &policy()))["status"], "needs_acceptance");
        assert_eq!(calls(d), 3);
        write(
            d.join("accept.run"),
            &json!({"host_context":read(format!("{FIXTURE}/host.acceptance.json"))}),
        );
        assert_eq!(report(execute(d, &policy()))["status"], "accepted");
        assert_eq!(calls(d), 3);
        write(
            d.join("acceptance-context.json"),
            &read(format!("{FIXTURE}/host.acceptance.json")),
        );
        let strict = stopped(
            Command::new(env!("CARGO_BIN_EXE_gdd"))
                .current_dir(FIXTURE)
                .args([
                    "pdd",
                    "model.gdd.json",
                    "--scope",
                    "action.quote",
                    "--require-evidence",
                    "--host-context",
                ])
                .arg(d.join("acceptance-context.json"))
                .output()
                .unwrap(),
        );
        assert_eq!(strict["implementation"], "PASS");
        assert_eq!(strict["evidence_gate"], "UNKNOWN");
        assert!(!strict["gaps"].as_array().unwrap().is_empty());
    }
}

#[test]
fn the_ideal_model_maps_every_promise_and_does_not_attest_itself() {
    let model = "verification/execution/gdd.json";
    let mut pdd = Command::new(env!("CARGO_BIN_EXE_gdd"));
    pdd.args(["pdd", model, "--require-evidence"]);
    let expected = [
        "mandate",
        "next",
        "brief",
        "reserve",
        "dispatch",
        "settle",
        "advance",
        "preflight",
        "repair",
        "observe",
    ];
    for id in expected {
        pdd.arg("--scope").arg(format!("action.{id}"));
    }
    let strict = stopped(pdd.output().unwrap());
    assert_eq!(strict["model"], "PASS");
    assert_eq!(strict["readiness"], "PASS");
    assert_eq!(strict["evidence_gate"], "UNKNOWN");
    assert_eq!(strict["gaps"], json!([]));
    let actions = strict["actions"].as_array().unwrap();
    assert_eq!(actions.len(), expected.len());
    for a in actions {
        assert_eq!(a["verification_level"], "defensive");
        let expected = if a["id"] == "action.preflight" { 3 } else { 2 };
        assert_eq!(
            a["contract"]["postconditions"].as_array().unwrap().len(),
            expected
        );
        assert_eq!(a["unmapped"], json!([]));
    }
    for id in expected {
        let rule = format!("rule.{id}");
        let check = format!("check.{id}");
        let obligation = strict["obligations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|obligation| obligation["rule"] == rule)
            .unwrap_or_else(|| panic!("Missing obligation for {rule}"));
        assert_eq!(obligation["plan_id"], check, "{obligation}");
        assert_eq!(obligation["plan"]["spec_revision"], strict["spec_revision"]);
        assert_eq!(
            obligation["assessment"]["result"], "UNKNOWN",
            "{obligation}"
        );
    }
    assert_eq!(
        strict["obligations"].as_array().unwrap().len(),
        expected.len()
    );
    let gaps = report(
        Command::new(env!("CARGO_BIN_EXE_gdd"))
            .args(["gaps", model, "--check"])
            .output()
            .unwrap(),
    );
    assert_eq!(gaps["findings"], json!([]));
    assert!(
        Command::new(env!("CARGO_BIN_EXE_gdd"))
            .args(["wiki", model, "--check"])
            .output()
            .unwrap()
            .status
            .success()
    );
}

#[test]
fn preview_distinguishes_start_from_completion() {
    let scratch = run_dir();
    let preview = |p: &Json| report(focus(scratch.path(), p, "preview").output().unwrap());
    let mut p = policy();
    p["limits"]["max_attempts"] = json!(1);
    let short = preview(&p);
    assert_eq!(short["status"], "ready");
    assert_eq!(short["completion"]["minimum_attempts"], 3);
    assert_eq!(short["completion"]["attempt_shortfall"], 2);
    assert_eq!(short["completion"]["status"], "blocked");
    p["limits"]["max_attempts"] = json!(3);
    p["limits"]["total_tokens"] = json!(60000);
    let enough = preview(&p);
    assert_eq!(enough["completion"]["status"], "no_known_blocker");
    assert_eq!(enough["completion"]["attempt_shortfall"], 0);
    p["limits"]["total_tokens"] = json!(20000);
    let tight = preview(&p);
    assert_eq!(tight["completion"]["status"], "at_risk");
    assert_eq!(tight["completion"]["reservation_shortfall_tokens"], 40000);
    // Find a byte boundary independently using the emitted briefs.
    let briefs = enough["batch"].as_array().unwrap();
    let bytes = |i: usize| serde_json::to_vec(&briefs[i]["brief"]).unwrap().len();
    assert_ne!(bytes(0), bytes(1));
    let large = usize::from(bytes(1) > bytes(0));
    p["queue"].as_array_mut().unwrap().swap(large, 1);
    p["limits"]["brief_bytes"] = json!(bytes(large) - 1);
    let late = preview(&p);
    assert_eq!(late["status"], "ready");
    assert_eq!(late["completion"]["status"], "blocked");
    assert!(
        late["completion"]["oversized_briefs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|b| b["package"] == p["queue"][1]["package"] && b["bytes"] == bytes(large))
    );
    assert_eq!(late["attempts"], json!([]));
}

#[test]
fn supervised_briefs_require_a_current_dispatch_and_cannot_take_over_focus() {
    let dir = run_dir();
    let run = dir.path().join("run");
    let preview = report(focus(dir.path(), &policy(), "preview").output().unwrap());
    let expected = &preview["batch"][0]["brief"];
    let package = expected["package"].as_str().unwrap();
    let attempt = expected["attempt"].as_str().unwrap();
    let model = Path::new(FIXTURE).join("model.gdd.json");
    let read = |file: &Path, id: &str, size: &str| {
        Command::new(env!("CARGO_BIN_EXE_gdd"))
            .args(["focus", "brief"])
            .arg(file)
            .arg("--run")
            .arg(&run)
            .args(["--package", package, "--attempt", id, "--brief-bytes", size])
            .output()
            .unwrap()
    };
    assert!(!read(&model, attempt, "32000").status.success());
    let dispatch = json!({"type":"dispatch","package":package,
        "attempt":attempt,"idempotency_key":"lead.dispatch",
        "expected_revision":preview["workflow_revision"]});
    let event = gdd::input::parse_json(&dispatch.to_string()).unwrap();
    let host = gdd::input::parse_json(include_str!(
        "../examples/agent-native/host.implementation.json"
    ))
    .unwrap();
    assert!(
        gdd::workflow_run::advance_run(&model, &run, &event, Some(&host))
            .unwrap()
            .applied
    );
    let revision = || {
        gdd::workflow_run::load_journal(&run)
            .unwrap()
            .revision()
            .to_owned()
    };
    let before = revision();
    assert_eq!(&report(read(&model, attempt, "32000")), expected);
    assert!(!read(&model, "other", "32000").status.success());
    assert!(!read(&model, attempt, "1").status.success());
    assert!(
        !read(
            Path::new("verification/architecture/gdd.json"),
            attempt,
            "32000"
        )
        .status
        .success()
    );
    let ledger = run.join("focus.json");
    assert!(!ledger.exists());
    fs::write(&ledger, b"preserve").unwrap();
    assert!(!read(&model, attempt, "32000").status.success());
    assert_eq!(fs::read(&ledger).unwrap(), b"preserve");
    assert_eq!(revision(), before);
}
