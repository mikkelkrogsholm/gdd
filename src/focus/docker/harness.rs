//! Route Docker's Codex subprocess through GDD's own workspace-write launch.
use super::super::contract::ThinkingBudget;
use super::super::{codex, discovery, fs, parse};
use super::{Contract, Json, Outcome, Path, invalid, io, json, now_ms};
use crate::host::process::{Execution, collect, collect_group};
use serde::{Deserialize, Serialize};
use std::ffi::OsStr;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

const REQUEST: &str = "GDD_FOCUS_CODEX_REQUEST";
const ORIGINAL_PATH: &str = "GDD_FOCUS_CODEX_PATH";
const RECEIPT: &str = "turn-result.json";

#[derive(Deserialize, Serialize)]
struct Turn {
    program: PathBuf,
    workspace: PathBuf,
    model: Option<String>,
    effort: Option<ThinkingBudget>,
    prompt: String,
    deadline_ms: u64,
    tokens: u64,
}

pub(in crate::focus) fn bridge_available() -> bool {
    cfg!(any(target_os = "linux", target_os = "macos"))
        && std::env::current_exe()
            .ok()
            .is_some_and(|path| path.file_name() == Some(OsStr::new("gdd")))
}

fn codex_path(path: &OsStr) -> io::Result<PathBuf> {
    std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("codex"))
        .find(|candidate| {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                candidate
                    .metadata()
                    .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
            }
            #[cfg(not(unix))]
            {
                candidate.is_file()
            }
        })
        .ok_or_else(|| invalid("Codex CLI was not found on the trusted PATH."))?
        .canonicalize()
}

#[cfg(unix)]
pub(super) fn launch(
    contract: &Contract,
    workspace: &Path,
    item: &Json,
    deadline: u64,
) -> io::Result<Outcome> {
    if !bridge_available() {
        return Err(invalid(
            "The Docker Codex harness requires the GDD CLI bridge.",
        ));
    }
    let deadline_ms = deadline
        .min(now_ms()?.saturating_add(contract.limits.attempt_seconds.saturating_mul(1000)));
    let agent = item["agent"].as_str().expect("selected agent");
    let worker = &contract.agents[agent];
    let harness = worker.harness.as_ref().expect("selected harness");
    let original = std::env::var_os("PATH").ok_or_else(|| invalid("Missing trusted PATH."))?;
    let turn = Turn {
        program: codex_path(&original)?,
        workspace: workspace.canonicalize()?,
        model: harness.model.clone(),
        effort: harness.effort,
        prompt: codex::prompt(worker, item),
        deadline_ms,
        tokens: contract.limits.tokens_per_attempt,
    };
    let dir = tempfile::tempdir()?;
    if dir.path().canonicalize()?.starts_with(&turn.workspace)
        || turn.program.starts_with(&turn.workspace)
    {
        return Err(invalid(
            "Keep the Codex executable and guarded state outside the worker workspace.",
        ));
    }
    let bin = dir.path().join("bin");
    fs::create_dir(&bin)?;
    let settings = dir.path().join("docker-config");
    fs::create_dir(&settings)?;
    std::os::unix::fs::symlink(std::env::current_exe()?, bin.join("codex"))?;
    let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&original)))
        .map_err(invalid)?;
    let request = dir.path().join("turn.json");
    fs::write(&request, serde_json::to_vec(&turn)?)?;
    let mut agents = serde_json::Map::new();
    agents.insert(
        agent.to_owned(),
        json!({
            "description":"GDD Codex coding worker",
            "instruction":worker.instruction,
            "harness":discovery::harness_config(harness.model.as_deref())
        }),
    );
    fs::write(
        dir.path().join("team.yaml"),
        serde_json::to_vec(&json!({"agents":agents}))?,
    )?;
    let mut command = super::command(workspace, dir.path(), agent, &item["brief"])?;
    command
        .env("PATH", path)
        .env(REQUEST, request)
        .env(ORIGINAL_PATH, original)
        .arg("--config-dir")
        .arg(settings)
        .arg("--data-dir")
        .arg(dir.path().join("data"))
        .arg("--cache-dir")
        .arg(dir.path().join("cache"));

    let remaining = deadline_ms.saturating_sub(now_ms()?);
    if remaining == 0 {
        return Ok(Outcome::deadline(Some(0)));
    }
    match collect_group(command, Duration::from_millis(remaining))? {
        Execution::NotStarted(_) => Ok(Outcome {
            tokens: Some(0),
            reason: "unavailable",
        }),
        Execution::TimedOut { .. } => Ok(Outcome::deadline(None)),
        Execution::Completed(output) => {
            let Some(receipt) = fs::read(dir.path().join(RECEIPT))
                .ok()
                .and_then(|b| parse(&b).ok())
            else {
                return Ok(Outcome::unknown());
            };
            let tokens = receipt["tokens"].as_u64();
            let reason = match receipt["reason"].as_str() {
                Some("completed")
                    if output.status.success()
                        && !dir.path().join("replayed").exists()
                        && tokens.is_some_and(|n| n > 0) =>
                {
                    "completed"
                }
                Some("completed" | "interrupted") => "interrupted",
                Some("deadline") => "deadline",
                Some("budget") => "budget",
                Some("unavailable") => "unavailable",
                _ => "unconfirmed",
            };
            Ok(Outcome {
                tokens,
                reason: if now_ms()? >= deadline_ms {
                    "deadline"
                } else {
                    reason
                },
            })
        }
    }
}

