//! A single writer drives the journal. Only Docker invocations run concurrently.
use super::{Attempt, Job, Json, Path, docker, fs, invalid, io, json, now_ms, parse, workflow_run};
use crate::host::process::{Execution, collect};
use crate::input;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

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
        program: &Path,
        stage: &str,
        item: &Json,
        workspace: Option<&Path>,
    ) -> io::Result<Json> {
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
        cmd.arg(stage).stdin(docker::stdin_json(&request)?);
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
        let key = format!("{}.{}", event["attempt"].as_str().unwrap_or("focus"), kind);
        event["expected_revision"] = json!(self.status.revision);
        event["idempotency_key"] = json!(key);
        let event = input::parse_json(&event.to_string()).map_err(invalid)?;
        let host = authority
            .filter(|v| !v.is_null())
            .map(|v| input::parse_json(&v.to_string()))
            .transpose()
            .map_err(invalid)?;
        let result = workflow_run::advance_run(self.model, self.run, &event, host.as_ref())?;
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
        host: &Path,
        batch: &'a [Json],
        path: &Path,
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
                || [self.run, self.model, host, path]
                    .iter()
                    .any(|p| p.starts_with(&dir))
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

    fn review(&mut self, host: &Path, w: &Work) -> io::Result<()> {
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
        self.apply(submit, None)?;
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
                .map(|w| {
                    scope.spawn(|| {
                        docker::launch(
                            &self.contract,
                            &w.workspace,
                            w.item,
                            self.ledger.deadline_ms,
                        )
                    })
                })
                .collect();
            workers
                .into_iter()
                .map(|h| {
                    h.join()
                        .ok()
                        .and_then(Result::ok)
                        .unwrap_or_else(docker::Outcome::unknown)
                })
                .collect::<Vec<_>>()
        });
        for (a, result) in self.ledger.attempts[start..].iter_mut().zip(&results) {
            a.tokens = result.tokens;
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

/// Run an explicitly approved local host and Docker Agent. The caller must
/// isolate worker access to the host, journal, source tree and credentials.
pub fn run(model: &Path, run: &Path, path: &Path, host: &Path) -> io::Result<Json> {
    if !host.is_absolute() {
        return Err(invalid("Pass an absolute path to the trusted host."));
    }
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
    let digest = crate::sha256(&fs::read(&host)?);
    let mut job = Job::open(&model, &run, &path)?;
    let revision = job.ledger.contract_revision.clone();
    if job.ledger.host_sha256.get_or_insert(digest.clone()) != &digest {
        return Err(invalid("Cannot resume with a different host program."));
    }
    job.ledger.save(&run)?;
    loop {
        let mut report = job.report()?;
        match report["status"].as_str() {
            Some("needs_acceptance") => {
                let reply = job.host(&host, "accept", &Json::Null, None)?;
                if job.apply(json!({"type":"accept"}), Some(&reply["host_context"]))? {
                    report["status"] = json!("accepted");
                    report["workflow_revision"] = json!(job.status.revision);
                }
                return Ok(report);
            }
            Some("ready") => {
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
            _ => return Ok(report),
        }
        job = Job::open(&model, &run, &path)?;
        if job.ledger.contract_revision != revision
            || job.ledger.host_sha256.as_ref() != Some(&digest)
        {
            return Err(invalid("The contract or host changed during execution."));
        }
    }
}
