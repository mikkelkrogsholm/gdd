<!-- gdd-navigation/0.1 project=project.gdd.cli sha256=1315aa44cb5e5aae58f591539302287d692421be9a3ecf7aa8ca664328f90841 -->
# CLI delivery contract

Graph navigation for `project.gdd.cli`.

## Nodes

<a name="gdd-node-action.pdd"></a>

### `action.pdd`

action · Deliver PDD results to a terminal or a structured consumer.

- [CLI delivery contract · CLI delivery contract / Independent challenges](<./claims.md#independent-challenges>) · contract (pinned)

<a name="gdd-node-component.cli"></a>

### `component.cli`

component · CLI delivery contract

<a name="gdd-node-rule.pdd"></a>

### `rule.pdd`

rule · The text route exposes the check revision and the JSON route and strict gate retain their behavior.

<a name="gdd-node-scenario.boundary.pdd"></a>

### `scenario.boundary.pdd`

scenario · The plan has a current check but lacks evidence and the user enables strict mode.

<a name="gdd-node-scenario.normal.pdd"></a>

### `scenario.normal.pdd`

scenario · All reviewed inputs are present.

## Edges

<a name="gdd-edge-edge.exercise.scenario.normal.pdd"></a>

### `edge.exercise.scenario.normal.pdd`

[`scenario.normal.pdd`](#gdd-node-scenario.normal.pdd) → [`action.pdd`](#gdd-node-action.pdd) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.pdd"></a>

### `edge.verify.scenario.normal.pdd`

[`scenario.normal.pdd`](#gdd-node-scenario.normal.pdd) → [`rule.pdd`](#gdd-node-rule.pdd) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.pdd"></a>

### `edge.exercise.scenario.boundary.pdd`

[`scenario.boundary.pdd`](#gdd-node-scenario.boundary.pdd) → [`action.pdd`](#gdd-node-action.pdd) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.pdd"></a>

### `edge.verify.scenario.boundary.pdd`

[`scenario.boundary.pdd`](#gdd-node-scenario.boundary.pdd) → [`rule.pdd`](#gdd-node-rule.pdd) · verifies

<a name="gdd-edge-edge.owner.pdd"></a>

### `edge.owner.pdd`

[`action.pdd`](#gdd-node-action.pdd) → [`component.cli`](#gdd-node-component.cli) · owned\_by

<a name="gdd-edge-edge.constrain.pdd"></a>

### `edge.constrain.pdd`

[`rule.pdd`](#gdd-node-rule.pdd) → [`action.pdd`](#gdd-node-action.pdd) · constrains

## Questions
