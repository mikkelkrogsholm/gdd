#[path = "cli/coverage.rs"]
mod coverage_cli;
#[path = "cli/guard.rs"]
mod guard_cli;
#[path = "cli/law.rs"]
mod law_cli;
#[path = "cli/pdd.rs"]
mod pdd_cli;
#[path = "cli/wiki.rs"]
mod wiki_cli;
#[path = "cli/work.rs"]
mod work_cli;
#[path = "cli/workspace.rs"]
mod workspace_cli;

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use gdd::validation::{self, Activity, Profile, ValidationOptions};
use gdd::{DEFAULT_PROJECT_ID, DEFAULT_TITLE, bundle, verification};
use serde::Serialize;

#[derive(Parser)]
#[command(version, about = "Graph-Driven Development project tools")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, ValueEnum)]
enum DisplayFormat {
    Json,
    Text,
}

#[derive(clap::Args)]
struct WorkflowArgs {
    #[arg(allow_negative_numbers = true)]
    path: PathBuf,
    #[arg(long, allow_negative_numbers = true)]
    host_context: Option<PathBuf>,
    #[arg(long, allow_negative_numbers = true)]
    output: Option<PathBuf>,
}

#[derive(Subcommand)]
enum WorkflowCommand {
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

#[derive(Subcommand)]
enum GraphifyCommand {
    /// Compare reviewed links between ideal model nodes and observed code.
    Align {
        path: PathBuf,
        #[arg(long)]
        observations: PathBuf,
        #[arg(long)]
        mapping: PathBuf,
        #[arg(long)]
        previous_observations: Option<PathBuf>,
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Preserve a raw artifact and publish a new observation bundle.
    #[command(args_override_self = true)]
    Import {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        output: PathBuf,
        /// Input profile. The default reads versioned Graphify graph.json files.
        #[arg(long, default_value = gdd::graphify::SCHEMA_V1_PROFILE, allow_negative_numbers = true)]
        profile: String,
        #[arg(long, allow_negative_numbers = true)]
        producer_version: Option<String>,
        #[arg(long, allow_negative_numbers = true)]
        code_revision: Option<String>,
        #[arg(long, default_value = "source.graphify", allow_negative_numbers = true)]
        source_id: String,
    },
    /// Assess a raw artifact or revalidate an observation bundle.
    #[command(args_override_self = true)]
    Validate {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        profile: Option<String>,
        #[arg(long, allow_negative_numbers = true)]
        producer_version: Option<String>,
    },
    /// Recover the original bytes to a new file.
    #[command(args_override_self = true)]
    Export {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        output: PathBuf,
    },
    /// Build an unaccepted model sketch from an explicit observation mapping.
    #[command(args_override_self = true)]
    Propose {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        mapping: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        output: PathBuf,
        #[arg(long, default_value = "gdd/0.3", value_parser = ["gdd/0.2", "gdd/0.3"])]
        format: String,
    },
}

#[derive(clap::Args)]
struct FocusArgs {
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

#[derive(Subcommand)]
enum FocusCommand {
    /// Find local runtimes, existing Codex login and Docker harness support without starting a model.
    Doctor {
        #[arg(long, default_value = "text", value_parser = ["text", "json"])]
        format: String,
    },
    /// Hash the exact source inventory used by a local Focus host.
    Snapshot {
        #[arg(long)]
        root: PathBuf,
        #[arg(required = true)]
        files: Vec<String>,
    },
    /// Inspect the worker route, model, budgets and next batch without starting agents.
    #[command(
        long_about = "Inspect the worker route, model, budgets and next batch without starting agents.\n\nPreview accepts a draft contract pinned to the frozen plan. Use gdd work to read an existing run without a Focus contract. When preparing to dispatch a worker, use gdd focus doctor and preflight to check the runtime and host."
    )]
    Preview(FocusArgs),
    /// Check the approved local host, source and selected runner before spending tokens.
    #[command(
        long_about = "Check the approved local host, source and selected runner before spending tokens.\n\nUse gdd focus doctor to discover alternatives. Preflight checks the selected Codex transport and any Docker Codex harness configuration. It does not dispatch workers or reserve tokens."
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
        /// Operator-approved local host policy. Its commands can run code.
        #[arg(long)]
        host_policy: Option<PathBuf>,
        /// Absolute path of an approved lead for bounded schedule repairs.
        #[arg(long, requires = "host_policy")]
        lead: Option<PathBuf>,
    },
}

