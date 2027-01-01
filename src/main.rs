#[path = "cli/check_code.rs"]
mod check_code_cli;
#[path = "cli/coverage.rs"]
mod coverage_cli;
#[path = "cli/focus.rs"]
mod focus_cli;
#[path = "cli/graphify.rs"]
mod graphify_cli;
#[path = "cli/guard.rs"]
mod guard_cli;
#[path = "cli/law.rs"]
mod law_cli;
#[path = "cli/pdd.rs"]
mod pdd_cli;
#[path = "cli/status.rs"]
mod status_cli;
#[path = "cli/validate.rs"]
mod validate_cli;
#[path = "cli/wiki.rs"]
mod wiki_cli;
#[path = "cli/work.rs"]
mod work_cli;
#[path = "cli/workflow.rs"]
mod workflow_cli;
#[path = "cli/workspace.rs"]
mod workspace_cli;

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use gdd::validation::{self, Profile};
use gdd::{DEFAULT_PROJECT_ID, DEFAULT_TITLE, bundle, verification};
use serde::Serialize;

const OVERVIEW: &str = "\
Graph-Driven Development project tools

Model       Which callers would a change affect?
  gdd impact MODEL --scope action.reserve --format text
Verify      Which checks have current evidence?
  gdd pdd MODEL --scope action.reserve --require-evidence --format text
Coordinate  What can start in an existing run?
  gdd work MODEL --run RUN --scope action.reserve --format text

Use the same model file and action ID throughout. RUN is an existing run directory.
These commands start no workers. Omit --format text to compare spec_revision in JSON.";

#[derive(Parser)]
#[command(version, about = OVERVIEW)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, ValueEnum)]
enum DisplayFormat {
    Json,
    Text,
}

#[derive(Subcommand)]
enum Command {
    /// List this CLI's version, commands, model formats and built-in profiles as JSON.
    Capabilities,
    /// Discover, preview and execute bounded work packages with Docker Agent or Codex CLI.
    Focus {
        #[command(subcommand)]
        command: focus_cli::Command,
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
    /// Check Python imports, Rust package declarations or trusted Blood observations.
    CheckCode(check_code_cli::Args),
    /// Collect Cargo metadata on a trusted host or seal reviewed external metadata.
    CaptureCargo(check_code_cli::CaptureArgs),
    /// Run the explicitly approved Blood compiler on a trusted package, including selected tests.
    CaptureBlood(check_code_cli::BloodArgs),
    /// Import, verify, recover or propose from Graphify observations.
    Graphify {
        #[command(subcommand)]
        command: graphify_cli::Command,
    },
    /// Prepare and verify development packets, manage runs, and publish run events.
    Workflow {
        #[command(subcommand)]
        command: workflow_cli::Command,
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
    Status(status_cli::Args),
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
    /// Find structural gaps, review questions and optional implementation gaps.
    Gaps {
        #[arg(value_name = "MODEL")]
        path: PathBuf,
        /// Exit 1 when any finding remains open.
        #[arg(long)]
        check: bool,
        /// Check the selected nodes and their context. Repeat to combine scopes.
        #[arg(long)]
        scope: Vec<String>,
        /// Check every expected file against each listed action's comparison inputs.
        /// Supply a gdd-implementation-coverage/0.1 JSON map for one workspace graph.
        #[arg(long, value_name = "MAP", requires = "index", conflicts_with = "scope")]
        implementation: Option<PathBuf>,
        /// Local directory of the complete workspace index built for this model.
        #[arg(long, requires = "implementation")]
        index: Option<String>,
        /// Report a gap if this repository-relative file is absent from the map. Repeat per file.
        #[arg(long, value_name = "PATH", requires = "implementation")]
        changed: Vec<String>,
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
    Validate(validate_cli::Args),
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
            "pdd": {
                "language_independent": true,
                "formats": ["json", "text", "focus"],
                "check_execution": "host",
                "rust_test_example": "cargo test"
            },
            "code_observers": check_code_cli::capabilities(),
            "code_check_alternatives": check_code_cli::ALTERNATIVES,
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
        Command::Workflow { command } => return workflow_cli::run(command),
        Command::Focus { command } => return focus_cli::run(command),
        Command::CheckCode(args) => return check_code_cli::run(args),
        Command::CaptureBlood(args) => check_code_cli::capture_blood(args)?,
        Command::CaptureCargo(args) => check_code_cli::capture(args)?,
        Command::Graphify { command } => return graphify_cli::run(command),
        Command::Pdd(args) => return pdd_cli::show(args),
        Command::Coverage(args) => return coverage_cli::show(args),
        Command::Law { command } => return law_cli::run(command),
        Command::Status(args) => return status_cli::run(args),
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
            implementation,
            index,
            changed,
            output,
            check,
        } => {
            let path = cli_path(path);
            let report = match (implementation, index) {
                (Some(map), Some(index)) => {
                    gdd::gaps::check_implementation(&path, &cli_path(map), &index, &changed)?
                }
                _ => gdd::gaps::check(&path, &scope)?,
            };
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
        Command::Validate(args) => return validate_cli::run(args),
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
