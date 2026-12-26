//! Observe local execution prerequisites without starting a model or exposing CLI output.
use super::contract::{CodexHarness, CodexTransport};
use super::{Json, Path, invalid, io, json, parse};
use crate::host::process::{Execution, collect_group};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

pub fn capabilities() -> Json {
    json!({
        "contract_format":"gdd-focus/0.1",
        "doctor_command":"gdd focus doctor --format json",
        "supervised_brief":"gdd focus brief MODEL --run RUN --package PACKAGE --attempt ATTEMPT",
        "codex_transport_field":"codex_transport",
        "codex_transports":["exec", "app-server", "app-server-files"],
        "codex_file_transport":{
            "id":"app-server-files","worker_shell":false,"workspace_access":"package-file-tools",
            "requires":"Codex App Server on Unix with an approved workspace supervisor",
            "checks":"The host runs the approved independent checks."
        },
        "checkpoint_policy_field":"checkpoint_review",
        "completion_field":"completion",
        "snapshot_reads_field":"snapshot_reads",
        "acceptance_implementation_policy_field":"implementation_policy",
        "readiness_context":{"preview":"--host-context","external_host":"--host-context",
            "local_host_policy":"implementation_context","grants_dispatch":false},
        "routes":[
            {"id":"docker-native","runner":"docker","authentication":"Docker Agent model provider",
                "model_field":"agents.<name>.model","model_syntax":"provider/model",
                "effort_field":"agents.<name>.thinking_budget",
                "token_accounting":"docker-run-counter","token_enforcement":"docker-run-budget",
                "native_tool_permissions":true,"hard_token_limit":false},
            {"id":"codex","runner":"codex","authentication":"existing Codex CLI login",
                "model_field":"agents.<name>.model","model_syntax":"Codex model ID",
                "effort_field":"agents.<name>.thinking_budget",
                "token_accounting":"codex-terminal-usage","token_enforcement":"codex-rollout-budget",
                "native_tool_permissions":false,"hard_token_limit":false},
            {"id":"docker-codex","runner":"docker","harness":"codex","authentication":"existing Codex CLI login",
                "harness_field":"agents.<name>.harness.type",
                "model_field":"agents.<name>.harness.model","model_syntax":"Codex model ID or CLI default",
                "effort_field":"agents.<name>.harness.effort","efforts":["low","medium","high","xhigh"],
                "token_accounting":"guarded-codex-terminal-usage","token_enforcement":"codex-rollout-budget",
                "native_tool_permissions":false,"hard_token_limit":false,
                "native_docker_budget":false,"requires":"GDD CLI on a Unix host with a trusted workspace supervisor"}
        ]
    })
}

fn probe(dir: &Path, program: &str, args: &[&str]) -> Option<Output> {
    let mut command = Command::new(program);
    command
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::null())
        .env("DOCKER_AGENT_TELEMETRY_DISABLED", "1");
    match collect_group(command, Duration::from_secs(5)).ok()? {
        Execution::Completed(output) => Some(output),
        _ => None,
    }
}

fn version(output: Option<&Output>, prefix: &str) -> Option<String> {
    let output = output.filter(|out| out.status.success())?;
    let text = std::str::from_utf8(&output.stdout).ok()?;
    let version = text
        .lines()
        .next()?
        .strip_prefix(prefix)?
        .split(|c: char| c.is_whitespace() || c == ',')
        .next()?;
    let token = version.strip_prefix('v').unwrap_or(version);
    (token.len() <= 48
        && token.starts_with(|c: char| c.is_ascii_digit())
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+')))
    .then(|| token.to_owned())
}

fn codex_login(dir: &Path) -> &'static str {
    let Some(output) = probe(dir, "codex", &["login", "status"]) else {
        return "unknown";
    };
    if output.status.success() {
        "authenticated"
    } else if [&output.stdout, &output.stderr].into_iter().any(|bytes| {
        String::from_utf8_lossy(bytes)
            .lines()
            .any(|line| line.trim().eq_ignore_ascii_case("not logged in"))
    }) {
        "sign_in_required"
    } else {
        "unknown"
    }
}

