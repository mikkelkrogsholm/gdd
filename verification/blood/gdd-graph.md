<!-- gdd-navigation/0.1 project=project.gdd.blood sha256=93e9f33f8536b4a36c711d423b10cc39af0a97e20a3af165559c18ff07e24c09 -->
# Blood support

Graph navigation for `project.gdd.blood`.

## Nodes

<a name="gdd-node-action.accept"></a>

### `action.accept`

action · Coordinate acceptance.

- [Blood support · Blood support / Coordinate acceptance](<./claims.md#coordinate-acceptance>) · contract (pinned)

<a name="gdd-node-action.calls"></a>

### `action.calls`

action · Check direct calls.

- [Blood support · Blood support / Check direct calls](<./claims.md#check-direct-calls>) · contract (pinned)

<a name="gdd-node-action.capture"></a>

### `action.capture`

action · Capture a revision.

- [Blood support · Blood support / Capture a revision](<./claims.md#capture-a-revision>) · contract (pinned)

<a name="gdd-node-action.tests"></a>

### `action.tests`

action · Verify named tests.

- [Blood support · Blood support / Verify named tests](<./claims.md#verify-named-tests>) · contract (pinned)

<a name="gdd-node-component.blood"></a>

### `component.blood`

component · Interpret host observations for Blood projects.

<a name="gdd-node-rule.accept"></a>

### `rule.accept`

rule · Coordinate acceptance.

<a name="gdd-node-rule.calls"></a>

### `rule.calls`

rule · Check direct calls.

<a name="gdd-node-rule.capture"></a>

### `rule.capture`

rule · Capture a revision.

<a name="gdd-node-rule.tests"></a>

### `rule.tests`

rule · Verify named tests.

<a name="gdd-node-scenario.boundary.accept"></a>

### `scenario.boundary.accept`

scenario · The captured callee changes after acceptance.

<a name="gdd-node-scenario.boundary.calls"></a>

### `scenario.boundary.calls`

scenario · The direct report is empty without full traversal and binding evidence.

<a name="gdd-node-scenario.boundary.capture"></a>

### `scenario.boundary.capture`

scenario · A source or compiler changes after capture.

<a name="gdd-node-scenario.boundary.tests"></a>

### `scenario.boundary.tests`

scenario · Only a cached aggregate or a successful type check remains.

<a name="gdd-node-scenario.normal.accept"></a>

### `scenario.normal.accept`

scenario · Current checks and authority cover the integrated version.

<a name="gdd-node-scenario.normal.calls"></a>

### `scenario.normal.calls`

scenario · The pricing total directly calls the forbidden quote function.

<a name="gdd-node-scenario.normal.capture"></a>

### `scenario.normal.capture`

scenario · The producer and all selected inputs match the reviewed fixture.

<a name="gdd-node-scenario.normal.tests"></a>

### `scenario.normal.tests`

scenario · The greeting and price checks execute on the frozen fixture.

## Edges

<a name="gdd-edge-edge.action.capture.component.blood"></a>

### `edge.action.capture.component.blood`

[`action.capture`](#gdd-node-action.capture) → [`component.blood`](#gdd-node-component.blood) · owned\_by

<a name="gdd-edge-edge.rule.capture.action.capture"></a>

### `edge.rule.capture.action.capture`

[`rule.capture`](#gdd-node-rule.capture) → [`action.capture`](#gdd-node-action.capture) · constrains

<a name="gdd-edge-edge.scenario.normal.capture.action.capture"></a>

### `edge.scenario.normal.capture.action.capture`

[`scenario.normal.capture`](#gdd-node-scenario.normal.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.scenario.normal.capture.rule.capture"></a>

### `edge.scenario.normal.capture.rule.capture`

[`scenario.normal.capture`](#gdd-node-scenario.normal.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.scenario.boundary.capture.action.capture"></a>

### `edge.scenario.boundary.capture.action.capture`

[`scenario.boundary.capture`](#gdd-node-scenario.boundary.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.scenario.boundary.capture.rule.capture"></a>

### `edge.scenario.boundary.capture.rule.capture`

[`scenario.boundary.capture`](#gdd-node-scenario.boundary.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.action.calls.component.blood"></a>

### `edge.action.calls.component.blood`

[`action.calls`](#gdd-node-action.calls) → [`component.blood`](#gdd-node-component.blood) · owned\_by

<a name="gdd-edge-edge.rule.calls.action.calls"></a>

### `edge.rule.calls.action.calls`

[`rule.calls`](#gdd-node-rule.calls) → [`action.calls`](#gdd-node-action.calls) · constrains

<a name="gdd-edge-edge.scenario.normal.calls.action.calls"></a>

### `edge.scenario.normal.calls.action.calls`

[`scenario.normal.calls`](#gdd-node-scenario.normal.calls) → [`action.calls`](#gdd-node-action.calls) · exercises

<a name="gdd-edge-edge.scenario.normal.calls.rule.calls"></a>

### `edge.scenario.normal.calls.rule.calls`

[`scenario.normal.calls`](#gdd-node-scenario.normal.calls) → [`rule.calls`](#gdd-node-rule.calls) · verifies

<a name="gdd-edge-edge.scenario.boundary.calls.action.calls"></a>

### `edge.scenario.boundary.calls.action.calls`

[`scenario.boundary.calls`](#gdd-node-scenario.boundary.calls) → [`action.calls`](#gdd-node-action.calls) · exercises

<a name="gdd-edge-edge.scenario.boundary.calls.rule.calls"></a>

### `edge.scenario.boundary.calls.rule.calls`

[`scenario.boundary.calls`](#gdd-node-scenario.boundary.calls) → [`rule.calls`](#gdd-node-rule.calls) · verifies

<a name="gdd-edge-edge.action.calls.action.capture"></a>

### `edge.action.calls.action.capture`

[`action.calls`](#gdd-node-action.calls) → [`action.capture`](#gdd-node-action.capture) · depends\_on

<a name="gdd-edge-edge.action.tests.component.blood"></a>

### `edge.action.tests.component.blood`

[`action.tests`](#gdd-node-action.tests) → [`component.blood`](#gdd-node-component.blood) · owned\_by

<a name="gdd-edge-edge.rule.tests.action.tests"></a>

### `edge.rule.tests.action.tests`

[`rule.tests`](#gdd-node-rule.tests) → [`action.tests`](#gdd-node-action.tests) · constrains

<a name="gdd-edge-edge.scenario.normal.tests.action.tests"></a>

### `edge.scenario.normal.tests.action.tests`

[`scenario.normal.tests`](#gdd-node-scenario.normal.tests) → [`action.tests`](#gdd-node-action.tests) · exercises

<a name="gdd-edge-edge.scenario.normal.tests.rule.tests"></a>

### `edge.scenario.normal.tests.rule.tests`

[`scenario.normal.tests`](#gdd-node-scenario.normal.tests) → [`rule.tests`](#gdd-node-rule.tests) · verifies

<a name="gdd-edge-edge.scenario.boundary.tests.action.tests"></a>

### `edge.scenario.boundary.tests.action.tests`

[`scenario.boundary.tests`](#gdd-node-scenario.boundary.tests) → [`action.tests`](#gdd-node-action.tests) · exercises

<a name="gdd-edge-edge.scenario.boundary.tests.rule.tests"></a>

### `edge.scenario.boundary.tests.rule.tests`

[`scenario.boundary.tests`](#gdd-node-scenario.boundary.tests) → [`rule.tests`](#gdd-node-rule.tests) · verifies

<a name="gdd-edge-edge.action.tests.action.capture"></a>

### `edge.action.tests.action.capture`

[`action.tests`](#gdd-node-action.tests) → [`action.capture`](#gdd-node-action.capture) · depends\_on

<a name="gdd-edge-edge.action.accept.component.blood"></a>

### `edge.action.accept.component.blood`

[`action.accept`](#gdd-node-action.accept) → [`component.blood`](#gdd-node-component.blood) · owned\_by

<a name="gdd-edge-edge.rule.accept.action.accept"></a>

### `edge.rule.accept.action.accept`

[`rule.accept`](#gdd-node-rule.accept) → [`action.accept`](#gdd-node-action.accept) · constrains

<a name="gdd-edge-edge.scenario.normal.accept.action.accept"></a>

### `edge.scenario.normal.accept.action.accept`

[`scenario.normal.accept`](#gdd-node-scenario.normal.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.scenario.normal.accept.rule.accept"></a>

### `edge.scenario.normal.accept.rule.accept`

[`scenario.normal.accept`](#gdd-node-scenario.normal.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.scenario.boundary.accept.action.accept"></a>

### `edge.scenario.boundary.accept.action.accept`

[`scenario.boundary.accept`](#gdd-node-scenario.boundary.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.scenario.boundary.accept.rule.accept"></a>

### `edge.scenario.boundary.accept.rule.accept`

[`scenario.boundary.accept`](#gdd-node-scenario.boundary.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.action.accept.action.calls"></a>

### `edge.action.accept.action.calls`

[`action.accept`](#gdd-node-action.accept) → [`action.calls`](#gdd-node-action.calls) · depends\_on

<a name="gdd-edge-edge.action.accept.action.tests"></a>

### `edge.action.accept.action.tests`

[`action.accept`](#gdd-node-action.accept) → [`action.tests`](#gdd-node-action.tests) · depends\_on

## Questions
