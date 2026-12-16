<!-- gdd-navigation/0.1 project=project.gdd sha256=f6f2a667d427529d65c4e9cd7074aa74cf5cd87353b4eb0d8c96c12c7a65c684 -->
# GDD decision checks

Graph navigation for `project.gdd`.

## Nodes

<a name="gdd-node-action.authority"></a>

### `action.authority`

action · Resolve applicability, explicit rejection and approval for a known request.

- [GDD decision contracts · GDD decision contracts / Authorization](<./wiki/decisions.md#authorization>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.conflict"></a>

### `action.conflict`

action · Classify a pair of write declarations.

- [GDD decision contracts · GDD decision contracts / Parallel writes](<./wiki/decisions.md#parallel-writes>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.evidence"></a>

### `action.evidence`

action · Decide whether an observed result applies to this implementation.

- [GDD decision contracts · GDD decision contracts / Current evidence](<./wiki/decisions.md#current-evidence>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.gate"></a>

### `action.gate`

action · Combine verdicts for a selected implementation and return a process status.

- [GDD decision contracts · GDD decision contracts / Strict evidence gate](<./wiki/decisions.md#strict-evidence-gate>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.impact"></a>

### `action.impact`

action · Trace declared callers and the dependencies needed to read a change.

- [GDD decision contracts · GDD decision contracts / Dependency checks](<./wiki/decisions.md#dependency-checks>) · contract (pinned), provenance (pinned)

<a name="gdd-node-component.decisions"></a>

### `component.decisions`

component · GDD validation and workflow decisions.

<a name="gdd-node-rule.kernel"></a>

### `rule.kernel`

rule · Decision functions obey their contracts for all typed inputs.

- [GDD decision contracts · GDD decision contracts](<./wiki/decisions.md#gdd-decision-contracts>) · provenance (pinned)

<a name="gdd-node-rule.routes"></a>

### `rule.routes`

rule · Independent expectations must agree with the integrated Rust decisions and their callers.

- [GDD decision contracts · GDD decision contracts](<./wiki/decisions.md#gdd-decision-contracts>) · provenance (pinned)

<a name="gdd-node-scenario.authority"></a>

### `scenario.authority`

scenario · An applicable rejection must prevent a grant even with an approval and a standing mandate.

- [GDD decision contracts · GDD decision contracts / Authorization](<./wiki/decisions.md#authorization>) · provenance (pinned)

<a name="gdd-node-scenario.conflict"></a>

### `scenario.conflict`

scenario · Two unordered writers in one workspace conflict even if they declare different files.

- [GDD decision contracts · GDD decision contracts / Parallel writes](<./wiki/decisions.md#parallel-writes>) · provenance (pinned)

<a name="gdd-node-scenario.evidence"></a>

### `scenario.evidence`

scenario · Reusing a successful receipt after changing the implementation or immutable check plan must give unknown.

- [GDD decision contracts · GDD decision contracts / Current evidence](<./wiki/decisions.md#current-evidence>) · provenance (pinned)

<a name="gdd-node-scenario.gate"></a>

### `scenario.gate`

scenario · A failing method and an unknown method in either order must give failure. An empty set must give unknown.

- [GDD decision contracts · GDD decision contracts / Strict evidence gate](<./wiki/decisions.md#strict-evidence-gate>) · provenance (pinned)

<a name="gdd-node-scenario.impact"></a>

### `scenario.impact`

scenario · A three-action chain with a back edge must preserve the transitive caller and terminate.

- [GDD decision contracts · GDD decision contracts / Dependency checks](<./wiki/decisions.md#dependency-checks>) · provenance (pinned)

<a name="gdd-node-scenario.normal.authority"></a>

### `scenario.normal.authority`

scenario · A current standing mandate with permitted scope and actor and no rejection.

<a name="gdd-node-scenario.normal.conflict"></a>

### `scenario.normal.conflict`

scenario · Two distinct writers with separate workspaces and disjoint resources.

<a name="gdd-node-scenario.normal.evidence"></a>

### `scenario.normal.evidence`

scenario · A trusted passing result for the exact revision with full coverage.

<a name="gdd-node-scenario.normal.gate"></a>

### `scenario.normal.gate`

scenario · A ready model with one mapped passing method and no gaps.

<a name="gdd-node-scenario.normal.impact"></a>

### `scenario.normal.impact`

scenario · One action calls a second action.

## Edges

<a name="gdd-edge-edge.normal.gate"></a>

### `edge.normal.gate`

[`scenario.normal.gate`](#gdd-node-scenario.normal.gate) → [`action.gate`](#gdd-node-action.gate) · exercises

<a name="gdd-edge-edge.owner.gate"></a>

### `edge.owner.gate`

[`action.gate`](#gdd-node-action.gate) → [`component.decisions`](#gdd-node-component.decisions) · owned\_by

<a name="gdd-edge-edge.exercise.gate"></a>

### `edge.exercise.gate`

[`scenario.gate`](#gdd-node-scenario.gate) → [`action.gate`](#gdd-node-action.gate) · exercises

<a name="gdd-edge-edge.normal.evidence"></a>

### `edge.normal.evidence`

[`scenario.normal.evidence`](#gdd-node-scenario.normal.evidence) → [`action.evidence`](#gdd-node-action.evidence) · exercises

<a name="gdd-edge-edge.owner.evidence"></a>

### `edge.owner.evidence`

[`action.evidence`](#gdd-node-action.evidence) → [`component.decisions`](#gdd-node-component.decisions) · owned\_by

<a name="gdd-edge-edge.exercise.evidence"></a>

### `edge.exercise.evidence`

[`scenario.evidence`](#gdd-node-scenario.evidence) → [`action.evidence`](#gdd-node-action.evidence) · exercises

<a name="gdd-edge-edge.normal.authority"></a>

### `edge.normal.authority`

[`scenario.normal.authority`](#gdd-node-scenario.normal.authority) → [`action.authority`](#gdd-node-action.authority) · exercises

<a name="gdd-edge-edge.owner.authority"></a>

### `edge.owner.authority`

[`action.authority`](#gdd-node-action.authority) → [`component.decisions`](#gdd-node-component.decisions) · owned\_by

<a name="gdd-edge-edge.exercise.authority"></a>

### `edge.exercise.authority`

[`scenario.authority`](#gdd-node-scenario.authority) → [`action.authority`](#gdd-node-action.authority) · exercises

<a name="gdd-edge-edge.normal.conflict"></a>

### `edge.normal.conflict`

[`scenario.normal.conflict`](#gdd-node-scenario.normal.conflict) → [`action.conflict`](#gdd-node-action.conflict) · exercises

<a name="gdd-edge-edge.owner.conflict"></a>

### `edge.owner.conflict`

[`action.conflict`](#gdd-node-action.conflict) → [`component.decisions`](#gdd-node-component.decisions) · owned\_by

<a name="gdd-edge-edge.exercise.conflict"></a>

### `edge.exercise.conflict`

[`scenario.conflict`](#gdd-node-scenario.conflict) → [`action.conflict`](#gdd-node-action.conflict) · exercises

<a name="gdd-edge-edge.normal.impact"></a>

### `edge.normal.impact`

[`scenario.normal.impact`](#gdd-node-scenario.normal.impact) → [`action.impact`](#gdd-node-action.impact) · exercises

<a name="gdd-edge-edge.owner.impact"></a>

### `edge.owner.impact`

[`action.impact`](#gdd-node-action.impact) → [`component.decisions`](#gdd-node-component.decisions) · owned\_by

<a name="gdd-edge-edge.exercise.impact"></a>

### `edge.exercise.impact`

[`scenario.impact`](#gdd-node-scenario.impact) → [`action.impact`](#gdd-node-action.impact) · exercises

<a name="gdd-edge-edge.assess"></a>

### `edge.assess`

[`action.gate`](#gdd-node-action.gate) → [`action.evidence`](#gdd-node-action.evidence) · calls

<a name="gdd-edge-edge.kernel.gate"></a>

### `edge.kernel.gate`

[`rule.kernel`](#gdd-node-rule.kernel) → [`action.gate`](#gdd-node-action.gate) · constrains

<a name="gdd-edge-edge.normal.kernel.gate"></a>

### `edge.normal.kernel.gate`

[`scenario.normal.gate`](#gdd-node-scenario.normal.gate) → [`rule.kernel`](#gdd-node-rule.kernel) · verifies

<a name="gdd-edge-edge.check.kernel.gate"></a>

### `edge.check.kernel.gate`

[`scenario.gate`](#gdd-node-scenario.gate) → [`rule.kernel`](#gdd-node-rule.kernel) · verifies

<a name="gdd-edge-edge.kernel.evidence"></a>

### `edge.kernel.evidence`

[`rule.kernel`](#gdd-node-rule.kernel) → [`action.evidence`](#gdd-node-action.evidence) · constrains

<a name="gdd-edge-edge.normal.kernel.evidence"></a>

### `edge.normal.kernel.evidence`

[`scenario.normal.evidence`](#gdd-node-scenario.normal.evidence) → [`rule.kernel`](#gdd-node-rule.kernel) · verifies

<a name="gdd-edge-edge.check.kernel.evidence"></a>

### `edge.check.kernel.evidence`

[`scenario.evidence`](#gdd-node-scenario.evidence) → [`rule.kernel`](#gdd-node-rule.kernel) · verifies

<a name="gdd-edge-edge.kernel.authority"></a>

### `edge.kernel.authority`

[`rule.kernel`](#gdd-node-rule.kernel) → [`action.authority`](#gdd-node-action.authority) · constrains

<a name="gdd-edge-edge.normal.kernel.authority"></a>

### `edge.normal.kernel.authority`

[`scenario.normal.authority`](#gdd-node-scenario.normal.authority) → [`rule.kernel`](#gdd-node-rule.kernel) · verifies

<a name="gdd-edge-edge.check.kernel.authority"></a>

### `edge.check.kernel.authority`

[`scenario.authority`](#gdd-node-scenario.authority) → [`rule.kernel`](#gdd-node-rule.kernel) · verifies

<a name="gdd-edge-edge.kernel.conflict"></a>

### `edge.kernel.conflict`

[`rule.kernel`](#gdd-node-rule.kernel) → [`action.conflict`](#gdd-node-action.conflict) · constrains

<a name="gdd-edge-edge.normal.kernel.conflict"></a>

### `edge.normal.kernel.conflict`

[`scenario.normal.conflict`](#gdd-node-scenario.normal.conflict) → [`rule.kernel`](#gdd-node-rule.kernel) · verifies

<a name="gdd-edge-edge.check.kernel.conflict"></a>

### `edge.check.kernel.conflict`

[`scenario.conflict`](#gdd-node-scenario.conflict) → [`rule.kernel`](#gdd-node-rule.kernel) · verifies

<a name="gdd-edge-edge.routes.gate"></a>

### `edge.routes.gate`

[`rule.routes`](#gdd-node-rule.routes) → [`action.gate`](#gdd-node-action.gate) · constrains

<a name="gdd-edge-edge.normal.routes.gate"></a>

### `edge.normal.routes.gate`

[`scenario.normal.gate`](#gdd-node-scenario.normal.gate) → [`rule.routes`](#gdd-node-rule.routes) · verifies

<a name="gdd-edge-edge.check.routes.gate"></a>

### `edge.check.routes.gate`

[`scenario.gate`](#gdd-node-scenario.gate) → [`rule.routes`](#gdd-node-rule.routes) · verifies

<a name="gdd-edge-edge.routes.evidence"></a>

### `edge.routes.evidence`

[`rule.routes`](#gdd-node-rule.routes) → [`action.evidence`](#gdd-node-action.evidence) · constrains

<a name="gdd-edge-edge.normal.routes.evidence"></a>

### `edge.normal.routes.evidence`

[`scenario.normal.evidence`](#gdd-node-scenario.normal.evidence) → [`rule.routes`](#gdd-node-rule.routes) · verifies

<a name="gdd-edge-edge.check.routes.evidence"></a>

### `edge.check.routes.evidence`

[`scenario.evidence`](#gdd-node-scenario.evidence) → [`rule.routes`](#gdd-node-rule.routes) · verifies

<a name="gdd-edge-edge.routes.authority"></a>

### `edge.routes.authority`

[`rule.routes`](#gdd-node-rule.routes) → [`action.authority`](#gdd-node-action.authority) · constrains

<a name="gdd-edge-edge.normal.routes.authority"></a>

### `edge.normal.routes.authority`

[`scenario.normal.authority`](#gdd-node-scenario.normal.authority) → [`rule.routes`](#gdd-node-rule.routes) · verifies

<a name="gdd-edge-edge.check.routes.authority"></a>

### `edge.check.routes.authority`

[`scenario.authority`](#gdd-node-scenario.authority) → [`rule.routes`](#gdd-node-rule.routes) · verifies

<a name="gdd-edge-edge.routes.conflict"></a>

### `edge.routes.conflict`

[`rule.routes`](#gdd-node-rule.routes) → [`action.conflict`](#gdd-node-action.conflict) · constrains

<a name="gdd-edge-edge.normal.routes.conflict"></a>

### `edge.normal.routes.conflict`

[`scenario.normal.conflict`](#gdd-node-scenario.normal.conflict) → [`rule.routes`](#gdd-node-rule.routes) · verifies

<a name="gdd-edge-edge.check.routes.conflict"></a>

### `edge.check.routes.conflict`

[`scenario.conflict`](#gdd-node-scenario.conflict) → [`rule.routes`](#gdd-node-rule.routes) · verifies

<a name="gdd-edge-edge.routes.impact"></a>

### `edge.routes.impact`

[`rule.routes`](#gdd-node-rule.routes) → [`action.impact`](#gdd-node-action.impact) · constrains

<a name="gdd-edge-edge.normal.routes.impact"></a>

### `edge.normal.routes.impact`

[`scenario.normal.impact`](#gdd-node-scenario.normal.impact) → [`rule.routes`](#gdd-node-rule.routes) · verifies

<a name="gdd-edge-edge.check.routes.impact"></a>

### `edge.check.routes.impact`

[`scenario.impact`](#gdd-node-scenario.impact) → [`rule.routes`](#gdd-node-rule.routes) · verifies

## Questions