impl FocusCommand {
    fn execute(self) -> io::Result<ExitCode> {
        let report = match self {
            Self::Doctor { format } => {
                let report = gdd::focus::doctor()?;
                if format == "text" {
                    print!("{}", gdd::focus::doctor_text(&report));
                } else {
                    write_output(None, &report)?;
                }
                return Ok(ExitCode::SUCCESS);
            }
            Self::Snapshot { root, files } => {
                let files = files.iter().map(String::as_str).collect::<Vec<_>>();
                write_output(None, &gdd::host::snapshot_code(&root, &files)?)?;
                return Ok(ExitCode::SUCCESS);
            }
            Self::Preview(a) => gdd::focus::preview(&a.path, &a.run, &a.contract)?,
            Self::Preflight {
                args: a,
                host_policy,
            } => gdd::focus::preflight(&a.path, &a.run, &a.contract, &host_policy)?,
            Self::Run {
                args: a,
                host: Some(host),
                ..
            } => gdd::focus::run(&a.path, &a.run, &a.contract, &host)?,
            Self::Run {
                args: a,
                host_policy: Some(policy),
                lead: Some(lead),
                ..
            } => gdd::focus::run_local_with_lead(&a.path, &a.run, &a.contract, &policy, &lead)?,
            Self::Run {
                args: a,
                host_policy: Some(policy),
                ..
            } => gdd::focus::run_local(&a.path, &a.run, &a.contract, &policy)?,
            Self::Run { .. } => unreachable!("clap requires a host or a host policy"),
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
}

#[derive(Subcommand)]
enum Command {
    /// List this CLI's version, commands, model formats and built-in profiles as JSON.
    Capabilities,
    /// Discover, preview and execute bounded work packages with Docker Agent or Codex CLI.
    Focus {
        #[command(subcommand)]
        command: FocusCommand,
    },
    /// Publish or explore a versioned graph spanning independent projects.
    Workspace {
        #[command(subcommand)]
        command: workspace_cli::Command,
    },
    /// Enforce reviewed architecture and behavior on a Git tree.
    Guard {
        #[command(subcommand)]
        command: guard_cli::GuardCommand,
    },
    /// Track graph progress, assignments, blockers, checks and issues. Use --watch to follow changes.
    Work(work_cli::WorkArgs),
    /// Inspect project wiki sections, graph references and open questions.
    Wiki(wiki_cli::WikiArgs),
    /// Link tracker issues and publish work results.
    Issues {
        #[command(subcommand)]
        command: work_cli::IssueCommand,
    },
    /// Check explicit architecture constraints against static Python imports.
    #[command(args_override_self = true)]
    CheckCode {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        root: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        implementation: String,
        #[arg(long, allow_negative_numbers = true)]
        profile: String,
        /// Override the shipped CPython 3.11.15 Linux aarch64 target with a JSON descriptor.
        #[arg(long, allow_negative_numbers = true)]
        python_runtime: Option<PathBuf>,
        #[arg(long, allow_negative_numbers = true)]
        records: Option<PathBuf>,
        #[arg(long, allow_negative_numbers = true)]
        scope: Vec<String>,
        #[arg(long, allow_negative_numbers = true)]
        exclude: Vec<String>,
        #[arg(long, allow_negative_numbers = true)]
        output: Option<PathBuf>,
    },
    /// Import, verify, recover or propose from Graphify observations.
    Graphify {
        #[command(subcommand)]
        command: GraphifyCommand,
    },
    /// Prepare and verify development packets, manage runs, and publish run events.
    Workflow {
        #[command(subcommand)]
        command: WorkflowCommand,
    },
    /// Create a valid, unready GDD 0.3 project draft.
    #[command(args_override_self = true)]
    Init {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, default_value = DEFAULT_PROJECT_ID, allow_negative_numbers = true)]
        project_id: String,
        #[arg(long, default_value = DEFAULT_TITLE, allow_negative_numbers = true)]
        title: String,
        /// Start the graph with a linked, editable project wiki.
        #[arg(long)]
        wiki: bool,
        /// Require a minimum depth of verification for each target action.
        #[arg(long, value_enum)]
        verification_profile: Option<verification::Level>,
    },
    /// Plan proof obligations and inspect current checks without running a verifier.
    Pdd(pdd_cli::Args),
    /// Compare a project to an independent requirement profile, such as eu-cra.
    Coverage(coverage_cli::Args),
    /// Fetch, inspect or check the official XML behind built-in EU catalogs.
    Law {
        #[command(subcommand)]
        command: law_cli::Command,
    },
    /// Summarize scoped assessments and open questions from one model capture.
    #[command(args_override_self = true)]
    Status {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        scope: Vec<String>,
        #[arg(long, allow_negative_numbers = true)]
        host_context: Option<PathBuf>,
        #[arg(long, allow_negative_numbers = true)]
        run: Option<PathBuf>,
        #[arg(long, allow_negative_numbers = true)]
        implementation: Option<String>,
        #[arg(long, allow_negative_numbers = true)]
        code_revision: Option<String>,
        #[arg(long, value_enum, default_value = "implementation")]
        activity: Activity,
        #[arg(long, value_enum, default_value = "json")]
        format: DisplayFormat,
        #[arg(long, allow_negative_numbers = true)]
        output: Option<PathBuf>,
    },
    /// Compare two model snapshots by stable identity.
    #[command(args_override_self = true)]
    Diff {
        #[arg(allow_negative_numbers = true)]
        base: PathBuf,
        #[arg(allow_negative_numbers = true)]
        head: PathBuf,
        #[arg(long, value_enum, default_value = "json")]
        format: DisplayFormat,
        #[arg(long, allow_negative_numbers = true)]
        output: Option<PathBuf>,
    },
    /// Explain declared change consumers and supporting model context.
    #[command(args_override_self = true)]
    Impact {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, required = true, allow_negative_numbers = true)]
        scope: Vec<String>,
        #[arg(long, allow_negative_numbers = true)]
        implementation: Option<String>,
        #[arg(long, value_enum, default_value = "json")]
        format: DisplayFormat,
        #[arg(long, allow_negative_numbers = true)]
        output: Option<PathBuf>,
    },
    /// Save a self-contained, read-only native graph view.
    #[command(args_override_self = true)]
    View {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        output: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        scope: Vec<String>,
    },
    /// Find structural gaps and source-backed review questions.
    Gaps {
        path: PathBuf,
        /// Exit 1 when structural findings or review questions remain open.
        #[arg(long)]
        check: bool,
        /// Check the selected nodes and their context. Repeat to combine scopes.
        #[arg(long)]
        scope: Vec<String>,
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Inspect advisory journey, component and data perspectives.
    #[command(args_override_self = true)]
    Perspectives {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        output: Option<PathBuf>,
    },
    /// Derive component interfaces, ownership and community call boundaries.
    #[command(args_override_self = true)]
    Boundaries {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        output: Option<PathBuf>,
    },
    /// Assess the applicability of an advisory design review.
    #[command(args_override_self = true)]
    DesignReview {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, allow_negative_numbers = true)]
        review: Option<PathBuf>,
        #[arg(long, allow_negative_numbers = true)]
        implementation: String,
        #[arg(long, allow_negative_numbers = true)]
        code_revision: String,
        #[arg(long, allow_negative_numbers = true)]
        scope: Vec<String>,
        #[arg(long, allow_negative_numbers = true)]
        output: Option<PathBuf>,
    },
    /// Compute the portable revision of a GDD 0.2 or 0.3 bundle.
    Snapshot {
        path: PathBuf,
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Extract revision-bound read context for the selected model nodes.
    #[command(args_override_self = true)]
    Context {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        #[arg(long, required = true, allow_negative_numbers = true)]
        scope: Vec<String>,
        #[arg(long, allow_negative_numbers = true)]
        output: Option<PathBuf>,
    },
    /// Validate a GDD document or model bundle.
    #[command(args_override_self = true)]
    Validate {
        #[arg(allow_negative_numbers = true)]
        path: PathBuf,
        /// Primary GDD model when the positional input is a secondary records file.
        #[arg(long)]
        model: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "model")]
        profile: Vec<Profile>,
        #[arg(long)]
        scope: Vec<String>,
        #[arg(long = "unsupported-extension")]
        unsupported_extensions: Vec<String>,
        #[arg(long)]
        host_context: Option<PathBuf>,
        #[arg(long, value_enum)]
        activity: Option<Activity>,
        #[arg(long)]
        package: Option<PathBuf>,
        #[arg(long)]
        parallel_plan: Option<PathBuf>,
        /// Portable view file to verify against the current model snapshot.
        #[arg(long, allow_negative_numbers = true)]
        view: Option<PathBuf>,
        /// Raw Graphify artifact or observations bundle for model-bound integration.
        #[arg(long, allow_negative_numbers = true)]
        graphify: Option<PathBuf>,
        #[arg(long, allow_negative_numbers = true)]
        graphify_profile: Option<String>,
        #[arg(long, allow_negative_numbers = true)]
        graphify_producer_version: Option<String>,
        /// Compare the original and reconstructed values in an import audit.
        #[arg(long, allow_negative_numbers = true)]
        import_audit: Option<PathBuf>,
        /// Explain readiness diagnostics and their scope paths on stderr.
        #[arg(long)]
        explain: bool,
        #[arg(long)]
        output: Option<PathBuf>,
    },
}

