use crate::{cli_path, read_input, tool_input, write_json, write_output};
use gdd::validation;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(clap::Args)]
pub struct WorkflowArgs {
    #[arg(allow_negative_numbers = true)]
    path: PathBuf,
    #[arg(long, allow_negative_numbers = true)]
    host_context: Option<PathBuf>,
    #[arg(long, allow_negative_numbers = true)]
    output: Option<PathBuf>,
}

#[derive(clap::Subcommand)]
pub enum Command {
    /// Derive complete development packets and assess package readiness.
    #[command(args_override_self = true)]
    Plan {
        #[command(flatten)]
        args: WorkflowArgs,
        #[arg(long, allow_negative_numbers = true)]
        request: PathBuf,
    },
    /// Re-derive a supplied workplan and compare its entire payload.
    #[command(args_override_self = true)]
    Verify {
        #[command(flatten)]
        args: WorkflowArgs,
        #[arg(long, allow_negative_numbers = true)]
        plan: PathBuf,
    },
    /// Publish a new draft run from a verified workplan.
    #[command(args_override_self = true)]
    Create {
        #[command(flatten)]
        args: WorkflowArgs,
        #[arg(long, allow_negative_numbers = true)]
        plan: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        run: PathBuf,
    },
    /// Publish or replay one host-reported workflow transition.
    #[command(args_override_self = true)]
    Event {
        #[command(flatten)]
        args: WorkflowArgs,
        #[arg(long, allow_negative_numbers = true)]
        run: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        event: PathBuf,
        /// For accept events, rerun Guard on HEAD and require a matching host code revision.
        #[arg(long, requires = "host_context")]
        require_guard: bool,
    },
    /// Record a stopped worker without its response. Other available packages can continue.
    Block {
        #[command(flatten)]
        args: WorkflowArgs,
        #[arg(long)]
        run: PathBuf,
        #[arg(long)]
        package: String,
        #[arg(long)]
        attempt: String,
        /// Journal head returned by workflow status.
        #[arg(long)]
        expected_revision: String,
        #[arg(long)]
        idempotency_key: String,
        #[arg(long, value_parser = ["policy", "interrupted", "unavailable", "needs-review"])]
        reason: String,
        /// Optional required check ID from this package.
        #[arg(long)]
        check: Option<String>,
    },
    /// Replay a run journal and assess its current gates.
    #[command(args_override_self = true)]
    Status {
        #[command(flatten)]
        args: WorkflowArgs,
        #[arg(long, allow_negative_numbers = true)]
        run: PathBuf,
    },
}

// Reserve the caller's exact destination before touching the journal. Drop
// the reservation on a rejected transition or incomplete write.
struct Delivery(Option<tempfile::NamedTempFile>);

impl Delivery {
    fn reserve(output: Option<&Path>, run: &Path) -> io::Result<Self> {
        let Some(path) = output else {
            return Ok(Self(None));
        };
        let parent = |p: &Path| {
            p.parent()
                .filter(|d| !d.as_os_str().is_empty())
                .unwrap_or(Path::new("."))
                .canonicalize()
        };
        let destination = parent(path).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!(
                    "Cannot resolve output {} before publication ({error}).",
                    path.display()
                ),
            )
        })?;
        let journal = if run.try_exists()? {
            run.canonicalize()?
        } else {
            parent(run)?.join(
                run.file_name()
                    .ok_or_else(|| io::Error::other("Invalid run path."))?,
            )
        };
        if destination.starts_with(&journal)
            || path
                .file_name()
                .is_some_and(|f| destination.join(f) == journal)
        {
            return Err(io::Error::other(
                "Choose a workflow output outside the journal.",
            ));
        }
        let file = std::fs::File::create_new(path).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!(
                    "Cannot reserve output {} before publication ({error}).",
                    path.display()
                ),
            )
        })?;
        let guard = tempfile::TempPath::try_from_path(path)?;
        Ok(Self(Some(tempfile::NamedTempFile::from_parts(file, guard))))
    }

    fn send(
        self,
        value: &impl serde::Serialize,
        publication: impl FnOnce() -> String,
    ) -> io::Result<()> {
        let deliver = || -> io::Result<()> {
            if let Some(mut file) = self.0 {
                write_json(&mut file, value)?;
                file.flush()?;
                file.keep()?;
                Ok(())
            } else {
                let mut out = io::stdout().lock();
                write_json(&mut out, value)?;
                out.flush()
            }
        };
        deliver().map_err(|error| io::Error::new(error.kind(),
            format!("{} Result delivery failed ({error}). Inspect gdd workflow status before proceeding.", publication())))
    }
}

