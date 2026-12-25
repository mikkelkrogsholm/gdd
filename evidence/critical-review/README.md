# Critical review of GDD · 25 December 2026

This is the original assessment of the pre-repair candidate. See the
[repair checks and their scope](repairs.md) for the subsequent results.

**Hold the release.** A synthetic run reached current acceptance using an
approval for a different code revision to resolve a blocking question.
Treat automatic acceptance as unreliable for this case until the check
compares the decision with the integrated implementation and code revision.

**Keep the method optional for small tasks.** Nine paired trials found no
correctness advantage from adding graph inspection to a precise brief and
tests. The graph arm took longer and consumed more tokens in every pair.
The strongest remaining case for GDD is coordinating work across people,
revisions and projects where the cost of a missed dependency is high.
These trials did not measure that benefit.

[Measurements](measurements.csv) · [Frozen protocol](protocol.md) · [Fixture digests](protocol.sha256) ·
[Acceptance reproduction](acceptance.sh) · [Other counterexamples](observations.sh) ·
[Previous worklist](../../docs/proposals/gdd-worklist.md)

## 1. Code quality

The review covered the local candidate based on `96d7f8c`, including
uncommitted code. Four independent reviewers examined Rust design, functional
counterexamples, product fit and challenges to the method. The lead reran the
main examples. Production sources were unchanged. The inventory covers 228
Rust files and 61,122 lines in the source directories of the workspace members
and standalone skill. Detailed reading sampled the paths below.

**Keep** the separate [reader, capture and index](../../src/bundle), viewer
projection and CLI modules. Smaller files make specific decisions easier to
locate. The bundle group grew from 1,827 lines to 1,904. The largest remaining
file in the inventory has 1,975 lines of [viewer tests](../../crates/viewer/src/viewer/frame_tests.rs).
File length alone is a poor criterion for splitting these tests.

**Medium · Two interpretations of the same assignment.**
[Workflow](../../src/model/workflow.rs) lines 377–441 projects typed
assignments back through JSON. [Planning](../../src/model/planning.rs)
lines 192–242 and 372–411 checks different conditions depending on entry
point. With `read_resources=["*.md"]` the workflow reported ownership
UNKNOWN, exit 2. Direct validation of its parallel projection returned 0.
A whitespace-only integration owner also passed planning. Use one semantic
validator for both projections. Preserve exact values in the original wire
request. Require both paths to agree on invalid inputs.

## 2. Architecture and the ideal graph

All six [self-models](../../verification/README.md) passed structural
validation, readiness, wiki and gap checks. Their 30 actions reached 27 PDD
obligations with zero mapping gaps. All six strict assessments returned
UNKNOWN without host evidence. All 68 binding paths contained the named
symbol or terminal identifier. That lexical check cannot establish behavior.
Impact from `reports::action.render` reached three products and three checks.

**High · A missing call can change prioritization silently.** Dropping only
`edge.calls.action.quote.action.discount` left readiness and gap checks
green. Impact still reported complete coverage of the declared model.
`action.quote` moved from a direct caller to supporting context, despite
the [actual call](../../examples/agent-native/rust/src/quote.rs).
Changing just the concert machine guard from global to per-concert also
left readiness and PDD content unchanged apart from revision. These checks
have documented structural scope. On consequential changes, compare declared
callers with an independent code observation and replay a discriminating
trace. Keep the existing cross-concert regression. Require the missing-call
control to flag uncertainty before relying on impact for test selection.

## 3. PDD, decisions and evidence

**Release blocker · Stale approval resolves a current question.**
[Decision selection](../../src/model/readiness/decisions.rs) lines 39–61
checks model revision and scope. The [acceptance path](../../src/model/workflow/run.rs)
lines 448–458 reuses it without comparing the receipt's implementation and
code. This conflicts with [decision applicability](../../standard/FORMAT.md)
and [the host contract](../../HOST.md).

The fixture has synthetic passing checks, a separate standing mandate and
one explicit question about approval of this exact delivery. A host has to
list the decision as trusted for the defect to appear. The exercise concerns
applicability after trust has been supplied. It creates no real approval.

| Host and decision | Expected | Observed |
| --- | --- | --- |
| Decision excluded from trust | Blocked | UNKNOWN, exit 2 |
| Trusted for current app and code | Accepted | Applied, exit 0 |
| Trusted for old code, same app | Blocked | Applied, current acceptance true |
| Trusted for another app, same code | Blocked | Applied, current acceptance true |

Filter applicable decisions once across readiness and acceptance. Retain
scope, supersession, policy and currentness checks by decision kind. Until
fixed, the host must prefilter decision IDs for each exact delivery and
independently review blocking questions. Repeat all four cases, including
the successful current case, before release.

**High · Archiving can hide a failure.** Adding one old check to a quote
ledger containing a current failure changed strict PDD from FAIL/1 with
four obligations to UNKNOWN/2 with zero. Records and work still reported
FAIL. [PDD](../../src/model/pdd.rs) lines 245–269 returns early on global
model uncertainty. No success was granted. Preserve observable current
failures while flagging missing history. Show the archive procedure from
[HOST.md](../../HOST.md) in the change guide. Keep old bundles immutable.