#[cfg(not(unix))]
pub(super) fn launch(_: &Contract, _: &Path, _: &Json, _: u64) -> io::Result<Outcome> {
    Err(invalid(
        "The Docker Codex harness requires a Unix workspace supervisor.",
    ))
}

/// Called only by the GDD executable. A private alias implements the Docker
/// harness subprocess protocol without forwarding its process options.
pub fn codex_entrypoint() -> io::Result<Option<u8>> {
    let mut args = std::env::args_os();
    let name = args.next().unwrap_or_default();
    if Path::new(&name).file_name() != Some(OsStr::new("codex")) {
        return Ok(None);
    }
    let request = PathBuf::from(
        std::env::var_os(REQUEST).ok_or_else(|| invalid("Missing guarded Codex request."))?,
    );
    if args.next().as_deref() != Some(OsStr::new("exec"))
        || args.next().as_deref() != Some(OsStr::new("--json"))
    {
        return Err(invalid(
            "The guarded Codex bridge accepts one fresh JSON execution.",
        ));
    }
    // The operator-approved GDD prompt and model selection are already in the
    // request. The remaining Docker arguments never reach the real CLI.
    let turn: Turn = serde_json::from_slice(&fs::read(&request)?)?;
    if std::env::current_dir()?.canonicalize()? != turn.workspace {
        return Err(invalid("Docker selected a different workspace."));
    }
    let dir = request
        .parent()
        .ok_or_else(|| invalid("Missing private harness state."))?;
    if let Err(error) = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dir.join("claimed"))
    {
        if error.kind() == io::ErrorKind::AlreadyExists {
            fs::write(dir.join("replayed"), b"")?;
        }
        return Err(error);
    }
    let original =
        std::env::var_os(ORIGINAL_PATH).ok_or_else(|| invalid("Missing original CLI PATH."))?;
    let remaining = turn.deadline_ms.saturating_sub(now_ms()?);
    if remaining == 0 {
        return Err(invalid("The guarded Codex deadline expired before launch."));
    }
    let mut command = codex::command(
        turn.program.as_os_str(),
        &turn.workspace,
        turn.model.as_deref(),
        turn.effort,
        &turn.prompt,
        dir,
    )?;
    command
        .env("PATH", original)
        .env_remove(ORIGINAL_PATH)
        .env_remove(REQUEST)
        .args([
            "-c",
            "sandbox_workspace_write.exclude_tmpdir_env_var=true",
            "-c",
            "sandbox_workspace_write.exclude_slash_tmp=true",
            "-c",
            "sandbox_workspace_write.network_access=false",
            "-",
        ]);
    let (observed, stdout, success) = match collect(command, Duration::from_millis(remaining))? {
        Execution::NotStarted(_) => (
            Outcome {
                tokens: Some(0),
                reason: "unavailable",
            },
            Vec::new(),
            false,
        ),
        Execution::TimedOut { .. } => (Outcome::deadline(None), Vec::new(), false),
        Execution::Completed(output) => {
            let mut observed =
                codex::events(&output.stdout, turn.tokens).unwrap_or_else(|_| Outcome::unknown());
            if !output.status.success() && observed.reason == "completed" {
                observed.reason = "interrupted";
            }
            (observed, output.stdout, output.status.success())
        }
    };
    let mut receipt = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dir.join(RECEIPT))?;
    serde_json::to_writer(
        &mut receipt,
        &json!({"tokens":observed.tokens,"reason":observed.reason}),
    )?;
    receipt.sync_all()?;
    io::stdout().write_all(&stdout)?;
    Ok(Some(if success { 0 } else { 1 }))
}