// Match the CLI's pathlib argument spelling without resolving symlinks or
// cancelling parent-directory components, which can change which file is read.
fn cli_path(path: PathBuf) -> PathBuf {
    let mut normalized: PathBuf = path
        .components()
        .filter(|part| *part != std::path::Component::CurDir)
        .collect();
    if normalized.as_os_str().is_empty() {
        normalized.push(".");
    }
    #[cfg(unix)]
    if path.as_os_str().as_encoded_bytes().starts_with(b"//")
        && !path.as_os_str().as_encoded_bytes().starts_with(b"///")
        && let Ok(relative) = normalized.strip_prefix("/")
    {
        return Path::new("//").join(relative);
    }
    normalized
}

fn write_json(writer: &mut impl Write, value: &impl Serialize) -> io::Result<()> {
    serde_json::to_writer_pretty(&mut *writer, value)?;
    writeln!(writer)
}

fn write_output(output: Option<&Path>, value: &impl Serialize) -> io::Result<()> {
    if let Some(path) = output {
        write_json(&mut File::create_new(path)?, value)
    } else {
        write_json(&mut io::stdout().lock(), value)
    }
}

fn write_text(output: Option<&Path>, text: &str) -> io::Result<()> {
    if let Some(path) = output {
        File::create_new(path)?.write_all(text.as_bytes())
    } else {
        io::stdout().lock().write_all(text.as_bytes())
    }
}

