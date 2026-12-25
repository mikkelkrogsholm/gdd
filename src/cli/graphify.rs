use crate::{cli_path, read_input, write_output};
use gdd::validation;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(clap::Subcommand)]
pub enum Command {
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

pub fn run(command: Command) -> io::Result<ExitCode> {
    use gdd::graphify::{GraphifyOptions, export_graphify, import_graphify, verify_graphify};
    let report = match command {
        Command::Align {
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
        Command::Import {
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
        Command::Validate {
            path,
            profile,
            producer_version,
        } => verify_graphify(
            &cli_path(path),
            profile.as_deref(),
            producer_version.as_deref(),
        )?,
        Command::Propose {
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
        Command::Export { path, output } => export_graphify(&cli_path(path), &cli_path(output))?,
    };
    write_output(None, &report)?;
    Ok(ExitCode::from(report.exit_code()))
}
