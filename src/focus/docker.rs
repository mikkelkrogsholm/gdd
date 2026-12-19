//! Run one native Docker Agent team in a host-provided workspace.
//! Never infer success from the process exit code or from the worker's prose.
mod harness;
pub(super) use harness::bridge_available;
pub use harness::codex_entrypoint;

use super::runner::{Outcome, stdin_bytes};
use super::{Contract, Json, Path, invalid, io, json, now_ms, parse};
use crate::host::process::{Execution, collect};
use std::io::Write;
use std::process::Command;
use std::time::{Duration, Instant};

/// Only Docker's cumulative run counter includes all delegated work.
/// A missing final count cannot be reconstructed by summing model events.
fn events(bytes: &[u8], agent: &str, limit: u64) -> io::Result<Outcome> {
    let mut tokens = None;
    let mut stop = None;
    let mut budget_stop = false;
    let mut final_answer = false;
    let mut pending_usage = false;
    let mut failed = false;
    for line in bytes
        .split(|&b| b == b'\n')
        .filter(|l| !l.iter().all(u8::is_ascii_whitespace))
    {
        let event = parse(line)?;
        match event["type"].as_str() {
            Some("budget_usage") => {
                let mut counters = event["budgets"]
                    .as_array()
                    .ok_or_else(|| invalid("Invalid budget event."))?
                    .iter()
                    .filter(|b| b["name"] == "run");
                let count = counters
                    .next()
                    .and_then(|b| b["tokens"].as_u64())
                    .ok_or_else(|| invalid("Missing shared token counter."))?;
                if counters.next().is_some() || tokens.is_some_and(|n| n > count) {
                    return Err(invalid("Ambiguous shared token counter."));
                }
                tokens = Some(count);
                pending_usage = false;
            }
            Some("stream_started") => {
                if event["agent_name"] == agent {
                    stop = None;
                }
                pending_usage = true;
            }
            Some("stream_stopped") => {
                // A later normal lead answer cannot erase a delegate's stop.
                let reason = event["reason"].as_str();
                budget_stop |= reason == Some("budget_exceeded");
                failed |= reason != Some("normal");
                if event["agent_name"] == agent {
                    stop = reason.map(str::to_owned);
                    final_answer = event["finish_reason"] == "stop";
                }
            }
            Some("budget_exceeded") => budget_stop = true,
            Some("error") => failed = true,
            None => return Err(invalid("Expected a Docker Agent event.")),
            _ => {}
        }
    }
    if stop.is_none() || pending_usage || tokens.is_none_or(|n| n == 0) {
        return Ok(Outcome::unknown());
    }
    let reason = if budget_stop || tokens.is_some_and(|n| n > limit) {
        "budget"
    } else if failed || !final_answer {
        "interrupted"
    } else {
        "completed"
    };
    Ok(Outcome { tokens, reason })
}

fn config(contract: &Contract, agent: &str, brief: &Json, ms: u64) -> Json {
    let l = &contract.limits;
    let delegates = &contract.agents[agent].sub_agents;
    let mut allow = vec![];
    if !delegates.is_empty() {
        allow.push("transfer_task".to_owned());
    }
    for field in ["read_resources", "write_resources"] {
        for entry in brief[field].as_array().into_iter().flatten() {
            let path = entry.as_str().expect("verified file name");
            allow.push(format!("read_file:path={path}"));
            if field == "write_resources" {
                allow.push(format!("edit_file:path={path}"));
                allow.push(format!("write_file:path={path}"));
            }
        }
    }
    let mut agents = serde_json::Map::new();
    let mut models = serde_json::Map::new();
    for (name, worker) in &contract.agents {
        if name != agent && !delegates.contains(name) {
            continue;
        }
        let tools: Vec<_> = worker
            .tools
            .iter()
            .map(|t| json!({"type":t,"allow_list":["."]}))
            .collect();
        let model = if let Some(budget) = worker.thinking_budget {
            let (provider, model) = worker
                .model
                .as_deref()
                .expect("verified native model")
                .split_once('/')
                .expect("verified provider/model");
            let key = format!("gdd-{name}");
            models.insert(
                key.clone(),
                json!({"provider":provider,"model":model,"thinking_budget":budget}),
            );
            key
        } else {
            worker.model.clone().expect("verified native model")
        };
        agents.insert(
            name.clone(),
            json!({
                "description":name,"instruction":worker.instruction,"model":model,
                "max_iterations":l.max_iterations,"toolsets":tools,"sub_agents":worker.sub_agents
            }),
        );
    }
    let mut team = json!({"agents":agents,"permissions":{"allow":allow},"budget":{"max_tokens":l.tokens_per_attempt,"max_time":format!("{ms}ms")}});
    if !models.is_empty() {
        team["models"] = Json::Object(models);
    }
    team
}

