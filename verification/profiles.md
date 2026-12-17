# Verification profiles and interrupted work

## Plan before implementation

Baseline at `654bd4e`. Running `gdd pdd verification/gdd.json --scope
action.gate --require-evidence` without host evidence gave model and readiness
PASS, no mapping gaps and evidence UNKNOWN (exit 2). The decision contracts
already cover failure precedence, stale evidence and authorization. They
do not specify the depth of a test plan or a suspended package.

On workspace revision
`sha256:7629543d2fe0a2adf5d4c357d90b2e60111fc925f872fd67e37e57ad3d4889ac`,
impact on `decisions::action.gate` names the CLI and Rust reporting API.
Recheck the kernel callers, PDD renderer and CLI. The graph does not cover
the workflow journal, work overview or Guard packets. Check those separately.

| Promise | Counterexample | Independent observation |
|---|---|---|
| An explicit project level applies to each target postcondition. A named action can override the default. | One well-tested claim hides a second uncovered claim or a misspelled override silently selects a weaker level. | Hand-label a table of plans. Change one claim, override, method or negative control at a time. Compare CLI output and the records assessor. |
| More demanding levels add obligations. Existing blocking methods stay required. | Repeating one method, claiming review without an independent reviewer, or losing a control turns UNKNOWN into PASS. | Use synthetic host receipts for the same selected plans. Remove host confirmations individually. Keep a current failure beside a gap and require FAIL. |
| A profile is bound to the reviewed model and workplan. | A changed profile reuses a positive receipt or a worker lowers a packet level. | Change the manifest after planning, then alter a packet alone. Recheck the original plan and the current acceptance gate. Replay the unchanged legacy example separately. |
| The host can record a stopped attempt without a response from its worker. | A late submit is accepted, a replay starts another agent, or a stale event affects a replacement. | Use separate CLI processes, inspect the saved receipt and reload the run. Try the wrong attempt, duplicate key, stale head and late submit. |
| Only the blocked package and its serialized successors wait. | Stopping discount cancels tax, releases quote, or allows acceptance. | The quote fixture declares discount and tax before quote. Block discount, integrate tax, retry discount explicitly under a fresh token, then integrate quote. Compare available sets with the declared ordering and check acceptance with current host evidence. |

These are regression and integration checks. They assume an honest host,
protected journal and independently confirmed test results. No claim is made
about arbitrary provider callbacks, the quality of a review or formal proof
of the new orchestration logic.

## Reproduce the checks

Run these commands from the source checkout. The strict PDD command has
expected exit 2 without a trusted execution.

```sh
cargo test --locked -p gdd --test rust_verification_profiles --test rust_workflow_block
cargo test --locked -p gdd --test rust_guard branch_packet_carries
cargo test --locked -p gdd --test rust_decisions --test rust_pdd --test rust_workspace_self
cargo run --locked -p gdd --bin gdd -- pdd verification/cli/gdd.json --scope action.pdd --require-evidence
```

The [CLI model](cli/gdd.json) now selects `defensive` for `action.pdd`
over a `standard` default. The plan includes the `strict-and-planning`
control. The [profile regressions](../tests/rust_verification_profiles.rs)
exercise all four levels with synthetic observations and reject acceptance
when the ordinary method passes but the action still lacks the required
depth. The [journal test](../tests/rust_workflow_block.rs) uses separate
processes and the recorded quote fixture to exercise a host interruption.
The [Guard test](../tests/rust_guard.rs) commits a downgrade in an isolated
repository and requires the pinned model check to reject it.

The workspace comparison with the baseline returned RECHECK for
`cli::action.pdd` and `reports::action.render`. Both affected products
matched the prediction. The CLI model and selected plan changed as well
as the renderer. The decision kernel stayed unchanged. The workspace
still has no claim about the scheduler or the quality of any reviewer.
The tests above cover selected cases. Historical workspace predictions
and proof receipts retain their original revisions.
