use crate::{DisplayFormat, write_output};
use gdd::guard;
use serde_json::Value;
use std::{
    io::{self, BufRead},
    path::PathBuf,
    process::ExitCode,
};

#[derive(clap::Subcommand)]
pub enum GuardCommand {
    /// Pin a host-reviewed policy and optionally install Worktrunk or Git hooks.
    Install {
        #[arg(long)]
        policy: PathBuf,
        /// Create .config/wt.toml without replacing existing project hooks.
        #[arg(long)]
        worktrunk: bool,
        /// Create pre-commit and pre-push in the default Git hooks directory.
        #[arg(long)]
        git_hooks: bool,
        /// Approve new commands and re-pin the model, mapping and protected files.
        #[arg(long)]
        replace_policy: bool,
    },
    /// Prepare a worktree-local context packet with contracts, tasks and wiki links.
    Start {
        #[arg(long, value_enum, default_value = "text")]
        format: DisplayFormat,
    },
    /// Rebuild the graph and execute reviewed tests on HEAD or another exact Git tree.
    Check {
        /// Check the index, including partial commits, instead of HEAD.
        #[arg(long,conflicts_with_all=["revision","base"])]
        staged: bool,
        /// Select a commit instead of HEAD.
        #[arg(long)]
        revision: Option<String>,
        /// Require the candidate to include this integration target.
        #[arg(long)]
        base: Option<String>,
        #[arg(long, value_enum, default_value = "text")]
        format: DisplayFormat,
    },
    /// Show whether the current commit has a matching full report.
    Status {
        /// Refresh the local progress file, without advancing workflow events.
        #[arg(long)]
        record: bool,
        #[arg(long, value_enum, default_value = "text")]
        format: DisplayFormat,
    },
    /// Read Git pre-push updates and check every non-deletion tip.
    PrePush,
    /// Print the Worktrunk hook template for manual integration.
    Worktrunk,
}

fn display(value: Value, format: DisplayFormat) -> io::Result<()> {
    if matches!(format, DisplayFormat::Json) {
        return write_output(None, &value);
    }
    let result = value["result"].as_str().unwrap_or("UNKNOWN");
    let branch = value["branch"].as_str().unwrap_or("HEAD");
    let candidate = value["candidate"]["commit"].as_str().unwrap_or("index");
    println!("GDD Guard {result} · {branch} · {candidate}");
    if let Some(path) = value["path"].as_str() {
        if let Some(task) = value["task"]["objective"].as_str() {
            println!("{task}");
        }
        println!("Scope {}\nAgent packet {path}", value["context"]["scope"]);
    }
    if value["current"] == false {
        println!("No current report. Run gdd guard check.");
    }
    if let Some(items) = value["workflow"]["available"].as_array() {
        println!("Available packages {}", Value::Array(items.clone()));
    }
    let checks = value["checks"]
        .as_array()
        .or_else(|| value["check"]["checks"].as_array());
    for row in checks.into_iter().flatten() {
        let level = if row["blocking"] == true {
            ""
        } else {
            " (informational)"
        };
        println!(
            "  {} {}{} · {}",
            row["result"].as_str().unwrap_or_default(),
            row["id"].as_str().unwrap_or_default(),
            level,
            row["detail"].as_str().unwrap_or_default()
        );
    }
    Ok(())
}

pub fn run(command: GuardCommand) -> io::Result<ExitCode> {
    match command {
        GuardCommand::Install {
            policy,
            worktrunk,
            git_hooks,
            replace_policy,
        } => {
            write_output(
                None,
                &guard::install(&policy, worktrunk, git_hooks, replace_policy)?,
            )?;
        }
        GuardCommand::Worktrunk => print!("{}", guard::WORKTRUNK),
        GuardCommand::Start { format } | GuardCommand::Status { format, .. } => {
            let (value, code) = if let GuardCommand::Status { record, .. } = command {
                guard::status(record)?
            } else {
                guard::start()?
            };
            display(value, format)?;
            return Ok(ExitCode::from(code));
        }
        GuardCommand::Check {
            staged,
            revision,
            base,
            format,
        } => {
            let revision = (!staged).then_some(revision.as_deref().unwrap_or("HEAD"));
            let report = guard::check(revision, base.as_deref(), None)?;
            display(serde_json::to_value(&report)?, format)?;
            return Ok(ExitCode::from(report.exit_code()));
        }
        GuardCommand::PrePush => {
            for line in io::stdin().lock().lines() {
                let line = line?;
                let fields = line.split_whitespace().collect::<Vec<_>>();
                let [local, oid, _, _] = fields.as_slice() else {
                    return Err(io::Error::other("Invalid Git pre-push update."));
                };
                if oid.bytes().all(|b| b == b'0') {
                    continue;
                }
                let report = guard::check(Some(oid), None, local.strip_prefix("refs/heads/"))?;
                display(serde_json::to_value(&report)?, DisplayFormat::Text)?;
                if report.exit_code() != 0 {
                    return Ok(ExitCode::from(report.exit_code()));
                }
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}
