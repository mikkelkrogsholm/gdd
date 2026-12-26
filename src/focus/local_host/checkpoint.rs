//! One reviewed continuation of a budget- or time-stopped package.
use super::{
    BTreeMap, BTreeSet, Job, Json, LocalHost, Path, PathBuf, Prepared, bytes, copy, exact_files,
    fs, invalid, io, json, names, now_ms, parse, read, snapshot,
};
use crate::focus::Attempt;
use crate::workflow_run::{self, PackagePhase, RunPhase};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::focus) struct Checkpoint {
    revision: String,
    inputs_revision: String,
    files: BTreeMap<String, String>,
    evidence: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Approval {
    attempt: String,
    checkpoint_revision: String,
    tokens_used: u64,
    evidence: String,
}

impl Checkpoint {
    fn path(&self, state: &Path) -> io::Result<PathBuf> {
        let hash = self
            .revision
            .strip_prefix("sha256:")
            .filter(|value| value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .ok_or_else(|| invalid("Invalid checkpoint revision."))?;
        Ok(state.join(format!("checkpoint-{hash}")))
    }

    pub(super) fn files(&self) -> &BTreeMap<String, String> {
        &self.files
    }

    fn verify(&self, root: &Path) -> io::Result<()> {
        if root.canonicalize()? != root {
            return Err(invalid("The reviewed checkpoint must stay in host state."));
        }
        let paths = self.files.keys().cloned().collect();
        exact_files(root, &paths)?;
        if snapshot(root, &paths)?.files != self.files || self.files.is_empty() {
            return Err(invalid("The reviewed checkpoint files changed."));
        }
        Ok(())
    }

    pub(super) fn input(
        &self,
        state: &Path,
        revision: &str,
        writes: &BTreeSet<String>,
    ) -> io::Result<PathBuf> {
        if self.inputs_revision != revision || self.files.keys().any(|name| !writes.contains(name))
        {
            return Err(invalid(
                "The checkpoint no longer matches the approved package inputs.",
            ));
        }
        let root = self.path(state)?.join("files");
        self.verify(&root)?;
        Ok(root)
    }
}

impl LocalHost {
    fn checkpoint_budget(job: &Job<'_>) -> io::Result<Option<bool>> {
        Ok(job.ledger.spent()?.map(|spent| {
            job.contract.limits.total_tokens.saturating_sub(spent)
                >= job.contract.limits.tokens_per_attempt
        }))
    }

    fn checkpoint_candidate(job: &Job<'_>, attempt: &Attempt) -> bool {
        let package = &job.status.state.packages[&attempt.package];
        crate::focus::continuation::ready(job, &attempt.package)
            && package.status == PackagePhase::Blocked
            && package.attempt.as_deref() == Some(&attempt.id)
            && matches!(attempt.outcome.as_str(), "budget" | "deadline")
            && (attempt.checkpoint.is_some()
                || !job
                    .ledger
                    .attempts
                    .iter()
                    .any(|prior| prior.package == attempt.package && prior.checkpoint.is_some()))
    }

    pub(in crate::focus) fn may_continue_checkpoint(&self, job: &Job<'_>) -> io::Result<bool> {
        Ok(self.policy.checkpoint_review.is_some()
            && job.status.state.status == RunPhase::Active
            && now_ms()? < job.ledger.deadline_ms
            && job.ledger.attempts.len() < job.contract.limits.max_attempts
            && job
                .ledger
                .attempts
                .iter()
                .any(|attempt| Self::checkpoint_candidate(job, attempt))
            && Self::checkpoint_budget(job)? != Some(false))
    }

    pub(in crate::focus) fn continue_checkpoint(&self, job: &mut Job<'_>) -> io::Result<bool> {
        if !self.may_continue_checkpoint(job)? {
            return Ok(false);
        }
        let can_reserve = Self::checkpoint_budget(job)?;
        for (index, attempt) in job.ledger.attempts.iter().enumerate() {
            if !Self::checkpoint_candidate(job, attempt) {
                continue;
            }
            if let Some(checkpoint) = &attempt.checkpoint {
                if can_reserve == Some(true) && self.publish_retry(job, attempt, checkpoint)? {
                    return Ok(true);
                }
                continue;
            }
            if let Some((checkpoint, tokens)) = self.review_checkpoint(job, attempt)? {
                let attempt = &mut job.ledger.attempts[index];
                attempt.tokens = Some(tokens);
                attempt.checkpoint = Some(checkpoint);
                job.ledger.save(job.run)?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn publish_retry(
        &self,
        job: &Job<'_>,
        attempt: &Attempt,
        checkpoint: &Checkpoint,
    ) -> io::Result<bool> {
        let info: Prepared =
            serde_json::from_value(read(&self.state.join(&attempt.id).join("prepared.json"))?)?;
        let base = self.base(&job.status.state.code_revision)?;
        if checkpoint
            .input(
                &self.state.join(&attempt.id),
                &snapshot(&base, &info.files)?.revision,
                &info.writes,
            )
            .is_err()
        {
            return Ok(false);
        }
        let event = json!({
            "type":"retry", "package":attempt.package,
            "expected_revision":job.status.revision, "idempotency_key":format!("{}.checkpoint-retry", attempt.id),
            "reason":format!("Continue from reviewed checkpoint {}.", checkpoint.revision)
        });
        let event = crate::input::parse_json(&event.to_string()).map_err(invalid)?;
        let result =
            workflow_run::advance_run(job.model, job.run, &event, job.readiness_context.as_ref())?;
        Ok(result.applied && !result.replayed)
    }

    fn review_checkpoint(
        &self,
        job: &Job<'_>,
        attempt: &Attempt,
    ) -> io::Result<Option<(Checkpoint, u64)>> {
        let state = self.state.join(&attempt.id);
        let info: Prepared = serde_json::from_value(read(&state.join("prepared.json"))?)?;
        let packet = job.plan["packages"]
            .as_array()
            .expect("verified plan")
            .iter()
            .find(|package| package["id"] == attempt.package)
            .expect("scheduled package");
        let writes: BTreeSet<_> = names(packet, "write_resources")
            .map(str::to_owned)
            .collect();
        let files = names(packet, "read_resources")
            .map(str::to_owned)
            .chain(writes.iter().cloned())
            .collect();
        if info.workspace.parent() != Some(&self.workspace_root)
            || info.workspace.canonicalize().ok().as_ref() != Some(&info.workspace)
            || info.files != files
            || info.writes != writes
            || !self.confirm_retry(job, &attempt.id)?
            || exact_files(&info.workspace, &files).is_err()
        {
            return Ok(None);
        }
        let before = snapshot(&self.base(&info.base)?, &files)?;
        if snapshot(&self.base(&job.status.state.code_revision)?, &files)? != before {
            return Ok(None);
        }
        let after = snapshot(&info.workspace, &files)?;
        if after.execute_bits != before.execute_bits {
            return Ok(None);
        }
        let changes: BTreeMap<_, _> = after
            .files
            .into_iter()
            .filter(|(path, hash)| before.files.get(path) != Some(hash))
            .collect();
        if changes.is_empty() || changes.keys().any(|path| !writes.contains(path)) {
            return Ok(None);
        }
        let staged = tempfile::tempdir_in(&state)?;
        let partial = staged.path().join("files");
        fs::create_dir(&partial)?;
        copy(
            &info.workspace,
            &partial,
            &changes.keys().cloned().collect(),
        )?;
        let minimum = attempt
            .observed_codex_usage
            .and_then(|usage| usage.total())
            .unwrap_or(0);
        let draft = json!({"format":"gdd-focus-checkpoint/0.1","attempt":attempt.id,"package":attempt.package,
            "plan_revision":job.contract.plan_revision,"base_code_revision":info.base,"inputs_revision":before.revision,
            "files":changes,"settled_tokens":attempt.tokens,"observed_tokens":minimum});
        let mut checkpoint = Checkpoint {
            revision: crate::canonical_digest(&draft),
            inputs_revision: before.revision,
            files: changes,
            evidence: String::new(),
        };
        checkpoint.verify(&partial)?;
        let request = staged.path().join("request.json");
        bytes(
            &request,
            &json!({"checkpoint_revision":checkpoint.revision,"checkpoint":draft}),
        )?;
        let mut checker = self
            .policy
            .checkpoint_review
            .clone()
            .expect("opted-in reviewer");
        checker.argv.push(
            request
                .to_str()
                .ok_or_else(|| invalid("Checkpoint paths must be UTF-8."))?
                .into(),
        );
        let private = tempfile::tempdir()?;
        let receipt = self.invoke(
            &checker,
            job,
            private.path(),
            &info.base,
            job.ledger.deadline_ms,
        )?;
        let approval: Option<Approval> = receipt["result"]["stdout"]
            .as_str()
            .filter(|_| receipt["result"]["status"] == "pass")
            .and_then(|stdout| parse(stdout.as_bytes()).ok())
            .and_then(|json: Json| serde_json::from_value(json).ok());
        let Some(approval) = approval.filter(|approval| {
            approval.attempt == attempt.id
                && approval.checkpoint_revision == checkpoint.revision
                && approval.tokens_used >= minimum
                && attempt
                    .tokens
                    .is_none_or(|tokens| tokens == approval.tokens_used)
                && !approval.evidence.trim().is_empty()
                && approval.evidence.len() <= 2048
        }) else {
            bytes(
                &state.join("checkpoint-review.json"),
                &json!({"status":"unconfirmed","checkpoint_revision":checkpoint.revision}),
            )?;
            return Ok(None);
        };
        checkpoint.evidence = approval.evidence;
        checkpoint.verify(&partial)?;
        let destination = checkpoint.path(&state)?;
        if !destination.exists() {
            crate::rename_exclusive(staged.path(), &destination)?;
        }
        checkpoint.verify(&destination.join("files"))?;
        bytes(
            &state.join("checkpoint-review.json"),
            &json!({"status":"approved","checkpoint_revision":checkpoint.revision,
            "tokens_used":approval.tokens_used,"evidence":checkpoint.evidence}),
        )?;
        Ok(Some((checkpoint, approval.tokens_used)))
    }
}