pub(super) fn check_codex_budget(dir: &Path, limit: u64) -> io::Result<()> {
    let setting = super::codex::rollout_budget(limit);
    let confirmed = probe(dir, "codex", &["-c", &setting, "features", "list"])
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .is_some_and(|output| {
            output.lines().any(|line| {
                let mut fields = line.split_whitespace();
                fields.next() == Some("rollout_budget") && fields.last() == Some("true")
            })
        });
    if confirmed {
        Ok(())
    } else {
        Err(invalid(
            "Codex CLI did not confirm the requested rollout budget. Check or update Codex CLI before running this plan.",
        ))
    }
}

pub(super) fn check_codex(dir: &Path, limit: u64, transport: CodexTransport) -> io::Result<()> {
    check_codex_budget(dir, limit)?;
    if transport.app_server() {
        #[cfg(unix)]
        return super::codex::app_server::probe(dir, limit, transport.file_tools());
        #[cfg(not(unix))]
        return Err(invalid(
            "The Codex App Server transport requires a Unix supervisor.",
        ));
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub(super) fn check_codex_sandbox(dir: &Path) -> io::Result<()> {
    use std::fs;

    let workspace = tempfile::tempdir_in(dir)?;
    let state = tempfile::tempdir()?;
    let home = state.path().join("codex-home");
    let temporary = state.path().join("codex-tmp");
    fs::create_dir(&home)?;
    fs::create_dir(&temporary)?;
    let inside = workspace.path().join("inside");
    let outside = state.path().join("outside");
    fs::write(&outside, b"unchanged")?;
    let marker = "gdd-focus-sandbox";
    let mut command = Command::new("codex");
    command
        .current_dir(workspace.path())
        .env("CODEX_HOME", home)
        .env("TMPDIR", temporary)
        .env_remove("OPENAI_API_KEY")
        .env_remove("CODEX_API_KEY")
        .args([
            "sandbox",
            "-c",
            "sandbox_mode=\"workspace-write\"",
            "-c",
            "project_root_markers=[]",
        ])
        .args(super::codex::WORKSPACE_WRITE_BOUNDARY)
        .args([
            "--",
            "/bin/sh",
            "-c",
            "printf '%s' \"$3\" > \"$1\" && ! (printf '%s' \"$3\" > \"$2\") 2>/dev/null",
            "gdd-sandbox-probe",
        ])
        .arg(&inside)
        .arg(&outside)
        .arg(marker)
        .stdin(Stdio::null());
    let execution = collect_group(command, Duration::from_secs(5))?;
    if fs::read(&outside)? != b"unchanged" {
        return Err(invalid("Codex sandbox did not contain the probe write."));
    }
    match execution {
        Execution::Completed(output)
            if output.status.success()
                && fs::read(&inside).is_ok_and(|bytes| bytes == marker.as_bytes()) =>
        {
            Ok(())
        }
        Execution::Completed(output)
            if String::from_utf8_lossy(&output.stderr).contains("bwrap: loopback:") =>
        {
            Err(invalid(
                "Bubblewrap could not start the Codex sandbox. Check the host's user namespace policy.",
            ))
        }
        Execution::TimedOut { .. } => Err(invalid("Codex sandbox write check timed out.")),
        _ => Err(invalid(
            "Codex did not complete the sandboxed workspace write check.",
        )),
    }
}

pub(super) fn harness_config(model: Option<&str>) -> Json {
    let mut config = json!({"type":"codex"});
    if let Some(model) = model {
        config["model"] = json!(model);
    }
    config
}

fn harness_probe(dir: &Path, model: Option<&str>) -> io::Result<bool> {
    let files = tempfile::tempdir_in(dir)?;
    let config = files.path().join("gdd-codex-probe.yaml");
    std::fs::write(
        &config,
        serde_json::to_vec(&json!({"agents":{"root":{
            "description":"GDD Codex harness configuration check","harness":harness_config(model)
        }}}))?,
    )?;
    let path = config
        .to_str()
        .ok_or_else(|| invalid("Docker requires UTF-8 configuration paths."))?;
    let report = probe(dir, "docker", &["agent", "doctor", "--json", path]);
    Ok(report.is_some_and(|output| {
        output.status.success()
            && parse(&output.stdout).is_ok_and(|report| report["agent_file"]["ref"] == path)
    }))
}

pub(super) fn check_harness(dir: &Path, harness: &CodexHarness) -> io::Result<()> {
    if !super::docker::bridge_available() {
        return Err(invalid(
            "The Docker Codex harness requires the GDD CLI and a Unix workspace supervisor.",
        ));
    }
    if codex_login(dir) != "authenticated" {
        return Err(invalid(
            "Codex CLI login is unconfirmed in this environment. Run gdd focus doctor.",
        ));
    }
    if !harness_probe(dir, harness.model.as_deref())? {
        return Err(invalid(
            "Docker Agent could not verify the generated Codex harness configuration. Run gdd focus doctor.",
        ));
    }
    Ok(())
}

pub fn doctor() -> io::Result<Json> {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    let docker = probe(dir, "docker", &["--version"]);
    let docker_agent = probe(dir, "docker", &["agent", "version"]);
    let codex = probe(dir, "codex", &["--version"]);
    let present = |out: &Option<Output>| out.as_ref().is_some_and(|o| o.status.success());
    let engine = present(&docker)
        && present(&probe(
            dir,
            "docker",
            &["info", "--format", "{{.ServerVersion}}"],
        ));
    let login = if present(&codex) {
        codex_login(dir)
    } else {
        "unknown"
    };
    let provider = present(&docker_agent)
        .then(|| {
            probe(dir, "docker", &["agent", "doctor", "--json"])
                .and_then(|output| parse(&output.stdout).ok())
                .filter(|report| report["providers"].is_array())
        })
        .flatten();
    let provider_ready = provider.as_ref().map(|report| {
        report["auto_model"]["usable"] == true
            || report["providers"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|p| p["found"] == true)
    });
    let config_ok = present(&docker_agent) && harness_probe(dir, None)?;
    let rollout_ok = present(&codex) && check_codex_budget(dir, 20_000).is_ok();
    #[cfg(target_os = "linux")]
    let sandbox_started = present(&codex).then(|| check_codex_sandbox(dir).is_ok());
    #[cfg(not(target_os = "linux"))]
    let sandbox_started: Option<bool> = None;
    let sandbox_blocked = sandbox_started == Some(false);
    #[cfg(unix)]
    let app_server_ok = rollout_ok && super::codex::app_server::probe(dir, 20_000, false).is_ok();
    #[cfg(not(unix))]
    let app_server_ok = false;
    #[cfg(unix)]
    let files_ok = rollout_ok && super::codex::app_server::probe(dir, 20_000, true).is_ok();
    #[cfg(not(unix))]
    let files_ok = false;
    let mut available = Vec::new();
    if rollout_ok && !sandbox_blocked {
        available.push("exec");
        if app_server_ok {
            available.push("app-server");
        }
    }
    if files_ok {
        available.push("app-server-files");
    }
    let docker_codex = config_ok && super::docker::bridge_available();
    let ready = if rollout_ok && login == "authenticated" && !sandbox_blocked {
        "prerequisites_observed"
    } else {
        "needs_setup"
    };
    let mut catalog = capabilities();
    let routes = catalog["routes"]
        .as_array_mut()
        .expect("static route catalog");
    for route in routes {
        let (status, next) = match route["id"].as_str() {
            Some("docker-native") => match (present(&docker_agent), provider_ready) {
                (true, Some(true)) => (
                    "prerequisites_observed",
                    "Select an approved Docker provider/model and run preview and preflight.",
                ),
                (true, None) => (
                    "unknown",
                    "Check the selected Docker Agent provider. For existing Codex authentication, see docker-codex.",
                ),
                _ => (
                    "needs_setup",
                    "No usable native Docker model was observed. For existing Codex authentication, see docker-codex.",
                ),
            },
            Some("codex" | "docker-codex")
                if sandbox_blocked
                    && files_ok
                    && login == "authenticated"
                    && (route["id"] == "codex" || docker_codex) =>
            {
                (
                    "prerequisites_observed",
                    "Reuse the Codex CLI login with codex_transport=app-server-files for approved file edits. The host runs the checks.",
                )
            }
            Some("codex" | "docker-codex") if sandbox_blocked => (
                "needs_setup",
                "The Codex sandbox failed its workspace write check. Check host isolation before starting a worker.",
            ),
            Some("codex") if ready == "prerequisites_observed" => (
                ready,
                "Reuse this Codex CLI login. Select runner=codex and an approved CLI model ID.",
            ),
            Some("codex") if login == "authenticated" => (
                ready,
                "Reuse the existing login. Check or update Codex CLI to enable the required rollout budget.",
            ),
            Some("codex") => (
                ready,
                "Install Codex CLI or check its login status under the execution user.",
            ),
            Some("docker-codex") if docker_codex && ready == "prerequisites_observed" => (
                ready,
                "Reuse this Codex CLI login with runner=docker and harness.type=codex. Supply a trusted isolated host, then preview and preflight.",
            ),
            _ => (
                "needs_setup",
                "Check Docker Agent configuration, Codex CLI login and its rollout budget support, and the GDD workspace supervisor. The direct Codex route is independent of Docker Agent.",
            ),
        };
        route["status"] = json!(status);
        route["next"] = json!(next);
    }
    Ok(json!({
        "format":"gdd-focus-doctor/0.1",
        "tools":{
            "docker":{"available":present(&docker),"version":version(docker.as_ref(),"Docker version "),"engine_reachable":engine},
            "docker_agent":{"available":present(&docker_agent),"version":version(docker_agent.as_ref(),"docker agent version "),
                "native_provider_detected":provider_ready,"codex_harness_configuration":if config_ok {"verified"} else {"unconfirmed"}},
            "codex":{"available":present(&codex),"version":version(codex.as_ref(),"codex-cli "),"login":login,
                "rollout_budget_configuration":if rollout_ok {"verified"} else {"unconfirmed"},
                "app_server_configuration":if app_server_ok {"verified"} else {"unconfirmed"},
                "app_server_files_configuration":if files_ok {"verified"} else {"unconfirmed"},
                "sandbox_workspace_write":sandbox_started.map(|passed| if passed {"verified"} else {"blocked"})}
        },
        "routes":catalog["routes"],
        "available_codex_transports":available,
        "available_codex_transport":if app_server_ok && !sandbox_blocked { Some("app-server") }
            else if files_ok { Some("app-server-files") } else { None },
        "preferred_docker_route":if docker_codex && (ready == "prerequisites_observed" || (files_ok && login == "authenticated")) {
            Some("docker-codex")
        } else if provider_ready == Some(true) { Some("docker-native") } else { None },
        "scope":"Local prerequisites only. Model access, authorization and full worker isolation are checked separately. The Codex rollout guard uses native units and a response can exceed its remaining allowance."
    }))
}

pub fn doctor_text(report: &Json) -> String {
    use std::fmt::Write as _;
    let tools = &report["tools"];
    let mut text = format!(
        "Focus execution\n\nDocker {} · engine {}\nDocker Agent {} · Codex harness configuration {}\nCodex CLI {} · login {} · rollout budget configuration {} · App Server configuration {}\n\n",
        tools["docker"]["version"].as_str().unwrap_or("unconfirmed"),
        if tools["docker"]["engine_reachable"] == true {
            "reachable"
        } else {
            "unconfirmed"
        },
        tools["docker_agent"]["version"]
            .as_str()
            .unwrap_or("unconfirmed"),
        tools["docker_agent"]["codex_harness_configuration"]
            .as_str()
            .unwrap_or("unconfirmed"),
        tools["codex"]["version"].as_str().unwrap_or("unconfirmed"),
        tools["codex"]["login"].as_str().unwrap_or("unknown"),
        tools["codex"]["rollout_budget_configuration"]
            .as_str()
            .unwrap_or("unconfirmed"),
        tools["codex"]["app_server_configuration"]
            .as_str()
            .unwrap_or("unconfirmed")
    );
    if let Some(result) = tools["codex"]["sandbox_workspace_write"].as_str() {
        writeln!(text, "Codex sandbox write check · {result}\n").unwrap();
    }
    if let Some(route) = report["preferred_docker_route"].as_str() {
        writeln!(text, "Preferred Docker route · {route}\n").unwrap();
    }
    if report["available_codex_transport"] == "app-server" {
        writeln!(
            text,
            "Set codex_transport=app-server in either Codex contract for observed gross-token stops.\n"
        )
        .unwrap();
    }
    if report["tools"]["codex"]["app_server_files_configuration"] == "verified" {
        writeln!(
            text,
            "Set codex_transport=app-server-files for approved file editing with host-run checks.\n"
        )
        .unwrap();
    }
    for route in report["routes"].as_array().into_iter().flatten() {
        writeln!(
            text,
            "{} · {}\n  {}",
            route["id"].as_str().unwrap_or_default(),
            route["status"].as_str().unwrap_or_default(),
            route["next"].as_str().unwrap_or_default()
        )
        .unwrap();
    }
    writeln!(text, "\n{}", report["scope"].as_str().unwrap_or_default()).unwrap();
    text
}
