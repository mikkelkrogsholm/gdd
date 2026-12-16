//! Explicit optional host for one reviewed single-file Rust check.
//! Only the caller names the ledger, executable, source files and fresh output.
use clap::Parser;
use gdd::{bundle, host, input, validation::to_json};
use host::verus::{Policy, Request, verify};
use std::fs::{self, File};
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
struct Args {
    #[arg(long)]
    model: PathBuf,
    /// Trusted policy supplied outside the candidate's control.
    #[arg(long)]
    policy: PathBuf,
    #[arg(long)]
    source: PathBuf,
    #[arg(long)]
    negative: PathBuf,
    /// Explicit path to the trusted Verus executable.
    #[arg(long)]
    verus: PathBuf,
    /// New directory for raw receipts, the fragment and host context.
    #[arg(long)]
    output: PathBuf,
    /// Unique suffix for a new binding and evidence pair.
    #[arg(long)]
    id: String,
    /// Append to this model's existing ledger only when requested.
    #[arg(long)]
    append_to: Option<PathBuf>,
}

fn main() -> io::Result<ExitCode> {
    let a = Args::parse();
    let data = input::parse(&fs::read(a.policy)?).map_err(io::Error::other)?;
    let policy: Policy = serde_json::from_value(to_json(&data)?)?;
    let model = a.model.canonicalize()?;
    if let Some(ledger) = &a.append_to {
        let bundle = bundle::load_model_only(&model);
        let location = bundle
            .records()
            .find(|r| r.id == policy.check_id)
            .ok_or_else(|| io::Error::other("Missing check."))?
            .location;
        if model
            .parent()
            .unwrap()
            .join(&location.file)
            .canonicalize()?
            != ledger.canonicalize()?
        {
            return Err(io::Error::other(
                "Choose the ledger containing the selected check.",
            ));
        }
    }
    let evidence = format!("evidence.{}", a.id);
    let fragment = verify(
        &policy,
        &Request {
            model: &model,
            source: &a.source,
            negative: &a.negative,
            executable: &a.verus,
            output: &a.output,
            binding_id: &format!("binding.{}", a.id),
            evidence_id: &evidence,
        },
    )?;
    serde_json::to_writer_pretty(File::create_new(a.output.join("fragment.json"))?, &fragment)?;
    if let Some(ledger) = &a.append_to {
        host::append_records(ledger, &fragment)?;
    }
    serde_json::to_writer_pretty(
        File::create_new(a.output.join("host-context.json"))?,
        &fragment["host"],
    )?;
    let result = fragment["records"][&evidence]["result"]
        .as_str()
        .ok_or_else(|| io::Error::other("Missing verification result."))?;
    println!("{evidence} {result}");
    Ok(if result == "PASS" {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