fn tool_input(path: Option<PathBuf>) -> io::Result<Option<gdd::input::Value>> {
    let Some(path) = path else {
        return Ok(None);
    };
    match read_input(path)? {
        gdd::input::Value::Null => Ok(None),
        value => Ok(Some(value)),
    }
}

fn read_input(path: PathBuf) -> io::Result<gdd::input::Value> {
    gdd::input::parse(&std::fs::read(path)?).map_err(io::Error::other)
}

fn workflow_command(command: WorkflowCommand) -> io::Result<ExitCode> {
    let args = match &command {
        WorkflowCommand::Plan { args, .. }
        | WorkflowCommand::Verify { args, .. }
        | WorkflowCommand::Create { args, .. }
        | WorkflowCommand::Event { args, .. }
        | WorkflowCommand::Block { args, .. }
        | WorkflowCommand::Status { args, .. } => args,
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
        WorkflowCommand::Plan { request, .. } => {
            let input = read_input(cli_path(request))?;
            let receipt = gdd::workflow::prepare_workflow(&path, &input, host.as_ref())?;
            if let Some(output) = &output {
                write_output(Some(output), &receipt.artifact)?;
            }
            write_output(None, &receipt)?;
            receipt.report.exit_code()
        }
        WorkflowCommand::Verify { plan, .. } => {
            let input = read_input(cli_path(plan))?;
            let report = gdd::workflow::verify_workflow(&path, &input, host.as_ref())?;
            write_output(output.as_deref(), &report)?;
            report.exit_code()
        }
        WorkflowCommand::Create { plan, run, .. } => {
            let plan = read_input(cli_path(plan))?;
            let result =
                gdd::workflow_run::create_run(&path, &plan, &cli_path(run), host.as_ref())?;
            write_output(output.as_deref(), &result)?;
            result.report.exit_code()
        }
        WorkflowCommand::Event {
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
            let result =
                gdd::workflow_run::advance_run(&path, &cli_path(run), &event, host.as_ref())?;
            write_output(output.as_deref(), &result)?;
            result.exit_code()
        }
        WorkflowCommand::Block {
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
            let result = gdd::workflow_run::advance_run(
                &path,
                &cli_path(run),
                &gdd::input::Value::from(&event),
                host.as_ref(),
            )?;
            write_output(output.as_deref(), &result)?;
            result.exit_code()
        }
        WorkflowCommand::Status { run, .. } => {
            let result = gdd::workflow_run::run_status(&path, &cli_path(run), host.as_ref())?;
            write_output(output.as_deref(), &result)?;
            result.report.exit_code()
        }
    };
    Ok(ExitCode::from(code))
}

