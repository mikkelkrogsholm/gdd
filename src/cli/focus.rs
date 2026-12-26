use crate::write_output;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(clap::Args)]
pub struct FocusArgs {
    /// Model matching the frozen workplan.
    path: PathBuf,
    /// Existing GDD workflow directory.
    #[arg(long)]
    run: PathBuf,
    /// gdd-focus/0.1 JSON for the frozen plan. Choose runner=docker or runner=codex.
    /// For Docker with Codex login, set agents.<name>.harness.type=codex.
    /// Either Codex route accepts codex_transport=app-server for observed gross-token stops.
    /// Use app-server-files for approved file edits with host-run checks and no worker shell.
    #[arg(long)]
    contract: PathBuf,
}

#[derive(clap::Subcommand)]
pub enum Command {
    /// Find local runtimes, existing Codex login and Docker harness support without starting a model.
    Doctor {
        #[arg(long, default_value = "text", value_parser = ["text", "json"])]
        format: String,
    },
    /// Hash the exact source inventory used by a local Focus host.
    Snapshot {
        #[arg(long)]
        root: PathBuf,
        /// Read a host-approved gdd-inventory/0.1 policy and expand all selected trees.
        #[arg(long, conflicts_with = "files")]
        inventory: Option<PathBuf>,
        #[arg(required_unless_present = "inventory")]
        files: Vec<String>,
    },
    /// Read one live host-supervised dispatch. No execution, token reservation or Focus ledger recovery.
    Brief {
        path: PathBuf,
        #[arg(long)]
        run: PathBuf,
        #[arg(long)]
        package: String,
        #[arg(long)]
        attempt: String,
        /// Reject oversized briefs without dropping controls.
        #[arg(long, default_value_t = 32000)]
        brief_bytes: usize,
        #[arg(long)]
        host_context: Option<PathBuf>,
    },
    /// Inspect the worker route, model, budgets and next batch without starting agents.
    #[command(
        long_about = "Inspect the worker route, model, budgets and next batch without starting agents.\n\nRead status for the next batch and completion.status for the remaining plan. A ready batch can still leave too few attempts to finish. Inspect readiness_blockers for each package.\n\nPreview accepts a draft contract pinned to the frozen plan. Use gdd work to read an existing run without a Focus contract. When preparing to dispatch a worker, use gdd focus doctor and preflight to check the runtime and host."
    )]
    Preview {
        #[command(flatten)]
        args: FocusArgs,
        /// Same trusted decision context as workflow status. Execution checks its own host.
        #[arg(long)]
        host_context: Option<PathBuf>,
    },
    /// Check the approved local host, source and selected runner before spending tokens.
    #[command(
        long_about = "Check the approved local host, source and selected runner before spending tokens.\n\nUse gdd focus doctor to discover alternatives. Preflight checks the selected Codex transport and any Docker Codex harness configuration. Read completion.status separately for limits on the remaining plan. Preflight does not dispatch workers or reserve tokens."
    )]
    Preflight {
        #[command(flatten)]
        args: FocusArgs,
        #[arg(long)]
        host_policy: PathBuf,
    },
    /// Execute approved packages until acceptance, review or a limit.
    #[command(
        long_about = "Execute approved packages until acceptance, review or a limit.\n\nUse gdd focus doctor to detect Docker Agent, Codex CLI and its existing login. Set runner=docker for a Docker provider/model or for agents.<name>.harness.type=codex. Set runner=codex to use Codex CLI directly. Preview and preflight the reviewed contract before starting an isolated worker. The local host can retry the same stopped package once with a reviewed checkpoint when retry_review and checkpoint_review are approved and the original allowance still fits."
    )]
    Run {
        #[command(flatten)]
        args: FocusArgs,
        /// Absolute path of the trusted host executable. This command can run code.
        #[arg(
            long,
            required_unless_present = "host_policy",
            conflicts_with = "host_policy"
        )]
        host: Option<PathBuf>,
        /// Readiness input for an external host. Each authorized event still needs its host reply.
        #[arg(long, requires = "host", conflicts_with = "host_policy")]
        host_context: Option<PathBuf>,
        /// Operator-approved local host policy. Its commands can run code.
        #[arg(long)]
        host_policy: Option<PathBuf>,
        /// Absolute path of an approved lead for bounded schedule repairs.
        #[arg(long, requires = "host_policy")]
        lead: Option<PathBuf>,
    },
}

pub fn run(command: Command) -> io::Result<ExitCode> {
    let report = match command {
        Command::Doctor { format } => {
            let report = gdd::focus::doctor()?;
            if format == "text" {
                print!("{}", gdd::focus::doctor_text(&report));
            } else {
                write_output(None, &report)?;
            }
            return Ok(ExitCode::SUCCESS);
        }
        Command::Snapshot {
            root,
            inventory,
            files,
        } => {
            let snapshot = match inventory {
                Some(path) => {
                    let policy =
                        gdd::host::VerificationInventory::try_from(&crate::read_input(path)?)?;
                    policy.snapshot(&root)?
                }
                None => {
                    let files = files.iter().map(String::as_str).collect::<Vec<_>>();
                    gdd::host::snapshot_code(&root, &files)?
                }
            };
            write_output(None, &snapshot)?;
            return Ok(ExitCode::SUCCESS);
        }
        Command::Brief {
            path,
            run,
            package,
            attempt,
            brief_bytes,
            host_context,
        } => {
            let brief = gdd::focus::supervised_brief(
                &path,
                &run,
                &package,
                &attempt,
                brief_bytes,
                crate::tool_input(host_context)?.as_ref(),
            )?;
            write_output(None, &brief)?;
            return Ok(ExitCode::SUCCESS);
        }
        Command::Preview {
            args: a,
            host_context,
        } => gdd::focus::preview_with_context(
            &a.path,
            &a.run,
            &a.contract,
            crate::tool_input(host_context)?.as_ref(),
        )?,
        Command::Preflight {
            args: a,
            host_policy,
        } => gdd::focus::preflight(&a.path, &a.run, &a.contract, &host_policy)?,
        Command::Run {
            args: a,
            host: Some(host),
            host_context,
            ..
        } => gdd::focus::run_with_context(
            &a.path,
            &a.run,
            &a.contract,
            &host,
            crate::tool_input(host_context)?.as_ref(),
        )?,
        Command::Run {
            args: a,
            host_policy: Some(policy),
            lead: Some(lead),
            ..
        } => gdd::focus::run_local_with_lead(&a.path, &a.run, &a.contract, &policy, &lead)?,
        Command::Run {
            args: a,
            host_policy: Some(policy),
            ..
        } => gdd::focus::run_local(&a.path, &a.run, &a.contract, &policy)?,
        Command::Run { .. } => unreachable!("clap requires a host or a host policy"),
    };
    write_output(None, &report)?;
    Ok(ExitCode::from(
        if matches!(report["status"].as_str(), Some("ready" | "accepted")) {
            0
        } else {
            2
        },
    ))
}