**Positive controls.** Strict high-assurance PDD passed the complete
synthetic case. A missing negative control, a different independent reviewer
and stale host code each yielded UNKNOWN. These are decision tests on
constructed inputs. They convey no formal certification of the software.

## 4. Focus, time, budgets and recovery

**High · CLI failure after journal publication.** With a missing parent for
`--output`, [workflow create and event](../../src/cli/workflow.rs) both
returned 1 after committing. The discount package was dispatched. Retrying
returned a replay receipt with no worker packet. No worker ran. Check the
destination before committing and report post-commit delivery failures
with the journal revision and recovery action. Preserve idempotency.

**High · Host-dependent work cannot enter Focus.** A current trusted
design decision let workflow planning make a package available. Preview
rejected the same plan as unready. [Job loading](../../src/focus/mod.rs)
lines 245–251 uses no host context. The same loader precedes local policy
handling in [the runner](../../src/focus/runner.rs). Only preview was
executed here. Pass the approved context through every readiness evaluation.
Test a valid decision and its withdrawal.

**Medium · Ready describes only the next batch.** With parallelism one and
6,360 brief bytes, discount first failed at 6,393 bytes. Tax first returned
ready even though the same later package could never fit. An attempt budget
of one also allowed a ready preview of a three-package plan. Report known
completion blockers alongside eligible work. Allow intentionally partial runs.

**Keep** the reservation ledger and independent retry review. With a
simulated interruption an unsettled 20,000-token reservation held dispatch.
After settling 4,300 tokens, tax could proceed independently. Late submission
and reuse of the previous attempt were rejected. A reviewed retry reopened
both tasks. A mismatched ledger suppressed accounting. The [Focus tests](../../tests/rust_focus.rs)
and [host tests](../../tests/rust_focus_local_host.rs) also exercised overruns,
restart, checkpoint checks and scope limits. App Server interruption follows
reported usage. It cannot guarantee a hard ceiling during an in-flight call.
No live Docker worker or provider deadline was tested here.

## 5. Where the method earns its cost

| Decision | Product implication |
| --- | --- |
| Keep | Revision-bound contracts, counterexamples, explicit UNKNOWN, stable IDs, declared callers and resumable journals make a consequential handoff inspectable. |
| Improve | Resolve the release blocker first. Then fix failure visibility, output recovery and host continuity. Show package evidence and strict PDD separately. |
| Simplify | Offer a single-owner path with a short brief, scoped obligations, tests and a handoff. Add coordination when needed. Preserve mandatory project policy on all paths. |
| Remove | Remove duplicate interpretation of assignments and the blanket demand to read all workflow guides before a small edit. Correct the single-concert claim in the README. |
| Investigate further | Measure repeated changes with a new owner, incomplete graphs, design updates and interruption. Include graph maintenance, failed attempts, human review and recovery time. |

A wiki earns its place when a stakeholder or approved source settles a
decision. A stale copy of a requirement can contradict its guard. Prefer
one authoritative rule, linked from consumers, and observable tests at
the points where it matters.

## 6. Comparative evaluation

[Protocol](protocol.md) and [host grader](judge.rs) were frozen before
the first trial. Eighteen fresh native sessions used the same recorded
model (`gpt-6.3-astra`) and effort (`max`). There were three paired
repetitions per task. The graph arm inspected impact, readiness and PDD
for an existing scoped model. Both arms received the same brief, had to
name a counterexample and implemented and tested real Rust locally.

| Task | Correct direct / GDD | Median seconds direct / GDD | Median gross tokens direct / GDD |
| --- | --- | --- | --- |
| New fare policy | 3 / 3 | 37.7 / 51.6 | 81,262 / 186,470 |
| Existing booking limit | 3 / 3 | 32.8 / 65.4 | 98,968 / 231,748 |
| AWK timetable port | 3 / 3 | 42.8 / 47.8 | 81,585 / 160,671 |

| All nine sessions per arm | Direct | GDD |
| --- | ---: | ---: |
| Independent requirement groups passed | 54/54 | 54/54 |
| Missed groups, regressions, interventions | 0, 0, 0 | 0, 0, 0 |
| Submitted tests passed | 44 | 53 |
| Gross tokens | 774,271 | 1,733,947 |
| Cached input | 734,796 | 1,623,454 |
| Output | 12,143 | 15,930 |
| Uncached input plus output | 39,475 | 110,493 |
| Median seconds per session | 38.684 | 51.520 |

GDD took longer and used more tokens in all nine pairs. The median paired
difference was **13.002 seconds**, **105,208 gross tokens** and **7,711
uncached input plus output tokens**. Total ratios were 2.24× gross and
2.80× excluding cached input. The [measurements](measurements.csv) record
each solution hash and session counters. Reported tokens include the agent
environment and repeated input. They are not a price. Sessions overlapped.
There were no interruptions. The four review agents and lead are outside
these trial totals.

