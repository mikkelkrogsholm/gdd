use crate::{DisplayFormat, write_output, write_text};
use gdd::coverage::law::{self, Law, Status};
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum PassageFormat {
    Text,
    Json,
    Xml,
}

#[derive(clap::Subcommand)]
pub enum Command {
    /// Download the reviewed English FORMEX XML into a new file.
    Fetch {
        profile: String,
        #[arg(long)]
        output: PathBuf,
    },
    /// Read the reviewed passage for one requirement. Downloads unless --xml is supplied.
    Show {
        profile: String,
        id: String,
        /// Use a previously saved XML file offline.
        #[arg(long)]
        xml: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "text")]
        format: PassageFormat,
    },
    /// Check the EU index and latest XML for one profile or all built-ins.
    Check {
        profile: Option<String>,
        /// Compare a local file instead of contacting the EU. Requires a profile.
        #[arg(long, requires = "profile")]
        xml: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "text")]
        format: DisplayFormat,
        #[arg(long)]
        output: Option<PathBuf>,
    },
}

fn lookup(id: &str) -> io::Result<&'static Law> {
    law::find(id).ok_or_else(|| {
        io::Error::other(format!(
            "Unknown built-in profile {id}. See gdd capabilities."
        ))
    })
}

fn open(path: &Path) -> io::Result<Vec<u8>> {
    law::read_xml(File::open(path)?)
}

pub fn run(command: Command) -> io::Result<ExitCode> {
    match command {
        Command::Fetch { profile, output } => {
            let law = lookup(&profile)?;
            if output.try_exists()? {
                return Err(io::Error::other("Choose a new file for the XML source."));
            }
            let bytes = law.download()?;
            let dir = output
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            let mut file = tempfile::NamedTempFile::new_in(dir)?;
            file.write_all(&bytes)?;
            file.persist_noclobber(&output).map_err(|e| e.error)?;
            eprintln!(
                "Saved {} · {} · SHA-256 {}",
                law.celex(),
                output.display(),
                gdd::sha256(&bytes)
            );
        }
        Command::Show {
            profile,
            id,
            xml,
            format,
        } => {
            let law = lookup(&profile)?;
            if !law.profile()?.requirements.iter().any(|r| r.id == id) {
                return Err(io::Error::other(format!(
                    "Unknown requirement {id} for {profile}."
                )));
            }
            let bytes = match xml {
                Some(p) => open(&p)?,
                None => law.download()?,
            };
            let passage = law.show(&id, &bytes)?;
            match format {
                PassageFormat::Json => write_output(None, &passage)?,
                PassageFormat::Xml => write_text(None, &passage.xml)?,
                PassageFormat::Text => write_text(
                    None,
                    &format!(
                        "{profile} · {id} · {}\n{}\n\n{}\n\nEnglish FORMEX · {}\n{}\n{}\n{}\nSHA-256 {}\n",
                        passage.reference,
                        passage.question,
                        passage.text,
                        passage.celex,
                        passage.source,
                        passage.archive,
                        passage.selector,
                        passage.source_sha256
                    ),
                )?,
            }
        }
        Command::Check {
            profile,
            xml,
            format,
            output,
        } => {
            let checks = match profile {
                Some(id) => {
                    let law = lookup(&id)?;
                    vec![match xml {
                        Some(p) => law.check_xml(&open(&p)?)?,
                        None => law.check_live()?,
                    }]
                }
                None => law::BUILTINS
                    .iter()
                    .map(Law::check_live)
                    .collect::<io::Result<Vec<_>>>()?,
            };
            let exit = if checks.iter().any(|c| c.status == Status::Changed) {
                1
            } else if checks.iter().any(|c| c.status == Status::Unknown) {
                2
            } else {
                0
            };
            match format {
                DisplayFormat::Json => write_output(
                    output.as_deref(),
                    &serde_json::json!({
                        "format":"gdd-law-check/0.1", "checks":checks, "exit_code":exit
                    }),
                )?,
                DisplayFormat::Text => {
                    let mut text = String::new();
                    for c in checks {
                        let outcome = match c.status {
                            Status::Changed => "CHANGED",
                            Status::Match => "MATCH",
                            Status::Unknown => "UNKNOWN",
                        };
                        let origin = if c.live { "EU index" } else { "local XML only" };
                        text.push_str(&format!(
                            "{}  {outcome}  {origin}  {} -> {}  {} resolved\n",
                            c.profile,
                            c.expected_celex,
                            c.observed_celex.as_deref().unwrap_or("?"),
                            c.section_sha256.len()
                        ));
                        if let Some(error) = c.error {
                            text.push_str(&format!("  {error}\n"));
                        }
                        if !c.changed.is_empty() {
                            text.push_str(&format!(
                                "  Changed elements: {}\n",
                                c.changed.join(", ")
                            ));
                        }
                        if !c.unresolved.is_empty() {
                            text.push_str(&format!("  Unresolved: {}\n", c.unresolved.join(", ")));
                        }
                        if c.status == Status::Changed {
                            text.push_str("  Review the entire source, including provisions outside the catalog. No assessment was changed.\n");
                        }
                    }
                    write_text(output.as_deref(), &text)?;
                }
            }
            return Ok(ExitCode::from(exit));
        }
    }
    Ok(ExitCode::SUCCESS)
}
