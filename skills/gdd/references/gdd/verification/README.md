# How GDD checks its own decisions

## Find the right graph

Start with [the architecture roadmap](architecture/README.md) to work on
code observers, or open [the workspace](workspace.json) to trace a change
across the seven members. Each graph owns its local IDs and PDD plans.
Use qualified IDs in the workspace.

| Question | Start here |
|---|---|
| What does the developer need to do? | [Model, Verify and Coordinate](adoption/claims.md) |
| What can a code observation establish? | [Architecture and guarded acceptance](architecture/claims.md) |
| Can this result count? | [Decision kernel](wiki/decisions.md) |
| How is the PDD result delivered? | [CLI](cli/claims.md) and [renderer](pdd-output/claims.md) |
| Can a worker start or resume? | [Execution](execution/README.md) |
| What must be rechecked across graphs? | [Workspaces](workspaces/claims.md) |

## Decision kernel

Can an old success still count after the code changes? GDD answers this twice.
First Verus checks the Rust decision for every combination of facts. Then
Rust tests call the validator with an actual recorded success, change the
requested revision, and require `UNKNOWN`. Either check alone leaves room
for a mistake.

[Decision contracts](wiki/decisions.md) · [Graph](gdd-graph.md) · [Model](gdd.json) · [Check plans](records.json) · [Original recorded run](../evidence/gdd-self/README.md)

The [December 19 repository review](../evidence/gdd-self/review-2026-12-19.md)
records a fresh execution of the kernel proof, its negative controls and
the contributor checks.

## Cross-project self-check

