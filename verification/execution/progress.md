# Observing implementation progress

## Predictions before implementation

At the working tree based on `8fac31c`, [settlement and progress](claims.md)
describe when work can advance. The PDD plan for `action.settle` and
`action.advance` is ready with evidence UNKNOWN. The work overview lists
packages from one journal head. It cannot say which part of the ideal graph
that run covers. The viewer needs another export to see a change.

Treat monitoring as a read-only projection of the same captured decisions.
It cannot start workers, change a gate, refresh an issue or claim that a
dispatched process is still alive.

| Promise | Counterexample | Independent control |
| --- | --- | --- |
| Count unique implementation targets in the model separately from packages. | Shared context, an owning component or a second package inflates progress. A narrow plan looks complete. | Count three actions by hand in the 20-node quote fixture. Remove a package from a fresh plan, then check for an unplanned action. Require every package targeting a shared node to integrate. |
| Integration and current verification stay separate. | A submission, an old acceptance or a stale host is painted as verified. | Replay the saved journal through events 0, 2, 3, 4, 6, 9 and 10. Expect 0, 0, 0, 1, 2, 3 and 3 integrations. At the final head compare absent, matching and mismatched host evidence. Change a model byte and require historical status. |
| Report who was assigned, what is waiting and which work can proceed. | A pending prerequisite is shown as a stopped attempt or a policy stop blocks every independent package. | Inspect the initial discount and tax queue, dispatch both, submit one and block a worker in the controller fixture. Compare package states and recent event IDs with the literal journal. |
| Preserve unknown spend. | An unsettled reservation looks free or an unrelated ledger is credited. | Compare observed totals with the controller fixture. Interrupt before settlement. Require a hold and no new events. |
| Updates preserve the user's place and remain read only. | Watching writes a file, loses the selected node, keeps a green badge on an unreadable journal or overlays another revision. | Use the CLI and headless native frames. Append original receipts, interrupt reads and compare the selected node and reported counts. Reject mismatched reports. Reopen a legacy capture. |

These observations apply to one run at one model revision. They do not prove
code coverage for other runs, worker liveness, cumulative effort or time to
completion. The trusted host still owns evidence and approval.

## Continuing after a missing dependency

The approved workplan fixes the product scope, required checks and writable
resources. A revision of the execution graph may add a prerequisite between
existing packages. It must preserve the frozen workplan and the shared
allowance. This is a new prediction, not an execution receipt.

| Promise | Counterexample and independent control |
| --- | --- |
| A known failed review can cause one scoped repair. | Omit discount → quote from the price plan and give quote first priority. The independent Rust check should fail once. Require an audited prerequisite, a reviewed retry and the exact launch order quote, discount, quote. |
| Restarts preserve the repair and budget. | Stop after the approved repair was saved and before the retry event. On resume, check that there is one retry, the same allowance and no duplicate lead request. |
| The lead cannot grant additional authority. | Submit a change of product rules, an unknown package or a dependency cycle. Require no new retry or permission. Unknown worker or lead usage must remain held. |
| The old writer must be stopped before a retry. | Refuse the operator's termination check. Keep the failed submission and prevent redispatch of that package. |

Run `cargo test --locked -p gdd --test rust_focus_local_host` to replay the
controls. The fixture records three worker launches and one lead request,
with 145 of 150 simulated tokens settled. The Rust discount and quote
assertions execute independently of the scripted agents. The restart
control reconstructs the durable state after the approved repair was saved
and before its retry receipt was published. The fixture stops awaiting
final acceptance. It supplies neither live provider usage nor an acceptance
attestation.

## Earlier self-review of the local host and continuation

The base Focus model at commit `c1d7152` had seven actions. This review adds
local preflight, execution repair and observation, preserves existing
postconditions, and names the integration and budget effects in the model.
The [workspace](../workspace.json) binds their implementations and check
plans. The updated Focus model revision is
`sha256:0b7abd1f416c2d513c94df9fe97b7900c64edfa74c2dc415c0252f5b63e8b3c3`.

The new case `resuming_a_waiting_run_checks_startup_before_calling_the_lead`
failed on the prior controller. Focus reached `needs_acceptance` while the
startup command was set to fail. The same test passed after applying the
startup gate before an eligible lead call. It observes the prior ledger,
journal head and launch count, then restores startup and finishes the retry
within the original allowance.

