//! A single writer drives the journal. Only worker invocations run concurrently.
use super::contract::{Contract, Runner};
use super::local_host::LocalHost;
use super::{
    Attempt, Job, Json, Path, codex, continuation, docker, fs, invalid, io, json, now_ms, parse,
    workflow_run,
};
use crate::host::process::{Execution, collect};
use crate::input;
use std::io::{Seek, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

pub(super) struct Outcome {
    pub tokens: Option<u64>,
    pub reason: &'static str,
    pub codex_usage: Option<codex::Usage>,
    pub observed_codex_usage: Option<codex::Usage>,
}

impl Outcome {
    pub(super) fn new(tokens: Option<u64>, reason: &'static str) -> Self {
        Self {
            tokens,
            reason,
            codex_usage: None,
            observed_codex_usage: None,
        }
    }

    pub(super) fn unknown() -> Self {
        Self::new(None, "unconfirmed")
    }

    pub(super) fn deadline(tokens: Option<u64>) -> Self {
        Self::new(tokens, "deadline")
    }
}

pub(super) fn stdin_bytes(bytes: &[u8]) -> io::Result<Stdio> {
    let mut file = tempfile::tempfile()?;
    file.write_all(bytes)?;
    file.rewind()?;
    Ok(Stdio::from(file))
}

fn launch(contract: &Contract, work: &Work<'_>, deadline: u64) -> io::Result<Outcome> {
    match contract.runner {
        Runner::Docker => docker::launch(contract, &work.workspace, work.item, deadline),
        Runner::Codex => codex::launch(contract, &work.workspace, work.item, deadline),
    }
}

enum Host<'a> {
    Program(&'a Path),
    Local(Box<LocalHost>),
}

impl Host<'_> {
    fn identity(&self) -> io::Result<String> {
        match self {
            Self::Program(path) => Ok(crate::sha256(&fs::read(path)?)),
            Self::Local(host) => Ok(host.identity.clone()),
        }
    }
}

struct Work<'a> {
    item: &'a Json,
    workspace: PathBuf,
    authority: Json,
}

impl Work<'_> {
    fn event(&self, kind: &str) -> Json {
        let brief = &self.item["brief"];
        json!({"type":kind,"package":brief["package"],"attempt":brief["attempt"]})
    }
}

