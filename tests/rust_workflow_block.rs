//! Exercise the host boundary through separate processes. The quote fixture
//! supplies reviewed inputs, integration receipts and a stable dependency DAG.
use serde_json::{Value as Json, json};
use std::io::{BufRead, BufReader};
use std::process::Stdio;
use std::{fs, path::Path, process::Command};

const FIXTURE: &str = "examples/agent-native";

fn read(path: impl AsRef<Path>) -> Json {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn archived(number: usize) -> Json {
    read(format!("{FIXTURE}/native-run/events/{number:06}.json"))["event"].take()
}

struct Host {
    root: tempfile::TempDir,
    context: Json,
    revision: Json,
}

impl Host {
    fn new() -> Self {
        let mut host = Self {
            root: tempfile::tempdir().unwrap(),
            context: read(format!("{FIXTURE}/host.implementation.json")),
            revision: Json::Null,
        };
        let result = host.cli(
            &["workflow", "create"],
            &["--plan", "workflow.plan.json"],
            true,
        );
        host.revision = result["revision"].clone();
        assert_eq!(
            result["available_packages"],
            json!(["package.discount", "package.tax"])
        );
        host
    }

    fn cli(&self, command: &[&str], args: &[&str], success: bool) -> Json {
        let run = self.root.path().join("run");
        let output = Command::new(env!("CARGO_BIN_EXE_gdd"))
            .current_dir(FIXTURE)
            .args(command)
            .arg("model.gdd.json")
            .arg("--run")
            .arg(run)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.success(), success, "{output:?}");
        if !success {
            return Json::Null;
        }
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn send(&mut self, mut event: Json, success: bool) -> Json {
        let root = self.root.path();
        let event_path = root.join("event.json");
        let host_path = root.join("context.json");
        event["expected_revision"] = self.revision.clone();
        let host = match event["type"].as_str().unwrap() {
            "accept" => read(format!("{FIXTURE}/host.acceptance.json")),
            "integrate" => {
                self.context["code_revision"] = event["code_revision"].clone();
                self.context.clone()
            }
            "dispatch" => self.context.clone(),
            _ => Json::Null,
        };
        fs::write(&event_path, event.to_string()).unwrap();
        fs::write(&host_path, host.to_string()).unwrap();
        let mut args = vec!["--event", event_path.to_str().unwrap()];
        if !host.is_null() {
            args.extend(["--host-context", host_path.to_str().unwrap()]);
        }
        let result = self.cli(&["workflow", "event"], &args, success);
        if success {
            assert_eq!(result["applied"], true);
            assert_eq!(!result["artifact"].is_null(), event["type"] == "dispatch");
            self.revision = result["receipt"]["revision"].clone();
        } else {
            assert_eq!(
                self.cli(&["workflow", "status"], &[], true)["revision"],
                self.revision
            );
        }
        result
    }
}

fn block() -> Json {
    json!({"type":"block","idempotency_key":"stop.discount","package":"package.discount",
        "attempt":"native.discount.1","check":"check.demo.all","reason":"policy"})
}

// A log collector can reconnect at any point. Each line is a complete snapshot.
fn watch_once(host: &Host) -> gdd::work_overview::WorkOverview {
    let mut child = Command::new(env!("CARGO_BIN_EXE_gdd"))
        .current_dir(FIXTURE)
        .args(["work", "model.gdd.json", "--watch", "--run"])
        .arg(host.root.path().join("run"))
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let out = child.stdout.take().unwrap();
    let (send, receive) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        let _ = send.send(BufReader::new(out).lines().next());
    });
    let result = receive.recv_timeout(std::time::Duration::from_secs(10));
    let _ = child.kill();
    child.wait().unwrap();
    reader.join().unwrap();
    let line = result.unwrap().expect("expected a work snapshot").unwrap();
    let snapshot: gdd::work_overview::WorkOverview = serde_json::from_str(&line).unwrap();
    assert_eq!(snapshot.run_revision, host.revision);
    let head = fs::read_dir(host.root.path().join("run/events"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|s| s == "json"))
        .max()
        .unwrap();
    assert_eq!(snapshot.run_revision, read(head)["revision"]);
    snapshot
}