fn graphify_command(command: GraphifyCommand) -> io::Result<ExitCode> {
    use gdd::graphify::{GraphifyOptions, export_graphify, import_graphify, verify_graphify};
    let report = match command {
        GraphifyCommand::Align {
            path,
            observations,
            mapping,
            previous_observations,
            output,
        } => {
            let alignment = gdd::graphify::alignment::align_with_previous(
                &path,
                &observations,
                &mapping,
                previous_observations.as_deref(),
            )?;
            write_output(output.as_deref(), &alignment)?;
            return Ok(ExitCode::SUCCESS);
        }
        GraphifyCommand::Import {
            path,
            output,
            profile,
            producer_version,
            code_revision,
            source_id,
        } => import_graphify(
            &cli_path(path),
            &cli_path(output),
            GraphifyOptions {
                profile: Some(&profile),
                producer_version: producer_version.as_deref(),
                code_revision: code_revision.as_deref(),
                source_id: &source_id,
                ..Default::default()
            },
        )?,
        GraphifyCommand::Validate {
            path,
            profile,
            producer_version,
        } => verify_graphify(
            &cli_path(path),
            profile.as_deref(),
            producer_version.as_deref(),
        )?,
        GraphifyCommand::Propose {
            path,
            mapping,
            output,
            format,
        } => {
            let mapping = validation::to_json(&read_input(cli_path(mapping))?)?;
            let proposal = gdd::graphify::propose_graphify_to_file(
                &cli_path(path),
                &mapping,
                &cli_path(output),
                &format,
            )?;
            write_output(None, &proposal)?;
            return Ok(ExitCode::SUCCESS);
        }
        GraphifyCommand::Export { path, output } => {
            export_graphify(&cli_path(path), &cli_path(output))?
        }
    };
    write_output(None, &report)?;
    Ok(ExitCode::from(report.exit_code()))
}

