use super::{
    Comparison, Guard, Report,
    git::{self, Candidate},
    save,
};
use crate::{
    context, knowledge::KnowledgeIndex, projection::load_projection_bundle, report::CheckResult,
    validation::to_json, work_overview::work_overview,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io;
use std::path::PathBuf;

fn local_file(name: &str) -> io::Result<PathBuf> {
    Ok(PathBuf::from(git::line(&["rev-parse", "--absolute-git-dir"])?).join(name))
}

/// Prepare a worktree-local agent packet using the approved scope and current HEAD.
pub fn start() -> io::Result<(Value, u8)> {
    let guard = Guard::load()?;
    let branch = git::branch()?;
    let mut report = Report::new(&guard, Candidate::capture(Some("HEAD"))?, branch.clone());
    let snapshot = report.candidate.materialize()?;
    guard.inspect(&snapshot, &mut report)?;
    if report.exit_code() != 0 {
        return Ok((serde_json::to_value(&report)?, report.exit_code()));
    }
    let policy = &guard.installed.policy;
    let task = policy.tasks.get(&branch);
    let scope = task.map_or(&policy.scope, |task| &task.scope);
    let model = snapshot.root().join(&policy.model);
    let bundle = load_projection_bundle(&model)?;
    let context = context::context_manifest(&bundle, scope)?;
    let mut nodes = serde_json::Map::new();
    for node in bundle.nodes().filter(|n| context.nodes.contains(&n.id)) {
        nodes.insert(node.id.to_owned(), to_json(node.value)?);
    }
    let ids = context
        .nodes
        .iter()
        .chain(context.edges.iter())
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let knowledge = KnowledgeIndex::from_bundle(&bundle)?.select(&ids, None)?;
    let file = local_file("gdd-guard-context.json")?;
    let mut packet = json!({"format":"gdd-guard-context/0.1","result":"PASS","branch":branch,
        "candidate":report.candidate,"policy_revision":guard.revision,"model":policy.model,
        "task":task,"context":context,"nodes":nodes,"knowledge":knowledge,
        "tests":policy.tests,"path":file});
    if let Some(graphify) = &policy.graphify {
        packet["graphify"] = json!(graphify);
    }
    if let Some(packages) = &policy.packages {
        packet["packages"] = json!(packages);
        packet["binding_revision"] = json!(guard.installed.binding_revision);
    }
    if let Some(profile) = bundle
        .manifest()
        .and_then(|doc| crate::verification::profile(&doc.value))
    {
        packet["verification_profile"] = to_json(profile)?;
    }
    save(&file, &serde_json::to_vec_pretty(&packet)?)?;
    Ok((packet, 0))
}

/// Only a complete check for this exact commit, tree and policy can be current.
/// A background hook can refresh the overview but cannot accept a package.
pub fn status(record: bool) -> io::Result<(Value, u8)> {
    let guard = Guard::load()?;
    let candidate = Candidate::capture(Some("HEAD"))?;
    let policy = &guard.installed.policy;
    let workflow = if let Some(run) = &policy.run {
        let snapshot = candidate.materialize()?;
        let work = work_overview(
            &snapshot.root().join(&policy.model),
            &snapshot.root().join(run),
            None,
        )?;
        let available: Vec<_> = work
            .packages
            .iter()
            .filter(|p| p.available)
            .map(|p| &p.id)
            .collect();
        Some(
            json!({"run_revision":work.run_revision,"available":available,"packages":work.packages}),
        )
    } else {
        None
    };
    // Read the latest receipt after any potentially lengthy workflow inspection.
    let receipt = guard.receipt(candidate.commit.as_ref().unwrap());
    let check: Value = match std::fs::read(&receipt) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => Value::Null,
        Err(e) => return Err(e),
    };
    let branch = git::branch()?;
    let current = check["format"] == "gdd-guard-report/0.1"
        && check["policy_revision"] == guard.revision
        && check["candidate"] == serde_json::to_value(&candidate)?
        && check["branch"] == branch
        // Earlier reports did not say whether an integration target was used.
        && check.get("integration_target").is_some()
        && check.get("task_base").is_some()
        && Comparison::deserialize(&check).is_ok_and(|comparison|
            guard.inputs_current(&branch, &comparison, check["capture_revision"].as_str())
        )
        && Guard::load().is_ok_and(|current| current.revision == guard.revision)
        && Candidate::capture(Some("HEAD")).is_ok_and(|current| current == candidate);
    let result = if current {
        serde_json::from_value(check["result"].clone())?
    } else {
        CheckResult::Unknown
    };
    let progress = json!({"format":"gdd-guard-status/0.1","result":result,"current":current,
        "candidate":candidate,"branch":branch,"policy_revision":guard.revision,
        "receipt":receipt,"check":current.then_some(check),"workflow":workflow});
    if record {
        save(
            &local_file("gdd-guard-progress.json")?,
            &serde_json::to_vec_pretty(&progress)?,
        )?;
    }
    Ok((progress, crate::decision::exit_code(result)))
}