The [adoption graph](adoption/gdd-graph.md) connects entry points, the
viewer, package checks and workspace scale to the existing contracts.
Review its [counterexamples](adoption/claims.md) and [check plans](adoption/records.json)
before changing these paths. A plan describes a check yet to be verified.
The [workspace bindings](workspace.json) link the original review and
six follow-up scenarios to permanent regression tests. Run
`cargo test --locked --workspace` for
the delivery decision, mixed history, journal output, Focus host, viewer
and parallel assignment controls. The optional 500-repository check has
its own [reproduction steps](../docs/workspaces.md#repeat-the-controls).

On Unix, run the focused host check from the checkout to reproduce the
Model, Verify, Coordinate and package decisions.

```sh
cargo test --locked -p gdd --test rust_vision_host -- --ignored --nocapture
```

The host runs 32 named Rust tests, checks for each success, captures the
selected inputs and issues temporary receipts covering 25 controls. It
requires strict PASS for eight plans and UNKNOWN after changing only
the requested code revision. The checked-in ledger keeps plans only.
These are execution tests. The Verus claims below have separate scope.

The [CLI model](cli/gdd.json) applies the defensive verification level to
`action.pdd`. See [the profile and interruption checks](profiles.md) for
the pre-implementation predictions and the reproduction commands.

The [focused execution graph](execution/gdd-graph.md) covers Docker Agent and
Codex CLI dispatch, the local host, reviewed execution repair and the shared
terminal and viewer status. Its [ten decisions](execution/claims.md) have
[independent check plans](execution/records.json) and a [reproduction guide](execution/README.md).
The established Verus proof below concerns the decision kernel.

The optional [workspace](workspace.json) connects the other contracts to
the decision graph. Read the [pre-implementation challenges](workspaces/claims.md),
review the [baseline architecture comparison](architecture/audit.md) and
run the [implementation coverage checks](../docs/gaps.md#implementation-coverage)
for [architecture](architecture/coverage.json) and [Focus](execution/coverage.json).
The [historical renderer experiment](workspaces/experiment.md) compares a
four-member prediction with observed CLI and library behavior. The [workspace guide](../docs/workspaces.md)
describes the index, query and trust boundaries. These tests leave the
original decision contracts and their proof scope intact.

## What is proved

Verus reads [the production source](../src/decision.rs) as a standalone
library. Rust builds the same executable bodies for GDD. The conditional
attributes add specifications, a loop invariant and verification support.
The normal build also supplies serialization and comparison traits. There
is no second implementation of the decision functions.

| Graph action | Verus checks | Rust checks the surrounding code |
|---|---|---|
| [Strict result](gdd-graph.md#gdd-node-action.gate) | `stronger` combines two report outcomes. `required` proves the result for a slice of any length. `gate` requires a passing model, readiness, checks and no mapping gaps. `exit_code` maps results to process status. | [Reports](../src/report.rs), [PDD](../src/model/pdd.rs), method selection, missing mappings and strict CLI behavior. |
| [Evidence](gdd-graph.md#gdd-node-action.evidence) | `observation` requires current model, immutable plan, implementation, code, provenance, scope, controls, environment and binding. Ambiguous context blocks a pass. An otherwise current failure stays visible. | [Records](../src/model/implementation.rs), host trust, withdrawn checks, historical evidence and revision drift. |
| [Authority](gdd-graph.md#gdd-node-action.authority) | `authority` rejects applicable prohibitions and denials. Explicit approval requires exactly one applicable approval. Ambiguity prevents a grant. | [Authorization](../src/model/authorization.rs), selection of trusted approvals and precedence of rejection. |
| [Parallel writes](gdd-graph.md#gdd-node-action.conflict) | `conflict` rejects distinct unordered writers with overlapping resources or the same workspace. | [Planning](../src/model/planning.rs), normalized paths, workspace identity and serialization. |
| [Dependencies](gdd-graph.md#gdd-node-action.impact) | No formal claim about graph traversal. | [Context](../src/model/context.rs) and [impact](../src/model/impact.rs) are compared to an independent transitive closure for every directed graph on three actions, including cycles and self calls. |

The loop in `required` maintains two facts about the processed prefix.
No failure or denial has been skipped. Its accumulated result is a pass
exactly when every entry examined so far passed. Returning early on a
failure is safe even if an earlier result was unknown. The empty input
has its own explicit case. A permission to act cannot count as proof of
an implementation.

## Run without Verus

From the repository root, use the local checkout. The default tests need
the Rust toolchain for GDD itself. Projects modeled with GDD can use any language.

```sh
cargo test --locked -p gdd --test rust_decisions
cargo run --locked -p gdd --bin gdd -- pdd verification/gdd.json \
  --scope action.gate --scope action.evidence --scope action.authority \
  --scope action.conflict --scope action.impact --format text
```

The checked-in ledger contains plans only. The initial result should show
`Model PASS`, `Readiness PASS` and `Evidence gate UNKNOWN`. Ordinary tests
also check that the model, check revisions and selected reviewed files
match [the local policy](policy.json). They never certify a Verus run.

## Run the two checks together

Use a trusted [Verus release](https://github.com/verus-lang/verus/releases/tag/release%2F0.2026.12.13.c2ee748)
and its matching Rust toolchain. The host checks the version pinned in
the policy. For a separate verifier toolchain directory set
`GDD_VERUS_RUSTUP_HOME`. The nested test run uses the local Cargo cache.
Use a new directory outside the captured inputs for every run.

```sh
run="$(mktemp -d)/result"
cargo run --locked -p gdd --features verus --example verify_gdd -- \
  --policy verification/policy.json --verus "$(command -v verus)" --output "$run"
cargo run --locked -p gdd --bin gdd -- pdd "$run/gdd.json" \
  --scope action.gate --scope action.evidence --scope action.authority \
  --scope action.conflict --scope action.impact \
  --host-context "$run/host-context.json" --require-evidence --format text
```

The final command displays the captured result. Run the entire sequence
again on a new revision. Providing an old host context alone cannot
establish that today's files or tools match.

1. The [local host](main.rs) checks the source fingerprints against the
   supplied policy. It captures the model, plans, proof source, test suite,
   relevant fixtures and GDD source tree. `before.json` must still be open.
2. It creates four isolated versions of the kernel. They accept an empty
   check set, overlook code drift, let approval override rejection or ignore
   a shared workspace. Each must fail a postcondition. A compiler error,
   missing executable or timeout cannot satisfy this check.
3. Verus must verify the whole decision file with `--no-cheating` and
   `--no-external-by-default`. The host checks the function list and
   verification counts, including the generated clone entries. The
   data in `kernel.receipt.json` includes the raw verifier output.
4. Cargo runs the [independent decision tests](../tests/rust_decisions.rs)
   and the records, planning and PDD suites. The host checks the named
   cases in `routes.receipt.json`. The same selected compiler supplies
   the recorded version and builds the tests. The host clears compiler wrappers
   for that execution. The two optional Python and standalone
   verifier demos in the PDD suite are outside this run.
5. The host appends both bindings and results to a fresh copy of the
   ledger. They must refer to the same code snapshot. It also checks
   that changing the requested revision invalidates the combined result.
   A completed run produces `after.json` and `host-context.json`.

## What remains trusted

A proof establishes the specified relationship between inputs and outputs.
It cannot establish that the written contract reflects the intended rule.
The transformation of documents into facts, system calls, toolchain,
external mandates and choice of tests need their own review. The conflict
decision concerns declared writes. It cannot stop a process from writing
to a file outside GDD.

The host and [policy](policy.json) in a working copy are a reproducible
local baseline. Anyone able to change both the code and its trusted
expectations can change the question being checked. For release evidence,
use a separately controlled host and policy and review the exact changes
to contracts and tests. Preserve the previous run. A changed fingerprint
requires explaining the difference before pinning new bytes. The local
host has no automatic update mode.

The [original work request](request.json) records the starting revision
for this change. A new task needs its own base. Preserve stable IDs,
review [the graph changes](../docs/model-diff.md), update the pinned wiki
source if its meaning changes, issue new check plans and run both checks
against the integrated code. Acceptance remains a separate decision.