`cargo test --locked -p gdd -p gdd-viewer` passed 373 tests. The final model
and workspace impact tests also passed when repeated after the contract
review. All five self-models passed validity, readiness, navigation and gap
checks. The authority seed reached ten execution actions, the repair seed
reached eight, and the renderer seed reached none. The graph comparison
reported zero removed identities and no structural weakening advisories.

The selected Focus review inputs were recorded with `gdd focus snapshot`
as `sha256:ce70dbe75f89fbb0d03420c2799f4e8a4b0b1fe7d0021f9d5921ddaab886a50c`
on the working tree based on `c1d7152`. To reconstruct this selection, use
Git's tracked and non-ignored untracked paths under `Cargo.toml`, `Cargo.lock`,
`build.rs`, `src`, `crates/viewer`, `tests`, `schemas`, `examples/focus`,
`examples/agent-native`, `verification/workspace.json` and the Focus model,
ledger and claims in this directory.

These are local execution results and reproducible plans. The strict Focus
evidence gate returned `UNKNOWN` across the ten plans. Historical evidence
retains its original revision.

The [December 19 repository review](../../evidence/gdd-self/review-2026-12-19.md)
records the subsequent Focus revision, restart and accounting regressions,
and package and proof checks. The revision above still identifies the
earlier run.

## Risk-based planning · January 2027

Baseline `7c06c94` already supported action overrides, multiple scopes,
shared check IDs, independent methods and current-evidence gates. The lead
still received every related action body in PDD text. A worker brief already
deduplicated check IDs. We kept that mechanism and changed the instructions
and the lead's reading view. No new profile, record format or runner.

### Restore comparison

A read-only trial on a private 0.3 graph paired restoration with retention.
The graph had 21 required plans in both closures. One retention plan covered
two postconditions. These numbers measure planning output, including the
trailing newline, with tiktoken `o200k_base` (`encode_ordinary`).

| Same graph and revision | CLI calls | UTF-8 bytes | Context tokens |
| --- | ---: | ---: | ---: |
| Retention, full text | 1 | 34,197 | 9,926 |
| Retention, focused | 1 | 4,729 | 1,729 |
| Restoration and retention, separate full reads | 2 | 68,394 | 19,852 |
| Both scopes together, full text | 1 | 34,196 | 9,926 |
| Both scopes together, focused | 1 | 5,870 | 2,023 |

Combining reads was already possible. The new view saved 7,903 tokens on
the combined read. It retained two target actions and 19 related gate rows.
The union of rule, method, plan ID, check revision and outcome was unchanged.
Single-target JSON and full text matched the baseline byte for byte.
Strict acceptance remained UNKNOWN (exit 2). No model ran for this trial,
so billed usage and end-to-end agent savings are unmeasured.

A separate synthetic checker evaluated two assertions on each of three
isolated outputs. Keep the retained record and exclude the erased one.
The intended result passed, loss failed the first assertion and revival
failed the second. Invoking the same checker per claim took six processes.
Grouping by the shared plan took three with identical outcomes. This was
a controlled scheduling comparison, not a measurement of production jobs.
Never merge independent methods or distinct trust contexts. No private
application code or customer data was changed or tested. Across the four
touched GDD production Rust files, line count rose from 1,469 to 1,523.
The saving was in repeated work, with 54 extra lines in the tools.

### Reproduce on the public fixtures

From the repository root with the updated CLI, run each action separately
in text mode, then both in text and focus modes. Compare the union of
obligations in JSON and compare exit codes with `--require-evidence`.
The public fixtures exercise the invariants with different token counts.

```sh
m=examples/agent-native/model.gdd.json
for a in discount tax; do
  gdd pdd "$m" --scope "action.$a" --format text
done
for f in text focus json; do
  gdd pdd "$m" --scope action.discount --scope action.tax --format "$f"
done
cargo test --locked --test rust_verification_profiles
cargo test --locked --test rust_focus_local_host
```

The profile tests challenge missing trust, stale inputs, failures, shared
plans and scope. The local host tests keep proposals outside the queue and
block failed required checks. These are regression results. The execution
model still requires independently attested evidence for formal acceptance.
