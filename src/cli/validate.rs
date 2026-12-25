use crate::{cli_path, tool_input, write_output};
use gdd::validation::{self, Activity, GraphifyValidationOptions, Profile, ValidationOptions};
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(clap::Args)]
#[command(args_override_self = true)]
pub struct Args {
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
}

pub fn run(args: Args) -> io::Result<ExitCode> {
    let host = tool_input(args.host_context)?;
    let package = tool_input(args.package)?;
    let parallel = tool_input(args.parallel_plan)?;
    let audit = tool_input(args.import_audit.map(cli_path))?;
    let graphify = args.graphify.map(cli_path);
    let options = ValidationOptions {
        profiles: &args.profile,
        activity: args.activity,
        scope: &args.scope,
        host_context: host.as_ref(),
        package: package.as_ref(),
        parallel_plan: parallel.as_ref(),
        unsupported_extensions: &args.unsupported_extensions,
    };
    let mut stderr = io::stderr().lock();
    let report = validation::validate_paths_with_integrations(
        &cli_path(args.path),
        args.model.map(cli_path).as_deref(),
        options,
        GraphifyValidationOptions {
            path: graphify.as_deref(),
            profile: args.graphify_profile.as_deref(),
            producer_version: args.graphify_producer_version.as_deref(),
            import_audit: audit.as_ref(),
        },
        args.view.map(cli_path).as_deref(),
        args.explain.then_some(&mut stderr),
    )?;
    write_output(args.output.as_deref(), &report)?;
    Ok(ExitCode::from(report.exit_code()))
}