/// Discover the installed interface without reading a project or contacting a service.
fn capabilities() -> io::Result<()> {
    let cli = Cli::command();
    let commands: Vec<_> = cli
        .get_subcommands()
        .filter(|command| !command.is_hide_set())
        .map(|command| command.get_name())
        .collect();
    let profiles = gdd::coverage::law::BUILTINS
        .iter()
        .map(|law| {
            let profile = law.profile()?;
            Ok(serde_json::json!({
                "id": profile.id, "version": profile.version,
                "requirements": profile.requirements.len(), "celex": law.celex(),
                "source": profile.source, "source_sha256": profile.source_sha256,
                "archive": law.archive()
            }))
        })
        .collect::<io::Result<Vec<_>>>()?;
    write_output(
        None,
        &serde_json::json!({
            "format": "gdd-capabilities/1",
            "tool": {"name": "gdd", "version": env!("CARGO_PKG_VERSION")},
            "commands": commands,
            "model_formats": ["gdd/0.2", "gdd/0.3"],
            "default_model_format": "gdd/0.3",
            "graphify_profiles": [
                gdd::graphify::SCHEMA_V1_PROFILE,
                gdd::graphify::NODE_LINK_PROFILE,
                gdd::graphify::AST_PROFILE
            ],
            "coverage_profiles": profiles,
            "verification_profiles": <verification::Level as clap::ValueEnum>::value_variants(),
            "focus": gdd::focus::capabilities()
        }),
    )
}

