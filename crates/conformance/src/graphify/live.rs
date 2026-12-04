use anyhow::{Context, Result, ensure};
use gdd::graphify::{
    GraphifyOptions, SCHEMA_V1_PROFILE, export_graphify, import_graphify, load_observations,
};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const RESERVATION: &str = include_str!("../../../../examples/graphify/code/reservation.py");
const BOOK: &str = "\n\ndef book(value: Reservation) -> Reservation:\n    return reserve(value)\n";

fn executable(path: &Path) -> Result<PathBuf> {
    if path.components().count() == 1 && !path.is_file() {
        return Ok(path.into());
    }
    path.canonicalize()
        .with_context(|| format!("locate Graphify executable {}", path.display()))
}

fn snapshot(
    producer: &Path,
    project: &Path,
    check_dir: &Path,
    calls: &[(&str, &str)],
) -> Result<Value> {
    let update = Command::new(producer)
        .arg("update")
        .arg(project)
        .current_dir(project)
        .output()
        .with_context(|| format!("run {} update", producer.display()))?;
    ensure!(
        update.status.success(),
        "Graphify update exited with {}\n{}\n{}",
        update.status,
        String::from_utf8_lossy(&update.stdout),
        String::from_utf8_lossy(&update.stderr)
    );
    let graph = project.join("graphify-out/graph.json");
    let bundle = check_dir.join("observations");
    let report = import_graphify(
        &graph,
        &bundle,
        GraphifyOptions {
            profile: Some(SCHEMA_V1_PROFILE),
            ..Default::default()
        },
    )?;
    ensure!(
        report.exit_code() == 0,
        "Graphify import failed\n{}",
        serde_json::to_string_pretty(&report)?
    );
    let loaded = load_observations(&bundle)?;
    let index = loaded.index.as_ref().context("missing observation index")?;
    let recovered = check_dir.join("recovered.json");
    export_graphify(&bundle, &recovered)?;
    ensure!(
        fs::read(&graph)? == fs::read(&recovered)?,
        "Graphify round trip changed the original bytes"
    );

    let nodes = index["nodes"]
        .as_array()
        .context("missing projected nodes")?;
    let edges = index["edges"]
        .as_array()
        .context("missing projected edges")?;
    let symbol = |label: &str| {
        nodes
            .iter()
            .find(|node| {
                node["classification"] == "code_candidate"
                    && node["raw"]["source_file"] == "reservation.py"
                    && node["raw"]["label"] == label
            })
            .map(|node| &node["id"])
            .with_context(|| format!("Graphify did not export the expected symbol {label}"))
    };
    for (from, to) in calls {
        let source = symbol(from)?;
        let target = symbol(to)?;
        ensure!(
            edges.iter().any(|edge| {
                edge["raw"]["relation"] == "calls"
                    && edge["direction"]["value"] == "source_to_target"
                    && edge["source_observation"] == *source
                    && edge["target_observation"] == *target
            }),
            "Missing directed call {from} -> {to} in Graphify observations"
        );
    }
    Ok(json!({
        "producer_version": index["producer_claims"]["/graph/graphify_version"],
        "schema_version": index["producer_claims"]["/graph/schema_version"],
        "artifact_revision": index["artifact"]["revision"],
        "nodes": nodes.len(),
        "edges": edges.len()
    }))
}

pub(crate) fn check(producer: &Path, previous_producer: Option<&Path>) -> Result<ExitCode> {
    let before_producer = executable(previous_producer.unwrap_or(producer))?;
    let after_producer = executable(producer)?;
    let temp = tempfile::Builder::new()
        .prefix("gdd-graphify-live-")
        .tempdir()?;
    let project = temp.path().join("project");
    fs::create_dir(&project)?;
    let code = project.join("reservation.py");
    fs::write(&code, RESERVATION)?;
    let original_call = ("reserve()", "Reservation");
    let before = snapshot(
        &before_producer,
        &project,
        &temp.path().join("before"),
        &[original_call],
    )
    .context("Check initial Graphify snapshot")?;
    fs::write(&code, format!("{RESERVATION}{BOOK}"))?;
    let after = snapshot(
        &after_producer,
        &project,
        &temp.path().join("after"),
        &[original_call, ("book()", "reserve()")],
    )
    .context("Check Graphify snapshot after updating the code")?;
    ensure!(
        before["artifact_revision"] != after["artifact_revision"],
        "Graphify update did not publish a new snapshot"
    );
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"before": before, "after": after}))?
    );
    Ok(ExitCode::SUCCESS)
}
