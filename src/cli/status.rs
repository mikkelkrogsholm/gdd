use crate::{DisplayFormat, cli_path, tool_input, write_output, write_text};
use gdd::status::{StatusOptions, project_status, project_status_with_run, status_text};
use gdd::validation::Activity;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(clap::Args)]
#[command(args_override_self = true)]
pub struct Args {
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
}

pub fn run(args: Args) -> io::Result<ExitCode> {
    let path = cli_path(args.path);
    let output = args.output.map(cli_path);
    let host = tool_input(args.host_context.map(cli_path))?;
    let options = StatusOptions {
        scope: &args.scope,
        host_context: host.as_ref(),
        implementation: args.implementation.as_deref(),
        code_revision: args.code_revision.as_deref(),
        activity: args.activity,
    };
    let status = match args.run {
        Some(directory) => project_status_with_run(&path, &cli_path(directory), options)?,
        None => project_status(&path, options)?,
    };
    match args.format {
        DisplayFormat::Json => write_output(output.as_deref(), &status)?,
        DisplayFormat::Text => write_text(output.as_deref(), &status_text(&status))?,
    }
    Ok(ExitCode::from(status.exit_code))
}
