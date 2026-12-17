# GDD — entry point for agents

Reading guide for the 0.3 draft. Normative requirements are in [SPEC.md](SPEC.md) and the chapters it references.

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

Use the installed [GDD validator](VALIDATOR.md) to check structural readiness.
For the initial action in a fresh `project` scaffold, run
`gdd validate project/gdd.json --profile readiness --scope action.main`.
For another scope, supply its manifest path and target node ID. Model, readiness, authorization and implementation are reported separately under the [validation contract](standard/VALIDATION.md). Do not invent tool results or treat planned tests as executed.

Run `gdd pdd MODEL --scope ID --format text` to inspect the obligations.
Preserve the distinction between formal proof, testing, analysis and review.
A project can use any language or checker. Verus is optional. Only a trusted
host executes selected checks and supplies current evidence.
See [how GDD checks its own decisions](verification/README.md) for a
worked example of combining proof, regression tests and independent controls.

When the project selects a [requirement profile](docs/coverage.md), run
`gdd coverage MODEL --profile PROFILE --format text` before implementation.
Keep the profile independent of the graph. Ask about missing facts, explain
applicability, map claims and process sources, and revisit changed decisions
with `--diff`. Report assessment, mapping and verification separately.

## Agent workflow

Use [WORKFLOW.md](WORKFLOW.md) for concrete development plans and run events, and the [lead](agents/gdd-lead.md)/[worker](agents/gdd-worker.md) instructions in existing agents. The graph's context closure is the reading basis; the plan's scope and explicit file areas determine the work. Workflow 0.1 is a tool layer above GDD 0.2/0.3 and grants no independent authorization or evidence.

Repository documentation, example prose and user-facing output must be English. Preserve identifiers, proper names and intentional Unicode test data. Follow [AGENTS.md](AGENTS.md) when updating generated or revision-bound assets.


For 0.3, read each relevant component's responsibility, boundary rationale and
exclusions. Cross-component calls use the target action in its owning provider's
interfaces. Contracts include postconditions; community membership grants no access.
Use `gdd boundaries` to inspect the derived public view. Review all four design
principles before implementation and delivery under
[DESIGN-PRINCIPLES](standard/DESIGN-PRINCIPLES.md). Record concrete advisory findings
with model/code revisions, graph IDs and actual code locations. A review COMPLETE
status is not acceptance or proof of KISS/DRY compliance. Preserve historical 0.2 runs.
