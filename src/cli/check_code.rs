use crate::{cli_path, write_output};
use gdd::code_check::{CodeCheckOptions, PythonRuntime, check_code};
use serde_json::{Value, json};
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(clap::Args)]
#[command(
    args_override_self = true,
    after_help = "\
This observer reads Python imports only. It never runs project code or a local
interpreter. The target JSON supplies impl, version, platform, builtin_names and
frozen_names. Supported CPython grammars are 3.11, 3.12, 3.13 and 3.14.

For Rust, use gdd pdd to inspect contracts and have the host run cargo test."
)]
pub struct Args {
    #[arg(allow_negative_numbers = true)]
    path: PathBuf,
    /// Python import root containing the source files.
    #[arg(long, allow_negative_numbers = true)]
    root: PathBuf,
    #[arg(long, allow_negative_numbers = true)]
    implementation: String,
    /// Select python-imports/0.1. An unsupported profile returns UNKNOWN.
    #[arg(long, allow_negative_numbers = true)]
    profile: String,
    /// Override the shipped CPython 3.11.15 Linux aarch64 target with a JSON descriptor.
    #[arg(long, allow_negative_numbers = true)]
    python_runtime: Option<PathBuf>,
    #[arg(long, allow_negative_numbers = true)]
    records: Option<PathBuf>,
    /// Architecture rule ID. Repeat to select more rules.
    #[arg(long, allow_negative_numbers = true)]
    scope: Vec<String>,
    #[arg(long, allow_negative_numbers = true)]
    exclude: Vec<String>,
    #[arg(long, allow_negative_numbers = true)]
    output: Option<PathBuf>,
}

pub fn capabilities() -> Value {
    json!({
        "command": "check-code",
        "profile": "python-imports/0.1",
        "language": "python",
        "scope": "rule",
        "executes_project_code": false,
        "default_runtime": {
            "impl": "cpython",
            "version": "3.11.15",
            "platform": "linux",
            "architecture": "aarch64"
        },
        "runtime_option": "--python-runtime",
        "supported_grammars": ["3.11", "3.12", "3.13", "3.14"]
    })
}

pub fn run(args: Args) -> io::Result<ExitCode> {
    let runtime = match args.python_runtime {
        Some(path) => PythonRuntime::from_json(&std::fs::read(cli_path(path))?)?,
        None => PythonRuntime::reference()?,
    };
    let records = args.records.map(cli_path);
    let report = check_code(
        &cli_path(args.path),
        CodeCheckOptions {
            root: &cli_path(args.root),
            implementation: &args.implementation,
            profile: &args.profile,
            records: records.as_deref(),
            scope: &args.scope,
            exclude: &args.exclude,
            runtime: &runtime,
        },
    )?;
    write_output(args.output.map(cli_path).as_deref(), &report)?;
    let code = match report["result"].as_str() {
        Some("PASS") => 0,
        Some("FAIL") => 1,
        _ => 2,
    };
    Ok(ExitCode::from(code))
}