fn command(workspace: &Path, config_dir: &Path, agent: &str, brief: &Json) -> io::Result<Command> {
    let mut cmd = Command::new("docker");
    cmd.current_dir(workspace)
        .args(["agent", "run"])
        .arg(config_dir.join("team.yaml"))
        .args(["--agent", agent, "--exec", "--json", "--session-db"])
        .arg(config_dir.join("session.db"))
        .args(["--safety", "restricted", "--working-dir"])
        .arg(workspace)
        .arg("-")
        .stdin(stdin_bytes(&serde_json::to_vec(brief)?)?);
    Ok(cmd)
}

pub(super) fn launch(
    contract: &Contract,
    workspace: &Path,
    item: &Json,
    deadline: u64,
) -> io::Result<Outcome> {
    let agent = item["agent"].as_str().expect("selected agent");
    if contract.agents[agent].harness.is_some() {
        return harness::launch(contract, workspace, item, deadline);
    }
    let ms = deadline
        .saturating_sub(now_ms()?)
        .min(contract.limits.attempt_seconds.saturating_mul(1000));
    if ms == 0 {
        return Ok(Outcome {
            tokens: Some(0),
            reason: "deadline",
        });
    }
    let config_dir = tempfile::tempdir()?;
    let path = config_dir.path().join("team.yaml");
    // JSON is a YAML subset. Serialize data directly instead of templating instructions.
    let mut file = std::fs::File::create(&path)?;
    serde_json::to_writer(&mut file, &config(contract, agent, &item["brief"], ms))?;
    file.flush()?;
    let cmd = command(workspace, config_dir.path(), agent, &item["brief"])?;
    let timeout = Duration::from_millis(ms.min(deadline.saturating_sub(now_ms()?)));
    if timeout.is_zero() {
        return Ok(Outcome {
            tokens: Some(0),
            reason: "deadline",
        });
    }
    let start = Instant::now();
    match collect(cmd, timeout)? {
        Execution::NotStarted(_) => Ok(Outcome {
            tokens: Some(0),
            reason: "unavailable",
        }),
        Execution::TimedOut { .. } => Ok(Outcome {
            tokens: None,
            reason: "deadline",
        }),
        Execution::Completed(output) => {
            let mut observed = events(&output.stdout, agent, contract.limits.tokens_per_attempt)?;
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
    const COUNT: &str = r#"{"type":"budget_usage","budgets":[{"name":"run","tokens":45}]}"#;
    const END: &str =
        r#"{"type":"stream_stopped","agent_name":"root","reason":"normal","finish_reason":"stop"}"#;

    #[test]
    fn only_a_complete_root_turn_with_accounting_can_finish() {
        let start = r#"{"type":"stream_started","agent_name":"root"}"#;
        let exceeded =
            r#"{"type":"stream_stopped","agent_name":"root","reason":"budget_exceeded"}"#;
        let child = r#"{"type":"stream_stopped","agent_name":"child","reason":"normal","finish_reason":"stop"}"#;
        let child_stop =
            r#"{"type":"stream_stopped","agent_name":"child","reason":"budget_exceeded"}"#;
        let error = r#"{"type":"error","message":"interrupted"}"#;
        for (events_in, limit, reason, charge) in [
            (vec![start, COUNT, COUNT, END], 60, "completed", Some(45)),
            (vec![COUNT, END], 40, "budget", Some(45)),
            (vec![COUNT, exceeded], 60, "budget", Some(45)),
            (vec![COUNT, start, exceeded], 60, "unconfirmed", None),
            (vec![COUNT, child_stop, END], 60, "budget", Some(45)),
            (vec![COUNT, error, END], 60, "interrupted", Some(45)),
            (vec![COUNT, child], 60, "unconfirmed", None),
            (vec![COUNT], 60, "unconfirmed", None),
            (vec![END], 60, "unconfirmed", None),
            (vec![COUNT, END, start, END], 60, "unconfirmed", None),
        ] {
            let got = events(events_in.join("\n").as_bytes(), "root", limit).unwrap();
            assert_eq!(got.reason, reason);
            assert_eq!(got.tokens, charge);
        }
        let decreased = COUNT.replace("45", "1");
        assert!(
            events(
                format!("{COUNT}\n{decreased}\n{END}").as_bytes(),
                "root",
                60
            )
            .is_err()
        );
        assert!(events(format!("{COUNT}\n{END}\n{{").as_bytes(), "root", 60).is_err());
    }
}