fn advance(
    path: &Path,
    run: PathBuf,
    event: &gdd::input::Value,
    host: Option<&gdd::input::Value>,
    output: Option<&Path>,
) -> io::Result<u8> {
    let run = cli_path(run);
    let delivery = Delivery::reserve(output, &run)?;
    let result = gdd::workflow_run::advance_run(path, &run, event, host)?;
    delivery.send(&result, || match &result.receipt {
        Some(receipt) => {
            let state = if result.replayed {
                "already committed"
            } else {
                "committed"
            };
            format!(
                "Event {} {state} at {}. Replaying this key cannot dispatch work again.",
                receipt["event"]["idempotency_key"], receipt["revision"]
            )
        }
        None => "No event was committed.".into(),
    })?;
    Ok(result.exit_code())
}

pub fn run(command: Command) -> io::Result<ExitCode> {
    let args = match &command {
        Command::Plan { args, .. }
        | Command::Verify { args, .. }
        | Command::Create { args, .. }
        | Command::Event { args, .. }
        | Command::Block { args, .. }
        | Command::Status { args, .. } => args,
    };
    let path = cli_path(args.path.clone());
    let output = args.output.clone().map(cli_path);
    if let Some(output) = &output
        && output.exists()
    {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("Output already exists: {}", output.display()),
        ));
    }
    let host = tool_input(args.host_context.clone().map(cli_path))?;
    let code = match command {
        Command::Plan { request, .. } => {
            let input = read_input(cli_path(request))?;
            let receipt = gdd::workflow::prepare_workflow(&path, &input, host.as_ref())?;
            if let Some(output) = &output {
                write_output(Some(output), &receipt.artifact)?;
            }
            write_output(None, &receipt)?;
            receipt.report.exit_code()
        }
        Command::Verify { plan, .. } => {
            let input = read_input(cli_path(plan))?;
            let report = gdd::workflow::verify_workflow(&path, &input, host.as_ref())?;
            write_output(output.as_deref(), &report)?;
            report.exit_code()
        }
        Command::Create { plan, run, .. } => {
            let plan = read_input(cli_path(plan))?;
            let run = cli_path(run);
            let delivery = Delivery::reserve(output.as_deref(), &run)?;
            let result = gdd::workflow_run::create_run(&path, &plan, &run, host.as_ref())?;
            delivery.send(&result, || format!("Run committed at {}.", result.revision))?;
            result.report.exit_code()
        }
        Command::Event {
            run,
            event,
            require_guard,
            ..
        } => {
            let event = read_input(cli_path(event))?;
            if require_guard {
                if validation::to_json(&event)?["type"] != "accept" {
                    return Err(io::Error::other(
                        "--require-guard applies to accept events only.",
                    ));
                }
                let context = host
                    .as_ref()
                    .ok_or_else(|| io::Error::other("Guard requires a host context."))?;
                let check = gdd::guard::check_acceptance(&path, &run, context)?;
                if check.exit_code() != 0 {
                    write_json(&mut io::stderr(), &check)?;
                    return Ok(ExitCode::from(check.exit_code()));
                }
            }
            advance(&path, run, &event, host.as_ref(), output.as_deref())?
        }
        Command::Block {
            run,
            package,
            attempt,
            expected_revision,
            idempotency_key,
            reason,
            check,
            ..
        } => {
            let mut event = serde_json::json!({
                "type":"block", "package":package, "attempt":attempt,
                "expected_revision":expected_revision, "idempotency_key":idempotency_key,
                "reason":reason
            });
            if let Some(id) = check {
                event["check"] = id.into();
            }
            advance(
                &path,
                run,
                &gdd::input::Value::from(&event),
                host.as_ref(),
                output.as_deref(),
            )?
        }
        Command::Status { run, .. } => {
            let result = gdd::workflow_run::run_status(&path, &cli_path(run), host.as_ref())?;
            write_output(output.as_deref(), &result)?;
            result.report.exit_code()
        }
    };
    Ok(ExitCode::from(code))
}
