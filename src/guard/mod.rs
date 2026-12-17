//! Local host checks on the Git index or a specific commit. Install only
//! reviewed commands and run them in an environment suitable for the code.
mod architecture;
pub(crate) mod git;
mod install;
mod policy;
mod progress;
pub use install::{WORKTRUNK, install};
pub use progress::{start, status};

use crate::host::process::{Execution, collect};
use crate::report::CheckResult::{self, Fail, Pass, Unknown};
use crate::{
    decision,
    validation::{Profile, ValidationOptions, validate_path},
};
use git::Candidate;
use policy::Installed;
use serde::Serialize;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{fs, time::Duration};

fn invalid(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, error.to_string())
}

pub(crate) fn relative(name: &str) -> io::Result<()> {
    if name.contains(['\\', '\0', ':'])
        || name
            .split('/')
            .any(|p| matches!(p, "" | "." | "..") || p.eq_ignore_ascii_case(".git"))
    {
        return Err(invalid(format!(
            "Expected a repository-relative path: {name:?}."
        )));
    }
    Ok(())
}

fn save(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = path.parent().unwrap();
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.persist(path)?;
    Ok(())
}

struct Guard {
    dir: PathBuf,
    installed: Installed,
    revision: String,
}

impl Guard {
    fn load() -> io::Result<Self> {
        let dir = git::root()?;
        let bytes = fs::read(dir.join("policy.json")).map_err(|e| {
            io::Error::other(format!(
                "Cannot load the host policy. Run gdd guard install after review. {e}"
            ))
        })?;
        Ok(Self {
            dir,
            installed: serde_json::from_slice(&bytes)?,
            revision: crate::sha256(&bytes),
        })
    }

    fn receipt(&self, commit: &str) -> PathBuf {
        self.dir.join("checks").join(format!("{commit}.json"))
    }

    fn inspect(&self, snapshot: &git::Snapshot, report: &mut Report) -> io::Result<()> {
        let installed = &self.installed;
        let policy = &installed.policy;
        let model = snapshot.root().join(&policy.model);
        report.code_revision = Some(snapshot.code.revision.clone());
        report.evidence_revision = if let Some(files) = &policy.code_files {
            let files = files.iter().map(String::as_str).collect::<Vec<_>>();
            Some(crate::host::snapshot_code(snapshot.root(), &files)?.revision)
        } else {
            report.code_revision.clone()
        };
        for (path, digest) in &installed.protected {
            if snapshot.code.files.get(path) != Some(digest) {
                report.add(
                    "guard.protected",
                    Fail,
                    true,
                    format!("Protected input changed or missing: {path}."),
                );
            }
        }
        let validation = validate_path(
            &model,
            ValidationOptions {
                profiles: &[Profile::Readiness],
                scope: &policy.scope,
                ..Default::default()
            },
            None,
        )?;
        if validation.spec_revision.as_ref() != Some(&installed.spec_revision) {
            report.add(
                "guard.model",
                Fail,
                true,
                "The candidate differs from the reviewed model snapshot.",
            );
        }
        let outcome = match validation.exit_code() {
            0 => Pass,
            1 => Fail,
            _ => Unknown,
        };
        let detail = validation
            .checks
            .iter()
            .filter(|c| c.result != Pass)
            .map(|c| format!("{}: {}", c.check_id, c.reason))
            .collect::<Vec<_>>()
            .join(" ");
        report.add(
            "guard.readiness",
            outcome,
            true,
            if detail.is_empty() {
                "The guarded scope is ready.".into()
            } else {
                detail
            },
        );
        Ok(())
    }

