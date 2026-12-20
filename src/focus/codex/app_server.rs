//! Supervise one Codex App Server turn over a private stdio connection.
use super::{Usage, WORKSPACE_WRITE_BOUNDARY, rollout_budget};
#[path = "file_tools.rs"]
mod file_tools;
use crate::focus::contract::{FileScope, ThinkingBudget};
use crate::focus::runner::Outcome;
use crate::focus::{Json, fs, invalid, io, json, now_ms, parse};
use crate::host::process::{Execution, collect_group, terminate};
use std::io::{BufRead, BufReader, Write};
use std::os::fd::OwnedFd;
use std::os::unix::{fs::symlink, net::UnixStream, process::CommandExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const MAX_FRAME: usize = 4 * 1024 * 1024;
const INTERRUPT_WAIT: Duration = Duration::from_secs(2);

pub(in crate::focus) struct Request<'a> {
    pub workspace: &'a Path,
    pub state: &'a Path,
    pub model: Option<&'a str>,
    pub effort: Option<ThinkingBudget>,
    pub prompt: &'a str,
    pub deadline_ms: u64,
    pub limit: u64,
    pub files: Option<&'a FileScope>,
}

fn sandbox_mode(request: &Request<'_>) -> &'static str {
    if request.files.is_some() {
        "read-only"
    } else {
        "workspace-write"
    }
}

fn configure(cmd: &mut Command, request: &Request<'_>) -> io::Result<()> {
    let workspace = request.workspace.canonicalize()?;
    let state = request.state.canonicalize()?;
    if state.starts_with(&workspace) || workspace.starts_with(&state) {
        return Err(invalid(
            "Keep App Server state outside the worker workspace.",
        ));
    }
    let home = state.join("codex-home");
    let temporary = state.join("codex-tmp");
    fs::create_dir(&home)?;
    fs::create_dir(&temporary)?;
    let login_home = std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|directory| directory.join(".codex")));
    if let Some(login_home) = login_home {
        match login_home.join("auth.json").canonicalize() {
            Ok(auth) if auth.is_file() && !auth.starts_with(&workspace) => {
                // Codex owns credential access and refresh. Focus never reads the bytes.
                symlink(auth, home.join("auth.json"))?;
            }
            Ok(_) => {
                return Err(invalid(
                    "Keep the Codex login outside the worker workspace.",
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    let root = workspace
        .to_str()
        .ok_or_else(|| invalid("App Server requires a UTF-8 workspace path."))?;
    let root = serde_json::to_string(root)?;
    cmd.current_dir(&state)
        .env("CODEX_HOME", home)
        .env("TMPDIR", temporary)
        .args(["app-server", "--strict-config"])
        .args([
            "--disable",
            "apps",
            "--disable",
            "plugins",
            "--disable",
            "hooks",
        ])
        .args(["--disable", "multi_agent", "--disable", "multi_agent_v2"])
        .args([
            "-c",
            "project_root_markers=[]",
            "-c",
            "mcp_servers={}",
            "-c",
            "agents.enabled=false",
        ])
        .args(["-c", "approval_policy=\"never\""])
        .arg("-c")
        .arg(format!("sandbox_mode=\"{}\"", sandbox_mode(request)))
        .args([
            "-c",
            "analytics.enabled=false",
            "-c",
            "cli_auth_credentials_store=\"file\"",
        ])
        .arg("-c")
        .arg(format!("projects={{{root}={{trust_level=\"untrusted\"}}}}"))
        .arg("-c")
        .arg(rollout_budget(request.limit));
    if request.files.is_some() {
        cmd.args([
            "--disable",
            "shell_tool",
            "--disable",
            "unified_exec",
            "--disable",
            "shell_snapshot",
            "--disable",
            "goals",
            "-c",
            "web_search=\"disabled\"",
        ]);
        cmd.arg("-c").arg(format!(
            "features.code_mode={{enabled=false,direct_only_tool_namespaces=[\"{}\"]}}",
            file_tools::NAMESPACE
        ));
    } else {
        cmd.args(WORKSPACE_WRITE_BOUNDARY);
    }
    if let Some(effort) = request.effort {
        cmd.arg("-c").arg(format!(
            "model_reasoning_effort={}",
            serde_json::to_string(&effort)?
        ));
    }
    Ok(())
}

pub(in crate::focus) fn probe(workspace: &Path, limit: u64, file_tools: bool) -> io::Result<()> {
    let state = tempfile::tempdir()?;
    let files = FileScope::default();
    let mut command = Command::new("codex");
    let workspace = workspace.canonicalize()?;
    let request = Request {
        workspace: &workspace,
        state: state.path(),
        model: None,
        effort: None,
        prompt: "",
        deadline_ms: 0,
        limit,
        files: file_tools.then_some(&files),
    };
    configure(&mut command, &request)?;
    if file_tools {
        command.arg("--stdio");
        let mut session = Session::start(command, true)?;
        session.thread(&request, Instant::now() + Duration::from_secs(5))?;
        return session.stop();
    }
    command.arg("--print-startup-config").stdin(Stdio::null());
    if matches!(collect_group(command, Duration::from_secs(5))?, Execution::Completed(output)
        if output.status.success() && parse(&output.stdout).is_ok_and(|config| config["appServerVersion"].is_string()))
    {
        Ok(())
    } else {
        Err(invalid(
            "Codex App Server could not validate the isolated stdio configuration.",
        ))
    }
}

struct Session {
    child: Child,
    pipe: BufReader<UnixStream>,
    group: bool,
    stopped: bool,
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

fn time_left(until: Instant) -> io::Result<Duration> {
    let remaining = until.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "App Server deadline expired.",
        ))
    } else {
        Ok(remaining)
    }
}

impl Session {
    fn start(mut cmd: Command, group: bool) -> io::Result<Self> {
        let (client, server) = UnixStream::pair()?;
        cmd.stdin(Stdio::from(OwnedFd::from(server.try_clone()?)))
            .stdout(Stdio::from(OwnedFd::from(server)))
            .stderr(Stdio::null());
        if group {
            cmd.process_group(0);
        }
        let child = cmd.spawn()?;
        Ok(Self {
            child,
            pipe: BufReader::new(client),
            group,
            stopped: false,
        })
    }

    fn stop(&mut self) -> io::Result<()> {
        if !self.stopped {
            terminate(&mut self.child, self.group)?;
            self.child.wait()?;
            self.stopped = true;
        }
        Ok(())
    }

    fn send(&mut self, message: Json, until: Instant) -> io::Result<()> {
        let mut frame = serde_json::to_vec(&message)?;
        if frame.len() >= MAX_FRAME {
            return Err(invalid("App Server request exceeds the frame limit."));
        }
        frame.push(b'\n');
        let pipe = self.pipe.get_mut();
        let mut rest = frame.as_slice();
        while !rest.is_empty() {
            pipe.set_write_timeout(Some(time_left(until)?))?;
            let written = pipe.write(rest)?;
            if written == 0 {
                return Err(io::ErrorKind::WriteZero.into());
            }
            rest = &rest[written..];
        }
        Ok(())
    }

    fn receive(&mut self, until: Instant) -> io::Result<Json> {
        let mut frame = Vec::new();
        loop {
            self.pipe
                .get_ref()
                .set_read_timeout(Some(time_left(until)?))?;
            let bytes = self.pipe.fill_buf()?;
            if bytes.is_empty() {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            let end = bytes.iter().position(|byte| *byte == b'\n');
            let size = end.map_or(bytes.len(), |index| index + 1);
            if frame.len() + size > MAX_FRAME {
                return Err(invalid("App Server response exceeds the frame limit."));
            }
            frame.extend_from_slice(&bytes[..size]);
            self.pipe.consume(size);
            if end.is_some() {
                return parse(&frame);
            }
        }
    }

    fn reply(&mut self, id: u64, until: Instant) -> io::Result<Json> {
        loop {
            let message = self.receive(until)?;
            reject_server_request(&message)?;
            if message["id"] == id {
                return message
                    .get("result")
                    .cloned()
                    .ok_or_else(|| invalid("App Server declined the worker setup."));
            }
        }
    }

    fn thread(&mut self, request: &Request<'_>, until: Instant) -> io::Result<String> {
        let mut init =
            json!({"clientInfo":{"name":"gdd-focus","version":env!("CARGO_PKG_VERSION")}});
        if request.files.is_some() {
            init["capabilities"] = json!({"experimentalApi":true});
        }
        self.send(json!({"id":1,"method":"initialize","params":init}), until)?;
        self.reply(1, until)?;
        self.send(json!({"method":"initialized"}), until)?;
        let mut params = json!({"cwd":request.workspace,"ephemeral":true,"approvalPolicy":"never","sandbox":sandbox_mode(request)});
        if request.files.is_some() {
            params["dynamicTools"] = file_tools::definitions();
            params["environments"] = json!([]);
        }
        if let Some(model) = request.model {
            params["model"] = json!(model);
        }
        self.send(
            json!({"id":2,"method":"thread/start","params":params}),
            until,
        )?;
        let reply = self.reply(2, until)?;
        let sandbox = &reply["sandbox"];
        if reply["thread"]["ephemeral"] != true
            || reply["cwd"] != json!(request.workspace)
            || reply["approvalPolicy"] != "never"
            || request.model.is_some_and(|model| reply["model"] != model)
            || request
                .effort
                .is_some_and(|effort| reply["reasoningEffort"] != json!(effort))
            || !approved_sandbox(sandbox, request)
        {
            return Err(invalid(
                "App Server did not confirm the approved ephemeral worker, model, effort and sandbox.",
            ));
        }
        id(&reply["thread"]["id"]).map(str::to_owned)
    }
}

fn approved_sandbox(sandbox: &Json, request: &Request<'_>) -> bool {
    if request.files.is_some() {
        return sandbox["type"] == "readOnly" && sandbox["networkAccess"] == false;
    }
    sandbox["type"] == "workspaceWrite"
        && sandbox["networkAccess"] == false
        && sandbox["excludeTmpdirEnvVar"] == true
        && sandbox["excludeSlashTmp"] == true
        && sandbox["writableRoots"]
            .as_array()
            .is_some_and(|roots| roots.iter().all(|root| root == &json!(request.workspace)))
}

fn reject_server_request(message: &Json) -> io::Result<()> {
    if message.get("id").is_some() && message.get("method").is_some() {
        return Err(invalid(
            "The worker requested host input outside its approved turn.",
        ));
    }
    Ok(())
}

fn id(value: &Json) -> io::Result<&str> {
    value
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| invalid("Missing App Server thread or turn ID."))
}

fn usage(total: &Json) -> io::Result<Option<Usage>> {
    let Some(input) = total["inputTokens"].as_u64() else {
        return Err(invalid("Missing App Server input usage."));
    };
    let Some(cached) = total["cachedInputTokens"].as_u64() else {
        return Err(invalid("Missing App Server cached usage."));
    };
    let Some(output) = total["outputTokens"].as_u64() else {
        return Err(invalid("Missing App Server output usage."));
    };
    let count = input
        .checked_add(output)
        .ok_or_else(|| invalid("Invalid App Server gross usage."))?;
    if cached > input || total["totalTokens"] != count {
        return Err(invalid("Inconsistent App Server usage."));
    }
    Ok((count > 0).then(|| Usage {
        uncached_input_tokens: input - cached,
        cached_input_tokens: cached,
        output_tokens: output,
    }))
}

#[derive(Default)]
struct Turn {
    id: Option<String>,
    usage: Option<Usage>,
    interrupt: Option<Instant>,
    acknowledged: bool,
}

impl Turn {
    fn identify(&mut self, value: &Json) -> io::Result<()> {
        let seen = id(value)?;
        if self.id.get_or_insert_with(|| seen.to_owned()) != seen {
            return Err(invalid("App Server changed the active turn ID."));
        }
        Ok(())
    }

    fn run(
        &mut self,
        session: &mut Session,
        thread: &str,
        request: &Request<'_>,
        until: Instant,
    ) -> io::Result<Outcome> {
        let file_mode = request.files.is_some();
        let guidance = if file_mode {
            file_tools::INSTRUCTIONS
        } else {
            ""
        };
        let policy = if file_mode {
            json!({"type":"readOnly","networkAccess":false})
        } else {
            json!({"type":"workspaceWrite","writableRoots":[request.workspace],"networkAccess":false,
                "excludeTmpdirEnvVar":true,"excludeSlashTmp":true})
        };
        let mut params = json!({
            "threadId":thread,"input":[{"type":"text","text":format!("{}{guidance}", request.prompt)}],
            "cwd":request.workspace,"approvalPolicy":"never","sandboxPolicy":policy
        });
        if file_mode {
            params["environments"] = json!([]);
        }
        session.send(json!({"id":3,"method":"turn/start","params":params}), until)?;
        let mut file_calls = 0;
        loop {
            let until = self.interrupt.unwrap_or(until);
            let message = session.receive(until)?;
            let params = &message["params"];
            if let Some(files) = request.files
                && message["method"] == "item/tool/call"
                && message
                    .get("id")
                    .is_some_and(|id| id.is_u64() || id.is_string())
                && params["threadId"] == thread
                && self.acknowledged
                && self.id.as_deref() == params["turnId"].as_str()
            {
                file_calls += 1;
                let result = if self.interrupt.is_some() {
                    file_tools::denied("The turn has reached its token limit.")
                } else {
                    time_left(until)?;
                    if file_calls > file_tools::MAX_CALLS {
                        return Err(invalid("The turn exceeded its file call limit."));
                    }
                    file_tools::call(request.workspace, files, params)?
                };
                session.send(json!({"id":message["id"],"result":result}), until)?;
                continue;
            }
            reject_server_request(&message)?;
            if message["id"] == 3 {
                self.identify(&message["result"]["turn"]["id"])?;
                self.acknowledged = true;
                continue;
            }
            if params["threadId"] != thread {
                continue;
            }
            match message["method"].as_str() {
                Some("turn/started") => self.identify(&params["turn"]["id"])?,
                Some("thread/tokenUsage/updated")
                    if params["turnId"].as_str() == self.id.as_deref() && self.id.is_some() =>
                {
                    let observed = usage(&params["tokenUsage"]["total"])?;
                    let gross = observed.and_then(Usage::total);
                    if gross < self.usage.and_then(Usage::total) {
                        return Err(invalid("App Server usage moved backwards."));
                    }
                    self.usage = observed;
                    if self.interrupt.is_none()
                        && gross.is_some_and(|tokens| tokens >= request.limit)
                    {
                        let stop_at = until.min(Instant::now() + INTERRUPT_WAIT);
                        self.interrupt = Some(stop_at);
                        session.send(
                            json!({"id":4,"method":"turn/interrupt","params":{
                                "threadId":thread,"turnId":self.id
                            }}),
                            stop_at,
                        )?;
                    }
                }
                Some("turn/completed")
                    if params["turn"]["id"].as_str() == self.id.as_deref() && self.id.is_some() =>
                {
                    let turn = &params["turn"];
                    if self.acknowledged
                        && turn["status"] == "completed"
                        && turn["error"].is_null()
                        && let Some(accounted) = self.usage
                    {
                        let reason = if self.interrupt.is_some() {
                            "budget"
                        } else {
                            "completed"
                        };
                        return Ok(Outcome {
                            codex_usage: Some(accounted),
                            ..Outcome::new(accounted.total(), reason)
                        });
                    }
                    let reason = if self.interrupt.is_some()
                        || turn["error"]["codexErrorInfo"] == "sessionBudgetExceeded"
                    {
                        "budget"
                    } else {
                        "interrupted"
                    };
                    return Ok(self.stopped(reason));
                }
                _ => {}
            }
        }
    }

    fn stopped(&self, reason: &'static str) -> Outcome {
        Outcome {
            observed_codex_usage: self.usage,
            ..Outcome::new(None, reason)
        }
    }
}

pub(in crate::focus) fn run(
    mut cmd: Command,
    request: Request<'_>,
    group: bool,
) -> io::Result<(Outcome, Option<String>)> {
    configure(&mut cmd, &request)?;
    cmd.arg("--stdio");
    let remaining = request.deadline_ms.saturating_sub(now_ms()?);
    if remaining == 0 {
        return Ok((Outcome::deadline(Some(0)), None));
    }
    let until = Instant::now()
        .checked_add(Duration::from_millis(remaining))
        .ok_or_else(|| invalid("Invalid Codex deadline."))?;
    let Ok(mut session) = Session::start(cmd, group) else {
        return Ok((Outcome::new(Some(0), "unavailable"), None));
    };
    let Ok(thread) = session.thread(&request, until) else {
        session.stop()?;
        let reason = if Instant::now() >= until {
            "deadline"
        } else {
            "unavailable"
        };
        return Ok((Outcome::new(Some(0), reason), None));
    };
    let mut turn = Turn::default();
    let mut outcome = turn
        .run(&mut session, &thread, &request, until)
        .unwrap_or_else(|_| {
            let reason = if turn.interrupt.is_some() {
                "budget"
            } else if Instant::now() >= until {
                "deadline"
            } else {
                "unconfirmed"
            };
            turn.stopped(reason)
        });
    session.stop()?;
    if outcome.reason == "completed" && Instant::now() >= until {
        outcome.reason = "deadline";
    }
    Ok((outcome, Some(thread)))
}
