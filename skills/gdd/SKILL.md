---
name: gdd
description: Use Graph-Driven Development (GDD) to model an intended system or rewrite, verify changes with Proof-Driven Development (PDD), or coordinate approved work with GDD Focus, Docker Agent or Codex. Use for GDD impact analysis, Rust package boundaries, Python imports, Blood checks, Graphify imports and alignment, EU requirement profiles and resuming stopped work.
---

# Graph-Driven Development

Keep the user in control of architecture, quality and priorities while you
implement the agreed design. Build the **ideal graph** together to describe
how the system should work. Link each decision to its source, affected
actions and checks so another agent can pick up the work.

Work in the user's project and follow its instructions. Treat this folder
as a read-only reference. A review request authorizes analysis only.
Bring decisions outside the agreed scope back to the user.

## One graph, three levels

Start with the user's question. **Model** alone can answer a design request.
Use **Verify** to assess a revision and **Coordinate** to organize work.
Keep required project checks at every level. Read only the relevant guides
and reuse the project's graph, wiki and journal.

Check `gdd --version` and `gdd capabilities` for available options.
`MODEL` is the manifest, `ID` a graph ID and `RUN` a run directory.

### Model

**What should we build?** Trace the rule to its source, affected actions,
dependencies and open decisions.

- **New brief.** Follow [new project](references/new-project.md). Use
  `gdd init NEW_DIRECTORY --wiki` once. Replace the starter with the real
  contract, source, scenarios and open decisions. Validate the graph and
  report readiness separately. An empty draft is unfinished.
- **Existing code or rewrite.** Follow [existing code](references/existing-code.md).
  Keep observations from code, tests or Graphify separate from approved intent.
- **Change or resume.** Follow [change](references/change.md). Read
  `gdd status MODEL --scope ID`, `gdd impact MODEL --scope ID` and
  `gdd context MODEL --scope ID`. Keep the same action and captured revision
  when moving to its checks. Investigate revision changes before carrying
  results forward.

### Verify

Before approval, name the consequence of a defect and choose the least
demanding existing level that covers it. Keep agreed minimums. Tie new
controls to plausible faults. Before adding a special case, try a simpler
data model or one shared invariant. Keep test scaffolding out of product code.

