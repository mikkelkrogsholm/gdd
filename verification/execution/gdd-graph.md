<!-- gdd-navigation/0.1 project=project.gdd.execution sha256=2f39600eea9b137825949e326e24ef9ba71a916d681c7299d50d47059a335ac8 -->
# Focused execution with Docker Agent

Graph navigation for `project.gdd.execution`.

## Nodes

<a name="gdd-node-action.advance"></a>

### `action.advance`

action · Reassess the integrated result and continue within the approved objective.

- [Focused execution · Focused execution / Progress](<./claims.md#progress>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.brief"></a>

### `action.brief`

action · Project the minimum mandatory context within a byte limit.

- [Focused execution · Focused execution / Brief](<./claims.md#brief>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.dispatch"></a>

### `action.dispatch`

action · Authorize one Docker Agent invocation for a committed attempt.

- [Focused execution · Focused execution / Dispatch](<./claims.md#dispatch>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.mandate"></a>

### `action.mandate`

action · Bind the approved objective and priority to one run and verified plan.

- [Focused execution · Focused execution / Mandate](<./claims.md#mandate>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.next"></a>

### `action.next`

action · Select the next eligible package from the current journal.

- [Focused execution · Focused execution / Selection](<./claims.md#selection>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.reserve"></a>

### `action.reserve`

action · Check the shared allowance before granting a worker attempt.

- [Focused execution · Focused execution / Reservation](<./claims.md#reservation>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.settle"></a>

### `action.settle`

action · Interpret Docker Agent termination and usage independently of the exit code.

- [Focused execution · Focused execution / Settlement](<./claims.md#settlement>) · contract (pinned), provenance (pinned)

<a name="gdd-node-component.docker"></a>

### `component.docker`

component · Specify the Docker Agent launch and result boundary.

<a name="gdd-node-component.host"></a>

### `component.host`

component · Account for attempts and decide if the next package may proceed.

<a name="gdd-node-component.lead"></a>

### `component.lead`

component · Keep each assignment within the agreed objective and prepare its next brief.

<a name="gdd-node-rule.advance"></a>

### `rule.advance`

rule · Only a reviewed integration releases dependents. Current authorization and PDD evidence are necessary for final acceptance.

<a name="gdd-node-rule.brief"></a>

### `rule.brief`

rule · The brief preserves target contracts, scope, revision, verification requirements, deliverables and a reference to the full packet.

<a name="gdd-node-rule.dispatch"></a>

### `rule.dispatch`

rule · Only a fresh authorized dispatch can start the selected worker in its assigned workspace.

<a name="gdd-node-rule.mandate"></a>

### `rule.mandate`

rule · The host accepts only the pinned scope, predecessor set and worker policy.

<a name="gdd-node-rule.next"></a>

### `rule.next`

rule · Select a ready package in approved order only after all required integrations and write isolation checks.

<a name="gdd-node-rule.reserve"></a>

### `rule.reserve`

rule · Reservations, actual spend, deadlines and attempts survive a restart and include delegated work.

<a name="gdd-node-rule.settle"></a>

### `rule.settle`

rule · Reconcile usage and stop signals before a result can be submitted. Missing or contradictory observations require review.

<a name="gdd-node-scenario.boundary.advance"></a>

### `scenario.boundary.advance`

scenario · A duplicate failure gets a new summary or a prior result no longer matches the code.

<a name="gdd-node-scenario.boundary.brief"></a>

### `scenario.boundary.brief`

scenario · The required control does not fit by one byte.

<a name="gdd-node-scenario.boundary.dispatch"></a>

### `scenario.boundary.dispatch`

scenario · The host restarts after launch but before receiving a result.

<a name="gdd-node-scenario.boundary.mandate"></a>

### `scenario.boundary.mandate`

scenario · A worker appends an unapproved repair or a package loses its prerequisite.

<a name="gdd-node-scenario.boundary.next"></a>

### `scenario.boundary.next`

scenario · Quote depends on two packages and only one has integrated.

<a name="gdd-node-scenario.boundary.reserve"></a>

### `scenario.boundary.reserve`

scenario · Two workers request 60 each from a shared 100.

<a name="gdd-node-scenario.boundary.settle"></a>

### `scenario.boundary.settle`

scenario · The process exits zero with a budget stop or a final turn exceeds its allowance.

<a name="gdd-node-scenario.concurrent.dispatch"></a>

### `scenario.concurrent.dispatch`

scenario · A worker is still writing after a coordinator timeout.

<a name="gdd-node-scenario.concurrent.next"></a>

### `scenario.concurrent.next`

scenario · Two schedulers read the same available package and journal revision.

<a name="gdd-node-scenario.concurrent.reserve"></a>

### `scenario.concurrent.reserve`

scenario · Two processes both read 100 remaining and request 60.

<a name="gdd-node-scenario.normal.advance"></a>

### `scenario.normal.advance`

scenario · Both arithmetic packages pass independent review and integrate.

<a name="gdd-node-scenario.normal.brief"></a>

### `scenario.normal.brief`

scenario · A single target has twenty context nodes.

<a name="gdd-node-scenario.normal.dispatch"></a>

### `scenario.normal.dispatch`

scenario · The host records a fresh attempt and an approved isolated directory.

<a name="gdd-node-scenario.normal.mandate"></a>

### `scenario.normal.mandate`

scenario · The lead approves discount before tax under a shared allowance.

<a name="gdd-node-scenario.normal.next"></a>

### `scenario.normal.next`

scenario · Discount stops while tax is ready.

<a name="gdd-node-scenario.normal.reserve"></a>

### `scenario.normal.reserve`

scenario · One reservation of 60 settles at 45 from an allowance of 100.

<a name="gdd-node-scenario.normal.settle"></a>

### `scenario.normal.settle`

scenario · The current worker returns a complete stream with accountable usage and an in-scope patch.

## Edges

<a name="gdd-edge-edge.exercise.scenario.normal.mandate"></a>

### `edge.exercise.scenario.normal.mandate`

[`scenario.normal.mandate`](#gdd-node-scenario.normal.mandate) → [`action.mandate`](#gdd-node-action.mandate) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.mandate"></a>

### `edge.verify.scenario.normal.mandate`

[`scenario.normal.mandate`](#gdd-node-scenario.normal.mandate) → [`rule.mandate`](#gdd-node-rule.mandate) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.mandate"></a>

### `edge.exercise.scenario.boundary.mandate`

[`scenario.boundary.mandate`](#gdd-node-scenario.boundary.mandate) → [`action.mandate`](#gdd-node-action.mandate) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.mandate"></a>

### `edge.verify.scenario.boundary.mandate`

[`scenario.boundary.mandate`](#gdd-node-scenario.boundary.mandate) → [`rule.mandate`](#gdd-node-rule.mandate) · verifies

<a name="gdd-edge-edge.owner.mandate"></a>

### `edge.owner.mandate`

[`action.mandate`](#gdd-node-action.mandate) → [`component.lead`](#gdd-node-component.lead) · owned\_by

<a name="gdd-edge-edge.constrain.mandate"></a>

### `edge.constrain.mandate`

[`rule.mandate`](#gdd-node-rule.mandate) → [`action.mandate`](#gdd-node-action.mandate) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.next"></a>

### `edge.exercise.scenario.normal.next`

[`scenario.normal.next`](#gdd-node-scenario.normal.next) → [`action.next`](#gdd-node-action.next) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.next"></a>

### `edge.verify.scenario.normal.next`

[`scenario.normal.next`](#gdd-node-scenario.normal.next) → [`rule.next`](#gdd-node-rule.next) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.next"></a>

### `edge.exercise.scenario.boundary.next`

[`scenario.boundary.next`](#gdd-node-scenario.boundary.next) → [`action.next`](#gdd-node-action.next) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.next"></a>

### `edge.verify.scenario.boundary.next`

[`scenario.boundary.next`](#gdd-node-scenario.boundary.next) → [`rule.next`](#gdd-node-rule.next) · verifies

<a name="gdd-edge-edge.exercise.scenario.concurrent.next"></a>

### `edge.exercise.scenario.concurrent.next`

[`scenario.concurrent.next`](#gdd-node-scenario.concurrent.next) → [`action.next`](#gdd-node-action.next) · exercises

<a name="gdd-edge-edge.verify.scenario.concurrent.next"></a>

### `edge.verify.scenario.concurrent.next`

[`scenario.concurrent.next`](#gdd-node-scenario.concurrent.next) → [`rule.next`](#gdd-node-rule.next) · verifies

<a name="gdd-edge-edge.owner.next"></a>

### `edge.owner.next`

[`action.next`](#gdd-node-action.next) → [`component.lead`](#gdd-node-component.lead) · owned\_by

<a name="gdd-edge-edge.constrain.next"></a>

### `edge.constrain.next`

[`rule.next`](#gdd-node-rule.next) → [`action.next`](#gdd-node-action.next) · constrains

<a name="gdd-edge-edge.next.mandate"></a>

### `edge.next.mandate`

[`action.next`](#gdd-node-action.next) → [`action.mandate`](#gdd-node-action.mandate) · depends\_on

<a name="gdd-edge-edge.exercise.scenario.normal.brief"></a>

### `edge.exercise.scenario.normal.brief`

[`scenario.normal.brief`](#gdd-node-scenario.normal.brief) → [`action.brief`](#gdd-node-action.brief) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.brief"></a>

### `edge.verify.scenario.normal.brief`

[`scenario.normal.brief`](#gdd-node-scenario.normal.brief) → [`rule.brief`](#gdd-node-rule.brief) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.brief"></a>

### `edge.exercise.scenario.boundary.brief`

[`scenario.boundary.brief`](#gdd-node-scenario.boundary.brief) → [`action.brief`](#gdd-node-action.brief) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.brief"></a>

### `edge.verify.scenario.boundary.brief`

[`scenario.boundary.brief`](#gdd-node-scenario.boundary.brief) → [`rule.brief`](#gdd-node-rule.brief) · verifies

<a name="gdd-edge-edge.owner.brief"></a>

### `edge.owner.brief`

[`action.brief`](#gdd-node-action.brief) → [`component.lead`](#gdd-node-component.lead) · owned\_by

<a name="gdd-edge-edge.constrain.brief"></a>

### `edge.constrain.brief`

[`rule.brief`](#gdd-node-rule.brief) → [`action.brief`](#gdd-node-action.brief) · constrains

<a name="gdd-edge-edge.brief.next"></a>

### `edge.brief.next`

[`action.brief`](#gdd-node-action.brief) → [`action.next`](#gdd-node-action.next) · depends\_on

<a name="gdd-edge-edge.exercise.scenario.normal.reserve"></a>

### `edge.exercise.scenario.normal.reserve`

[`scenario.normal.reserve`](#gdd-node-scenario.normal.reserve) → [`action.reserve`](#gdd-node-action.reserve) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.reserve"></a>

### `edge.verify.scenario.normal.reserve`

[`scenario.normal.reserve`](#gdd-node-scenario.normal.reserve) → [`rule.reserve`](#gdd-node-rule.reserve) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.reserve"></a>

### `edge.exercise.scenario.boundary.reserve`

[`scenario.boundary.reserve`](#gdd-node-scenario.boundary.reserve) → [`action.reserve`](#gdd-node-action.reserve) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.reserve"></a>

### `edge.verify.scenario.boundary.reserve`

[`scenario.boundary.reserve`](#gdd-node-scenario.boundary.reserve) → [`rule.reserve`](#gdd-node-rule.reserve) · verifies

<a name="gdd-edge-edge.exercise.scenario.concurrent.reserve"></a>

### `edge.exercise.scenario.concurrent.reserve`

[`scenario.concurrent.reserve`](#gdd-node-scenario.concurrent.reserve) → [`action.reserve`](#gdd-node-action.reserve) · exercises

<a name="gdd-edge-edge.verify.scenario.concurrent.reserve"></a>

### `edge.verify.scenario.concurrent.reserve`

[`scenario.concurrent.reserve`](#gdd-node-scenario.concurrent.reserve) → [`rule.reserve`](#gdd-node-rule.reserve) · verifies

<a name="gdd-edge-edge.owner.reserve"></a>

### `edge.owner.reserve`

[`action.reserve`](#gdd-node-action.reserve) → [`component.host`](#gdd-node-component.host) · owned\_by

<a name="gdd-edge-edge.constrain.reserve"></a>

### `edge.constrain.reserve`

[`rule.reserve`](#gdd-node-rule.reserve) → [`action.reserve`](#gdd-node-action.reserve) · constrains

<a name="gdd-edge-edge.reserve.next"></a>

### `edge.reserve.next`

[`action.reserve`](#gdd-node-action.reserve) → [`action.next`](#gdd-node-action.next) · depends\_on

<a name="gdd-edge-edge.exercise.scenario.normal.dispatch"></a>

### `edge.exercise.scenario.normal.dispatch`

[`scenario.normal.dispatch`](#gdd-node-scenario.normal.dispatch) → [`action.dispatch`](#gdd-node-action.dispatch) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.dispatch"></a>

### `edge.verify.scenario.normal.dispatch`

[`scenario.normal.dispatch`](#gdd-node-scenario.normal.dispatch) → [`rule.dispatch`](#gdd-node-rule.dispatch) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.dispatch"></a>

### `edge.exercise.scenario.boundary.dispatch`

[`scenario.boundary.dispatch`](#gdd-node-scenario.boundary.dispatch) → [`action.dispatch`](#gdd-node-action.dispatch) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.dispatch"></a>

### `edge.verify.scenario.boundary.dispatch`

[`scenario.boundary.dispatch`](#gdd-node-scenario.boundary.dispatch) → [`rule.dispatch`](#gdd-node-rule.dispatch) · verifies

<a name="gdd-edge-edge.exercise.scenario.concurrent.dispatch"></a>

### `edge.exercise.scenario.concurrent.dispatch`

[`scenario.concurrent.dispatch`](#gdd-node-scenario.concurrent.dispatch) → [`action.dispatch`](#gdd-node-action.dispatch) · exercises

<a name="gdd-edge-edge.verify.scenario.concurrent.dispatch"></a>

### `edge.verify.scenario.concurrent.dispatch`

[`scenario.concurrent.dispatch`](#gdd-node-scenario.concurrent.dispatch) → [`rule.dispatch`](#gdd-node-rule.dispatch) · verifies

<a name="gdd-edge-edge.owner.dispatch"></a>

### `edge.owner.dispatch`

[`action.dispatch`](#gdd-node-action.dispatch) → [`component.docker`](#gdd-node-component.docker) · owned\_by

<a name="gdd-edge-edge.constrain.dispatch"></a>

### `edge.constrain.dispatch`

[`rule.dispatch`](#gdd-node-rule.dispatch) → [`action.dispatch`](#gdd-node-action.dispatch) · constrains

<a name="gdd-edge-edge.dispatch.brief"></a>

### `edge.dispatch.brief`

[`action.dispatch`](#gdd-node-action.dispatch) → [`action.brief`](#gdd-node-action.brief) · depends\_on

<a name="gdd-edge-edge.dispatch.reserve"></a>

### `edge.dispatch.reserve`

[`action.dispatch`](#gdd-node-action.dispatch) → [`action.reserve`](#gdd-node-action.reserve) · depends\_on

<a name="gdd-edge-edge.exercise.scenario.normal.settle"></a>

### `edge.exercise.scenario.normal.settle`

[`scenario.normal.settle`](#gdd-node-scenario.normal.settle) → [`action.settle`](#gdd-node-action.settle) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.settle"></a>

### `edge.verify.scenario.normal.settle`

[`scenario.normal.settle`](#gdd-node-scenario.normal.settle) → [`rule.settle`](#gdd-node-rule.settle) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.settle"></a>

### `edge.exercise.scenario.boundary.settle`

[`scenario.boundary.settle`](#gdd-node-scenario.boundary.settle) → [`action.settle`](#gdd-node-action.settle) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.settle"></a>

### `edge.verify.scenario.boundary.settle`

[`scenario.boundary.settle`](#gdd-node-scenario.boundary.settle) → [`rule.settle`](#gdd-node-rule.settle) · verifies

<a name="gdd-edge-edge.owner.settle"></a>

### `edge.owner.settle`

[`action.settle`](#gdd-node-action.settle) → [`component.docker`](#gdd-node-component.docker) · owned\_by

<a name="gdd-edge-edge.constrain.settle"></a>

### `edge.constrain.settle`

[`rule.settle`](#gdd-node-rule.settle) → [`action.settle`](#gdd-node-action.settle) · constrains

<a name="gdd-edge-edge.settle.dispatch"></a>

### `edge.settle.dispatch`

[`action.settle`](#gdd-node-action.settle) → [`action.dispatch`](#gdd-node-action.dispatch) · depends\_on

<a name="gdd-edge-edge.exercise.scenario.normal.advance"></a>

### `edge.exercise.scenario.normal.advance`

[`scenario.normal.advance`](#gdd-node-scenario.normal.advance) → [`action.advance`](#gdd-node-action.advance) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.advance"></a>

### `edge.verify.scenario.normal.advance`

[`scenario.normal.advance`](#gdd-node-scenario.normal.advance) → [`rule.advance`](#gdd-node-rule.advance) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.advance"></a>

### `edge.exercise.scenario.boundary.advance`

[`scenario.boundary.advance`](#gdd-node-scenario.boundary.advance) → [`action.advance`](#gdd-node-action.advance) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.advance"></a>

### `edge.verify.scenario.boundary.advance`

[`scenario.boundary.advance`](#gdd-node-scenario.boundary.advance) → [`rule.advance`](#gdd-node-rule.advance) · verifies

<a name="gdd-edge-edge.owner.advance"></a>

### `edge.owner.advance`

[`action.advance`](#gdd-node-action.advance) → [`component.host`](#gdd-node-component.host) · owned\_by

<a name="gdd-edge-edge.constrain.advance"></a>

### `edge.constrain.advance`

[`rule.advance`](#gdd-node-rule.advance) → [`action.advance`](#gdd-node-action.advance) · constrains

<a name="gdd-edge-edge.advance.settle"></a>

### `edge.advance.settle`

[`action.advance`](#gdd-node-action.advance) → [`action.settle`](#gdd-node-action.settle) · depends\_on

## Questions
