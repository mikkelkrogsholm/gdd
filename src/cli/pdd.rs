use crate::{DisplayFormat, tool_input, write_output, write_text};
use gdd::{bundle, host, input::Value, pdd};
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(clap::Args)]
pub struct Args {
    path: PathBuf,
    #[arg(long, required = true)]
    scope: Vec<String>,
    #[arg(long)]
    host_context: Option<PathBuf>,
    /// Recompute the selected code revision instead of relying on a saved revision.
    #[arg(long, requires_all = ["file","host_context"])]
    code_root: Option<PathBuf>,
    /// A snapshot input relative to --code-root. Repeat for the complete file set.
    #[arg(long, requires = "code_root")]
    file: Vec<String>,
    /// Require readiness, explicit claim mappings and current passing checks.
    #[arg(long)]
    require_evidence: bool,
    #[arg(long, value_enum, default_value = "json")]
    format: DisplayFormat,
    #[arg(long)]
    output: Option<PathBuf>,
}

pub fn show(args: Args) -> io::Result<ExitCode> {
    let mut host = tool_input(args.host_context)?;
    if let Some(root) = args.code_root {
        let Some(Value::Object(fields)) = &mut host else {
            return Err(io::Error::other(
                "Supply a host context object for a fresh code snapshot.",
            ));
        };
        let files = args.file.iter().map(String::as_str).collect::<Vec<_>>();
        let current = host::snapshot_code(&root, &files)?;
        fields.insert("code_revision".into(), Value::String(current.revision));
    }
    let bundle = bundle::load_for_readiness(&args.path, &args.scope);
    let plan = pdd::plan(&bundle, &args.scope, host.as_ref())?;
    match args.format {
        DisplayFormat::Text => write_text(args.output.as_deref(), &plan.text())?,
        DisplayFormat::Json => write_output(args.output.as_deref(), &plan)?,
    }
    Ok(ExitCode::from(plan.exit_code(args.require_evidence)))
}
