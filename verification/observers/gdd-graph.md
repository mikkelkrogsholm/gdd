<!-- gdd-navigation/0.1 project=project.gdd.observers sha256=3fe874e07a1bf07f8f1e7cd9ecdb3e48e8fefbd8b60630b9d61986c97475e878 -->
# Observer conformance

Graph navigation for `project.gdd.observers`.

## Nodes

<a name="gdd-node-action.contract"></a>

### `action.contract`

action · Define the observer contract.

- [Observer conformance · Observer conformance / Define the observer contract](<./claims.md#define-the-observer-contract>) · contract (pinned)

<a name="gdd-node-action.decision"></a>

### `action.decision`

action · Decide a ban.

- [Observer conformance · Observer conformance / Decide a ban](<./claims.md#decide-a-ban>) · contract (pinned)

<a name="gdd-node-action.discovery"></a>

### `action.discovery`

action · Describe supported relations.

- [Observer conformance · Observer conformance / Describe supported relations](<./claims.md#describe-supported-relations>) · contract (pinned)

<a name="gdd-node-action.inputs"></a>

### `action.inputs`

action · Check the inputs.

- [Observer conformance · Observer conformance / Check the inputs](<./claims.md#check-the-inputs>) · contract (pinned)

<a name="gdd-node-action.tools"></a>

### `action.tools`

action · Verify language boundaries.

- [Observer conformance · Observer conformance / Verify language boundaries](<./claims.md#verify-language-boundaries>) · contract (pinned)

<a name="gdd-node-component.observers"></a>

### `component.observers`

component · Use one evidence decision for three distinct observer profiles.

<a name="gdd-node-rule.contract"></a>

### `rule.contract`

rule · Define the observer contract.

<a name="gdd-node-rule.decision"></a>

### `rule.decision`

rule · Decide a ban.

<a name="gdd-node-rule.discovery"></a>

### `rule.discovery`

rule · Describe supported relations.

<a name="gdd-node-rule.inputs"></a>

### `rule.inputs`

rule · Check the inputs.

<a name="gdd-node-rule.tools"></a>

### `rule.tools`

rule · Verify language boundaries.

<a name="gdd-node-scenario.boundary.contract"></a>

### `scenario.boundary.contract`

scenario · A mandatory plan or source is missing.

<a name="gdd-node-scenario.boundary.decision"></a>

### `scenario.boundary.decision`

scenario · No edge was seen under partial coverage.

<a name="gdd-node-scenario.boundary.discovery"></a>

### `scenario.boundary.discovery`

scenario · An unsupported query or missing tool is requested.

<a name="gdd-node-scenario.boundary.inputs"></a>

### `scenario.boundary.inputs`

scenario · An old dependency list accompanies a changed manifest.

<a name="gdd-node-scenario.boundary.tools"></a>

### `scenario.boundary.tools`

scenario · Disconnected packages share a component.

<a name="gdd-node-scenario.normal.contract"></a>

### `scenario.normal.contract`

scenario · Five targeted rules have fresh plans.

<a name="gdd-node-scenario.normal.decision"></a>

### `scenario.normal.decision`

scenario · An independent witness survives unrelated uncertainty.

<a name="gdd-node-scenario.normal.discovery"></a>

### `scenario.normal.discovery`

scenario · All three profiles match help and the portable skill.

<a name="gdd-node-scenario.normal.inputs"></a>

### `scenario.normal.inputs`

scenario · Current inputs agree on the selected relation.

<a name="gdd-node-scenario.normal.tools"></a>

### `scenario.normal.tools`

scenario · A forbidden edge is added and removed.

## Edges

<a name="gdd-edge-edge.action.contract.component.observers"></a>

### `edge.action.contract.component.observers`

[`action.contract`](#gdd-node-action.contract) → [`component.observers`](#gdd-node-component.observers) · owned\_by

<a name="gdd-edge-edge.rule.contract.action.contract"></a>

### `edge.rule.contract.action.contract`

[`rule.contract`](#gdd-node-rule.contract) → [`action.contract`](#gdd-node-action.contract) · constrains

<a name="gdd-edge-edge.scenario.normal.contract.action.contract"></a>

### `edge.scenario.normal.contract.action.contract`

[`scenario.normal.contract`](#gdd-node-scenario.normal.contract) → [`action.contract`](#gdd-node-action.contract) · exercises

<a name="gdd-edge-edge.scenario.normal.contract.rule.contract"></a>

### `edge.scenario.normal.contract.rule.contract`

[`scenario.normal.contract`](#gdd-node-scenario.normal.contract) → [`rule.contract`](#gdd-node-rule.contract) · verifies

<a name="gdd-edge-edge.scenario.boundary.contract.action.contract"></a>

### `edge.scenario.boundary.contract.action.contract`

[`scenario.boundary.contract`](#gdd-node-scenario.boundary.contract) → [`action.contract`](#gdd-node-action.contract) · exercises

<a name="gdd-edge-edge.scenario.boundary.contract.rule.contract"></a>

### `edge.scenario.boundary.contract.rule.contract`

[`scenario.boundary.contract`](#gdd-node-scenario.boundary.contract) → [`rule.contract`](#gdd-node-rule.contract) · verifies

<a name="gdd-edge-edge.action.inputs.component.observers"></a>

### `edge.action.inputs.component.observers`

[`action.inputs`](#gdd-node-action.inputs) → [`component.observers`](#gdd-node-component.observers) · owned\_by

<a name="gdd-edge-edge.rule.inputs.action.inputs"></a>

### `edge.rule.inputs.action.inputs`

[`rule.inputs`](#gdd-node-rule.inputs) → [`action.inputs`](#gdd-node-action.inputs) · constrains

<a name="gdd-edge-edge.scenario.normal.inputs.action.inputs"></a>

### `edge.scenario.normal.inputs.action.inputs`

[`scenario.normal.inputs`](#gdd-node-scenario.normal.inputs) → [`action.inputs`](#gdd-node-action.inputs) · exercises

<a name="gdd-edge-edge.scenario.normal.inputs.rule.inputs"></a>

### `edge.scenario.normal.inputs.rule.inputs`

[`scenario.normal.inputs`](#gdd-node-scenario.normal.inputs) → [`rule.inputs`](#gdd-node-rule.inputs) · verifies

<a name="gdd-edge-edge.scenario.boundary.inputs.action.inputs"></a>

### `edge.scenario.boundary.inputs.action.inputs`

[`scenario.boundary.inputs`](#gdd-node-scenario.boundary.inputs) → [`action.inputs`](#gdd-node-action.inputs) · exercises

<a name="gdd-edge-edge.scenario.boundary.inputs.rule.inputs"></a>

### `edge.scenario.boundary.inputs.rule.inputs`

[`scenario.boundary.inputs`](#gdd-node-scenario.boundary.inputs) → [`rule.inputs`](#gdd-node-rule.inputs) · verifies

<a name="gdd-edge-edge.dep.inputs"></a>

### `edge.dep.inputs`

[`action.inputs`](#gdd-node-action.inputs) → [`action.contract`](#gdd-node-action.contract) · depends\_on

<a name="gdd-edge-edge.action.decision.component.observers"></a>

### `edge.action.decision.component.observers`

[`action.decision`](#gdd-node-action.decision) → [`component.observers`](#gdd-node-component.observers) · owned\_by

<a name="gdd-edge-edge.rule.decision.action.decision"></a>

### `edge.rule.decision.action.decision`

[`rule.decision`](#gdd-node-rule.decision) → [`action.decision`](#gdd-node-action.decision) · constrains

<a name="gdd-edge-edge.scenario.normal.decision.action.decision"></a>

### `edge.scenario.normal.decision.action.decision`

[`scenario.normal.decision`](#gdd-node-scenario.normal.decision) → [`action.decision`](#gdd-node-action.decision) · exercises

<a name="gdd-edge-edge.scenario.normal.decision.rule.decision"></a>

### `edge.scenario.normal.decision.rule.decision`

[`scenario.normal.decision`](#gdd-node-scenario.normal.decision) → [`rule.decision`](#gdd-node-rule.decision) · verifies

<a name="gdd-edge-edge.scenario.boundary.decision.action.decision"></a>

### `edge.scenario.boundary.decision.action.decision`

[`scenario.boundary.decision`](#gdd-node-scenario.boundary.decision) → [`action.decision`](#gdd-node-action.decision) · exercises

<a name="gdd-edge-edge.scenario.boundary.decision.rule.decision"></a>

### `edge.scenario.boundary.decision.rule.decision`

[`scenario.boundary.decision`](#gdd-node-scenario.boundary.decision) → [`rule.decision`](#gdd-node-rule.decision) · verifies

<a name="gdd-edge-edge.dep.decision"></a>

### `edge.dep.decision`

[`action.decision`](#gdd-node-action.decision) → [`action.inputs`](#gdd-node-action.inputs) · depends\_on

<a name="gdd-edge-edge.action.tools.component.observers"></a>

### `edge.action.tools.component.observers`

[`action.tools`](#gdd-node-action.tools) → [`component.observers`](#gdd-node-component.observers) · owned\_by

<a name="gdd-edge-edge.rule.tools.action.tools"></a>

### `edge.rule.tools.action.tools`

[`rule.tools`](#gdd-node-rule.tools) → [`action.tools`](#gdd-node-action.tools) · constrains

<a name="gdd-edge-edge.scenario.normal.tools.action.tools"></a>

### `edge.scenario.normal.tools.action.tools`

[`scenario.normal.tools`](#gdd-node-scenario.normal.tools) → [`action.tools`](#gdd-node-action.tools) · exercises

<a name="gdd-edge-edge.scenario.normal.tools.rule.tools"></a>

### `edge.scenario.normal.tools.rule.tools`

[`scenario.normal.tools`](#gdd-node-scenario.normal.tools) → [`rule.tools`](#gdd-node-rule.tools) · verifies

<a name="gdd-edge-edge.scenario.boundary.tools.action.tools"></a>

### `edge.scenario.boundary.tools.action.tools`

[`scenario.boundary.tools`](#gdd-node-scenario.boundary.tools) → [`action.tools`](#gdd-node-action.tools) · exercises

<a name="gdd-edge-edge.scenario.boundary.tools.rule.tools"></a>

### `edge.scenario.boundary.tools.rule.tools`

[`scenario.boundary.tools`](#gdd-node-scenario.boundary.tools) → [`rule.tools`](#gdd-node-rule.tools) · verifies

<a name="gdd-edge-edge.dep.tools"></a>

### `edge.dep.tools`

[`action.tools`](#gdd-node-action.tools) → [`action.decision`](#gdd-node-action.decision) · depends\_on

<a name="gdd-edge-edge.action.discovery.component.observers"></a>

### `edge.action.discovery.component.observers`

[`action.discovery`](#gdd-node-action.discovery) → [`component.observers`](#gdd-node-component.observers) · owned\_by

<a name="gdd-edge-edge.rule.discovery.action.discovery"></a>

### `edge.rule.discovery.action.discovery`

[`rule.discovery`](#gdd-node-rule.discovery) → [`action.discovery`](#gdd-node-action.discovery) · constrains

<a name="gdd-edge-edge.scenario.normal.discovery.action.discovery"></a>

### `edge.scenario.normal.discovery.action.discovery`

[`scenario.normal.discovery`](#gdd-node-scenario.normal.discovery) → [`action.discovery`](#gdd-node-action.discovery) · exercises

<a name="gdd-edge-edge.scenario.normal.discovery.rule.discovery"></a>

### `edge.scenario.normal.discovery.rule.discovery`

[`scenario.normal.discovery`](#gdd-node-scenario.normal.discovery) → [`rule.discovery`](#gdd-node-rule.discovery) · verifies

<a name="gdd-edge-edge.scenario.boundary.discovery.action.discovery"></a>

### `edge.scenario.boundary.discovery.action.discovery`

[`scenario.boundary.discovery`](#gdd-node-scenario.boundary.discovery) → [`action.discovery`](#gdd-node-action.discovery) · exercises

<a name="gdd-edge-edge.scenario.boundary.discovery.rule.discovery"></a>

### `edge.scenario.boundary.discovery.rule.discovery`

[`scenario.boundary.discovery`](#gdd-node-scenario.boundary.discovery) → [`rule.discovery`](#gdd-node-rule.discovery) · verifies

<a name="gdd-edge-edge.dep.discovery"></a>

### `edge.dep.discovery`

[`action.discovery`](#gdd-node-action.discovery) → [`action.tools`](#gdd-node-action.tools) · depends\_on

## Questions