#[test]
fn blocked_attempt_survives_restart_and_only_holds_its_successors() {
    let mut host = Host::new();
    host.send(archived(1), true);
    let response = host.send(block(), true);
    assert_eq!(response["state"]["status"], "active");
    let package = &response["state"]["packages"]["package.discount"];
    assert_eq!(package["status"], "blocked");
    assert_eq!(
        package["block"],
        json!({"reason":"policy","check":"check.demo.all"})
    );
    assert!(package.get("result").is_none());
    let saved = read(host.root.path().join("run/events/000002.json"));
    assert_eq!(response["receipt"], saved);
    let head = saved["previous_revision"].as_str().unwrap();
    let mut args = [
        "--package",
        "package.discount",
        "--attempt",
        "native.discount.1",
        "--reason",
        "policy",
        "--expected-revision",
        head,
        "--idempotency-key",
        "stop.discount",
        "--check",
        "check.demo.all",
    ];
    let shortcut = host.cli(&["workflow", "block"], &args, true);
    assert_eq!(shortcut["replayed"], true);
    assert_eq!(shortcut["receipt"], saved);
    args[9] = "stale";
    host.cli(&["workflow", "block"], &args, false);
    let retry_path = host.root.path().join("event.json");
    let replay = host.cli(
        &["workflow", "event"],
        &["--event", retry_path.to_str().unwrap()],
        true,
    );
    assert_eq!(replay["replayed"], true);
    assert_eq!(
        replay["status"]["available_packages"],
        json!(["package.tax"])
    );
    assert!(replay.get("artifact").is_none());
    let overview = host.cli(&["work"], &[], true);
    let discount = &overview["packages"][0];
    assert_eq!(discount["phase"], "blocked");
    assert_eq!(discount["verification"], "UNKNOWN");
    let interrupted = watch_once(&host);
    assert_eq!(interrupted.packages[0].phase, "blocked");
    assert!(!interrupted.acceptance_current);
    assert!(discount["blockers"][0].as_str().unwrap().contains("policy"));
    assert_eq!(overview["packages"][1]["available"], false);
    assert_eq!(overview["packages"][2]["available"], true);
    let status = host.cli(&["status"], &[], true);
    assert_eq!(
        status["workflow"]["state"]["packages"]["package.discount"]["status"],
        "blocked"
    );
    host.send(archived(3), false); // late submission
    host.send(archived(7), false); // serialized successor
    host.send(archived(10), false);
    host.send(archived(2), true);
    host.send(archived(5), true);
    let mut tax = archived(6);
    tax["base_code_revision"] = host.context["code_revision"].clone();
    tax["code_revision"] = json!("tax-first");
    host.send(tax, true);
    let status = host.cli(&["workflow", "status"], &[], true);
    assert_eq!(status["available_packages"], json!([]));
    assert_eq!(
        status["state"]["packages"]["package.tax"]["status"],
        "integrated"
    );
    host.send(
        json!({"type":"retry","idempotency_key":"retry.discount",
        "package":"package.discount","reason":"Host reviewed the independent test environment."}),
        true,
    );
    let mut dispatch = archived(1);
    dispatch["idempotency_key"] = json!("dispatch.replacement");
    host.send(dispatch.clone(), false); // original attempt token remains spent
    dispatch["attempt"] = json!("replacement");
    let next = host.send(dispatch, true);
    assert_eq!(next["artifact"]["base_code_revision"], "tax-first");
    let resumed = watch_once(&host);
    assert_eq!(resumed.packages[0].attempt.as_deref(), Some("replacement"));
    assert!(!resumed.acceptance_current);
    let mut late = block();
    late["idempotency_key"] = json!("late-block");
    host.send(late, false);
    let mut submit = archived(3);
    submit["attempt"] = json!("replacement");
    host.send(submit, true);
    let mut integrate = archived(4);
    integrate["attempt"] = json!("replacement");
    integrate["base_code_revision"] = json!("tax-first");
    integrate["code_revision"] = archived(6)["code_revision"].clone();
    host.send(integrate, true);
    assert_eq!(
        host.cli(&["workflow", "status"], &[], true)["available_packages"],
        json!(["package.quote"])
    );
    for n in 7..=10 {
        host.send(archived(n), true);
    }
    let final_status = host.cli(
        &["workflow", "status"],
        &["--host-context", "host.acceptance.json"],
        true,
    );
    assert_eq!(final_status["acceptance_current"], true);
    // Replaying the same journal without trusted context must not inherit a PASS.
    let untrusted = watch_once(&host);
    assert!(!untrusted.acceptance_current);
    assert!(untrusted.packages.iter().all(|p| p.phase == "integrated"));
    assert_eq!(read(host.root.path().join("run/events/000002.json")), saved);
}

#[test]
fn invalid_blocks_leave_the_head_and_attempt_intact() {
    let mut host = Host::new();
    host.send(block(), false);
    host.send(archived(1), true);
    for (field, invalid) in [
        ("reason", "PASS"),
        ("check", "check.unknown"),
        ("attempt", "old"),
        ("package", "package.tax"),
        ("summary", "private"),
        ("result", "PASS"),
    ] {
        let mut event = block();
        event[field] = json!(invalid);
        host.send(event, false);
    }
    host.send(archived(3), true);
    host.send(block(), false);
}
