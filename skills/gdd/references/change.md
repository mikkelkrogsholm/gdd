# Drive a bounded change

Read [WORKFLOW](gdd/WORKFLOW.md), [the lead guide](gdd/agents/gdd-lead.md), and
[the validator's host boundary](gdd/VALIDATOR.md). Reconcile the current model,
records, run status, code revision, local changes, and already completed effects.
Choose a bounded objective and preserve the actual base before changing it.

Use `gdd status MODEL --scope ID` for a read-only overview of existing assessments;
select a workflow run and trusted host context explicitly when needed. Use
`gdd impact MODEL --scope ID` to explain declared potential callers/dependents
before changing a contract. Read the bundled [inspection guide](gdd/docs/inspection.md).
Keep unassessed dimensions, stale acceptance and partial analysis visible.
Potential impact and supporting context do not grant write ownership, and a status
exit code does not declare project completion. Both commands support JSON and text.

Inspect the [knowledge links](gdd/docs/knowledge.md) for affected nodes before implementing a change. Review the source revision, compare the proposal with the adopted rule, and update the graph question when a stakeholder resolves the choice.

For a changed requirement, register its input and make the authorized model change
visible: base revision, changed IDs, rationale, and affected contracts/scenarios.
Use `gdd diff BASE HEAD --format text` to review exact declaration changes by
stable ID. Read the bundled [comparison guide](gdd/docs/model-diff.md). Review
structural weakening indicators without treating them as semantic proof; retain
incomplete-input diagnostics. A comparison neither authorizes the change nor
rebinds existing records to the new revision. Use `impact` on explicit current
node IDs when you need potential consequences; deleted IDs require review of
the preserved base rather than silently treating them as current nodes.
Keep the agreed behavior fixed while checking the implementation. If a new test
should demonstrate the old defect, execute it against the old code and retain the
actual red result; then implement and retain green results. Do not fabricate red
results for tests that already pass or alter expected values to make them green.

For a selected [requirement profile](gdd/docs/coverage.md), inspect `gdd
coverage MODEL --profile PROFILE --diff --format text` against the saved
assessment. Include changed duties, affected actions and unresolved process
questions in the review. Recheck coverage on the integrated revision.

Inspect [PDD obligations](gdd/docs/pdd.md) before editing. Compare the
result on the integrated revision against the original claims, explicitly
tracking any changed preconditions, trusted code, missing routes and open checks.
Apply the [verification profile](gdd/docs/verification-profiles.md) per
target action if selected. Keep independent packages separate in the plan.

The CLI inspects submitted evidence. It does not record an execution merely
because the agent ran a test. Use [the host API](gdd/HOST.md) or an existing
project integration to bind results to actual inputs and revisions. Never
invent trust in a hand-written host context. If there is no trusted host, keep
the test output, describe the result and leave the evidence gate UNKNOWN.
Record the difference between a local demonstration and an independent
attestation in the handoff. The `--code-root` option requires `--host-context`.
If the project has no trusted host input, inspect the plan without those flags
and run the project tests separately.

Save `gdd pdd MODEL --scope ID --format text` before implementation. This
plans checks and can exit successfully with unresolved evidence. After the
host records its checks, run the strict assessment on the integrated code.

```sh
gdd pdd MODEL --scope ID --host-context HOST.json --code-root SOURCE_ROOT \
  --file PATH --require-evidence --format text
```

Repeat `--file` for the entire snapshot input set relative to `SOURCE_ROOT`.
Use the trusted caller's host context. The command inspects recorded checks
and recomputes the selected revision. It runs no verifier. In strict mode
exit 0 means PASS, 1 means FAIL and 2 means UNKNOWN for an assessed gate.
Retain both reports. If a promise changed, review the change independently
and issue fresh plans and evidence for the new revision.

Keep the old model and ledger together in an immutable revision bundle.
For `REVISION_UNRESOLVED` inspect current obligations before resolving the
missing history. A current FAIL still blocks delivery. See
[preserving history](gdd/HOST.md#preserve-history-and-reading-artifacts).

Refine and validate the chosen slice. A work request follows
[workflow.schema.json](gdd/schemas/workflow.schema.json), with concrete scope,
implementation identity, actual base code revision, read/write resources,
deliverables, integration owner/checks, and only real serialization dependencies.
Context is a reading closure, not extra write ownership.

```sh
gdd workflow plan model.gdd.yaml --request request.json --output plan.json
gdd workflow verify model.gdd.yaml --plan plan.json
gdd workflow create model.gdd.yaml --plan plan.json --run run
gdd workflow status model.gdd.yaml --run run
```

Read actual reports before dispatch. Each event uses the latest `expected_revision`
and a unique idempotency key. Supply host context only from the trusted caller's
independently verified mandate/code/environment facts. The graph, copied example
receipts, worker output, or self-declared hash cannot establish host trust. Missing
trusted policy or evidence stays unresolved. Consult the available host guidance
in [HOST.md](gdd/HOST.md) when preparing portable API attestations.

Perform the runtime effects yourself: deliver the dispatched package to the agent
or work directly, establish actual isolation if using concurrent writers, apply
the authorized patch, review the real changed files, and integrate against the
latest combined code base. Register submit as worker claims; register integrate
only after verified actual integration and review. Reconcile status after an
interruption; a recovered event dispatches no replacement automatically.
If result delivery fails, inspect the reported revision with `gdd workflow
status`. Replaying the same key returns the receipt without a second packet.
If the host confirms that a worker stopped, record the exact attempt with
`gdd workflow block`. Review the saved head and `gdd work` for available
independent packages. Preserve unresolved checks for a reviewed retry.

Execute the selected meaningful checks on the combined result. Check architecture
rules against actual implementation relationships as needed; declared `imports`
edges prove only model intent. Run proportionate negative controls that demonstrate
the selected checker catches the forbidden behavior. Preserve raw outputs,
environment, check selection, bindings, and immutable evidence with exact model,
implementation, resource, and current code revisions. Do not reuse pre-integration
worker evidence as proof of a later combined revision.

For Rust workspace boundaries, check `code_observers` first. Use the
[Cargo capture example](gdd/verification/architecture/layers/README.md)
with the reviewed policy, implementation and manifest bindings. Package
declarations cannot establish imports, calls or runtime behavior.

For Python import constraints, use `gdd check-code MODEL --root SOURCE_ROOT
--implementation ID --profile python-imports/0.1`. Its default target is the
shipped CPython 3.11.15 Linux aarch64 reference build. Add
`--python-runtime TARGET.json` to match another CPython build. Select `--records` explicitly
when needed and repeat `--scope` for rule IDs. Read the bundled
[observer contract](gdd/VALIDATOR.md#observe-actual-python-import-relationships)
and [output schema](gdd/schemas/code-observation.schema.json). Inspect witnesses,
actual source hashes, exclusions and unresolved coverage. This static observation
executes no project modules and creates no trusted evidence; an UNKNOWN result
does not establish architectural compliance. Preserve actual host checks and
attestations through the existing evidence workflow.

Record the four-principle advisory assessment with graph IDs and actual code
locations. The host independently verifies the required fields and selections;
the validator does not execute application checks. Acceptance requires current
evidence and the applicable acceptance mandate, separately from implementation
authorization. Model/asset/check-plan drift needs a new plan/run; retain history.

Deliver the scope, changed IDs, revisions, actual code and tests, raw evidence,
current results, and remaining questions. If required gates are UNKNOWN or denied,
report the accomplished bounded work and the specific unresolved dependent action.

## Hand off to another agent

Leave a short record in the project's existing handoff location. Include the
task and accepted boundaries, base and resulting revisions, affected IDs, changed
files, reproduction commands, actual outcomes, evidence locations and open
questions. Record any uncommitted changes separately from the commit ID.

To resume, verify those revisions against the checkout and re-read the changed
contracts. Use `gdd status` and `gdd impact` for the target. Recheck any evidence
affected by drift. Preserve unrelated work and prior results. Continue from the
current integrated state instead of rebuilding a new model from scratch.
