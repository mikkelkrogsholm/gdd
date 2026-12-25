# Six review repairs · 25 December 2026

This follow-up covers the local working tree based on `96d7f8c` on Linux
ARM64. The [original review](README.md) records the earlier behavior.
The [self-model](../../verification/adoption/claims.md) defines the claims,
counterexamples and checks. The [workspace](../../verification/workspace.json)
links the six scenarios to code and regression tests.

## What changed

Each row has a regression that failed on the earlier implementation. The
positive cases protect the paths that should still work.

| Boundary | Counterexample and observed result after repair | Permanent checks |
| --- | --- | --- |
| Delivery approval | An untrusted decision, old code, a different implementation or the wrong policy cannot unblock acceptance. The matching approval commits. Changing the binding on replay removes current acceptance. | [Commit and replay](../../tests/rust_workflow_run.rs) |
| Mixed history | An unavailable old plan previously hid all four current obligations. The model stays UNKNOWN and the current failure remains FAIL, exit 1. A passing result with unavailable history cannot grant strict PASS. | [Historical plans](../../tests/rust_adoption.rs) |
| Journal and output | A missing output parent leaves the run unpublished or the existing head unchanged. Correcting it yields one dispatch. A disconnected writer after commit reports the revision and recovery action. Replay never issues a second packet. | [Publication](../../tests/rust_workflow_publication.rs) and [block](../../tests/rust_workflow_block.rs) |
| Focus host | A trusted decision releases discount before quote. Withdrawal prevents resume. Restoring it permits the reviewed retry and dependent package. Preview authority alone cannot authorize execution. | [Local host](../../tests/rust_focus_local_host.rs) and [external host](../../tests/rust_focus.rs) |
| Viewer | Changing a check and removing evidence leaves the graph revision fixed. Verify shows the new control, method UNKNOWN and action UNKNOWN. Coordinate retains the captured package PASS. A current passing method alone cannot establish the action gate. | [Viewer frames](../../crates/viewer/src/viewer/frame_tests/action.rs) |
| Parallel work | Workflow and direct validation agree on literal resources, wildcard reads, invalid write scopes and blank integration owners. Existing serialized assignments retain their meaning. | [Ownership and serialization](../../tests/rust_workflow.rs) |

## Repeat the checks

Run from the checkout root. Use the repository's `gdd-work` wrapper for each
command in the disk-limited worktree. The two shell probes use Bash and
`jq` on disposable inputs. They print observations including intentional
nonzero exits. The Rust suite asserts the outcomes.

```sh
env GDD_CONCERT_REQUIREMENT_PHASE=B cargo test --locked --workspace --all-features
cargo build --locked -p gdd --bin gdd
bash evidence/critical-review/acceptance.sh target/debug/gdd old
bash evidence/critical-review/acceptance.sh target/debug/gdd new
bash evidence/critical-review/acceptance.sh target/debug/gdd new app.other
bash evidence/critical-review/observations.sh target/debug/gdd
```

For the independent viewer check, save the quote report with `gdd work`
using the [original model](../../examples/agent-native/model.gdd.json),
`native-run` and `host.acceptance.json`. Copy the model, requirements and
records to a new directory. Delete `evidence.demo.final` and change
`check.demo.all.negative_controls` in the copy. Open the copy with
`gdd-viewer MODEL --work REPORT`. Compare Verify and Coordinate for
`action.discount`. Both this native walkthrough under Xvfb and the frame
tests gave the results above.

## Scope of verification

All six self-models passed readiness, wiki and gap checks. Their 30 actions
reached 27 obligations with zero mapping gaps. All 80 workspace references
had a matching file and identifier. Querying the six changed adoption
actions returned those six checks with no declared gaps. Checked-in plans
alone yield UNKNOWN.

A temporary local host took a snapshot of 549 inputs, ran named tests
for each of the eight adoption plans and checked that every selected test
actually ran. It compared before and after fingerprints and used
`verification_records` on a disposable ledger. The CLI recomputed the
snapshot with `pdd --code-root`, repeated `--file` arguments and
`--require-evidence`. The inputs covered the Cargo manifests, lockfile,
source, tests, schemas, verification models, examples, crates, templates
and tutorial fixtures.

| Independent observation | PASS | UNKNOWN | Strict exit |
| --- | ---: | ---: | ---: |
| All current receipts including the 500-repository run | 8 | 0 | 0 |
| Host withdraws trust in `evidence.commands` | 7 | 1 | 2 |
| Append a newline to `src/model/pdd.rs` in a separate copy | 0 | 8 | 2 |

Adoption model `sha256:f248a6f7891a5a5f96f76e9fb1dd6d354cacb8b25d081af6fe90a38582985444`.
Code snapshot `sha256:c5bd3747c50d9f23f0b17536ffba964b048b31ba33130d7f3207ba841a1dc387`.
These results describe a local execution. Fresh trust and checks are
required to obtain a new approval. The installed CLI reproduced all
three strict reports byte for byte.

The separate [decision kernel](../../verification/README.md)
passed Verus with nine verified items and zero errors. All four kernel
mutations failed verification. The strict kernel and routing checks passed
on code snapshot
`sha256:551fe9202d419606f96b2e04c473bd756cf57b5763b7d2d998d74c9ef291f747`.

The proof concerns the decision kernel. The six integration results are
executable checks. The Focus test used a controlled worker and real local
compiler checks. No external model call, live approval or release occurred.

## Local release checks

All 33 steps of the [local release procedure](../../CONTRIBUTING.md)
passed, including the concert requirement change from expected failure
to success. The workspace passed 508 tests and the skill passed 10.
The nine conformance suites
matched 220 of 220 cases. The temporary installation passed 40 controls
and the quote demo moved from Cargo exit 101 to exit 0 with current
acceptance. The installed native viewer reproduced the saved-report
case. The extracted GDD source package passed 344 tests, including all
five regressions outside the viewer crate.

The workspace count excludes ten opt-in tests. The Python, Verus,
500-repository and packaged tutorial checks ran separately. The live EU
source, Worktrunk and four Chromium examples were outside this run. Cargo
warned that the existing lockfile pins yanked versions of `serde`,
`serde_core` and `serde_derive` at 1.0.229. The lockfile is unchanged.
