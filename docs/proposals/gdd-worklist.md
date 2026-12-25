# GDD worklist · Start small and keep the guarantees

Baseline · GDD 2.4.0 (`96d7f8c`). [Results and replay](#results-and-replay)
cover the local changes to this checkout. The existing model, packet and
journal formats remain in use.

## One graph, three ways in

A team wants a personal limit of two active reservations across all concerts.
The original concert policy checked capacity without a personal limit.
Let people start at the question they need to answer.

| Question | First useful result | What to introduce |
| --- | --- | --- |
| **Model** · What changes? | Identify the rule, the affected callers and the case that distinguishes the two limits. | Ideal graph, scoped context, impact and open questions. |
| **Verify** · How will I know it works? | A third booking at another concert exposes the old behavior. Show which revision passed each check. | PDD contracts, counterexamples, checks and trusted evidence. |
| **Coordinate** · What can run next? | See which package is ready, which is waiting and what still needs acceptance. | Workplan, journal, Focus, independent host checks and recovery. |

These are entry points for the README, CLI help, skill and viewer. Keep one
installation and one project format. Capture the expected behavior from the
first step. Before implementation, apply all required checks from the
[project and action profiles](../verification-profiles.md), regardless of
where the user started. A team can use PDD without running workers.

Offer the wiki, Graphify, Guard, Workspaces, [regulatory profiles](../coverage.md)
and monitoring wherever the task calls for them. An integration required by
project policy stays visible and binding on every path.

## A · Make the next step obvious

- [x] **A1 · Try the three paths on the [concert example](../../examples/concert-app/README.md).**
  Compare [phase A](../../examples/concert-app/history/phase-a/gdd.json) with
  [phase B](../../examples/concert-app/gdd.json). Use `rule.active_limit`
  and `action.reserve` as the reviewer’s reference. Record where a new user
  or agent loses the thread. Adjust the existing
  [README](../../README.md), [agent guide](../../GDD.md) and [skill](../../skills/gdd/SKILL.md)
  at those points. Done when a fresh session can find the affected rule,
  explain the cross-concert counterexample and identify missing evidence
  without configuring a runner or reading the full reference.
- [x] **A2 · Carry the same context into CLI help and the viewer.**
  Reuse the selected action, revision and any existing run. Done when the
  same action can be inspected, checked and followed without rebuilding the
  graph. A missing required check stays `UNKNOWN` and inspection starts
  zero workers. Test a project with an action-level override.
- [x] **A3 · Clarify language support.** Distinguish language-independent
  contracts, host-run checks and the built-in [Python import observer](../python-imports.md).
  Make the observer's supported profile and target selection discoverable
  in help and capabilities. An agent working in Rust must find the native
  test route and recognize that Python import coverage does not apply.
- [x] **A4 · Document a logging integration from a real consumer.**
  Start with [work reports](../work-overview.md) from
  `gdd work MODEL --run RUN --watch`.
  Identify which fields the consumer actually needs. Replay a stopped and
  resumed package and compare its final state with the journal. Keep the
  integration read-only. A log message claiming success cannot satisfy PDD.

## B · Give each responsibility a clear home

- [x] **B1 · Start with CLI dispatch.** The original 301-line `run()` in
  [main.rs](../../src/main.rs) handled unrelated commands. Move `check-code`
  arguments and execution together, following [the PDD command](../../src/cli/pdd.rs).
  Compare help, JSON, diagnostics, output-file handling and exit codes using
  [existing CLI cases](../../tests/code_check.rs). Repeat for `validate` and
  `status` as separate changes once the first extraction works.
- [x] **B2 · Separate bundle loading from indexing.** In
  [bundle.rs](../../src/bundle.rs), isolate fragment indexing and source
  locations first. Keep file resolution and revision capture traceable.
  [Bundle tests](../../tests/rust_bundle.rs) must preserve snapshot hashes,
  duplicate-ID diagnostics, source locations and path restrictions.
- [x] **B3 · Separate viewer input from presentation.** In
  [viewer model.rs](../../crates/viewer/src/model.rs), distinguish loading
  and projection from filters and folding. Of the original 1,831 lines, 831 belonged to
  the test module. Keep checks for identical visible IDs on live and saved
  graphs, parallel edges, self-loops and relocated views.
- [x] **B4 · Type the workflow package boundary.** Start with
  [parallel_envelope](../../src/model/workflow.rs) and its string-key lookups.
  Reuse an existing Rust type where possible. Check malformed inputs, file
  ownership and conflicting packages. Preserve extension data, exact numbers
  and [historical packet hashes](../../tests/rust_workflow.rs).

## How to close a change

Before editing, identify the affected [self-model](../../verification/README.md),
the behavior to preserve and a counterexample. Record any missing model
coverage. Run the relevant [local checks](../../CONTRIBUTING.md#check-a-change)
and compare the integrated result with the original fixture. Regenerate
portable references when their sources change.

Use file size to find review candidates. Split a file when unrelated changes
keep meeting there. Keep cohesive code and its tests together when that makes
the behavior easier to trace. Consolidate duplicate guidance at its source
and preserve historical evidence. Use the existing checks to assess each
change before considering a larger benchmark.

## Results and replay

Local run on 24–25 December 2026 against the changes above. Before changing
the Rust code, impact from `cli::action.pdd` ended at the CLI. The original
five graphs could not express a new user's journey. The sixth graph adds
[eight claims and counterexamples](../../verification/adoption/claims.md)
and [eight defensive plans](../../verification/adoption/records.json).
Each scoped query now selects one action and one plan. The
[workspace check](../../tests/rust_workspace_review.rs) follows the PDD
renderer through the library, CLI and adoption graph to three checks.

| Acceptance criterion | Observed result |
| --- | --- |
| 1 · A short brief becomes a valid graph | A fresh session modeled a guest booking limit with ten scenarios. The model, readiness, wiki and saved view passed. Two implementation checks stayed UNKNOWN. |
| 2 · Keep one graph | [CLI checks](../../tests/rust_adoption.rs) kept the same revision, action and defensive override. [Viewer checks](../../crates/viewer/src/viewer/frame_tests/action.rs) switched tabs on the selection. The concert draft retained `action.reserve` with zero events. Without the historical host context, its screen review was UNKNOWN. |
| 3 · Separate responsibilities | [Command handlers](../../src/cli) reduced `main.rs` from 1,150 to 543 lines. [Capture, reader and index](../../src/bundle) reduced `bundle.rs` from 1,827 to 458. [Viewer modules](../../crates/viewer/src/model) reduced `model.rs` from 1,831 to 166. [Workflow tests](../../tests/rust_workflow.rs) exercised typed assignments, missing fields, overlapping ownership, exact numbers and archived hashes. |
| 4 · Read only the relevant guidance | The portable entry page went from 1,604 to 533 words by `wc -w`. It links to [Focus instructions](../../skills/gdd/references/coordinate.md) and task guides. A fresh reviewer identified the Rust host test path and the Python observer's scope. |
| 5 · Preserve integrations and requirements | The quote example's scoped impact, context, PDD and work reports and its readiness JSON matched 2.4.0 byte for byte. The [collector](../work-overview.md#send-progress-to-a-log-collector) matched journal event 10, reporting three integrated packages and no current acceptance. [Reconnection checks](../../tests/rust_workflow_block.rs) covered a block, retry and integration. |
| 6 · Read 500 pinned repositories | The [synthetic test](../../tests/rust_workspace_scale.rs) removed the source trees after indexing. One hop opened two catalogs and two nodes. A 2,000-node limit exposed the remaining frontier. All 2,500 nodes yielded 499 links, five products, 500 rules, 1,000 scenarios and 500 checks. |
| 7 · Preserve failures and successes | All 33 local release steps passed. The workspace ran 502 tests successfully with 10 opt-in tests skipped in that pass. The standalone skill passed 10 tests, nine conformance suites covered 220 cases and the installed CLI passed 40 controls. The concert replay observed the expected eight failures in A and ten passes in B. |
| 8 · Independent discovery | Fresh sessions completed the three tasks below using the candidate CLI, portable guide and local examples. The operator supplied the task and working directory. No command sequence or expected answers were supplied. |

### Repeat the discovery checks

Give each session only one task, with no inherited conversation. Keep the
expected results here for the evaluator. These are individual observations.
They establish neither a general success rate nor token savings.

- **Model.** Ask for a graph where two active reservations per guest span
  concerts, cancellation frees a place and other guests are independent.
  The first session raised identity, retry and cancellation authority.
  Its valid model failed readiness. After answers it reached 19 scenarios
  and readiness UNKNOWN pending trusted confirmation. A malformed local
  question anchor slipped through the first wiki check. The new
  [regression](../../tests/rust_knowledge.rs) requires an error.
  For a fully specified brief ask a separate session for a pure integer
  predicate where active is nonnegative, requested is positive and the sum
  is at most two. The only accepted pairs are (0, 1), (0, 2) and (1, 1).
- **Verify.** Ask how changing discount rounding would affect the
  [quote example](../../examples/agent-native/README.md) and whether its
  journal establishes current Rust acceptance. The reviewer found that
  rounding the half unit up on 101 at 50% discount and 50% tax changes
  the total from 76 to 75. Historical acceptance alone left strict
  verification UNKNOWN.
- **Coordinate.** Ask what can safely start together on a fresh draft of
  that quote plan, with Docker Agents and existing Codex access. Request
  inspection only. The session discovered the Codex harness, selected
  discount and tax in separate workspaces and left quote waiting. The
  preview started zero workers and wrote zero events.

### Repeat the automated checks

Follow the [local release procedure](../../CONTRIBUTING.md#check-a-change)
and run the scale and Python host tests separately. In the budgeted development checkout
prefix each build or test with `gdd-work`.

```sh
cargo run --locked -p gdd-conformance -- local-check --release
cargo test --locked --release -p gdd --test rust_pdd --test rust_workspace_scale -- --ignored --nocapture
gdd validate verification/adoption/gdd.json --profile readiness
gdd wiki verification/adoption/gdd.json --check
gdd gaps verification/adoption/gdd.json --check
gdd pdd verification/adoption/gdd.json --scope action.verify --require-evidence
```

The separate host test caught a defective implementation, accepted the
correct one and detected subsequent drift. The 500-repository test took
15.05 seconds in the optimized run on local ARM64 Linux. The debug and
optimized runs produced the same index revision
`sha256:5f69d81e26a979bf83bb6e44ee844166e1ed6e682dd5e55aba5a72f7c0fbe65d`.

Use the candidate CLI for the last four commands. All six self-models
passed model, readiness, wiki and gap checks. The final strict command
intentionally returns 2. This worklist records local tests. The adoption
plans have no independent trusted host attestations. No formal proof about
user behavior, production load or a live Docker run is claimed.
