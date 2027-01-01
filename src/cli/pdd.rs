use crate::{tool_input, write_output, write_text};
use gdd::{bundle, host, input::Value, pdd};
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Clone, clap::ValueEnum)]
enum Format {
    Json,
    Text,
    /// Expand targets and failures, keeping related checks in the gate.
    Focus,
}

#[derive(clap::Args)]
#[command(after_help = "\
Use --format focus for one reviewable change. Repeat --scope for related targets.
PDD contracts are language-independent. The host chooses and runs project checks
such as cargo test for Rust, then verifies their results for the current revision.
Supply the trusted host context with --host-context FILE. A missing required check
stays UNKNOWN. With --require-evidence, UNKNOWN exits 2 and a known failure exits 1.")]
pub struct Args {
    path: PathBuf,
    #[arg(long, required = true)]
    scope: Vec<String>,
    #[command(flatten)]
    host: HostArgs,
    /// Require readiness, explicit claim mappings and current passing checks.
    #[arg(long)]
    require_evidence: bool,
    #[arg(long, value_enum, default_value = "json")]
    format: Format,
    #[arg(long)]
    output: Option<PathBuf>,
}

#[derive(clap::Args)]
pub struct HostArgs {
    /// Caller-verified context for the recorded checks.
    #[arg(long)]
    host_context: Option<PathBuf>,
    /// Recompute the selected code revision instead of relying on a saved revision.
    #[arg(long, requires_all = ["file","host_context"])]
    code_root: Option<PathBuf>,
    /// A snapshot input relative to --code-root. Repeat for the complete file set.
    #[arg(long, requires = "code_root")]
    file: Vec<String>,
}

impl HostArgs {
    pub fn load(self) -> io::Result<Option<Value>> {
        let mut host = tool_input(self.host_context)?;
        if let Some(root) = self.code_root {
            let Some(Value::Object(fields)) = &mut host else {
                return Err(io::Error::other(
                    "Supply a host context object for a fresh code snapshot.",
                ));
            };
            let files = self.file.iter().map(String::as_str).collect::<Vec<_>>();
            let current = host::snapshot_code(&root, &files)?;
            if let Some(Value::Object(selection)) = fields.get_mut("verification_inventory") {
                let fresh = std::path::absolute(root)?;
                let path = fresh
                    .to_str()
                    .ok_or_else(|| io::Error::other("Use a UTF-8 verification root."))?;
                selection.insert("root".into(), Value::String(path.to_owned()));
            }
            fields.insert("code_revision".into(), Value::String(current.revision));
        }
        Ok(host)
    }
}

pub fn show(args: Args) -> io::Result<ExitCode> {
    let host = args.host.load()?;
    let bundle = bundle::load_for_readiness(&args.path, &args.scope);
    let plan = pdd::plan(&bundle, &args.scope, host.as_ref())?;
    match args.format {
        Format::Focus => write_text(args.output.as_deref(), &plan.focused_text())?,
        Format::Text => write_text(args.output.as_deref(), &plan.text())?,
        Format::Json => write_output(args.output.as_deref(), &plan)?,
    }
    Ok(ExitCode::from(plan.exit_code(args.require_evidence)))
}
