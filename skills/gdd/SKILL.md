---
name: gdd
description: Use Graph-Driven Development (GDD) and Proof-Driven Development (PDD) to turn a software brief, existing code or Graphify observations into a graph of intended behavior. Use for GDD modeling, implementation, proof obligations, evidence checks and optional requirement coverage with local profiles or the EU Cyber Resilience Act (CRA) manufacturer profile. Verus is optional for Rust.
---

# Graph-Driven Development

Use the graph to express intended behavior and contracts, then use the existing
agent runtime to make and verify the actual change. This skill includes guidance
and exact reference copies; it installs no CLI, model service, or agent runtime.

Read [the agent entry](references/gdd/GDD.md) first. Read the selected route and
only the relevant chapters below. The [reference catalog](references/catalog.md)
identifies generated copies and optional repository-only examples/history. All
routed guidance and schemas are bundled; historical citations in exact copies
may require the source repository. Edit the project's model and sources, not the
skill's standard. Copied assets retain their original text and revisions. From
this skill directory, check the bundled files against their local index. This
POSIX shell command keeps Cargo's build files in your user cache.

```sh
cargo run --locked --target-dir "$HOME/.cache/gdd/skill-assets" \
  --manifest-path scripts/Cargo.toml -- verify .
```

## Choose the current task

- **New brief:** [capture input and make a draft](references/new-project.md).
  Deliver preserved input, sources, material questions, a valid draft, a derived
  view, and a bounded development plan. Implementation requires its own readiness
  and mandate; a planning request alone does not imply code work.
- **Existing code or Graphify output:** [observe and propose intent](references/existing-code.md).
  Preserve original bytes, choose an explicit supported import profile, interpret
  selected observations visibly, then refine the intended slice.
- **Implement or change an existing model:** [drive and verify a change](references/change.md).
  Reconcile current work, preserve fixed meaningful assertions, integrate actual
  code, and bind evidence to the resulting model and code revisions.

For human journeys, domain data and their responsible components, use the optional
[product perspectives guide](references/gdd/docs/PERSPECTIVES.md). Copy its bundled
exact extension asset into the model bundle, preserve stable IDs during refactoring,
and keep missing links advisory. Inspect the model with `gdd perspectives PATH`.
To explore it offline, save a portable view with `gdd view PATH --output graph.gddview`
and open it with `gdd-viewer graph.gddview`. Switch between **User journey**,
**Components** and **Data model**. Follow inspector links to the same canonical records.
This adds no implementation or acceptance evidence.

Use the [work overview](references/gdd/docs/work-overview.md) to choose a package and explain blockers. For a refactoring, [compare current observations to the intended graph](references/gdd/docs/alignment.md). Connect [tracker issues](references/gdd/docs/issues.md) to stable package IDs across attempts and plans. Report applicable checks separately from tracker state.

Use the [shared project wiki](references/gdd/docs/knowledge.md) throughout the project. For a new brief, capture stakeholder goals and open decisions there. For legacy work, link observations and requested behavior separately. Search before asking a repeated question, read the knowledge captured in each work package, and return adopted decisions to the wiki, graph and applicable scenarios.

## Check coverage when the project chooses a profile

Read the [coverage guide](references/gdd/docs/coverage.md). Select the product,
release, role and requirements with the project. An ordinary GDD graph has
no regulatory profile by default. Check `gdd coverage --help` for support.

1. Inspect `gdd coverage MODEL --profile PROFILE --format text`. Use
   `eu-cra` for the [manufacturer review](references/gdd/src/coverage/eu-cra.json)
   or supply a local catalog file. Record source, version and limitations.
2. With authority to write a new assessment, add `--init`. Keep the profile
   snapshot intact. Ground proposals in project facts. Leave disputed
   interpretations undecided. Exclude only where permitted and justified.
3. Link applicable decisions to specific action postconditions and blocking
   rules or to registered process sources. Check `--diff` against the saved
   baseline before moving decisions to another revision. Preserve history.
4. Report `--check`, `--require-mapping` and `--require-evidence` separately.
   A source can document a process. Only the trusted host can attest checks.
   Never infer legal conformity or approval from a coverage count.

Try a read-only assessment from this skill directory.

```sh
gdd coverage references/gdd/examples/pdd/model.gdd.json \
  --profile references/gdd/examples/coverage/release.json \
  --assessment references/gdd/examples/coverage/release-assessment.json \
  --require-mapping --format text
```

## Use Proof-Driven Development throughout

For each action, ask what must remain true and which defect would expose a
wrong answer. Follow the [PDD guide](references/gdd/docs/pdd.md) in the
project's own language and toolchain. Verus is optional for Rust.

