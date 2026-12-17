use crate::{pdd_cli::HostArgs, write_output, write_text};
use gdd::{
    bundle,
    coverage::{self, Assessment, Gate, Profile, law},
};
use std::{fs, io, path::PathBuf, process::ExitCode};

#[derive(Clone, Copy, clap::ValueEnum)]
enum Format {
    Json,
    Text,
    Summary,
}

#[derive(clap::Args)]
#[command(group(clap::ArgGroup::new("gate").args(["check","require_mapping","require_evidence"])))]
pub struct Args {
    /// GDD model manifest.
    path: PathBuf,
    /// Built-in EU catalog (see gdd capabilities), or a local profile file.
    #[arg(long)]
    profile: PathBuf,
    /// Defaults to coverage/PROFILE_ID.json next to the manifest.
    #[arg(long)]
    assessment: Option<PathBuf>,
    /// Write a new undecided assessment. Never overwrites an existing file.
    #[arg(long,conflicts_with_all=["gate","diff","output","host_context","format"])]
    init: bool,
    /// Compare the current profile with the reviewed baseline and trace affected actions.
    #[arg(long)]
    diff: bool,
    /// Require a current, reasoned decision for every requirement.
    #[arg(long)]
    check: bool,
    /// Also require valid action or process links for every applicable item.
    #[arg(long)]
    require_mapping: bool,
    /// Also require passing PDD evidence for every applicable item.
    #[arg(long)]
    require_evidence: bool,
    #[command(flatten)]
    host: HostArgs,
    #[arg(long, value_enum, default_value = "json")]
    format: Format,
    #[arg(long)]
    output: Option<PathBuf>,
}

pub fn show(args: Args) -> io::Result<ExitCode> {
    let builtin = args.profile.to_str().and_then(law::find);
    let profile = if let Some(law) = builtin {
        law.profile()?
    } else {
        Profile::parse(&fs::read(&args.profile).map_err(|e| {
            io::Error::other(format!(
                "Cannot read profile {}: {e}",
                args.profile.display()
            ))
        })?)?
    };
    let default = args.assessment.is_none();
    let path = args.assessment.unwrap_or_else(|| {
        args.path
            .with_file_name("coverage")
            .join(format!("{}.json", profile.id))
    });
    let bundle = bundle::load(&args.path);
    if args.init {
        let draft = coverage::draft(&bundle, &profile)?;
        if default {
            let parent = path.parent().expect("default coverage directory");
            if !parent.try_exists()? {
                fs::create_dir(parent)?;
            }
            if fs::symlink_metadata(parent)?.is_symlink() {
                return Err(io::Error::other(
                    "Choose an explicit assessment path outside a linked coverage directory.",
                ));
            }
        }
        write_output(Some(&path), &draft)?;
        eprintln!(
            "Created {} with {} undecided requirements.",
            path.display(),
            profile.requirements.len()
        );
        return Ok(ExitCode::SUCCESS);
    }
    let assessment = match fs::read(&path) {
        Ok(bytes) => Some(Assessment::parse(&bytes)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound && !args.diff => None,
        Err(e) => {
            return Err(io::Error::other(format!(
                "Cannot read assessment {}: {e}",
                path.display()
            )));
        }
    };
    let report = coverage::assess(
        &bundle,
        &profile,
        assessment.as_ref(),
        args.host.load()?.as_ref(),
        args.diff,
    )?;
    match args.format {
        Format::Json => write_output(args.output.as_deref(), &report)?,
        Format::Text => {
            let mut out = report.text(args.diff);
            if let Some(law) = builtin {
                out.push_str(&format!(
                    "Read the source with gdd law show {0} ID. Check for updates with gdd law check {0}.\n",
                    law.id()
                ));
            }
            write_text(args.output.as_deref(), &out)?;
        }
        Format::Summary => write_text(args.output.as_deref(), &report.summary_text(args.diff))?,
    }
    let gate = if args.require_evidence {
        Gate::Evidence
    } else if args.require_mapping {
        Gate::Mapping
    } else if args.check {
        Gate::Assessment
    } else {
        Gate::Inspect
    };
    Ok(ExitCode::from(report.exit_code(gate)))
}