    fn assess(&self, report: &mut Report, base: Option<&str>) -> io::Result<()> {
        let policy = &self.installed.policy;
        let head = match &report.candidate.commit {
            Some(commit) => commit.clone(),
            None => git::resolve("HEAD")?,
        };
        if let Some(base) = base
            && !git::ancestor(base, &head)?
        {
            report.add(
                "guard.base",
                Fail,
                true,
                "Rebase onto the integration target and check again.",
            );
        }
        if let Some(task) = policy.tasks.get(&report.branch) {
            let from = git::line(&["merge-base", &git::resolve(&task.base)?, &head])?;
            let denied: Vec<_> = git::changed(&from, &report.candidate.tree)?
                .into_iter()
                .filter(|file| !task.write_resources.contains(file))
                .collect();
            if denied.is_empty() {
                report.add(
                    "guard.ownership",
                    Pass,
                    true,
                    "All changes are within the assigned files.",
                );
            } else {
                report.add(
                    "guard.ownership",
                    Fail,
                    true,
                    format!("Outside the assigned files: {}.", denied.join(", ")),
                );
            }
        }
        let snapshot = report.candidate.materialize()?;
        self.inspect(&snapshot, report)?;
        if report.result != Pass {
            return Ok(());
        }
        if let Err(e) = architecture::check(policy, &snapshot, report) {
            report.add("guard.graphify", Unknown, true, e.to_string());
        }
        drop(snapshot);
        for test in &policy.tests {
            // A checker must not inherit files generated by the extractor or another test.
            let snapshot = report.candidate.materialize()?;
            let checked = execute(
                &snapshot.root().join(&test.cwd),
                &test.argv,
                policy.timeout_seconds,
            )?;
            report.add(&test.id, checked.result, true, checked.detail);
            if !snapshot.unchanged()? {
                report.add(
                    "guard.inputs",
                    Fail,
                    true,
                    format!("{} modified tracked files.", test.id),
                );
            }
        }
        Ok(())
    }
}

#[derive(Serialize)]
pub struct Finding {
    pub id: String,
    pub result: CheckResult,
    pub blocking: bool,
    pub detail: String,
}

/// A local observation. This never grants authorization or publishes an
/// acceptance event in a workflow journal.
#[derive(Serialize)]
pub struct Report {
    format: &'static str,
    pub result: CheckResult,
    candidate: Candidate,
    pub branch: String,
    pub scope: Vec<String>,
    pub policy_revision: String,
    pub spec_revision: String,
    pub code_revision: Option<String>,
    pub evidence_revision: Option<String>,
    pub observation_revision: Option<String>,
    pub mapping_revision: Option<String>,
    pub checks: Vec<Finding>,
}

impl Report {
    fn new(guard: &Guard, candidate: Candidate, branch: String) -> Self {
        Self {
            format: "gdd-guard-report/0.1",
            result: Pass,
            candidate,
            branch,
            scope: guard.installed.policy.scope.clone(),
            policy_revision: guard.revision.clone(),
            spec_revision: guard.installed.spec_revision.clone(),
            code_revision: None,
            evidence_revision: None,
            observation_revision: None,
            mapping_revision: None,
            checks: vec![],
        }
    }

    fn add(&mut self, id: &str, result: CheckResult, blocking: bool, detail: impl Into<String>) {
        if blocking {
            self.result = decision::stronger(self.result, result);
        }
        self.checks.push(Finding {
            id: id.to_owned(),
            result,
            blocking,
            detail: detail.into(),
        });
    }

    pub fn exit_code(&self) -> u8 {
        decision::exit_code(self.result)
    }
}

struct Run {
    result: CheckResult,
    detail: String,
}

fn execute(cwd: &Path, argv: &[String], timeout: u64) -> io::Result<Run> {
    let mut cmd = Command::new(&argv[0]);
    cmd.args(&argv[1..]).current_dir(cwd).stdin(Stdio::null());
    // Keep Cargo builds out of other worktrees and the host's target dir.
    let target = tempfile::tempdir()?;
    cmd.env("CARGO_TARGET_DIR", target.path());
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("GIT_") {
            cmd.env_remove(name);
        }
    }
    let (result, detail) = match collect(cmd, Duration::from_secs(timeout))? {
        Execution::NotStarted(e) => (Unknown, format!("Cannot run {}. {e}", argv[0])),
        Execution::TimedOut { .. } => (
            Unknown,
            format!("{} timed out after {timeout} seconds.", argv[0]),
        ),
        Execution::Completed(output) => {
            let result = match output.status.code() {
                Some(0) => Pass,
                Some(_) => Fail,
                None => Unknown,
            };
            let mut message = format!("{} returned {}.", argv[0], output.status);
            for bytes in [output.stdout, output.stderr] {
                let tail = String::from_utf8_lossy(&bytes[bytes.len().saturating_sub(2048)..]);
                let lines = tail.lines().skip(usize::from(bytes.len() > 2048));
                for line in lines.filter(|s| result != Pass || s.starts_with("test result:")) {
                    message.push('\n');
                    message.extend(line.chars().filter(|c| !c.is_control()));
                }
            }
            (result, message)
        }
    };
    Ok(Run { result, detail })
}