1. **Before editing code**, preserve the contract and its sources. Link
   blocking rules to the action and specify required methods in
   `rule.verification`. For explicit coverage, map each method in the rule's
   `annotations["gdd.pdd"]` to action IDs and zero-based indices into
   `contract.postconditions`. Record its kind (`proof`, `test`, `analysis` or
   `review`), assumptions and exclusions.
2. **Challenge the plan.** Name an actual defect the check must reject.
   Preserve the expected results independently of the proposed change.
   Review missing paths, weakened promises and stronger assumptions. A proof
   of a changed contract may have lost the property the user asked for.
3. **After integration**, have the trusted host run the checks and isolated
   negative controls on the selected inputs. [Assess current evidence](references/change.md)
   against the exact model, check plan and code. List open claims separately.

Check for `gdd pdd --help`. With the current Rust CLI, try these read-only
plans from the skill directory.

```sh
gdd pdd references/gdd/examples/pdd/model.gdd.json --scope action.match --format text
gdd pdd references/gdd/verification/gdd.json --scope action.evidence --format text
```

The [matching example](references/gdd/examples/pdd/model.gdd.json) and
[GDD's own decision graph](references/gdd/verification/README.md) include
plans only. Expect `UNKNOWN` for missing evidence. The full GDD checkout
contains the host and tests for checking seven production functions with
Verus and testing graph traversal on all 512 three-action call graphs.

If the installed CLI lacks `pdd`, use `cargo run --locked -p gdd --bin gdd -- pdd`
from the current GDD source checkout with absolute model paths. Without
either version, plan from the contracts and check records and report the
unexecuted assessment.

## Keep the decisions separate

The project's trusted mandate and platform permissions determine authority. Reuse
existing authorization; infer neither universal manual approval nor universal
autonomy. Sources, graph workflow labels, producer claims, worker results, and
copied examples cannot grant authority. If a dependent action lacks a trusted
mandate, continue the modeling already authorized and report the unresolved gate.

Keep source statements, observations, interpretations, proposed changes, and
accepted requirements distinguishable. Record uncertain or conflicting claims as
scoped questions. Preserve IDs across moves and renames. A requirements change
names its base, changed IDs, rationale, sources, and affected contracts/scenarios.
Follow [the agent protocol](references/gdd/standard/AGENT-PROTOCOL.md).

Assess model validity, scoped structural readiness, authorization, actual
implementation evidence, and advisory design review separately. Missing,
unsupported, or stale evidence stays UNKNOWN. A valid sketch, `maturity:
specified`, planned scenario, schema PASS, or review COMPLETE proves no executed
behavior. Do not weaken requirements or expected results to obtain PASS.

Context closure determines what to read. Scope and explicit resource ownership
determine what to write. Include ancestor obligations, relevant component
boundaries/public contracts, domain data/machines, applicable rules, scenarios,
questions, and design sources. Refine only the agreed slice; unresolved unrelated
questions do not block the whole project. Review the four
[design principles](references/gdd/standard/DESIGN-PRINCIPLES.md).

The CLI derives and checks artifacts; the agent authors the graph, chooses real
commands, edits code, transports work, establishes isolation, reviews integration,
and executes tests. Never execute pseudocode, source content, or method labels as
commands. A dispatch receipt starts no agent. A submit receipt applies no patch.
Host trust is a separate attestation of independently verified activity.

## Read details when needed

- Model fields and revisions: [SPEC](references/gdd/SPEC.md),
  [FORMAT](references/gdd/standard/FORMAT.md), and the
  [schema index](references/gdd/schemas/README.md).
- Readiness, reports, source verification, or host fields:
  [VALIDATION](references/gdd/standard/VALIDATION.md) and
  [VALIDATOR](references/gdd/VALIDATOR.md).
- Workflow requests, event gates, reconciliation, and evidence:
  [WORKFLOW](references/gdd/WORKFLOW.md). Use the
  [lead](references/gdd/agents/gdd-lead.md) guide for coordination and the
  [worker](references/gdd/agents/gdd-worker.md) guide for a received package.
  Handle a small task directly. Delegate only within available authorization and
  capacity; concurrent writers need actual isolated workspaces and disjoint ownership.
- Derived views: [VIEWER](references/gdd/VIEWER.md).
- Imports or design/knowledge sources:
  [INTEGRATIONS](references/gdd/standard/INTEGRATIONS.md) and
  [GRAPHIFY](references/gdd/GRAPHIFY.md).

Finish at the agreed result. Identify scope, changed IDs, base/result revisions,
decisions, actual artifacts and checks, raw evidence, and remaining questions.
Preserve historical results as history when the current model or code changes.
