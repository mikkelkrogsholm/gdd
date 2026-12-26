//! A reference host for a bounded, explicitly inventoried local checkout.
use super::{Job, Json, Path, fs, invalid, io, json, now_ms, parse};
use crate::host::{
    CodeSnapshot, VerificationInventory,
    process::{Execution, collect_group},
    snapshot_code,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

const FORMAT: &str = "gdd-focus-local-host/0.1";
mod checkpoint;
pub(super) use checkpoint::Checkpoint;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    format: String,
    contract_revision: String,
    source: PathBuf,
    workspace_root: PathBuf,
    files: BTreeSet<String>,
    verification_inventory: Option<VerificationInventory>,
    implementation_context: Json,
    #[serde(default)]
    startup: Vec<Check>,
    review: BTreeMap<String, Vec<Check>>,
    acceptance: Option<Check>,
    retry_review: Option<Check>,
    checkpoint_review: Option<Check>,
}

impl Policy {
    fn snapshot(&self, root: &Path) -> io::Result<CodeSnapshot> {
        let Some(policy) = &self.verification_inventory else {
            return snapshot(root, &self.files);
        };
        let current = policy.snapshot(root)?;
        if !current.files.keys().eq(self.files.iter()) {
            return Err(invalid(
                "The host file list must exactly cover the current verification inventory.",
            ));
        }
        Ok(current)
    }

    fn copy_verified(&self, source: &Path, target: &Path, revision: &str) -> io::Result<()> {
        // Validate paths on the source before creating even an empty selected root.
        if self.snapshot(source)?.revision != revision {
            return Err(invalid("The verification source changed before copying."));
        }
        if let Some(policy) = &self.verification_inventory {
            for tree in &policy.trees {
                fs::create_dir_all(target.join(tree))?;
            }
        }
        copy_files(source, target, &self.files)?;
        if self.snapshot(target)?.revision != revision
            || self.snapshot(source)?.revision != revision
        {
            return Err(invalid(
                "Verification inputs changed while preparing a host copy.",
            ));
        }
        Ok(())
    }

    fn context(&self, revision: &str) -> Json {
        let mut context = self.implementation_context.clone();
        context["code_revision"] = json!(revision);
        context
    }
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Check {
    id: String,
    argv: Vec<String>,
    timeout_seconds: u64,
    #[serde(default)]
    findings: bool,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Finding {
    Improvement {
        summary: String,
    },
    Proposal {
        summary: String,
    },
    Risk {
        summary: String,
    },
    Blocker {
        check: String,
        observation: String,
        consequence: String,
    },
}

// Review output is evidence only. It never amends the plan or authorizes a retry.
fn disposition(stdout: &str, plans: &Json) -> &'static str {
    let Ok(items) = serde_json::from_str::<Vec<Finding>>(stdout) else {
        return "invalid";
    };
    let mut decision = "clear";
    for item in items {
        match item {
            Finding::Improvement { summary } | Finding::Proposal { summary }
                if !summary.trim().is_empty() =>
            {
                if decision == "clear" {
                    decision = "backlog";
                }
            }
            Finding::Risk { summary } if !summary.trim().is_empty() => decision = "decision",
            Finding::Blocker {
                check,
                observation,
                consequence,
            } if plans.get(&check).is_some()
                && !observation.trim().is_empty()
                && !consequence.trim().is_empty() =>
            {
                if decision != "decision" {
                    decision = "blocked";
                }
            }
            _ => return "invalid",
        }
    }
    decision
}

#[derive(Serialize, Deserialize)]
struct Prepared {
    base: String,
    workspace: PathBuf,
    files: BTreeSet<String>,
    writes: BTreeSet<String>,
}

pub(super) struct LocalHost {
    policy: Policy,
    source: PathBuf,
    workspace_root: PathBuf,
    state: PathBuf,
    pub(super) identity: String,
}

pub(super) fn safe_resource(path: &str) -> bool {
    !path.is_empty()
        && !path.contains(['\\', ':'])
        && path.split('/').all(|part| {
            !matches!(part, "" | "." | "..")
                && !part.eq_ignore_ascii_case(".git")
                && !part.chars().any(char::is_control)
        })
        && Path::new(path)
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

fn names<'a>(item: &'a Json, field: &str) -> impl Iterator<Item = &'a str> {
    item[field]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Json::as_str)
}