**How do we know it works?** Use Proof-Driven Development (PDD). Before
coding, state what must hold and a counterexample the check should catch. Run
`gdd validate MODEL --profile readiness --scope ID` and
`gdd pdd MODEL --scope ID --format focus`. Repeat `--scope` for one coherent
change. Expand with `--format text` when needed. Preserve the effective
[verification level](references/gdd/docs/verification-profiles.md), including
action overrides and every blocking method. Inspect [PDD](references/gdd/docs/pdd.md)
for mappings and gaps. Only the trusted [host](references/gdd/HOST.md)
runs approved checks on the actual revision. For Rust that can include
`cargo test`. Check [implementation coverage](references/gdd/docs/gaps.md#implementation-coverage)
when a workspace map exists. For `gdd_inventory`, keep worker access small,
pin the [full selection](references/gdd/HOST.md#verification-inventory) with
`gdd focus snapshot --root SOURCE --inventory FILE` and recheck it at acceptance.

For an [architecture question](references/existing-code.md#choose-an-architecture-check),
inspect `code_observers` in `gdd capabilities` and `gdd check-code --help`.
Discovery starts no workers. Use only a listed profile for the requested
relation. Check `traversal_unit` and `reach` before choosing a rule.

| Profile | Traversal unit | Reach |
| --- | --- | --- |
| `python-imports/0.1` | component | direct, transitive |
| `rust-package-declarations/0.1` | package | direct, transitive |
| `blood/0.1` | function | direct |

Python joins files mapped to the same component. Rust requires continuous
package IDs. A stale input or conflicting reports on the selected edge
leave the decision UNKNOWN. Partial coverage cannot establish absence.

- [Rust package declarations](references/gdd/verification/architecture/layers/README.md)
  use `rust-package-declarations/0.1`. Select a pinned ban with `--scope`,
  bind member manifests to components and supply the reviewed output of
  `gdd capture-cargo` with `--capture`.
  On a trusted frozen host prefer `gdd capture-cargo --root . --cargo "$(command -v cargo)" --output capture.json`.
  External metadata requires independent freshness checks. This covers
  normal, unconditional, non-optional workspace path dependencies.
- [Static Python imports](references/gdd/docs/python-imports.md) use
  `python-imports/0.1` with a Python root and reviewed source bindings.
- [Blood 0.0.25 through 0.0.30](references/gdd/verification/blood/README.md) uses `blood/0.1`.
  Pass the reviewed binary directly with `--compiler`. Capture uses
  `BLOOD_TOOLCHAIN=local`. Match the full compiler version against `gdd capabilities` and refresh the
  approved binary digest and evidence on upgrade. Pin one query per rule.
  Only a trusted isolated host may run
  `gdd capture-blood`. Use `--capture` offline to check the approved result.
  Direct bans cover the static graph. PASS needs two distinct functions in
  one package, an unskipped outline and agreeing direct and full caller
  reports. A lone empty list stays UNKNOWN. A type check cannot replace
  a named test or authorize integration.
- For external observations use [`gdd graphify align`](references/gdd/docs/alignment.md)
  with reviewed symbols and relations. If a profile or coverage is missing,
  leave that claim UNKNOWN and continue with mapping and approved host checks.
  Runtime calls and trait dispatch need separate execution evidence.

[Guard](references/gdd/docs/guard.md) can require reviewed package or
Graphify rules alongside behavior tests. A passing boundary check alone
grants no approval.

Use `gdd pdd MODEL --scope ID --require-evidence` with the reviewed host
context for a strict assessment. Missing or stale evidence stays UNKNOWN.
Missing evidence alone does not authorize implementation. Check the cause
and revision. Required UNKNOWN blocks acceptance. Leave future proposals
outside the queue. Reuse trusted current results only within their verified
scope. One test can cover several claims with distinct assertions. Keep
independent methods separate. Report integration and acceptance separately.

### Coordinate

**What can start next?** Identify ready packages, dependencies and blockers.
For an existing run, read `gdd work MODEL --run RUN --scope ID --format text`.
Use the [work overview](references/gdd/docs/work-overview.md) to distinguish
integration from current verification. A progress request starts no workers.

#### Drive development with Focus

For implementation with Docker Agent or Codex, follow the
[coordination guide](references/coordinate.md) before dispatch.
Use `gdd focus doctor` to check existing Codex access, including the Docker
Agent Codex harness, before suggesting credentials. Verify the plan, preview
the next packages, inspect `completion` and run preflight. Continue eligible work within the approved
limits. Reconcile stopped attempts through the host and preserve their journal.
The lead coordinates recovery and keeps implementation assigned to workers.

### When to stop

Agree the objective, exclusions, required checks and verification level before
dispatch. Review the agreed change. Tie blockers to a required check, an
observation and its consequence. Escalate unresolved material risks. Record
improvements and proposals for later prioritization without adding work.
A repeated finding alone cannot justify a retry. Recheck the fix and affected
dependencies while preserving all mandatory checks. Never weaken a requirement.

Use [structured review](references/gdd/docs/focus.md#review-findings) for local
host findings. Budget exhaustion leaves missing evidence UNKNOWN. Continue
independent approved work. Check `gdd workflow status MODEL --run RUN` with
current trusted host context. Stop when `acceptance_current` is true.
Reassess changed inputs before relying on an old acceptance.

## Project-specific checks

Use [Workspaces](references/gdd/docs/workspaces.md) for connected graphs,
[Guard](references/gdd/docs/guard.md) for installed integration checks and
[coverage](references/gdd/docs/coverage.md) for requirement catalogs.
These obligations follow project policy on every path. A coverage count
alone cannot establish legal conformity.

Leave a handoff with changed IDs, revisions, checks, results, open questions
and the next action. Use the [method](references/gdd/GDD.md) and
[catalog](references/catalog.md) for specific questions. Without the CLI,
use the [format](references/gdd/standard/FORMAT.md) and report unexecuted checks.
