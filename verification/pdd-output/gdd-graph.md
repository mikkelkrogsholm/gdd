<!-- gdd-navigation/0.1 project=project.gdd.pdd_output sha256=df5ddc87a119216dc9db6ce207976226a5cc2817836e90c8f6fd8fe84c43d908 -->
# PDD report contract

Graph navigation for `project.gdd.pdd_output`.

## Nodes

<a name="gdd-node-action.render"></a>

### `action.render`

action · Render PDD obligations for a human reader.

- [PDD report contract · PDD report contract / Independent challenges](<./claims.md#independent-challenges>) · contract (pinned)

<a name="gdd-node-component.pdd_output"></a>

### `component.pdd_output`

component · PDD report contract

<a name="gdd-node-rule.render"></a>

### `rule.render`

rule · Text identifies each selected check by its ID and immutable revision. Missing selections remain unresolved.

<a name="gdd-node-scenario.boundary.render"></a>

### `scenario.boundary.render`

scenario · Two plans with the same ID have different revisions.

<a name="gdd-node-scenario.normal.render"></a>

### `scenario.normal.render`

scenario · All reviewed inputs are present.

## Edges

<a name="gdd-edge-edge.exercise.scenario.normal.render"></a>

### `edge.exercise.scenario.normal.render`

[`scenario.normal.render`](#gdd-node-scenario.normal.render) → [`action.render`](#gdd-node-action.render) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.render"></a>

### `edge.verify.scenario.normal.render`

[`scenario.normal.render`](#gdd-node-scenario.normal.render) → [`rule.render`](#gdd-node-rule.render) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.render"></a>

### `edge.exercise.scenario.boundary.render`

[`scenario.boundary.render`](#gdd-node-scenario.boundary.render) → [`action.render`](#gdd-node-action.render) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.render"></a>

### `edge.verify.scenario.boundary.render`

[`scenario.boundary.render`](#gdd-node-scenario.boundary.render) → [`rule.render`](#gdd-node-rule.render) · verifies

<a name="gdd-edge-edge.owner.render"></a>

### `edge.owner.render`

[`action.render`](#gdd-node-action.render) → [`component.pdd_output`](#gdd-node-component.pdd_output) · owned\_by

<a name="gdd-edge-edge.constrain.render"></a>

### `edge.constrain.render`

[`rule.render`](#gdd-node-rule.render) → [`action.render`](#gdd-node-action.render) · constrains

## Questions
