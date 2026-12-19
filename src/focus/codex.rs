//! Launch a fresh, bounded Codex CLI turn and settle only its reported usage.
use super::contract::{Agent, ThinkingBudget};
use super::runner::{Outcome, stdin_bytes};
use super::{Contract, Json, Path, invalid, io, now_ms, parse};
use crate::host::process::{Execution, collect_group};
use std::ffi::OsStr;
use std::process::Command;
use std::time::{Duration, Instant};

fn usage(event: &Json) -> io::Result<u64> {
    let report = &event["usage"];
    let (Some(input), Some(cached), Some(output)) = (
        report["input_tokens"].as_u64(),
        report["cached_input_tokens"].as_u64(),
        report["output_tokens"].as_u64(),
    ) else {
        return Err(invalid("Incomplete Codex token usage."));
    };
    if cached > input {
        return Err(invalid("Codex cache reads exceed input tokens."));
    }
    // Cached input and reasoning are already included in their parent counts.
    input
        .checked_add(output)
        .filter(|&n| n > 0)
        .ok_or_else(|| invalid("Invalid Codex token total."))
}

pub(super) fn events(bytes: &[u8], limit: u64) -> io::Result<Outcome> {
    let mut started = false;
    let mut tokens = None;
    let mut failed = false;
    for line in bytes
        .split(|&b| b == b'\n')
        .filter(|l| !l.iter().all(u8::is_ascii_whitespace))
    {
        let event = parse(line)?;
        match event["type"].as_str() {
            Some("turn.started") if !started && !failed => started = true,
            Some("turn.completed") if started && tokens.is_none() && !failed => {
                tokens = Some(usage(&event)?);
            }
            Some("turn.started" | "turn.completed") => {
                return Err(invalid("Expected exactly one completed Codex turn."));
            }
            Some("turn.failed" | "error") => failed = true,
            None => return Err(invalid("Expected a Codex JSON event.")),
            _ => {}
        }
    }
    let Some(tokens) = tokens else {
        return Ok(Outcome::unknown());
    };
    Ok(Outcome {
        tokens: Some(tokens),
        reason: if tokens > limit {
            "budget"
        } else if failed {
            "interrupted"
        } else {
            "completed"
        },
    })
}

pub(super) fn prompt(worker: &Agent, item: &Json) -> String {
    format!(
        "{}\n\nUse the supplied workspace and approved files. Complete this package only. Do not start other agents. The host checks and integrates the result separately.\n\nGDD brief:\n{}",
        worker.instruction, item["brief"]
    )
}

pub(super) fn command(
    program: &OsStr,
    workspace: &Path,
    model: Option<&str>,
    effort: Option<ThinkingBudget>,
    prompt: &str,
    state: &Path,
) -> io::Result<Command> {
    let path_setting = |key, subdir| -> io::Result<String> {
        let path = state.join(subdir);
        std::fs::create_dir(&path)?;
        let path = path
            .to_str()
            .ok_or_else(|| invalid("Codex requires UTF-8 state paths."))?;
        Ok(format!("{key}={}", serde_json::to_string(path)?))
    };
    let mut command = Command::new(program);
    command
        .current_dir(workspace)
        .args([
            "exec",
            "--ephemeral",
            "--ignore-user-config",
            "--json",
            "--sandbox",
            "workspace-write",
            "--skip-git-repo-check",
            "-c",
            "approval_policy=\"never\"",
        ])
        .arg("-c")
        .arg(path_setting("sqlite_home", "db")?)
        .arg("-c")
        .arg(path_setting("log_dir", "logs")?);
    if let Some(model) = model {
        command.args(["--model", model]);
    }
    if let Some(effort) = effort {
        command.arg("-c").arg(format!(
            "model_reasoning_effort={}",
            serde_json::to_string(&effort)?
        ));
    }
    command.stdin(stdin_bytes(prompt.as_bytes())?);
    Ok(command)
}

pub(super) fn launch(
    contract: &Contract,
    workspace: &Path,
    item: &Json,
    deadline: u64,
) -> io::Result<Outcome> {
    let agent = item["agent"].as_str().expect("selected agent");
    let worker = &contract.agents[agent];
    let state = tempfile::tempdir()?;
    let mut command = command(
        OsStr::new("codex"),
        workspace,
        worker.model.as_deref(),
        worker.thinking_budget,
        &prompt(worker, item),
        state.path(),
    )?;
    command.arg("-");
    let ms = deadline
        .saturating_sub(now_ms()?)
        .min(contract.limits.attempt_seconds.saturating_mul(1000));
    if ms == 0 {
        return Ok(Outcome::deadline(Some(0)));
    }
    let timeout = Duration::from_millis(ms);
    let start = Instant::now();
    match collect_group(command, timeout)? {
        Execution::NotStarted(_) => Ok(Outcome {
            tokens: Some(0),
            reason: "unavailable",
        }),
        Execution::TimedOut { .. } => Ok(Outcome::deadline(None)),
        Execution::Completed(output) => {
            let mut observed = events(&output.stdout, contract.limits.tokens_per_attempt)?;
            if start.elapsed() >= timeout || now_ms()? >= deadline {
                observed.reason = "deadline";
            } else if !output.status.success() && observed.reason == "completed" {
                observed.reason = "interrupted";
            }
            Ok(observed)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charge_the_complete_turn_once_including_cached_input() {
        let start = r#"{"type":"turn.started"}"#;
        let completed = r#"{"type":"turn.completed","usage":{"input_tokens":38,"cached_input_tokens":24,"output_tokens":7,"reasoning_output_tokens":3}}"#;
        let run = |lines: &[&str], cap| events(lines.join("\n").as_bytes(), cap);
        let within = run(&[start, completed], 45).unwrap();
        assert_eq!((within.tokens, within.reason), (Some(45), "completed"));
        let over = run(&[start, completed], 40).unwrap();
        assert_eq!((over.tokens, over.reason), (Some(45), "budget"));
        let failure = r#"{"type":"turn.failed","error":{"message":"interrupted"}}"#;
        for lines in [&[start][..], &[start, failure][..]] {
            assert!(run(lines, 45).unwrap().tokens.is_none());
        }
        for lines in [
            &[completed][..],
            &[start, completed, completed],
            &[start, completed, start],
            &[start, completed, "{"],
        ] {
            assert!(run(lines, 45).is_err());
        }
        let bad = completed.replace("24", "40");
        assert!(run(&[start, &bad], 45).is_err());
    }
}