fn overlaps(a: &Path, b: &Path) -> bool {
    a.starts_with(b) || b.starts_with(a)
}

fn bytes(path: &Path, value: &Json) -> io::Result<()> {
    let file = tempfile::NamedTempFile::new_in(path.parent().expect("state file has parent"))?;
    serde_json::to_writer_pretty(file.as_file(), value)?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    Ok(())
}

fn read(path: &Path) -> io::Result<Json> {
    parse(&fs::read(path)?)
}

fn copy_files(source: &Path, target: &Path, files: &BTreeSet<String>) -> io::Result<()> {
    for file in files {
        let destination = target.join(file);
        fs::create_dir_all(destination.parent().expect("file has parent"))?;
        fs::copy(source.join(file), destination)?;
    }
    Ok(())
}

fn copy(source: &Path, target: &Path, files: &BTreeSet<String>) -> io::Result<()> {
    let before = snapshot(source, files)?;
    copy_files(source, target, files)?;
    if before != snapshot(target, files)? || before != snapshot(source, files)? {
        return Err(invalid(
            "Source files changed while the host was preparing a copy.",
        ));
    }
    Ok(())
}

fn snapshot(root: &Path, files: &BTreeSet<String>) -> io::Result<CodeSnapshot> {
    let paths = files.iter().map(String::as_str).collect::<Vec<_>>();
    snapshot_code(root, &paths).map_err(|error| {
        paths
            .iter()
            .find_map(|file| {
                snapshot_code(root, &[*file]).err().map(|cause| {
                    io::Error::new(
                        cause.kind(),
                        format!("Input '{file}' is unavailable: {cause}"),
                    )
                })
            })
            .unwrap_or(error)
    })
}

fn exact_files(root: &Path, files: &BTreeSet<String>) -> io::Result<()> {
    let mut directories = BTreeSet::new();
    for name in files {
        for parent in Path::new(name).ancestors().skip(1) {
            directories.insert(parent.to_path_buf());
        }
    }
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let relative = path.strip_prefix(root).expect("path belongs to workspace");
            let kind = entry.file_type()?;
            if kind.is_dir() && directories.contains(relative) {
                pending.push(path);
            } else if !kind.is_file()
                || !relative
                    .iter()
                    .map(|part| part.to_str())
                    .collect::<Option<Vec<_>>>()
                    .is_some_and(|parts| files.contains(&parts.join("/")))
            {
                return Err(invalid(format!(
                    "Unexpected workspace entry {}.",
                    relative.display()
                )));
            }
        }
    }
    snapshot(root, files)?;
    Ok(())
}