impl Job<'_> {
    fn host(
        &self,
        host: &Host<'_>,
        stage: &str,
        item: &Json,
        workspace: Option<&Path>,
    ) -> io::Result<Json> {
        let program = match host {
            Host::Program(program) => program,
            Host::Local(host) => return host.call(self, stage, item, workspace),
        };
        let request = json!({
            "format":"gdd-focus-host/0.1","stage":stage,"run":self.run,"model":self.model,
            "contract_revision":self.ledger.contract_revision,"workflow_revision":self.status.revision,
            "code_revision":self.status.state.code_revision,"deadline_ms":self.ledger.deadline_ms,
            "workspace":workspace,"assignment":item
        });
        if self.ledger.host_sha256.as_deref() != Some(&crate::sha256(&fs::read(program)?)) {
            return Err(invalid("The approved host program changed."));
        }
        let mut cmd = Command::new(program);
        cmd.arg(stage)
            .stdin(stdin_bytes(&serde_json::to_vec(&request)?)?);
        let ms = self.ledger.deadline_ms.saturating_sub(now_ms()?);
        if ms == 0 {
            return Err(invalid("The host deadline expired."));
        }
        match collect(cmd, Duration::from_millis(ms))? {
            Execution::Completed(output)
                if output.status.success() && now_ms()? < self.ledger.deadline_ms =>
            {
                let reply = parse(&output.stdout)?;
                if !reply.is_object() || reply["attempt"] != item["brief"]["attempt"] {
                    return Err(invalid(format!(
                        "Missing or stale host response at {stage}."
                    )));
                }
                Ok(reply)
            }
            _ => Err(invalid(format!(
                "Trusted host failed or timed out at {stage}. Inspect the journal before resuming."
            ))),
        }
    }

    fn apply(&mut self, mut event: Json, authority: Option<&Json>) -> io::Result<bool> {
        let kind = event["type"].as_str().expect("internal event");
        let report_only = matches!(kind, "submit" | "block");
        let key = format!("{}.{}", event["attempt"].as_str().unwrap_or("focus"), kind);
        event["expected_revision"] = json!(self.status.revision);
        event["idempotency_key"] = json!(key);
        let event = input::parse_json(&event.to_string()).map_err(invalid)?;
        let host = authority
            .filter(|v| !v.is_null())
            .map(|v| input::parse_json(&v.to_string()))
            .transpose()
            .map_err(invalid)?;
        // Only non-authorizing reports inherit the inspection context. A
        // missing host reply must never grant dispatch, integration or acceptance.
        let context = if report_only {
            self.readiness_context.as_ref()
        } else {
            host.as_ref()
        };
        let result = workflow_run::advance_run(self.model, self.run, &event, context)?;
        if result.replayed {
            return Err(invalid(
                "An existing receipt cannot authorize another launch.",
            ));
        }
        if !result.applied {
            return Ok(false);
        }
        self.status.state = result.state.expect("applied state");
        self.status.revision = result.receipt.expect("applied receipt")["revision"]
            .as_str()
            .unwrap()
            .into();
        Ok(true)
    }

    fn prepare<'a>(
        &self,
        host: &Host<'_>,
        batch: &'a [Json],
        contract_path: &Path,
    ) -> io::Result<Vec<Work<'a>>> {
        let mut work: Vec<Work> = vec![];
        for item in batch {
            let response = self.host(host, "prepare", item, None)?;
            if let Some(previous) = self
                .ledger
                .attempts
                .iter()
                .rev()
                .find(|a| item["brief"]["package"] == a.package)
                && response["reviewed_attempt"] != previous.id
            {
                return Err(invalid(
                    "Retry needs host review of the prior attempt and confirmation that its writer stopped.",
                ));
            }
            let raw = Path::new(
                response["workspace"]
                    .as_str()
                    .ok_or_else(|| invalid("Missing prepared workspace."))?,
            );
            let dir = raw.canonicalize()?;
            if !raw.is_absolute()
                || !dir.is_dir()
                || dir.starts_with(self.run)
                || [self.run, self.model, contract_path]
                    .iter()
                    .any(|p| p.starts_with(&dir))
                || matches!(host, Host::Program(program) if program.starts_with(&dir))
                || work
                    .iter()
                    .any(|w| w.workspace.starts_with(&dir) || dir.starts_with(&w.workspace))
            {
                return Err(invalid(
                    "Use distinct absolute workspaces outside the host control files.",
                ));
            }
            work.push(Work {
                item,
                workspace: dir,
                authority: response["host_context"].clone(),
            });
        }
        Ok(work)
    }

    fn block(&mut self, w: &Work, reason: &str) -> io::Result<()> {
        let mut event = w.event("block");
        event["reason"] = json!(reason);
        self.apply(event, None)?;
        Ok(())
    }

    fn review(&mut self, host: &Host<'_>, w: &Work) -> io::Result<()> {
        let inspection = self.host(host, "inspect", w.item, Some(&w.workspace))?;
        if let Some(reason) = inspection.get("block") {
            return self.block(
                w,
                reason
                    .as_str()
                    .ok_or_else(|| invalid("Invalid host block."))?,
            );
        }
        let mut submit = w.event("submit");
        for key in ["summary", "artifact_uri", "changed_resources"] {
            submit[key] = inspection[key].clone()
        }
        if !self.apply(submit, None)? {
            return self.block(w, "needs-review");
        }
        let review = self.host(host, "integrate", w.item, Some(&w.workspace))?;
        if review["review"]["verdict"] != "PASS" {
            return Ok(());
        }
        let mut integrate = w.event("integrate");
        integrate["base_code_revision"] = json!(self.status.state.code_revision);
        integrate["code_revision"] = review["host_context"]["code_revision"].clone();
        for key in ["review", "verified_resources"] {
            integrate[key] = review[key].clone()
        }
        self.apply(integrate, Some(&review["host_context"]))?;
        Ok(())
    }

    fn dispatch(&mut self, work: &[Work]) -> io::Result<()> {
        let start = self.ledger.attempts.len();
        for w in work {
            let brief = &w.item["brief"];
            self.ledger.attempts.push(Attempt {
                id: brief["attempt"].as_str().unwrap().into(),
                package: brief["package"].as_str().unwrap().into(),
                reserved: self.contract.limits.tokens_per_attempt,
                tokens: None,
                codex_usage: None,
                observed_codex_usage: None,
                checkpoint: None,
                outcome: "reserved".into(),
            });
            self.ledger.save(self.run)?;
            if !self.apply(w.event("dispatch"), Some(&w.authority))? {
                self.ledger.attempts.pop();
                for a in &mut self.ledger.attempts[start..] {
                    a.tokens = Some(0);
                    a.outcome = "not_launched".into();
                }
                self.ledger.save(self.run)?;
                for earlier in &work[..self.ledger.attempts.len() - start] {
                    self.block(earlier, "needs-review")?
                }
                return Err(invalid(
                    "The host did not authorize dispatch on the current base.",
                ));
            }
        }
        if workflow_run::load_journal(self.run)?.revision() != self.status.revision {
            return Err(invalid(
                "Workflow changed before launch. Reconcile reservations.",
            ));
        }
        let results = std::thread::scope(|scope| {
            let workers: Vec<_> = work
                .iter()
                .map(|w| scope.spawn(|| launch(&self.contract, w, self.ledger.deadline_ms)))
                .collect();
            workers
                .into_iter()
                .map(|h| {
                    h.join()
                        .ok()
                        .and_then(Result::ok)
                        .unwrap_or_else(Outcome::unknown)
                })
                .collect::<Vec<_>>()
        });
        for (a, result) in self.ledger.attempts[start..].iter_mut().zip(&results) {
            a.tokens = result.tokens;
            a.codex_usage = result.codex_usage;
            a.observed_codex_usage = result.observed_codex_usage;
            a.outcome = result.reason.into();
        }
        self.ledger.save(self.run)?;
        for (w, result) in work.iter().zip(&results) {
            match result.reason {
                "completed" if now_ms()? < self.ledger.deadline_ms => {}
                "unavailable" => self.block(w, "unavailable")?,
                "budget" => self.block(w, "needs-review")?,
                _ => self.block(w, "interrupted")?,
            }
        }
        Ok(())
    }
}

