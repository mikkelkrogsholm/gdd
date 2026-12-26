<!-- gdd-navigation/0.1 project=project.gdd.workspaces sha256=4bb15ec135a996927a305aa5cda700b10df7d18d8dc64a89a8ee066f13913763 -->
# Workspace contracts

Graph navigation for `project.gdd.workspaces`.

## Nodes

<a name="gdd-node-action.capture"></a>

### `action.capture`

action · Bind graph-local identities to their source snapshot.

- [Workspace contracts · Workspace contracts / Independent challenges](<./claims.md#independent-challenges>) · contract (pinned)

<a name="gdd-node-action.compare"></a>

### `action.compare`

action · Revisit conclusions after a change.

- [Workspace contracts · Workspace contracts / Independent challenges](<./claims.md#independent-challenges>) · contract (pinned)

<a name="gdd-node-action.impact"></a>

### `action.impact`

action · Trace declared consequences across member boundaries.

- [Workspace contracts · Workspace contracts / Independent challenges](<./claims.md#independent-challenges>) · contract (pinned)

<a name="gdd-node-action.slice"></a>

### `action.slice`

action · Retrieve a bounded neighborhood.

- [Workspace contracts · Workspace contracts / Independent challenges](<./claims.md#independent-challenges>) · contract (pinned)

<a name="gdd-node-action.view"></a>

### `action.view`

action · Present connected workspace records in the native viewer.

- [Workspace contracts · Workspace contracts / Independent challenges](<./claims.md#independent-challenges>) · contract (pinned)

<a name="gdd-node-component.workspaces"></a>

### `component.workspaces`

component · Workspace contracts

<a name="gdd-node-rule.capture"></a>

### `rule.capture`

rule · Equal local IDs in different graphs stay distinct. A pinned Git source reads only the selected commit. Every answer names its version.

<a name="gdd-node-rule.compare"></a>

### `rule.compare`

rule · A changed provider or removed dependency reopens affected conclusions. Missing inputs stay unknown. A disconnected stable basis can be distinguished from proof.

<a name="gdd-node-rule.impact"></a>

### `rule.impact`

rule · Forward and reverse closures preserve direction, terminate on cycles and explain every reached consumer, product and associated check.

<a name="gdd-node-rule.slice"></a>

### `rule.slice`

rule · A scoped read succeeds without unrelated payloads. Truncation names its boundary and a changed required object cannot silently pass.

<a name="gdd-node-rule.view"></a>

### `rule.view`

rule · The displayed graph preserves qualified IDs and declared endpoints and distinguishes uncertainty.

<a name="gdd-node-scenario.boundary.capture"></a>

### `scenario.boundary.capture`

scenario · Two independent repositories use the same local ID and one working copy changes after capture.

<a name="gdd-node-scenario.boundary.compare"></a>

### `scenario.boundary.compare`

scenario · A provider changes while a disconnected product retains its inputs.

<a name="gdd-node-scenario.boundary.impact"></a>

### `scenario.boundary.impact`

scenario · A three-member cycle also has a provider with an unrelated consumer.

<a name="gdd-node-scenario.boundary.slice"></a>

### `scenario.boundary.slice`

scenario · A remote member outside a one-hop slice disappears and a selected node is later corrupted.

<a name="gdd-node-scenario.boundary.view"></a>

### `scenario.boundary.view`

scenario · Two graphs have colliding local IDs in the visible slice.

<a name="gdd-node-scenario.normal.capture"></a>

### `scenario.normal.capture`

scenario · All reviewed inputs are present.

<a name="gdd-node-scenario.normal.compare"></a>

### `scenario.normal.compare`

scenario · All reviewed inputs are present.

<a name="gdd-node-scenario.normal.impact"></a>

### `scenario.normal.impact`

scenario · All reviewed inputs are present.

<a name="gdd-node-scenario.normal.slice"></a>

### `scenario.normal.slice`

scenario · All reviewed inputs are present.

<a name="gdd-node-scenario.normal.view"></a>

### `scenario.normal.view`

scenario · All reviewed inputs are present.

## Edges

<a name="gdd-edge-edge.exercise.scenario.normal.capture"></a>

### `edge.exercise.scenario.normal.capture`

[`scenario.normal.capture`](#gdd-node-scenario.normal.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.capture"></a>

### `edge.verify.scenario.normal.capture`

[`scenario.normal.capture`](#gdd-node-scenario.normal.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.capture"></a>

### `edge.exercise.scenario.boundary.capture`

[`scenario.boundary.capture`](#gdd-node-scenario.boundary.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.capture"></a>

### `edge.verify.scenario.boundary.capture`

[`scenario.boundary.capture`](#gdd-node-scenario.boundary.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.owner.capture"></a>

### `edge.owner.capture`

[`action.capture`](#gdd-node-action.capture) → [`component.workspaces`](#gdd-node-component.workspaces) · owned\_by

<a name="gdd-edge-edge.constrain.capture"></a>

### `edge.constrain.capture`

[`rule.capture`](#gdd-node-rule.capture) → [`action.capture`](#gdd-node-action.capture) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.impact"></a>

### `edge.exercise.scenario.normal.impact`

[`scenario.normal.impact`](#gdd-node-scenario.normal.impact) → [`action.impact`](#gdd-node-action.impact) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.impact"></a>

### `edge.verify.scenario.normal.impact`

[`scenario.normal.impact`](#gdd-node-scenario.normal.impact) → [`rule.impact`](#gdd-node-rule.impact) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.impact"></a>

### `edge.exercise.scenario.boundary.impact`

[`scenario.boundary.impact`](#gdd-node-scenario.boundary.impact) → [`action.impact`](#gdd-node-action.impact) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.impact"></a>

### `edge.verify.scenario.boundary.impact`

[`scenario.boundary.impact`](#gdd-node-scenario.boundary.impact) → [`rule.impact`](#gdd-node-rule.impact) · verifies

<a name="gdd-edge-edge.owner.impact"></a>

### `edge.owner.impact`

[`action.impact`](#gdd-node-action.impact) → [`component.workspaces`](#gdd-node-component.workspaces) · owned\_by

<a name="gdd-edge-edge.constrain.impact"></a>

### `edge.constrain.impact`

[`rule.impact`](#gdd-node-rule.impact) → [`action.impact`](#gdd-node-action.impact) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.slice"></a>

### `edge.exercise.scenario.normal.slice`

[`scenario.normal.slice`](#gdd-node-scenario.normal.slice) → [`action.slice`](#gdd-node-action.slice) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.slice"></a>

### `edge.verify.scenario.normal.slice`

[`scenario.normal.slice`](#gdd-node-scenario.normal.slice) → [`rule.slice`](#gdd-node-rule.slice) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.slice"></a>

### `edge.exercise.scenario.boundary.slice`

[`scenario.boundary.slice`](#gdd-node-scenario.boundary.slice) → [`action.slice`](#gdd-node-action.slice) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.slice"></a>

### `edge.verify.scenario.boundary.slice`

[`scenario.boundary.slice`](#gdd-node-scenario.boundary.slice) → [`rule.slice`](#gdd-node-rule.slice) · verifies

<a name="gdd-edge-edge.owner.slice"></a>

### `edge.owner.slice`

[`action.slice`](#gdd-node-action.slice) → [`component.workspaces`](#gdd-node-component.workspaces) · owned\_by

<a name="gdd-edge-edge.constrain.slice"></a>

### `edge.constrain.slice`

[`rule.slice`](#gdd-node-rule.slice) → [`action.slice`](#gdd-node-action.slice) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.compare"></a>

### `edge.exercise.scenario.normal.compare`

[`scenario.normal.compare`](#gdd-node-scenario.normal.compare) → [`action.compare`](#gdd-node-action.compare) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.compare"></a>

### `edge.verify.scenario.normal.compare`

[`scenario.normal.compare`](#gdd-node-scenario.normal.compare) → [`rule.compare`](#gdd-node-rule.compare) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.compare"></a>

### `edge.exercise.scenario.boundary.compare`

[`scenario.boundary.compare`](#gdd-node-scenario.boundary.compare) → [`action.compare`](#gdd-node-action.compare) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.compare"></a>

### `edge.verify.scenario.boundary.compare`

[`scenario.boundary.compare`](#gdd-node-scenario.boundary.compare) → [`rule.compare`](#gdd-node-rule.compare) · verifies

<a name="gdd-edge-edge.owner.compare"></a>

### `edge.owner.compare`

[`action.compare`](#gdd-node-action.compare) → [`component.workspaces`](#gdd-node-component.workspaces) · owned\_by

<a name="gdd-edge-edge.constrain.compare"></a>

### `edge.constrain.compare`

[`rule.compare`](#gdd-node-rule.compare) → [`action.compare`](#gdd-node-action.compare) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.view"></a>

### `edge.exercise.scenario.normal.view`

[`scenario.normal.view`](#gdd-node-scenario.normal.view) → [`action.view`](#gdd-node-action.view) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.view"></a>

### `edge.verify.scenario.normal.view`

[`scenario.normal.view`](#gdd-node-scenario.normal.view) → [`rule.view`](#gdd-node-rule.view) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.view"></a>

### `edge.exercise.scenario.boundary.view`

[`scenario.boundary.view`](#gdd-node-scenario.boundary.view) → [`action.view`](#gdd-node-action.view) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.view"></a>

### `edge.verify.scenario.boundary.view`

[`scenario.boundary.view`](#gdd-node-scenario.boundary.view) → [`rule.view`](#gdd-node-rule.view) · verifies

<a name="gdd-edge-edge.owner.view"></a>

### `edge.owner.view`

[`action.view`](#gdd-node-action.view) → [`component.workspaces`](#gdd-node-component.workspaces) · owned\_by

<a name="gdd-edge-edge.constrain.view"></a>

### `edge.constrain.view`

[`rule.view`](#gdd-node-rule.view) → [`action.view`](#gdd-node-action.view) · constrains

<a name="gdd-edge-edge.view.slice"></a>

### `edge.view.slice`

[`action.view`](#gdd-node-action.view) → [`action.slice`](#gdd-node-action.slice) · depends\_on

<a name="gdd-edge-edge.impact.slice"></a>

### `edge.impact.slice`

[`action.impact`](#gdd-node-action.impact) → [`action.slice`](#gdd-node-action.slice) · depends\_on

<a name="gdd-edge-edge.compare.slice"></a>

### `edge.compare.slice`

[`action.compare`](#gdd-node-action.compare) → [`action.slice`](#gdd-node-action.slice) · depends\_on

<a name="gdd-edge-edge.slice.capture"></a>

### `edge.slice.capture`

[`action.slice`](#gdd-node-action.slice) → [`action.capture`](#gdd-node-action.capture) · depends\_on

## Questions
