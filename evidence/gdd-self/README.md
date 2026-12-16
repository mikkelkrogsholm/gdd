# GDD checks its own decisions

**Result for this snapshot** · The model was ready with both check plans open.
The strict evidence gate changed from `UNKNOWN` to `PASS` after Verus and
the Rust integration tests ran on the same captured revision.

[Reproduce the run](../../verification/README.md) · [Graph](../../verification/gdd-graph.md) · [PDD result](report.json) · [Verus output](verus.json) · [Check results and receipt hashes](checks.json)

## Scope and versions

The starting point was the working tree at `018b881f3d06f4f901bdc372d4757f973dea4a22`
including the in-progress PDD implementation. The [request](../../verification/request.json)
captures a base over the starting Rust sources, Rust tests, Cargo manifest and
lockfile. The combined run selects a wider set of 181 inputs, including the
proof host, model, tests, schemas and fixtures. These two digests identify
different input sets and cannot be used to count changes.

| Item | Captured identity |
|---|---|
| Model | `sha256:e47352a63944bcc4645391c56acaade33a7a36e848bbcb6c3d858570d7b28a6c` |
| Verified code snapshot | `sha256:19a3592009c08d65d716cef7559cf4c6ea6453c27a94b541f51756583a2cdc3a` |
| Decision file | `sha256:6f1cf6eea18a45d907b30067542101e72ca473075c02b12930df28ed9221bff1` |
| Verifier | Verus `0.2026.12.13.c2ee748` with its Rust 1.100.1 toolchain on Linux AArch64 |
| Native tests | Rust 1.99.1 on Linux AArch64 |

The [two plans](../../verification/records.json) were present before the code
change. The checked-in model stays free of live evidence. This folder keeps
a historical report, the verifier's JSON output and a compact account of
the original execution receipts. Raw receipts include local machine paths
and are retained in the local run directory. Replaying a historical report
does not establish freshness or acceptance.

## What passed

- `check.kernel` covered all seven executable decision functions in
  [the production module](../../src/decision.rs). Verus reported nine
  successful checks and no errors. The two additional checks are associated
  with generated clone code. The loop proof covers any representable length
  of the required-result slice.
- `check.routes` ran 22 named tests in four test binaries. The independent
  tables cover 111,960 combinations of bounded result lists, model status,
  readiness and gaps, 49,152 evidence combinations, 1,024 authority cases and
  16 writer combinations. Tests compare all 512 three-action call graphs
  with a separate transitive closure for every root in both directions.
- The CLI built before the extraction and the updated CLI both produced
  the exact same PDD report when supplied with the same fresh snapshot.
  Both returned `UNKNOWN` and exit code 2 when the input set changed.
  These CLIs share ancestry. The independent decision tables and Verus are
  the additional checks on their interpretation.
- All 233 default test cases that ran passed. The two opt-in cases were
  exercised separately alongside the additional Verus checks. All 220
  named expectations matched across the standard, impact, design, workflow,
  diff, status, Graphify, visualization and code conformance suites.

## How the checks failed on purpose

| Isolated change | Verus with original postconditions | Independent Rust table |
|---|---|---|
| Accept an empty list | Detected | Detected |
| Ignore the code revision | Detected | Detected |
| Let approval override a rejection | Detected | Detected |
| Ignore a shared workspace | Detected | Detected |

Each failing verifier run reported a postcondition violation and exactly one
verification error. For the separate native experiment, the three table tests
were compiled directly with the unchanged production file, then with each
altered file in turn. All three passed on the original. Exactly one failed
on each altered version.

A fifth experiment removed the code revision comparison **and** removed it
from the two corresponding postconditions in a disposable copy. Verus then
verified the weakened claim. The host refused the changed source against
the preserved policy before emitting evidence. The independent Rust table
still detected the error. This is why the contract and trusted policy need
review outside the proposed implementation.

## Design review

| Principle | Finding on this snapshot |
|---|---|
| KISS | `action.gate` uses one loop with an explicit empty case in [decision.rs](../../src/decision.rs). The strict result cannot acquire an implicit success from an empty collection. |
| DRY | `action.evidence` uses the same [assessment](../../src/model/implementation.rs) for records and PDD. Independent expected results in the tests deliberately use different logic. |
| Separation of concerns | [Authorization](../../src/model/authorization.rs) resolves identity and applicability for `action.authority`. The kernel selects the verdict. [Planning](../../src/model/planning.rs) resolves paths and order for `action.conflict`. These inputs remain a test and review boundary. |
| Modularity | The [verification host](../../verification/main.rs) is optional. `action.impact` continues to use the graph implementation. Only its three-action call cases have exhaustive test coverage here. |

The result concerns the stated contracts. It does not cover every parser,
all graph sizes, external host trust, correctness of the compiler, operating
system enforcement of workspace isolation, or a release authorization.