/// Run an explicitly approved local host and worker runtime. The caller must
/// isolate worker access to the host, journal, source tree and credentials.
pub fn run(model: &Path, run: &Path, path: &Path, host: &Path) -> io::Result<Json> {
    run_with_context(model, run, path, host, None)
}

/// Run with an external host and an optional context for readiness inspection.
pub fn run_with_context(
    model: &Path,
    run: &Path,
    path: &Path,
    host: &Path,
    context: Option<&input::Value>,
) -> io::Result<Json> {
    if !host.is_absolute() {
        return Err(invalid("Pass an absolute path to the trusted host."));
    }
    run_with(model, run, path, host, false, None, context)
}

/// Check a local host policy and runner before any worker starts.
pub fn preflight(model: &Path, run: &Path, contract: &Path, policy: &Path) -> io::Result<Json> {
    let (model, run, contract) = (
        model.canonicalize()?,
        run.canonicalize()?,
        contract.canonicalize()?,
    );
    let (host, job) = LocalHost::open(policy, &model, &run, &contract)?;
    host.preflight(&job)
}

/// Run Focus with operator-chosen local inputs and trusted host commands.
pub fn run_local(model: &Path, run: &Path, contract: &Path, policy: &Path) -> io::Result<Json> {
    run_with(model, run, contract, policy, true, None, None)
}

/// Run a local host with an explicitly approved lead that can add missing
/// dependencies between already approved packages.
pub fn run_local_with_lead(
    model: &Path,
    run: &Path,
    contract: &Path,
    policy: &Path,
    lead: &Path,
) -> io::Result<Json> {
    if !lead.is_absolute() {
        return Err(invalid("Pass an absolute path to the trusted Focus lead."));
    }
    let lead = lead.canonicalize()?;
    run_with(model, run, contract, policy, true, Some(&lead), None)
}