fn run() -> io::Result<ExitCode> {
    if let Some(code) = gdd::focus::codex_entrypoint()? {
        return Ok(ExitCode::from(code));
    }
    match Cli::parse().command {
        Command::Capabilities => capabilities()?,
        Command::Workspace { command } => return workspace_cli::run(command),
        Command::Guard { command } => return guard_cli::run(command),
        Command::Work(args) => work_cli::show(args)?,
        Command::Wiki(args) => return wiki_cli::show(args),
        Command::Issues { command } => work_cli::issue_command(command)?,
        Command::Init {
            path,
            project_id,
            title,
            wiki,
            verification_profile,
        } => {
            if wiki {
                write_json(
                    &mut io::stdout().lock(),
                    &gdd::init_wiki_with_profile(&path, &project_id, &title, verification_profile)?,
                )?;
            } else {
                write_json(
                    &mut io::stdout().lock(),
                    &gdd::init_project_with_profile(
                        &path,
                        &project_id,
                        &title,
                        verification_profile,
                    )?,
                )?;
            }
        }
        Command::Workflow { command } => return workflow_command(command),
        Command::Focus { command } => return command.execute(),
        Command::CheckCode {
            path,
            root,
            implementation,
            profile,
            python_runtime,
            records,
            scope,
            exclude,
            output,
        } => {
            use gdd::code_check::{CodeCheckOptions, PythonRuntime, check_code};
            let runtime = match python_runtime {
                Some(path) => PythonRuntime::from_json(&std::fs::read(cli_path(path))?)?,
                None => PythonRuntime::reference()?,
            };
            let records = records.map(cli_path);
            let report = check_code(
                &cli_path(path),
                CodeCheckOptions {
                    root: &cli_path(root),
                    implementation: &implementation,
                    profile: &profile,
                    records: records.as_deref(),
                    scope: &scope,
                    exclude: &exclude,
                    runtime: &runtime,
                },
            )?;
            write_output(output.map(cli_path).as_deref(), &report)?;
            let code = match report["result"].as_str() {
                Some("PASS") => 0,
                Some("FAIL") => 1,
                _ => 2,
            };
            return Ok(ExitCode::from(code));
        }
        Command::Graphify { command } => return graphify_command(command),
        Command::Pdd(args) => return pdd_cli::show(args),
        Command::Coverage(args) => return coverage_cli::show(args),
        Command::Law { command } => return law_cli::run(command),
        Command::Status {
            path,
            run,
            scope,
            host_context,
            implementation,
            code_revision,
            activity,
            format,
            output,
        } => {
            let path = cli_path(path);
            let output = output.map(cli_path);
            let host = tool_input(host_context.map(cli_path))?;
            let options = gdd::status::StatusOptions {
                scope: &scope,
                host_context: host.as_ref(),
                implementation: implementation.as_deref(),
                code_revision: code_revision.as_deref(),
                activity,
            };
            let status = match run {
                Some(directory) => {
                    gdd::status::project_status_with_run(&path, &cli_path(directory), options)?
                }
                None => gdd::status::project_status(&path, options)?,
            };
            match format {
                DisplayFormat::Json => write_output(output.as_deref(), &status)?,
                DisplayFormat::Text => {
                    let text = gdd::status::status_text(&status);
                    write_text(output.as_deref(), &text)?;
                }
            }
            return Ok(ExitCode::from(status.exit_code));
        }
        Command::Diff {
            base,
            head,
            format,
            output,
        } => {
            let result = gdd::model_diff::diff_models(&cli_path(base), &cli_path(head))?;
            let output = output.map(cli_path);
            match format {
                DisplayFormat::Json => write_output(output.as_deref(), &result)?,
                DisplayFormat::Text => {
                    write_text(output.as_deref(), &gdd::model_diff::diff_text(&result))?
                }
            }
            return Ok(ExitCode::from(result.exit_code));
        }
        Command::Impact {
            path,
            scope,
            implementation,
            format,
            output,
        } => {
            let report =
                gdd::impact::analyze_impact(&cli_path(path), &scope, implementation.as_deref())?;
            let output = output.map(cli_path);
            match format {
                DisplayFormat::Json => write_output(output.as_deref(), &report)?,
                DisplayFormat::Text => {
                    write_text(output.as_deref(), &gdd::impact::impact_text(&report))?
                }
            }
            return Ok(ExitCode::from(report.exit_code));
        }
        Command::View {
            path,
            output,
            scope,
        } => {
            let report = gdd::view::render_view(&cli_path(path), &cli_path(output), &scope)?;
            write_output(None, &report)?;
        }
        Command::Gaps {
            path,
            scope,
            output,
            check,
        } => {
            let report = gdd::gaps::check(&cli_path(path), &scope)?;
            write_output(output.map(cli_path).as_deref(), &report)?;
            if check && report.open_count() > 0 {
                return Ok(ExitCode::FAILURE);
            }
            if check && !report.unsupported_extensions.is_empty() {
                return Ok(ExitCode::from(2));
            }
        }
        Command::Perspectives { path, output } => {
            let views = gdd::perspectives::perspectives(&cli_path(path))?;
            if let Some(output) = output.map(cli_path) {
                let parent = output
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new("."));
                let mut staging = tempfile::Builder::new();
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    staging.permissions(std::fs::Permissions::from_mode(0o666));
                }
                let mut staged = staging.prefix(".gdd-perspectives-").tempfile_in(parent)?;
                let mut writer = io::BufWriter::new(staged.as_file_mut());
                write_json(&mut writer, &views)?;
                writer.flush()?;
                drop(writer);
                staged.persist_noclobber(output)?;
            } else {
                write_output(None, &views)?;
            }
        }
        Command::Boundaries { path, output } => {
            let model = gdd::projection::load_projection_bundle(&cli_path(path))?;
            let view = gdd::boundaries::boundary_view(&model, None)?;
            write_output(output.map(cli_path).as_deref(), &view)?;
        }
        Command::DesignReview {
            path,
            review,
            implementation,
            code_revision,
            scope,
            output,
        } => {
            let model = gdd::projection::load_projection_bundle(&cli_path(path))?;
            let review = tool_input(review.map(cli_path))?;
            let status = gdd::design_review::review_design(
                &model,
                review.as_ref(),
                Some(&implementation),
                Some(&code_revision),
                (!scope.is_empty()).then_some(scope.as_slice()),
            )?;
            write_output(output.map(cli_path).as_deref(), &status)?;
            return Ok(ExitCode::from(status.exit_code()));
        }
        Command::Snapshot { path, output } => {
            let bundle = bundle::load_model_only(&path);
            let report = validation::validate(&bundle, Profile::Model);
            let code = report.exit_code();
            if code == 0
                && let Some(snapshot) = bundle.snapshot()
            {
                write_output(output.as_deref(), snapshot)?;
                return Ok(ExitCode::from(code));
            }
            write_output(output.as_deref(), &report)?;
            return Ok(ExitCode::from(if code == 0 { 2 } else { code }));
        }
        Command::Context {
            path,
            scope,
            output,
        } => {
            let bundle = bundle::load_model_only(&path);
            let report = validation::validate(&bundle, Profile::Model);
            let code = report.exit_code();
            if code != 0 {
                write_output(output.as_deref(), &report)?;
                return Ok(ExitCode::from(code));
            }
            write_output(
                output.as_deref(),
                &gdd::context::context_manifest(&bundle, &scope)?,
            )?;
        }
        Command::Validate {
            path,
            model,
            profile,
            scope,
            unsupported_extensions,
            host_context,
            activity,
            package,
            parallel_plan,
            view,
            graphify,
            graphify_profile,
            graphify_producer_version,
            import_audit,
            explain,
            output,
        } => {
            let host = tool_input(host_context)?;
            let package = tool_input(package)?;
            let parallel = tool_input(parallel_plan)?;
            let audit = tool_input(import_audit.map(cli_path))?;
            let graphify = graphify.map(cli_path);
            let options = ValidationOptions {
                profiles: &profile,
                activity,
                scope: &scope,
                host_context: host.as_ref(),
                package: package.as_ref(),
                parallel_plan: parallel.as_ref(),
                unsupported_extensions: &unsupported_extensions,
            };
            let mut stderr = io::stderr().lock();
            let report = validation::validate_paths_with_integrations(
                &cli_path(path),
                model.map(cli_path).as_deref(),
                options,
                validation::GraphifyValidationOptions {
                    path: graphify.as_deref(),
                    profile: graphify_profile.as_deref(),
                    producer_version: graphify_producer_version.as_deref(),
                    import_audit: audit.as_ref(),
                },
                view.map(cli_path).as_deref(),
                explain.then_some(&mut stderr),
            )?;
            write_output(output.as_deref(), &report)?;
            return Ok(ExitCode::from(report.exit_code()));
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("gdd: {error}");
            if let Some(journal) = error
                .get_ref()
                .and_then(|e| e.downcast_ref::<gdd::workflow_run::JournalError>())
            {
                return ExitCode::from(journal.exit_code());
            }
            if let Some(projection) = error
                .get_ref()
                .and_then(|e| e.downcast_ref::<gdd::projection::ProjectionError>())
            {
                return ExitCode::from(projection.exit_code);
            }
            if error
                .get_ref()
                .and_then(|e| e.downcast_ref::<gdd::input::InputError>())
                == Some(&gdd::input::InputError::UnsupportedDepth)
            {
                ExitCode::from(2)
            } else {
                ExitCode::FAILURE
            }
        }
    }
}
