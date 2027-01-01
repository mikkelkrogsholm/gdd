# GDD — entry point for agents

Use this guide when a user points you at GDD from another project.
Work in that project. Keep its existing instructions, files and uncommitted
changes intact outside the requested change. A request to develop GDD itself
follows [the contributor instructions](AGENTS.md).

## Start here

1. Identify the requested outcome, project root and permitted actions. Read the
   local instructions. Look for a manifest, records and wiki before creating
   anything. Reuse an existing model even if its filename differs from `gdd.json`.
2. Run `gdd --version` and `gdd capabilities` if available. The [2.10.0 install guide](https://github.com/mikkelkrogsholm/gdd/blob/v2.10.0/INSTALL.md)
   includes a CLI-only setup. You can also model from the [format](standard/FORMAT.md)
   without installing the tools. Report which checks you could actually run.
3. Pick the question you need to answer. Use the same model, action ID and
   captured revision throughout. Open additional guides when the work or
   project policy calls for them.

| Task | Start with | What to keep |
| --- | --- | --- |
| **Model** | `gdd impact MODEL --scope ID --format text` | Rule, affected callers, sources and unresolved decisions. For a new graph use the brief route below. |
| **Verify** | `gdd pdd MODEL --scope ID --format text` | Effective verification level, claim, counterexample, current result and what is missing. |
| **Coordinate** | `gdd work MODEL --run RUN --scope ID --format text` | Current run, eligible work, independent checks and blockers. For a new run use the [workflow](#agent-workflow). |

These queries start no workers. Supply the actual run directory for `RUN`.
When the revision changes, recheck which claims and plans still apply.

### Find the model

| Starting point | First useful result |
| --- | --- |
| Brief or idea | Preserve the brief. Use `gdd init NEW_DIRECTORY --wiki` for a new draft. Show the intended behavior, open questions and next check. |
| Existing code without a graph | Read the code and tests. Map what exists, optionally with [Graphify](GRAPHIFY.md). Separate observations, proposed changes and accepted requirements. |
| Existing graph | Use `gdd status MODEL --scope ID`, `gdd impact MODEL --scope ID` and `gdd context MODEL --scope ID`. Explain what the requested change can affect. |
| Several graphs or repositories | With a published [workspace](docs/workspaces.md), find the qualified ID, pin the index revision and run `gdd workspace impact INDEX --scope graph::node`. Record affected products, checks, paths and gaps before editing. |
| Review only | Use inspection commands. Report gaps, supporting sources and uncertainty. Leave the project untouched. |

Replace `MODEL` with the manifest path and `ID` with an actual graph node ID.
If the task includes implementation, carry it through integration and verification
within the project mandate. A planning request can end with an open draft.

## Model, build and check

Normative requirements are in [SPEC.md](SPEC.md) and the chapters it references.
New graphs use draft 0.3. Preserve explicit 0.2 input and its historical records.

1. Read the format version, model manifest and trusted mandate. Do not assume an approval mode.
2. Register input as sources and maintain the [shared project wiki](docs/knowledge.md). Search it for existing standards and decisions. Link graph records to exact sections and wiki sections back to graph IDs. Keep stakeholder requests, observed behavior and adopted rules distinguishable.
3. Use existing Graphify data as observations with provenance. Propose intent explicitly.
4. Iterate the graph with stable IDs, fixed contracts and free-form pseudocode. Apply [Proof-Driven Development](docs/pdd.md) before implementation. Name each claim, its assumptions, intended evidence, a defect the check should detect and what remains outside. Record material questions.
5. Assemble the task's full contracts, ancestors, relevant data, machines, global/local rules, scenarios and design references. Bound the write area separately.
6. Assess validity, structural readiness and authorization separately. A schema PASS is not a behavior PASS.
7. Implement only within the task and mandate. Coordinate shared contracts and model changes during parallel work.
8. Revisit the claims on the integrated code. Connect code bindings, check plans and executed evidence with stable IDs and exact revisions. An exception does not change FAIL/UNKNOWN to PASS.
9. Show derived results to the human and incorporate feedback through the agent.
10. Deliver scope, changed IDs, decisions, revisions, results and open questions. Do not secretly weaken requirements to make checks green.

For existing code graphs, use the [Graphify adapter](GRAPHIFY.md) to create a lossless observation bundle. Then select an interpretation and stable model IDs through an explicit mapping; propose creates an unaccepted sketch that must go through the project's normal model-change process. Producer claims are not authorization or implementation evidence.

If the host has installed [GDD Guard](docs/guard.md), read the branch packet
with `gdd guard start --format json`. Respect its write resources and the
dispatch mandate. Run `gdd guard check --staged` before committing and check
the integrated commit again. Report blocked and uncertain checks to the lead.
Only the host can approve changes to the pinned rules and test commands.

Use the installed [GDD validator](VALIDATOR.md) to check structural readiness.
For the initial action in a fresh `project` scaffold, run
`gdd validate project/gdd.json --profile readiness --scope action.main`.
For another scope, supply its manifest path and target node ID. Model, readiness, authorization and implementation are reported separately under the [validation contract](standard/VALIDATION.md). Do not invent tool results or treat planned tests as executed.

Run `gdd pdd MODEL --scope ID --format text` to inspect the obligations.
When the project selects a [verification profile](docs/verification-profiles.md),
preserve the effective level for every target action. Treat unavailable tests
as open evidence. If a dispatched worker stops, the host can use
`gdd workflow block` and continue with independent available packages.
Reconcile any partial changes and the actual worker state before retrying.
Preserve the distinction between formal proof, testing, analysis and review.
A project can use any language or checker. Only a trusted host executes
selected checks and supplies current evidence. Inspect `code_observers`
in capabilities before choosing an architecture check. Use `check-code` for
static Python imports or [Rust package declarations](verification/architecture/layers/README.md)
from approved Cargo metadata. Use the project's tests for behavior.
Verus is optional.
See [how GDD checks its own decisions](verification/README.md) for a
worked example of combining proof, regression tests and independent controls.

When the project selects a [requirement profile](docs/coverage.md), run
`gdd coverage MODEL --profile PROFILE --format text` before implementation.
Keep the profile independent of the graph. Ask about missing facts, explain
applicability, map claims and process sources, and revisit changed decisions
with `--diff`. Report assessment, mapping and verification separately.

For EU reviews, discover supported catalogs and the `law` command with
`gdd capabilities`. For a live source check run `gdd law check PROFILE`.
Read a question's source with `gdd law show PROFILE ID`. Both commands
support `--xml FILE` for offline comparison or lookup. Review changes in
context before updating a profile or carrying decisions forward.

## Agent workflow

For a single change, apply the selected action's checks directly. When a
lead coordinates packages, use the [work overview](docs/work-overview.md)
to read the existing journal. A request to monitor work needs no runner.
When execution is authorized, follow [Focus](docs/focus.md) to verify the
plan, inspect available runners and existing login, preview, preflight and
continue with independent checks after each integration.

Use [WORKFLOW.md](WORKFLOW.md) for concrete development plans and run events, and the [lead](agents/gdd-lead.md)/[worker](agents/gdd-worker.md) instructions in existing agents. The graph's context closure is the reading basis; the plan's scope and explicit file areas determine the work. Workflow 0.1 is a tool layer above GDD 0.2/0.3 and grants no independent authorization or evidence.


For 0.3, read each relevant component's responsibility, boundary rationale and
exclusions. Cross-component calls use the target action in its owning provider's
interfaces. Contracts include postconditions; community membership grants no access.
Use `gdd boundaries` to inspect the derived public view. Review all four design
principles before implementation and delivery under
[DESIGN-PRINCIPLES](standard/DESIGN-PRINCIPLES.md). Record concrete advisory findings
with model/code revisions, graph IDs and actual code locations. A review COMPLETE
status is not acceptance or proof of KISS/DRY compliance. Preserve historical 0.2 runs.