fn run_with(
    model: &Path,
    run: &Path,
    path: &Path,
    host: &Path,
    local: bool,
    lead: Option<&Path>,
    context: Option<&input::Value>,
) -> io::Result<Json> {
    let (model, run, path, host) = (
        model.canonicalize()?,
        run.canonicalize()?,
        path.canonicalize()?,
        host.canonicalize()?,
    );
    let lock = fs::File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(run.join(".focus.lock"))?;
    lock.try_lock()
        .map_err(|_| invalid("A focus controller already owns this run."))?;
    let open = || -> io::Result<_> {
        if local {
            let (local, job) = LocalHost::open(&host, &model, &run, &path)?;
            Ok((Host::Local(Box::new(local)), job))
        } else {
            Ok((
                Host::Program(host.as_path()),
                Job::open(&model, &run, &path, |_| context.cloned())?,
            ))
        }
    };
    let (host, mut job) = open()?;
    let digest = host.identity()?;
    let revision = job.ledger.contract_revision.clone();
    if job.ledger.host_sha256.get_or_insert(digest.clone()) != &digest {
        return Err(invalid("Cannot resume with a different host program."));
    }
    let lead = match (&host, lead) {
        (Host::Local(local), Some(lead)) => {
            local.check_lead(&job, lead)?;
            continuation::Continuation::bind(&mut job.ledger, lead)?;
            Some((local.as_ref(), lead))
        }
        (_, None) if job.ledger.continuation.is_none() => None,
        _ => {
            return Err(invalid(
                "Resume this run with its approved local Focus lead.",
            ));
        }
    };
    let mut report = job.report()?;
    let mut startup_checked = false;
    let mut saved = false;
    loop {
        let may_repair = matches!(
            report["status"].as_str(),
            Some("ready" | "waiting" | "needs_decision")
        );
        if !startup_checked
            && (report["status"] == "ready"
                || (matches!(&host, Host::Local(local) if local.may_continue_checkpoint(&job)?))
                || (lead.is_some() && may_repair && continuation::may_call_lead(&job)?))
        {
            match &host {
                Host::Local(host) => {
                    let preflight = host.preflight(&job)?;
                    host.record_preflight(&preflight)?;
                    if preflight["status"] != "ready" {
                        report["status"] = json!("preflight_blocked");
                        report["preflight"] = preflight;
                        return Ok(report);
                    }
                }
                Host::Program(_) if job.contract.uses_codex() => {
                    let probe = tempfile::tempdir()?;
                    super::discovery::check_codex(
                        probe.path(),
                        job.contract.limits.tokens_per_attempt,
                        job.contract.codex_transport,
                    )?;
                    #[cfg(target_os = "linux")]
                    if !job.contract.codex_transport.file_tools() {
                        super::discovery::check_codex_sandbox(probe.path())?;
                    }
                }
                Host::Program(_) => {}
            }
            startup_checked = true;
            report = job.report()?;
        }
        if !saved {
            job.ledger.save(&run)?;
            saved = true;
        }
        let resumed = if let Host::Local(local) = &host {
            local.continue_checkpoint(&mut job)?
        } else {
            false
        };
        let repair = if !resumed
            && let Some((local, lead)) = lead
            && matches!(
                report["status"].as_str(),
                Some("ready" | "waiting" | "needs_decision")
            ) {
            continuation::apply(&job)? || continuation::consider(&mut job, local, lead)?
        } else {
            false
        };
        match (resumed || repair, report["status"].as_str()) {
            (false, Some("needs_acceptance")) => {
                let reply = job.host(&host, "accept", &Json::Null, None)?;
                if !reply["host_context"].is_null()
                    && job.apply(json!({"type":"accept"}), Some(&reply["host_context"]))?
                {
                    report["status"] = json!("accepted");
                    report["acceptance_current"] = json!(true);
                    report["workflow_revision"] = json!(job.status.revision);
                }
                return Ok(report);
            }
            (false, Some("ready")) => {
                let work = job.prepare(&host, report["batch"].as_array().unwrap(), &path)?;
                job.dispatch(&work)?;
                for w in &work {
                    let package = w.item["brief"]["package"].as_str().unwrap();
                    if job.status.state.packages[package].status == super::PackagePhase::Dispatched
                        && now_ms()? < job.ledger.deadline_ms
                    {
                        job.review(&host, w)?;
                    }
                }
            }
            (true, _) => {}
            _ => return Ok(report),
        }
        let (current, next) = open()?;
        job = next;
        if current.identity()? != digest
            || job.ledger.contract_revision != revision
            || job.ledger.host_sha256.as_ref() != Some(&digest)
        {
            return Err(invalid("The contract or host changed during execution."));
        }
        report = job.report()?;
    }
}