The old limit implementation failed groups 1, 2 and 6 before the trials.
The timetable oracle ran the supplied AWK program. All submitted tests
passed on their respective solutions. As an **exploratory follow-up**,
[three seeded faults per task](faults.sh) tested the additional test count.
The host grader detected every fault. Both arms caught 27/27 in their
own tests. The sample hit the measurement ceiling. It cannot demonstrate
equivalence or predict results for large migrations. This comparison
excludes setup, wiki and graph upkeep, Focus dispatch and multi-owner work.

## 7. Usability

**High · Saved PASS beside changed checks.** A native viewer walkthrough
opened a saved accepted quote report after removing the execution evidence
and changing a negative control. The graph revision stayed fixed and the
check digest changed. Verify displayed “Assessment at capture: PASS”
beside the new, unexecuted control. Fresh work marked the plan stale. The
[loader](../../crates/viewer/src/model/load.rs) and [inspector](../../crates/viewer/src/viewer/action.rs)
need a matching method and check revision before presenting those results
together. Keep historical results visible with a separate current status.
Even on the original quote fixture with its historical host context,
`work` reported three verified targets while strict PDD returned UNKNOWN
because four methods lacked mappings. The two assessments legitimately
answer different questions. Label package verification and the full
action gate separately.

**Medium · An entry page can be short while a task remains expensive.**
The 533-word skill leads through [change.md](../../skills/gdd/references/change.md)
to 6,895 words if all its opening instructions are followed. Status, impact
and context JSON for `action.reserve` emitted 104,904 bytes. Context included
all 69 nodes and 153 edges. The quote discount reached 20/20 nodes, while
the adoption example reached 5/40. Text status and impact with JSON context
reduced concert output to 31,706 bytes. These are output sizes. Start with
a concise summary and allow expansion while retaining mandatory checks.

**Medium · Navigation and logging scope.** Removing the generated graph
page after `init --wiki` left `wiki --check` green. Distinguish semantic
links from a readable, current navigation file. The sample log projection
omits package availability, and its example run is absent from the standalone
skill. Use a labeled source-checkout example and distinguish pending tasks
from eligible ones. No deployed logging consumer was established.

**Low · Examples and diagnostics.** A same-concert third booking can also
distinguish no personal limit from a global limit when capacity permits.
The cross-concert case additionally detects a per-concert bug. In heading
selectors `1` passed while equivalent `1.0` and `1e0` reached UNKNOWN.
Align [ordinal parsing](../../src/model/readiness/sources.rs) with the schema.

This was a native UI walkthrough plus independent agent use. No new
human-subject usability study was performed.

## 8. Reassessment of the previous eight claims

| Prior criterion | Independent judgment |
| --- | --- |
| Brief to valid model | Supported for a small predicate. Contradictory prose can still pass structural checks. |
| One graph throughout | Supported on fixed inputs. Current evidence can diverge from saved reports and mixed history can hide plans. |
| Module boundaries and types | Supported for the named extractions. Assignment semantics still diverge. |
| Task-specific guidance | Partial. The first page shrank but the change path is broad. |
| Preserve integrations and requirements | Partial. Standard paths pass. Stale decisions, historical records and Focus host context need correction. |
| 500 repositories | Reproduced on 500 local Git histories, one repeated model and a linear chain. One hop loaded two catalogs and nodes. Full impact returned 2,500 nodes. |
| Regressions and negative controls | Reproduced the 20-step local check, 502 workspace tests, 10 skill tests, 220 conformance cases and separate scale and Python host tests. Ten opt-in tests were skipped in the workspace pass. The earlier 33-step release result was not rerun here. |
| Independent discovery | Individual examples hold. The 18 task prompts specify the assigned method, so they cannot measure unprompted adoption. |

## Reproduce

From the checkout on Linux with Cargo, Bash, jq, AWK and GNU coreutils.
The host used Rust 1.100.1 on ARM64 Linux. The material manifest was
recorded at 23:16:05 UTC on December 24 before the first session at
23:16:12 UTC. It covers the briefs, initial files, protocol, model
generation and grader. It excludes later analysis and orchestration.
Use `gdd-work` for builds and tests on the maintainer's budgeted volume.
The following commands expect a new output directory for the fixtures.

```sh
(cd evidence/critical-review && sha256sum --check protocol.sha256)
cargo build --locked -p gdd --bin gdd
cargo run --locked -p gdd-conformance -- local-check
cargo test --locked -p gdd --test rust_pdd --test rust_workspace_scale -- --ignored --nocapture
bash evidence/critical-review/acceptance.sh target/debug/gdd
bash evidence/critical-review/acceptance.sh target/debug/gdd new app
bash evidence/critical-review/acceptance.sh target/debug/gdd new app.other
bash evidence/critical-review/observations.sh target/debug/gdd
bash evidence/critical-review/prepare.sh target/debug/gdd target/new-trials
```

[Protocol](protocol.md) describes the prompts and ordering. Use
`bash evidence/critical-review/grade.sh TASK PATH_TO_LIB_RS` on a reviewed
submission. Substitute `faults.sh` to print three detection bits.
The scripts report observations on isolated fixtures. A successful script
exit alone cannot establish that the defects were fixed.