/// Check an explicit Git revision, or the active index when revision is None.
/// A staged result is never reusable as evidence for a later commit.
pub fn check(
    revision: Option<&str>,
    base: Option<&str>,
    branch: Option<&str>,
) -> io::Result<Report> {
    run_check(Guard::load()?, revision, base, branch, None)
}

fn run_check(
    guard: Guard,
    revision: Option<&str>,
    base: Option<&str>,
    branch: Option<&str>,
    acceptance: Option<(&Path, &str)>,
) -> io::Result<Report> {
    let candidate = Candidate::capture(revision)?;
    let target = base.map(git::resolve).transpose()?;
    let branch = match branch {
        Some(name) => name.to_owned(),
        None => git::branch()?,
    };
    let mut report = Report::new(&guard, candidate, branch);
    let receipt = report
        .candidate
        .commit
        .as_ref()
        .map(|sha| guard.receipt(sha));
    if let Some(path) = &receipt {
        // Invalidate a previous result even when a recheck is interrupted.
        save(
            path,
            br#"{"result":"UNKNOWN","reason":"Check in progress or interrupted."}"#,
        )?;
    }
    if let Err(e) = guard.assess(&mut report, target.as_deref()) {
        report.add("guard.check", Unknown, true, e.to_string());
    }
    if report.result == Pass
        && let Some((model, code)) = acceptance
    {
        if report.evidence_revision.as_deref() != Some(code) {
            report.add(
                "guard.evidence",
                Fail,
                true,
                "The host code revision does not match the reviewed files in HEAD.",
            );
        } else {
            report.add(
                "guard.evidence",
                Pass,
                true,
                "The host code revision matches the reviewed files in HEAD.",
            );
        }
        let bundle = crate::projection::load_projection_bundle(model)?;
        if bundle.snapshot().unwrap().revision != report.spec_revision
            || !git::line(&["status", "--porcelain", "--untracked-files=no"])?.is_empty()
        {
            report.add(
                "guard.acceptance",
                Unknown,
                true,
                "Acceptance requires the exact checked HEAD and clean tracked files.",
            );
        }
    }
    if Guard::load()?.revision != guard.revision
        || Candidate::capture(revision)? != report.candidate
        || base.map(git::resolve).transpose()? != target
    {
        report.add(
            "guard.drift",
            Unknown,
            true,
            "Policy, integration target or candidate changed during the check.",
        );
    }
    if let Some(path) = receipt {
        save(&path, &serde_json::to_vec_pretty(&report)?)?;
    }
    Ok(report)
}

/// Extra host gate for a workflow acceptance. Recheck the integrated HEAD,
/// never a worker's receipt. The journal's own authority and evidence checks
/// still run after this function succeeds.
pub fn check_acceptance(
    model: &Path,
    run: &Path,
    host: &crate::input::Value,
) -> io::Result<Report> {
    let guard = Guard::load()?;
    let policy = &guard.installed.policy;
    if model.canonicalize()? != Path::new(&policy.model).canonicalize()? {
        return Err(invalid("Guard policy selects a different model."));
    }
    if let Some(expected) = &policy.run
        && run.canonicalize()? != Path::new(expected).canonicalize()?
    {
        return Err(invalid("Guard policy selects a different workflow run."));
    }
    let code = crate::model::get(host, "code_revision")
        .and_then(crate::model::text)
        .ok_or_else(|| invalid("Guard requires a host code revision."))?;
    run_check(guard, Some("HEAD"), None, None, Some((model, code)))
}
