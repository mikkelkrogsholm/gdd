---
name: gdd
description: Use Graph-Driven Development (GDD) to model an intended system or rewrite, verify changes with Proof-Driven Development (PDD), or coordinate approved work with GDD Focus, Docker Agent or Codex. Use for GDD impact analysis, Graphify imports, EU requirement profiles and resuming stopped work.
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

**How do we know it works?** Use Proof-Driven Development (PDD). Before
coding, state what must hold and a counterexample the check should catch. Run
`gdd validate MODEL --profile readiness --scope ID` and
`gdd pdd MODEL --scope ID --format text`. Preserve the effective
[verification level](references/gdd/docs/verification-profiles.md), including
action overrides and every blocking method. Inspect [PDD](references/gdd/docs/pdd.md)
for mappings and gaps. Only the trusted [host](references/gdd/HOST.md)
runs approved checks on the actual revision. For Rust that can include
`cargo test`. The built-in `check-code` profile observes static Python imports.
Look for `code_observers` in capabilities before assuming language coverage.

Use `gdd pdd MODEL --scope ID --require-evidence` with the reviewed host
context for a strict assessment. Missing or stale evidence stays UNKNOWN.
Report authorization, implementation, review and acceptance separately.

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