impl LocalHost {
    pub(super) fn open<'a>(
        path: &Path,
        model: &'a Path,
        run: &'a Path,
        contract: &Path,
    ) -> io::Result<(Self, Job<'a>)> {
        let path = path.canonicalize()?;
        let data = read(&path)?;
        let policy: Policy = serde_json::from_value(data.clone())?;
        if !policy.implementation_context.is_object() {
            return Err(invalid("Supply the local host implementation context."));
        }
        let job = Job::open(model, run, contract, |revision| {
            Some(crate::input::Value::from(&policy.context(revision)))
        })?;
        let parent = path.parent().expect("policy has parent");
        let source = parent.join(&policy.source).canonicalize()?;
        let workspace_root = parent.join(&policy.workspace_root).canonicalize()?;
        if policy.format != FORMAT || policy.contract_revision != job.ledger.contract_revision {
            return Err(invalid(
                "Local host policy must pin the selected Focus contract.",
            ));
        }
        if overlaps(&workspace_root, &source)
            || overlaps(&workspace_root, job.run)
            || job.model.starts_with(&workspace_root)
            || path.starts_with(&workspace_root)
            || overlaps(job.run, &source)
        {
            return Err(invalid(
                "Keep the host policy, run, source and worker workspaces separate.",
            ));
        }
        if !source.is_dir()
            || !workspace_root.is_dir()
            || policy.files.is_empty()
            || policy.files.iter().any(|name| !safe_resource(name))
        {
            return Err(invalid(
                "Supply existing directories, an explicit source inventory and implementation authority.",
            ));
        }
        if policy.checkpoint_review.is_some() && policy.retry_review.is_none() {
            return Err(invalid(
                "A checkpoint reviewer needs a separate retry_review command for writer termination.",
            ));
        }
        for packet in job.plan["packages"].as_array().expect("verified plan") {
            let id = packet["id"].as_str().expect("verified package");
            if policy.verification_inventory.is_none()
                && packet["check_plans"].as_object().is_some_and(|plans| {
                    plans.values().any(|plan| {
                        names(plan, "required_environment").any(|key| key == "gdd_inventory")
                    })
                })
            {
                return Err(invalid(format!(
                    "Package {id} requires a host verification_inventory."
                )));
            }
            if policy.review.get(id).is_none_or(Vec::is_empty)
                || ["read_resources", "write_resources"]
                    .into_iter()
                    .flat_map(|field| names(packet, field))
                    .any(|file| !policy.files.contains(file))
            {
                return Err(invalid(format!(
                    "Package {id} needs inventoried files and at least one approved review command."
                )));
            }
        }
        if policy
            .startup
            .iter()
            .chain(&policy.acceptance)
            .chain(&policy.retry_review)
            .chain(&policy.checkpoint_review)
            .any(|check| check.findings)
        {
            return Err(invalid("Only package review commands can report findings."));
        }
        for check in policy
            .startup
            .iter()
            .chain(policy.review.values().flatten())
            .chain(policy.acceptance.iter())
            .chain(policy.retry_review.iter())
            .chain(policy.checkpoint_review.iter())
        {
            if check.id.is_empty()
                || check.timeout_seconds == 0
                || check
                    .argv
                    .first()
                    .is_none_or(|program| !Path::new(program).is_absolute())
            {
                return Err(invalid(
                    "Host checks need an ID, an absolute program and a positive timeout.",
                ));
            }
        }
        let host = Self {
            policy,
            source,
            workspace_root,
            state: job.run.join("local-host"),
            identity: format!("local:{}", crate::canonical_digest(&data)),
        };
        Ok((host, job))
    }

    fn snapshot_path(&self, revision: &str) -> io::Result<PathBuf> {
        let hash = revision
            .strip_prefix("sha256:")
            .filter(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or_else(|| invalid("Expected a code snapshot revision."))?;
        Ok(self.state.join("snapshots").join(hash))
    }

    fn base(&self, revision: &str) -> io::Result<PathBuf> {
        let stored = self.snapshot_path(revision)?;
        let base = if stored.is_dir() {
            stored
        } else {
            self.source.clone()
        };
        if self.policy.snapshot(&base)?.revision != revision {
            return Err(invalid(
                "The source inventory does not match the journal's code revision.",
            ));
        }
        Ok(base)
    }

    fn program(&self, path: &str, job: &Job<'_>) -> io::Result<PathBuf> {
        let path = Path::new(path).canonicalize().map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("Checker '{path}' is unavailable: {error}"),
            )
        })?;
        if !path.is_file()
            || path.starts_with(&self.workspace_root)
            || path.starts_with(&self.source)
            || path.starts_with(job.run)
        {
            return Err(invalid(
                "Use an operator-controlled checker executable outside source, workspaces and run.",
            ));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if fs::metadata(&path)?.permissions().mode() & 0o111 == 0 {
                return Err(invalid(format!("{} is not executable.", path.display())));
            }
        }
        Ok(path)
    }

    fn invoke(
        &self,
        check: &Check,
        job: &Job<'_>,
        root: &Path,
        revision: &str,
        deadline: u64,
    ) -> io::Result<Json> {
        let program = self.program(&check.argv[0], job)?;
        let remaining = deadline.saturating_sub(now_ms()?);
        let timeout =
            Duration::from_millis(remaining.min(check.timeout_seconds.saturating_mul(1000)));
        if timeout.is_zero() {
            return Err(invalid("The host check deadline expired."));
        }
        let mut command = Command::new(program);
        command
            .args(&check.argv[1..])
            .current_dir(root)
            .stdin(Stdio::null())
            .env("GDD_FOCUS_MODEL", job.model)
            .env("GDD_FOCUS_RUN", job.run)
            .env("GDD_FOCUS_CODE_REVISION", revision);
        let receipt = match collect_group(command, timeout)? {
            Execution::Completed(output) => json!({
                "status": if output.status.success() { "pass" } else { "fail" },
                "exit_code": output.status.code(),
                "stdout": String::from_utf8_lossy(&output.stdout),
                "stderr": String::from_utf8_lossy(&output.stderr)
            }),
            Execution::TimedOut { .. } => json!({"status":"unknown","reason":"Check timed out."}),
            Execution::NotStarted(err) => json!({"status":"unknown","reason":err.to_string()}),
        };
        Ok(json!({"id":check.id,"code_revision":revision,"result":receipt}))
    }

    pub(super) fn preflight(&self, job: &Job<'_>) -> io::Result<Json> {
        let revision = &job.status.state.code_revision;
        let deadline = now_ms()?.saturating_add(30_000);
        let mut checks = vec![];
        let base = self.base(revision);
        checks.push(observation("source", &base.as_ref().map(|_| ())));
        let workspace = tempfile::tempdir_in(&self.workspace_root);
        checks.push(observation("workspace", &workspace.as_ref().map(|_| ())));
        for check in self
            .policy
            .startup
            .iter()
            .chain(self.policy.review.values().flatten())
            .chain(self.policy.acceptance.iter())
            .chain(self.policy.retry_review.iter())
            .chain(self.policy.checkpoint_review.iter())
        {
            checks.push(observation(
                &check.id,
                &self.program(&check.argv[0], job).as_ref().map(|_| ()),
            ));
        }
        let (program, args): (&str, &[&str]) = match job.contract.runner {
            super::contract::Runner::Docker => ("docker", &["agent", "version"]),
            super::contract::Runner::Codex => ("codex", &["--version"]),
        };
        if let Ok(workspace) = workspace {
            let mut probe = Command::new(program);
            probe
                .args(args)
                .current_dir(workspace.path())
                .stdin(Stdio::null());
            let status = match collect_group(probe, Duration::from_secs(8))? {
                Execution::Completed(output) if output.status.success() => Ok(()),
                Execution::Completed(output) => {
                    Err(invalid(format!("{program} exited {}.", output.status)))
                }
                Execution::NotStarted(err) => Err(err),
                Execution::TimedOut { .. } => Err(invalid(format!("{program} probe timed out."))),
            };
            checks.push(observation("runner", &status.as_ref().map(|_| ())));
            if status.is_ok() {
                if job.contract.uses_codex() {
                    let result = super::discovery::check_codex(
                        workspace.path(),
                        job.contract.limits.tokens_per_attempt,
                        job.contract.codex_transport,
                    );
                    let check = if job.contract.codex_transport.file_tools() {
                        "runner.codex_files"
                    } else {
                        "runner.codex_budget"
                    };
                    checks.push(observation(check, &result.as_ref().map(|_| ())));
                    #[cfg(target_os = "linux")]
                    if result.is_ok() && !job.contract.codex_transport.file_tools() {
                        let sandbox = super::discovery::check_codex_sandbox(workspace.path());
                        checks.push(observation(
                            "runner.codex_sandbox",
                            &sandbox.as_ref().map(|_| ()),
                        ));
                    }
                }
                let mut seen = BTreeSet::new();
                for entry in &job.contract.queue {
                    if seen.insert(&entry.agent)
                        && let Some(harness) = &job.contract.agents[&entry.agent].harness
                    {
                        let result = super::discovery::check_harness(workspace.path(), harness);
                        checks.push(observation(
                            &format!("runner.{}", entry.agent),
                            &result.as_ref().map(|_| ()),
                        ));
                    }
                }
            }
            if checks.iter().all(|check| check["status"] == "pass") {
                let base = base.expect("source passed");
                let prepared = self.policy.copy_verified(&base, workspace.path(), revision);
                checks.push(observation(
                    "verification_copy",
                    &prepared.as_ref().map(|_| ()),
                ));
            }
            if checks.iter().all(|check| check["status"] == "pass") {
                for check in &self.policy.startup {
                    let result = self.invoke(check, job, workspace.path(), revision, deadline)?;
                    if !self
                        .policy
                        .snapshot(workspace.path())
                        .is_ok_and(|s| s.revision == *revision)
                    {
                        checks.push(json!({"id":check.id,"status":"fail",
                            "reason":"The startup command changed or invalidated the selected inputs."}));
                        break;
                    }
                    checks.push(json!({"id":check.id,"status":result["result"]["status"],
                    "reason":result["result"]["reason"].as_str().unwrap_or(
                        if result["result"]["status"] == "pass" { "Startup check passed." }
                        else { "The approved startup check failed." }
                    )}));
                }
            }
        }
        Ok(json!({"format":"gdd-focus-preflight/0.1",
            "status":if checks.iter().all(|check| check["status"] == "pass") { "ready" } else { "preflight_blocked" },
            "execution":job.contract.execution(),
            "completion":job.completion(job.ledger.spent()?.map(|n|job.contract.limits.total_tokens.saturating_sub(n)),now_ms()?)?,
            "workflow_revision":job.status.revision,"code_revision":revision,"checks":checks}))
    }

    pub(super) fn record_preflight(&self, report: &Json) -> io::Result<()> {
        fs::create_dir_all(&self.state)?;
        bytes(&self.state.join("preflight.json"), report)
    }

    pub(super) fn call(
        &self,
        job: &Job<'_>,
        stage: &str,
        item: &Json,
        workspace: Option<&Path>,
    ) -> io::Result<Json> {
        let revision = &job.status.state.code_revision;
        if stage == "accept" {
            return self.accept(job, revision);
        }
        let brief = &item["brief"];
        let attempt = brief["attempt"].as_str().expect("selected attempt");
        let package = brief["package"].as_str().expect("selected package");
        let state = self.state.join(attempt);
        let prepared = state.join("prepared.json");
        if stage == "prepare" {
            let previous = job.ledger.attempts.iter().rfind(|a| a.package == package);
            if let Some(attempt) = previous
                && attempt.checkpoint.is_none()
                && !super::continuation::reviewed(&job.ledger, &attempt.id)
                && !self.confirm_retry(job, &attempt.id)?
            {
                return Err(invalid(
                    "Review previous worker termination before retrying with the local host.",
                ));
            }
            let base = self.base(revision)?;
            let writes: BTreeSet<_> = names(brief, "write_resources").map(str::to_owned).collect();
            let files = names(brief, "read_resources")
                .map(str::to_owned)
                .chain(writes.iter().cloned())
                .collect();
            let base_inputs = snapshot(&base, &files)?;
            let seed = previous.and_then(|attempt| {
                attempt
                    .checkpoint
                    .as_ref()
                    .map(|checkpoint| (&attempt.id, checkpoint))
            });
            let mut expected = base_inputs.files;
            let seed = if let Some((prior, checkpoint)) = seed {
                let path =
                    checkpoint.input(&self.state.join(prior), &base_inputs.revision, &writes)?;
                expected.extend(checkpoint.files().clone());
                Some((path, checkpoint.files().keys().cloned().collect()))
            } else {
                None
            };
            let matches_inputs = |root: &Path| -> io::Result<bool> {
                let input = snapshot(root, &files)?;
                Ok(input.files == expected && input.execute_bits == base_inputs.execute_bits)
            };
            fs::create_dir_all(&state)?;
            for artifact in [
                "inspection.json",
                "submission",
                "review.json",
                "retry-review.json",
            ] {
                if state.join(artifact).try_exists()? {
                    return Err(invalid(
                        "Prepared attempt contains review artifacts. Reconcile this run.",
                    ));
                }
            }
            let existing = match fs::read(&prepared) {
                Ok(raw) => Some(serde_json::from_value::<Prepared>(parse(&raw)?)?),
                Err(error) if error.kind() == io::ErrorKind::NotFound => None,
                Err(error) => return Err(error),
            };
            // Until the reservation is published, a stopped preparation can be
            // repeated. Reuse its copy only if it still matches the approved base.
            let workspace = if let Some(info) = existing
                && &info.base == revision
                && info.workspace.parent() == Some(&self.workspace_root)
                && info.files == files
                && info.writes == writes
                && exact_files(&info.workspace, &files).is_ok()
                && matches_inputs(&info.workspace)?
            {
                info.workspace
            } else {
                let worker = tempfile::Builder::new()
                    .prefix("gdd-worker-")
                    .tempdir_in(&self.workspace_root)?;
                copy(&base, worker.path(), &files)?;
                if let Some((partial, paths)) = seed {
                    copy(&partial, worker.path(), &paths)?;
                }
                if !matches_inputs(worker.path())? {
                    return Err(invalid(
                        "The prepared workspace differs from its reviewed inputs.",
                    ));
                }
                let info = Prepared {
                    base: revision.clone(),
                    workspace: worker.path().canonicalize()?,
                    files,
                    writes,
                };
                bytes(&prepared, &serde_json::to_value(&info)?)?;
                let _ = worker.keep();
                info.workspace
            };
            return Ok(json!({"attempt":attempt,"workspace":workspace,
                "reviewed_attempt":previous.map(|a| &a.id),"host_context":self.policy.context(revision)}));
        }
        let info: Prepared = serde_json::from_value(read(&prepared)?)?;
        if workspace != Some(info.workspace.as_path())
            || !info.workspace.starts_with(&self.workspace_root)
        {
            return Err(invalid(
                "The workspace no longer matches the prepared attempt.",
            ));
        }
        match stage {
            "inspect" => self.inspect(attempt, &state, &info),
            "integrate" => self.integrate(job, attempt, package, &state, &info),
            _ => Err(invalid("Unknown local host stage.")),
        }
    }

    pub(super) fn check_lead(&self, job: &Job<'_>, lead: &Path) -> io::Result<()> {
        if self.policy.retry_review.is_none() {
            return Err(invalid(
                "A Focus lead needs an approved local retry_review command.",
            ));
        }
        self.program(
            lead.to_str()
                .ok_or_else(|| invalid("Expected a UTF-8 lead path."))?,
            job,
        )?;
        Ok(())
    }

    pub(super) fn confirm_retry(&self, job: &Job<'_>, attempt: &str) -> io::Result<bool> {
        let Some(mut check) = self.policy.retry_review.clone() else {
            return Ok(false);
        };
        let state = self.state.join(attempt);
        let previous: Prepared = serde_json::from_value(read(&state.join("prepared.json"))?)?;
        if !previous.workspace.starts_with(&self.workspace_root) {
            return Err(invalid(
                "Previous workspace is outside the operator's root.",
            ));
        }
        check.argv.push(attempt.into());
        check.argv.push(
            previous
                .workspace
                .to_str()
                .ok_or_else(|| invalid("Expected a UTF-8 workspace path."))?
                .into(),
        );
        let private = tempfile::tempdir()?;
        let receipt = self.invoke(
            &check,
            job,
            private.path(),
            &previous.base,
            job.ledger.deadline_ms,
        )?;
        bytes(&state.join("retry-review.json"), &receipt)?;
        Ok(receipt["result"]["status"] == "pass")
    }

    fn inspect(&self, attempt: &str, state: &Path, info: &Prepared) -> io::Result<Json> {
        let block = |reason: &str| -> io::Result<Json> {
            bytes(
                &state.join("inspection.json"),
                &json!({"status":"needs-review","reason":reason}),
            )?;
            Ok(json!({"attempt":attempt,"block":"needs-review"}))
        };
        if let Err(error) = exact_files(&info.workspace, &info.files) {
            return block(&error.to_string());
        }
        let before = snapshot(&self.base(&info.base)?, &info.files)?;
        let after = snapshot(&info.workspace, &info.files)?;
        if before.execute_bits != after.execute_bits {
            return block("The worker changed executable permissions.");
        }
        let changed: BTreeSet<_> = after
            .files
            .iter()
            .filter(|(p, hash)| before.files.get(*p) != Some(*hash))
            .map(|(p, _)| p.clone())
            .collect();
        if changed.is_empty() || !changed.is_subset(&info.writes) {
            return block(
                "The observed files contain no approved change or include an out-of-scope write.",
            );
        }
        let submission = state.join("submission");
        fs::create_dir(&submission)?;
        copy(&info.workspace, &submission, &changed)?;
        let submitted = snapshot(&submission, &changed)?;
        if submitted.files.iter().any(|(p, hash)| {
            after.files.get(p) != Some(hash)
                || submitted.execute_bits.get(p) != after.execute_bits.get(p)
        }) {
            return block("A worker file changed during inspection.");
        }
        bytes(
            &state.join("inspection.json"),
            &json!({"status":"observed","files":submitted.files}),
        )?;
        Ok(
            json!({"attempt":attempt,"summary":"Observed changes within the approved package files.",
            "artifact_uri":format!("local-host/{attempt}/submission"),"changed_resources":changed}),
        )
    }

    fn integrate(
        &self,
        job: &Job<'_>,
        attempt: &str,
        package: &str,
        state: &Path,
        info: &Prepared,
    ) -> io::Result<Json> {
        let revision = &job.status.state.code_revision;
        let base = self.base(revision)?;
        let observed: BTreeMap<String, String> =
            serde_json::from_value(read(&state.join("inspection.json"))?["files"].clone())?;
        let changed: BTreeSet<_> = observed.keys().cloned().collect();
        let previous = snapshot(&self.base(&info.base)?, &changed)?;
        let submission = state.join("submission");
        let submitted = snapshot(&submission, &changed)?;
        if observed != submitted.files
            || submitted.execute_bits != previous.execute_bits
            || !changed.is_subset(&info.writes)
            || snapshot(&base, &changed)? != previous
        {
            return Err(invalid(
                "The submission or its integration base changed before review.",
            ));
        }
        let roots = self.state.join("snapshots");
        fs::create_dir_all(&roots)?;
        let candidate = tempfile::tempdir_in(&roots)?;
        self.policy
            .copy_verified(&base, candidate.path(), revision)?;
        copy(&submission, candidate.path(), &changed)?;
        if snapshot(candidate.path(), &changed)? != submitted {
            return Err(invalid("The submission changed while preparing review."));
        }
        let pin = self.policy.snapshot(candidate.path())?;
        let mut results = Vec::new();
        let mut pass = true;
        let packet = job.plan["packages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == package)
            .expect("verified package");
        for check in &self.policy.review[package] {
            let mut result = self.invoke(
                check,
                job,
                candidate.path(),
                &pin.revision,
                job.ledger.deadline_ms,
            )?;
            let unchanged = self
                .policy
                .snapshot(candidate.path())
                .is_ok_and(|after| after == pin);
            if check.findings {
                let decision = disposition(
                    result["result"]["stdout"].as_str().unwrap_or(""),
                    &packet["check_plans"],
                );
                result["disposition"] = json!(decision);
                pass &= matches!(decision, "clear" | "backlog");
            }
            result["input_unchanged"] = json!(unchanged);
            pass &= unchanged && result["result"]["status"] == "pass";
            results.push(result);
            if !unchanged {
                break;
            }
        }
        let receipt = state.join("review.json");
        bytes(
            &receipt,
            &json!({"package":package,"attempt":attempt,"base_code_revision":revision,
            "candidate_code_revision":pin.revision,"passed":pass,"checks":results}),
        )?;
        let reviewer = self.policy.implementation_context["policy"]["actor"]
            .as_str()
            .ok_or_else(|| invalid("Implementation authority needs a reviewer actor."))?;
        if pass {
            // Publish only inventoried bytes. Cargo outputs and other checker scratch
            // files stay with the discarded candidate.
            let destination = self.snapshot_path(&pin.revision)?;
            if !destination.exists() {
                let integrated = tempfile::tempdir_in(&roots)?;
                self.policy
                    .copy_verified(candidate.path(), integrated.path(), &pin.revision)?;
                crate::rename_exclusive(integrated.path(), &destination)?;
            }
            if self.policy.snapshot(&destination)? != pin {
                return Err(invalid(
                    "The integrated snapshot differs from the reviewed candidate.",
                ));
            }
        }
        Ok(json!({"attempt":attempt,"verified_resources":changed,
            "review":{"reviewer":reviewer,"verdict":if pass { "PASS" } else { "FAIL" },
            "evidence_uri":format!("local-host/{attempt}/review.json")},
            "host_context":self.policy.context(&pin.revision)}))
    }

    fn accept(&self, job: &Job<'_>, revision: &str) -> io::Result<Json> {
        let Some(check) = &self.policy.acceptance else {
            return Ok(json!({"host_context":null}));
        };
        let base = self.base(revision)?;
        let private = tempfile::tempdir()?;
        self.policy.copy_verified(&base, private.path(), revision)?;
        let result = self.invoke(check, job, private.path(), revision, job.ledger.deadline_ms)?;
        bytes(&self.state.join("acceptance-check.json"), &result)?;
        if result["result"]["status"] != "pass"
            || self.base(revision)? != base
            || self.policy.snapshot(private.path())?.revision != revision
        {
            return Ok(json!({"host_context":null}));
        }
        let mut context = parse(
            result["result"]["stdout"]
                .as_str()
                .unwrap_or_default()
                .as_bytes(),
        )?;
        if context["code_revision"] != revision || context["policy"]["activity"] != "acceptance" {
            return Err(invalid(
                "The acceptance checker must return a current acceptance host context.",
            ));
        }
        if let Some(policy) = &self.policy.verification_inventory {
            if context["environment"]["gdd_inventory"] != policy.identity() {
                return Err(invalid(
                    "The acceptance checker did not attest the configured inventory.",
                ));
            }
            // The checker ran on a disposable copy. Recheck the retained integrated
            // candidate on acceptance and on every later assessment.
            context["verification_inventory"] =
                json!({"root":base.canonicalize()?, "policy":policy});
        } else if context.get("verification_inventory").is_some() {
            return Err(invalid(
                "Select the verification inventory in the trusted local host policy.",
            ));
        }
        Ok(json!({"host_context":context}))
    }
}

fn observation(id: &str, result: &Result<(), &io::Error>) -> Json {
    match result {
        Ok(()) => json!({"id":id,"status":"pass"}),
        Err(error) => json!({"id":id,"status":"fail","reason":error.to_string()}),
    }
}
