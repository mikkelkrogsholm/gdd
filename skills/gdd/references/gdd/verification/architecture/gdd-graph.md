<!-- gdd-navigation/0.1 project=project.gdd.architecture sha256=66e5802d69a50043012407384eb32256fb6eabb38086b44992925d07a523d14b -->
# Architecture checks

Graph navigation for `project.gdd.architecture`.

## Nodes

<a name="gdd-node-action.accept"></a>

### `action.accept`

action · Accept guarded work.

- [Architecture checks · Architecture checks / Accept guarded work](<./claims.md#accept-guarded-work>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.align"></a>

### `action.align`

action · Align external observations.

- [Architecture checks · Architecture checks / Align external observations](<./claims.md#align-external-observations>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.assess"></a>

### `action.assess`

action · Assess a boundary.

- [Architecture checks · Architecture checks / Assess a boundary](<./claims.md#assess-a-boundary>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.capture"></a>

### `action.capture`

action · Capture facts.

- [Architecture checks · Architecture checks / Capture facts](<./claims.md#capture-facts>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.discover"></a>

### `action.discover`

action · Discover the right check.

- [Architecture checks · Architecture checks / Discover the right check](<./claims.md#discover-the-right-check>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.guard"></a>

### `action.guard`

action · Gate integration.

- [Architecture checks · Architecture checks / Gate integration](<./claims.md#gate-integration>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.python"></a>

### `action.python`

action · Preserve Python imports.

- [Architecture checks · Architecture checks / Preserve Python imports](<./claims.md#preserve-python-imports>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.rust"></a>

### `action.rust`

action · Observe Rust packages.

- [Architecture checks · Architecture checks / Observe Rust packages](<./claims.md#observe-rust-packages>) · contract (pinned), provenance (pinned)

<a name="gdd-node-action.snapshot"></a>

### `action.snapshot`

action · Read a Git candidate.

- [Architecture checks · Architecture checks / Read a Git candidate](<./claims.md#read-a-git-candidate>) · contract (pinned), provenance (pinned)

<a name="gdd-node-component.discovery"></a>

### `component.discovery`

component · Describe the routes available in this installation.

<a name="gdd-node-component.integration"></a>

### `component.integration`

component · Apply the optional Guard prerequisite before workflow acceptance.

<a name="gdd-node-component.observation"></a>

### `component.observation`

component · Capture immutable facts from selected observers.

<a name="gdd-node-component.policy"></a>

### `component.policy`

component · Decide explicit boundary rules and block unsafe integration.

<a name="gdd-node-component.repository"></a>

### `component.repository`

component · Read Git objects at the selected revision.

<a name="gdd-node-rule.accept"></a>

### `rule.accept`

rule · Accept guarded work.

<a name="gdd-node-rule.align"></a>

### `rule.align`

rule · Align external observations.

<a name="gdd-node-rule.assess"></a>

### `rule.assess`

rule · Assess a boundary.

<a name="gdd-node-rule.capture"></a>

### `rule.capture`

rule · Capture facts.

<a name="gdd-node-rule.discover"></a>

### `rule.discover`

rule · Discover the right check.

<a name="gdd-node-rule.guard"></a>

### `rule.guard`

rule · Gate integration.

<a name="gdd-node-rule.python"></a>

### `rule.python`

rule · Preserve Python imports.

<a name="gdd-node-rule.rust"></a>

### `rule.rust`

rule · Observe Rust packages.

<a name="gdd-node-rule.snapshot"></a>

### `rule.snapshot`

rule · Read a Git candidate.

<a name="gdd-node-scenario.artifact.discover"></a>

### `scenario.artifact.discover`

scenario · A previous review uses the same skill but a different binary or checkout.

<a name="gdd-node-scenario.assignment.guard"></a>

### `scenario.assignment.guard`

scenario · A passing subset omits or reassigns the protected-mode test.

<a name="gdd-node-scenario.boundary.accept"></a>

### `scenario.boundary.accept`

scenario · Guard passes but the host approval is absent, or the tree is dirty.

<a name="gdd-node-scenario.boundary.align"></a>

### `scenario.boundary.align`

scenario · The capture is altered, a selector matches twice or direction is absent.

<a name="gdd-node-scenario.boundary.assess"></a>

### `scenario.boundary.assess`

scenario · The intermediate binding is unresolved or an import replaces a declaration.

<a name="gdd-node-scenario.boundary.capture"></a>

### `scenario.boundary.capture`

scenario · The inventory changes during capture or a relation is unknown.

<a name="gdd-node-scenario.boundary.discover"></a>

### `scenario.boundary.discover`

scenario · The user asks for dynamic dispatch from a package declaration.

<a name="gdd-node-scenario.boundary.guard"></a>

### `scenario.boundary.guard`

scenario · Behavior passes with a banned edge, or a stale success is supplied.

<a name="gdd-node-scenario.boundary.python"></a>

### `scenario.boundary.python`

scenario · A target descriptor is invalid or a local root is excluded.

<a name="gdd-node-scenario.boundary.rust"></a>

### `scenario.boundary.rust`

scenario · A changed manifest, omitted member or unsupported target selection affects the query.

<a name="gdd-node-scenario.boundary.snapshot"></a>

### `scenario.boundary.snapshot`

scenario · A pinned file is unavailable or the path escapes its declared tree.

<a name="gdd-node-scenario.branch.guard"></a>

### `scenario.branch.guard`

scenario · A branch changes at a fixed commit.

<a name="gdd-node-scenario.buildinput.agent.discover"></a>

### `scenario.buildinput.agent.discover`

scenario · A build or verification input changes at skills/gdd/agents/openai.yaml.

<a name="gdd-node-scenario.buildinput.builder.snapshot"></a>

### `scenario.buildinput.builder.snapshot`

scenario · A build or verification input changes at skills/gdd/scripts/Cargo.toml.

<a name="gdd-node-scenario.buildinput.compiler.capture"></a>

### `scenario.buildinput.compiler.capture`

scenario · A build or verification input changes at tests/fixtures/architecture\_build.rs.

<a name="gdd-node-scenario.buildinput.compiler.snapshot"></a>

### `scenario.buildinput.compiler.snapshot`

scenario · The shared build uses a different tests/fixtures/architecture\_build.rs.

<a name="gdd-node-scenario.buildinput.generator.snapshot"></a>

### `scenario.buildinput.generator.snapshot`

scenario · A build or verification input changes at skills/gdd/scripts/src/sync.rs.

<a name="gdd-node-scenario.buildinput.inventory.capture"></a>

### `scenario.buildinput.inventory.capture`

scenario · The reviewed verification basis changes at verification/architecture/inventory.json.

<a name="gdd-node-scenario.buildinput.inventory.snapshot"></a>

### `scenario.buildinput.inventory.snapshot`

scenario · A build or verification input changes at verification/architecture/inventory.json.

<a name="gdd-node-scenario.buildinput.lock.capture"></a>

### `scenario.buildinput.lock.capture`

scenario · A build or verification input changes at Cargo.lock.

<a name="gdd-node-scenario.buildinput.lock.snapshot"></a>

### `scenario.buildinput.lock.snapshot`

scenario · The shared build uses a different Cargo.lock.

<a name="gdd-node-scenario.buildinput.manifest.capture"></a>

### `scenario.buildinput.manifest.capture`

scenario · A build or verification input changes at Cargo.toml.

<a name="gdd-node-scenario.buildinput.manifest.snapshot"></a>

### `scenario.buildinput.manifest.snapshot`

scenario · The shared build uses a different Cargo.toml.

<a name="gdd-node-scenario.buildinput.schema.discover"></a>

### `scenario.buildinput.schema.discover`

scenario · A build or verification input changes at schemas/validator-inputs.schema.json.

<a name="gdd-node-scenario.buildinput.template.snapshot"></a>

### `scenario.buildinput.template.snapshot`

scenario · A build or verification input changes at skills/gdd/scripts/catalog.template.

<a name="gdd-node-scenario.buildinput.toolchain.snapshot"></a>

### `scenario.buildinput.toolchain.snapshot`

scenario · A build or verification input changes at skills/gdd/scripts/Cargo.lock.

<a name="gdd-node-scenario.buildinput.witness.capture"></a>

### `scenario.buildinput.witness.capture`

scenario · The reviewed verification basis changes at tests/rust\_build\_chain.rs.

<a name="gdd-node-scenario.buildinput.witness.snapshot"></a>

### `scenario.buildinput.witness.snapshot`

scenario · A build or verification input changes at tests/rust\_build\_chain.rs.

<a name="gdd-node-scenario.cache.snapshot"></a>

### `scenario.cache.snapshot`

scenario · A failing edit preserves its modification time.

<a name="gdd-node-scenario.cases.discover"></a>

### `scenario.cases.discover`

scenario · A required mutation case disappears while its aggregate still passes.

<a name="gdd-node-scenario.chain.accept"></a>

### `scenario.chain.accept`

scenario · A retained receipt or test mapping changes.

<a name="gdd-node-scenario.checks.accept"></a>

### `scenario.checks.accept`

scenario · The reviewed set of control tests changes.

<a name="gdd-node-scenario.concurrency.accept"></a>

### `scenario.concurrency.accept`

scenario · The journal revision changes while Guard runs.

<a name="gdd-node-scenario.concurrency.capture"></a>

### `scenario.concurrency.capture`

scenario · An input changes between inventory reads.

<a name="gdd-node-scenario.concurrency.guard"></a>

### `scenario.concurrency.guard`

scenario · The policy, active branch or resolved base changes during a check.

<a name="gdd-node-scenario.concurrency.snapshot"></a>

### `scenario.concurrency.snapshot`

scenario · A branch moves while reading blobs.

<a name="gdd-node-scenario.coverage.capture"></a>

### `scenario.coverage.capture`

scenario · A rule has a code location outside the affected action basis.

<a name="gdd-node-scenario.evidence.accept"></a>

### `scenario.evidence.accept`

scenario · Approval and Guard pass but one receipt is absent.

<a name="gdd-node-scenario.fault.align"></a>

### `scenario.fault.align`

scenario · The valid import fault is replaced by another experiment.

<a name="gdd-node-scenario.fault.guard"></a>

### `scenario.fault.guard`

scenario · A status exit code defect is substituted for the branch identity fault.

<a name="gdd-node-scenario.fresh.accept"></a>

### `scenario.fresh.accept`

scenario · A file outside the worker brief changes after verification.

<a name="gdd-node-scenario.head.accept"></a>

### `scenario.head.accept`

scenario · A clean commit adds a file outside the Guard list inside a selected tree.

<a name="gdd-node-scenario.host.capture"></a>

### `scenario.host.capture`

scenario · The shared host changes for capture.

<a name="gdd-node-scenario.host.snapshot"></a>

### `scenario.host.snapshot`

scenario · The shared host changes for snapshot.

<a name="gdd-node-scenario.installation.guard"></a>

### `scenario.installation.guard`

scenario · An installed policy selects a different boundary.

<a name="gdd-node-scenario.inventory.snapshot"></a>

### `scenario.inventory.snapshot`

scenario · The worker sees fewer files than the verifier.

<a name="gdd-node-scenario.isolation.accept"></a>

### `scenario.isolation.accept`

scenario · Review preparation changes code before a passing check and cleanup.

<a name="gdd-node-scenario.limit.discover"></a>

### `scenario.limit.discover`

scenario · A review exceeds 8 MiB.

<a name="gdd-node-scenario.locator.capture"></a>

### `scenario.locator.capture`

scenario · A published locator reports impossible execute bits.

<a name="gdd-node-scenario.map.capture"></a>

### `scenario.map.capture`

scenario · A verification file changes without an implementation expectation.

<a name="gdd-node-scenario.matrix.capture"></a>

### `scenario.matrix.capture`

scenario · A reviewed target loses its coverage expectation.

<a name="gdd-node-scenario.metadata.capture"></a>

### `scenario.metadata.capture`

scenario · A file binding includes executable metadata.

<a name="gdd-node-scenario.mode.capture"></a>

### `scenario.mode.capture`

scenario · Only execute permissions on a bound file change.

<a name="gdd-node-scenario.mode.snapshot"></a>

### `scenario.mode.snapshot`

scenario · An executable script loses permission without a byte change.

<a name="gdd-node-scenario.namesake.guard"></a>

### `scenario.namesake.guard`

scenario · Only another test target reports the expected name.

<a name="gdd-node-scenario.normal.accept"></a>

### `scenario.normal.accept`

scenario · The host supplies current evidence, a matching approval and an integrated candidate with a passing Guard report.

<a name="gdd-node-scenario.normal.align"></a>

### `scenario.normal.align`

scenario · A moved symbol maps to a stable action ID.

<a name="gdd-node-scenario.normal.assess"></a>

### `scenario.normal.assess`

scenario · A declares B and B declares C. The reviewed ban is transitive from A to C.

<a name="gdd-node-scenario.normal.capture"></a>

### `scenario.normal.capture`

scenario · A pinned, complete fact has reviewed endpoints.

<a name="gdd-node-scenario.normal.discover"></a>

### `scenario.normal.discover`

scenario · A Rust project needs to check an architecture rule.

<a name="gdd-node-scenario.normal.guard"></a>

### `scenario.normal.guard`

scenario · Current selected checks pass with an advisory observation.

<a name="gdd-node-scenario.normal.python"></a>

### `scenario.normal.python`

scenario · A reviewed module imports another through a third one.

<a name="gdd-node-scenario.normal.rust"></a>

### `scenario.normal.rust`

scenario · Member A renames its normal path dependency on B.

<a name="gdd-node-scenario.normal.snapshot"></a>

### `scenario.normal.snapshot`

scenario · Index, commit and working files differ.

<a name="gdd-node-scenario.permission.accept"></a>

### `scenario.permission.accept`

scenario · A verified checker loses permission to execute its input.

<a name="gdd-node-scenario.protect.guard"></a>

### `scenario.protect.guard`

scenario · A protected file changes Git mode without changing bytes.

<a name="gdd-node-scenario.provider.align"></a>

### `scenario.provider.align`

scenario · A producer supplies a valid source ID.

<a name="gdd-node-scenario.rebuild.snapshot"></a>

### `scenario.rebuild.snapshot`

scenario · A frozen checkout omits a skill generator input.

<a name="gdd-node-scenario.redirect.guard"></a>

### `scenario.redirect.guard`

scenario · Cargo maps a reviewed name to another file.

<a name="gdd-node-scenario.route.discover"></a>

### `scenario.route.discover`

scenario · A client selects the advertised Rust profile.

<a name="gdd-node-scenario.selection.snapshot"></a>

### `scenario.selection.snapshot`

scenario · A mode-aware verification policy is required.

<a name="gdd-node-scenario.skill.discover"></a>

### `scenario.skill.discover`

scenario · A worker relies on the portable skill.

<a name="gdd-node-scenario.suite.capture"></a>

### `scenario.suite.capture`

scenario · The shared suite changes for capture.

<a name="gdd-node-scenario.suite.snapshot"></a>

### `scenario.suite.snapshot`

scenario · The shared suite changes for snapshot.

<a name="gdd-node-scenario.target.accept"></a>

### `scenario.target.accept`

scenario · The rust\_focus\_local\_host test target changes.

<a name="gdd-node-scenario.target.assess"></a>

### `scenario.target.assess`

scenario · The rust\_architecture test target changes.

<a name="gdd-node-scenario.target.capture"></a>

### `scenario.target.capture`

scenario · The rust\_implementation\_gaps test target changes.

<a name="gdd-node-scenario.target.guard"></a>

### `scenario.target.guard`

scenario · The rust\_guard\_acceptance test target changes.

<a name="gdd-node-scenario.target.rust"></a>

### `scenario.target.rust`

scenario · The rust\_layers test target changes.

<a name="gdd-node-scenario.target.snapshot"></a>

### `scenario.target.snapshot`

scenario · The rust\_focus\_local\_host test target changes.

<a name="gdd-node-scenario.transcript.discover"></a>

### `scenario.transcript.discover`

scenario · The archived review changes after approval.

## Edges

<a name="gdd-edge-edge.owner.capture"></a>

### `edge.owner.capture`

[`action.capture`](#gdd-node-action.capture) → [`component.observation`](#gdd-node-component.observation) · owned\_by

<a name="gdd-edge-edge.constrain.capture"></a>

### `edge.constrain.capture`

[`rule.capture`](#gdd-node-rule.capture) → [`action.capture`](#gdd-node-action.capture) · constrains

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

<a name="gdd-edge-edge.exercise.scenario.concurrency.capture"></a>

### `edge.exercise.scenario.concurrency.capture`

[`scenario.concurrency.capture`](#gdd-node-scenario.concurrency.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verify.scenario.concurrency.capture"></a>

### `edge.verify.scenario.concurrency.capture`

[`scenario.concurrency.capture`](#gdd-node-scenario.concurrency.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.owner.python"></a>

### `edge.owner.python`

[`action.python`](#gdd-node-action.python) → [`component.observation`](#gdd-node-component.observation) · owned\_by

<a name="gdd-edge-edge.constrain.python"></a>

### `edge.constrain.python`

[`rule.python`](#gdd-node-rule.python) → [`action.python`](#gdd-node-action.python) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.python"></a>

### `edge.exercise.scenario.normal.python`

[`scenario.normal.python`](#gdd-node-scenario.normal.python) → [`action.python`](#gdd-node-action.python) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.python"></a>

### `edge.verify.scenario.normal.python`

[`scenario.normal.python`](#gdd-node-scenario.normal.python) → [`rule.python`](#gdd-node-rule.python) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.python"></a>

### `edge.exercise.scenario.boundary.python`

[`scenario.boundary.python`](#gdd-node-scenario.boundary.python) → [`action.python`](#gdd-node-action.python) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.python"></a>

### `edge.verify.scenario.boundary.python`

[`scenario.boundary.python`](#gdd-node-scenario.boundary.python) → [`rule.python`](#gdd-node-rule.python) · verifies

<a name="gdd-edge-edge.owner.rust"></a>

### `edge.owner.rust`

[`action.rust`](#gdd-node-action.rust) → [`component.observation`](#gdd-node-component.observation) · owned\_by

<a name="gdd-edge-edge.constrain.rust"></a>

### `edge.constrain.rust`

[`rule.rust`](#gdd-node-rule.rust) → [`action.rust`](#gdd-node-action.rust) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.rust"></a>

### `edge.exercise.scenario.normal.rust`

[`scenario.normal.rust`](#gdd-node-scenario.normal.rust) → [`action.rust`](#gdd-node-action.rust) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.rust"></a>

### `edge.verify.scenario.normal.rust`

[`scenario.normal.rust`](#gdd-node-scenario.normal.rust) → [`rule.rust`](#gdd-node-rule.rust) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.rust"></a>

### `edge.exercise.scenario.boundary.rust`

[`scenario.boundary.rust`](#gdd-node-scenario.boundary.rust) → [`action.rust`](#gdd-node-action.rust) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.rust"></a>

### `edge.verify.scenario.boundary.rust`

[`scenario.boundary.rust`](#gdd-node-scenario.boundary.rust) → [`rule.rust`](#gdd-node-rule.rust) · verifies

<a name="gdd-edge-edge.owner.align"></a>

### `edge.owner.align`

[`action.align`](#gdd-node-action.align) → [`component.observation`](#gdd-node-component.observation) · owned\_by

<a name="gdd-edge-edge.constrain.align"></a>

### `edge.constrain.align`

[`rule.align`](#gdd-node-rule.align) → [`action.align`](#gdd-node-action.align) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.align"></a>

### `edge.exercise.scenario.normal.align`

[`scenario.normal.align`](#gdd-node-scenario.normal.align) → [`action.align`](#gdd-node-action.align) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.align"></a>

### `edge.verify.scenario.normal.align`

[`scenario.normal.align`](#gdd-node-scenario.normal.align) → [`rule.align`](#gdd-node-rule.align) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.align"></a>

### `edge.exercise.scenario.boundary.align`

[`scenario.boundary.align`](#gdd-node-scenario.boundary.align) → [`action.align`](#gdd-node-action.align) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.align"></a>

### `edge.verify.scenario.boundary.align`

[`scenario.boundary.align`](#gdd-node-scenario.boundary.align) → [`rule.align`](#gdd-node-rule.align) · verifies

<a name="gdd-edge-edge.owner.assess"></a>

### `edge.owner.assess`

[`action.assess`](#gdd-node-action.assess) → [`component.policy`](#gdd-node-component.policy) · owned\_by

<a name="gdd-edge-edge.constrain.assess"></a>

### `edge.constrain.assess`

[`rule.assess`](#gdd-node-rule.assess) → [`action.assess`](#gdd-node-action.assess) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.assess"></a>

### `edge.exercise.scenario.normal.assess`

[`scenario.normal.assess`](#gdd-node-scenario.normal.assess) → [`action.assess`](#gdd-node-action.assess) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.assess"></a>

### `edge.verify.scenario.normal.assess`

[`scenario.normal.assess`](#gdd-node-scenario.normal.assess) → [`rule.assess`](#gdd-node-rule.assess) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.assess"></a>

### `edge.exercise.scenario.boundary.assess`

[`scenario.boundary.assess`](#gdd-node-scenario.boundary.assess) → [`action.assess`](#gdd-node-action.assess) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.assess"></a>

### `edge.verify.scenario.boundary.assess`

[`scenario.boundary.assess`](#gdd-node-scenario.boundary.assess) → [`rule.assess`](#gdd-node-rule.assess) · verifies

<a name="gdd-edge-edge.owner.guard"></a>

### `edge.owner.guard`

[`action.guard`](#gdd-node-action.guard) → [`component.policy`](#gdd-node-component.policy) · owned\_by

<a name="gdd-edge-edge.constrain.guard"></a>

### `edge.constrain.guard`

[`rule.guard`](#gdd-node-rule.guard) → [`action.guard`](#gdd-node-action.guard) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.guard"></a>

### `edge.exercise.scenario.normal.guard`

[`scenario.normal.guard`](#gdd-node-scenario.normal.guard) → [`action.guard`](#gdd-node-action.guard) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.guard"></a>

### `edge.verify.scenario.normal.guard`

[`scenario.normal.guard`](#gdd-node-scenario.normal.guard) → [`rule.guard`](#gdd-node-rule.guard) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.guard"></a>

### `edge.exercise.scenario.boundary.guard`

[`scenario.boundary.guard`](#gdd-node-scenario.boundary.guard) → [`action.guard`](#gdd-node-action.guard) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.guard"></a>

### `edge.verify.scenario.boundary.guard`

[`scenario.boundary.guard`](#gdd-node-scenario.boundary.guard) → [`rule.guard`](#gdd-node-rule.guard) · verifies

<a name="gdd-edge-edge.owner.discover"></a>

### `edge.owner.discover`

[`action.discover`](#gdd-node-action.discover) → [`component.discovery`](#gdd-node-component.discovery) · owned\_by

<a name="gdd-edge-edge.constrain.discover"></a>

### `edge.constrain.discover`

[`rule.discover`](#gdd-node-rule.discover) → [`action.discover`](#gdd-node-action.discover) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.discover"></a>

### `edge.exercise.scenario.normal.discover`

[`scenario.normal.discover`](#gdd-node-scenario.normal.discover) → [`action.discover`](#gdd-node-action.discover) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.discover"></a>

### `edge.verify.scenario.normal.discover`

[`scenario.normal.discover`](#gdd-node-scenario.normal.discover) → [`rule.discover`](#gdd-node-rule.discover) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.discover"></a>

### `edge.exercise.scenario.boundary.discover`

[`scenario.boundary.discover`](#gdd-node-scenario.boundary.discover) → [`action.discover`](#gdd-node-action.discover) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.discover"></a>

### `edge.verify.scenario.boundary.discover`

[`scenario.boundary.discover`](#gdd-node-scenario.boundary.discover) → [`rule.discover`](#gdd-node-rule.discover) · verifies

<a name="gdd-edge-edge.owner.accept"></a>

### `edge.owner.accept`

[`action.accept`](#gdd-node-action.accept) → [`component.integration`](#gdd-node-component.integration) · owned\_by

<a name="gdd-edge-edge.constrain.accept"></a>

### `edge.constrain.accept`

[`rule.accept`](#gdd-node-rule.accept) → [`action.accept`](#gdd-node-action.accept) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.accept"></a>

### `edge.exercise.scenario.normal.accept`

[`scenario.normal.accept`](#gdd-node-scenario.normal.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.accept"></a>

### `edge.verify.scenario.normal.accept`

[`scenario.normal.accept`](#gdd-node-scenario.normal.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.accept"></a>

### `edge.exercise.scenario.boundary.accept`

[`scenario.boundary.accept`](#gdd-node-scenario.boundary.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.accept"></a>

### `edge.verify.scenario.boundary.accept`

[`scenario.boundary.accept`](#gdd-node-scenario.boundary.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.exercise.scenario.concurrency.accept"></a>

### `edge.exercise.scenario.concurrency.accept`

[`scenario.concurrency.accept`](#gdd-node-scenario.concurrency.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.verify.scenario.concurrency.accept"></a>

### `edge.verify.scenario.concurrency.accept`

[`scenario.concurrency.accept`](#gdd-node-scenario.concurrency.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.exercise.scenario.evidence.accept"></a>

### `edge.exercise.scenario.evidence.accept`

[`scenario.evidence.accept`](#gdd-node-scenario.evidence.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.verify.scenario.evidence.accept"></a>

### `edge.verify.scenario.evidence.accept`

[`scenario.evidence.accept`](#gdd-node-scenario.evidence.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.exercise.scenario.concurrency.guard"></a>

### `edge.exercise.scenario.concurrency.guard`

[`scenario.concurrency.guard`](#gdd-node-scenario.concurrency.guard) → [`action.guard`](#gdd-node-action.guard) · exercises

<a name="gdd-edge-edge.verify.scenario.concurrency.guard"></a>

### `edge.verify.scenario.concurrency.guard`

[`scenario.concurrency.guard`](#gdd-node-scenario.concurrency.guard) → [`rule.guard`](#gdd-node-rule.guard) · verifies

<a name="gdd-edge-edge.owner.snapshot"></a>

### `edge.owner.snapshot`

[`action.snapshot`](#gdd-node-action.snapshot) → [`component.repository`](#gdd-node-component.repository) · owned\_by

<a name="gdd-edge-edge.constrain.snapshot"></a>

### `edge.constrain.snapshot`

[`rule.snapshot`](#gdd-node-rule.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · constrains

<a name="gdd-edge-edge.exercise.scenario.normal.snapshot"></a>

### `edge.exercise.scenario.normal.snapshot`

[`scenario.normal.snapshot`](#gdd-node-scenario.normal.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verify.scenario.normal.snapshot"></a>

### `edge.verify.scenario.normal.snapshot`

[`scenario.normal.snapshot`](#gdd-node-scenario.normal.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercise.scenario.boundary.snapshot"></a>

### `edge.exercise.scenario.boundary.snapshot`

[`scenario.boundary.snapshot`](#gdd-node-scenario.boundary.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verify.scenario.boundary.snapshot"></a>

### `edge.verify.scenario.boundary.snapshot`

[`scenario.boundary.snapshot`](#gdd-node-scenario.boundary.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercise.scenario.concurrency.snapshot"></a>

### `edge.exercise.scenario.concurrency.snapshot`

[`scenario.concurrency.snapshot`](#gdd-node-scenario.concurrency.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verify.scenario.concurrency.snapshot"></a>

### `edge.verify.scenario.concurrency.snapshot`

[`scenario.concurrency.snapshot`](#gdd-node-scenario.concurrency.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.accept.guard"></a>

### `edge.accept.guard`

[`action.accept`](#gdd-node-action.accept) → [`action.guard`](#gdd-node-action.guard) · depends\_on

<a name="gdd-edge-edge.guard.snapshot"></a>

### `edge.guard.snapshot`

[`action.guard`](#gdd-node-action.guard) → [`action.snapshot`](#gdd-node-action.snapshot) · depends\_on

<a name="gdd-edge-edge.python.capture"></a>

### `edge.python.capture`

[`action.python`](#gdd-node-action.python) → [`action.capture`](#gdd-node-action.capture) · depends\_on

<a name="gdd-edge-edge.rust.capture"></a>

### `edge.rust.capture`

[`action.rust`](#gdd-node-action.rust) → [`action.capture`](#gdd-node-action.capture) · depends\_on

<a name="gdd-edge-edge.align.capture"></a>

### `edge.align.capture`

[`action.align`](#gdd-node-action.align) → [`action.capture`](#gdd-node-action.capture) · depends\_on

<a name="gdd-edge-edge.assess.capture"></a>

### `edge.assess.capture`

[`action.assess`](#gdd-node-action.assess) → [`action.capture`](#gdd-node-action.capture) · depends\_on

<a name="gdd-edge-edge.exercises.scenario.route.discover"></a>

### `edge.exercises.scenario.route.discover`

[`scenario.route.discover`](#gdd-node-scenario.route.discover) → [`action.discover`](#gdd-node-action.discover) · exercises

<a name="gdd-edge-edge.verifies.scenario.route.discover"></a>

### `edge.verifies.scenario.route.discover`

[`scenario.route.discover`](#gdd-node-scenario.route.discover) → [`rule.discover`](#gdd-node-rule.discover) · verifies

<a name="gdd-edge-edge.exercises.scenario.target.assess"></a>

### `edge.exercises.scenario.target.assess`

[`scenario.target.assess`](#gdd-node-scenario.target.assess) → [`action.assess`](#gdd-node-action.assess) · exercises

<a name="gdd-edge-edge.verifies.scenario.target.assess"></a>

### `edge.verifies.scenario.target.assess`

[`scenario.target.assess`](#gdd-node-scenario.target.assess) → [`rule.assess`](#gdd-node-rule.assess) · verifies

<a name="gdd-edge-edge.exercises.scenario.target.accept"></a>

### `edge.exercises.scenario.target.accept`

[`scenario.target.accept`](#gdd-node-scenario.target.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.verifies.scenario.target.accept"></a>

### `edge.verifies.scenario.target.accept`

[`scenario.target.accept`](#gdd-node-scenario.target.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.exercises.scenario.target.snapshot"></a>

### `edge.exercises.scenario.target.snapshot`

[`scenario.target.snapshot`](#gdd-node-scenario.target.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.target.snapshot"></a>

### `edge.verifies.scenario.target.snapshot`

[`scenario.target.snapshot`](#gdd-node-scenario.target.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.target.guard"></a>

### `edge.exercises.scenario.target.guard`

[`scenario.target.guard`](#gdd-node-scenario.target.guard) → [`action.guard`](#gdd-node-action.guard) · exercises

<a name="gdd-edge-edge.verifies.scenario.target.guard"></a>

### `edge.verifies.scenario.target.guard`

[`scenario.target.guard`](#gdd-node-scenario.target.guard) → [`rule.guard`](#gdd-node-rule.guard) · verifies

<a name="gdd-edge-edge.exercises.scenario.target.capture"></a>

### `edge.exercises.scenario.target.capture`

[`scenario.target.capture`](#gdd-node-scenario.target.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.target.capture"></a>

### `edge.verifies.scenario.target.capture`

[`scenario.target.capture`](#gdd-node-scenario.target.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.target.rust"></a>

### `edge.exercises.scenario.target.rust`

[`scenario.target.rust`](#gdd-node-scenario.target.rust) → [`action.rust`](#gdd-node-action.rust) · exercises

<a name="gdd-edge-edge.verifies.scenario.target.rust"></a>

### `edge.verifies.scenario.target.rust`

[`scenario.target.rust`](#gdd-node-scenario.target.rust) → [`rule.rust`](#gdd-node-rule.rust) · verifies

<a name="gdd-edge-edge.exercises.scenario.assignment.guard"></a>

### `edge.exercises.scenario.assignment.guard`

[`scenario.assignment.guard`](#gdd-node-scenario.assignment.guard) → [`action.guard`](#gdd-node-action.guard) · exercises

<a name="gdd-edge-edge.verifies.scenario.assignment.guard"></a>

### `edge.verifies.scenario.assignment.guard`

[`scenario.assignment.guard`](#gdd-node-scenario.assignment.guard) → [`rule.guard`](#gdd-node-rule.guard) · verifies

<a name="gdd-edge-edge.exercises.scenario.artifact.discover"></a>

### `edge.exercises.scenario.artifact.discover`

[`scenario.artifact.discover`](#gdd-node-scenario.artifact.discover) → [`action.discover`](#gdd-node-action.discover) · exercises

<a name="gdd-edge-edge.verifies.scenario.artifact.discover"></a>

### `edge.verifies.scenario.artifact.discover`

[`scenario.artifact.discover`](#gdd-node-scenario.artifact.discover) → [`rule.discover`](#gdd-node-rule.discover) · verifies

<a name="gdd-edge-edge.exercises.scenario.namesake.guard"></a>

### `edge.exercises.scenario.namesake.guard`

[`scenario.namesake.guard`](#gdd-node-scenario.namesake.guard) → [`action.guard`](#gdd-node-action.guard) · exercises

<a name="gdd-edge-edge.verifies.scenario.namesake.guard"></a>

### `edge.verifies.scenario.namesake.guard`

[`scenario.namesake.guard`](#gdd-node-scenario.namesake.guard) → [`rule.guard`](#gdd-node-rule.guard) · verifies

<a name="gdd-edge-edge.exercises.scenario.transcript.discover"></a>

### `edge.exercises.scenario.transcript.discover`

[`scenario.transcript.discover`](#gdd-node-scenario.transcript.discover) → [`action.discover`](#gdd-node-action.discover) · exercises

<a name="gdd-edge-edge.verifies.scenario.transcript.discover"></a>

### `edge.verifies.scenario.transcript.discover`

[`scenario.transcript.discover`](#gdd-node-scenario.transcript.discover) → [`rule.discover`](#gdd-node-rule.discover) · verifies

<a name="gdd-edge-edge.exercises.scenario.matrix.capture"></a>

### `edge.exercises.scenario.matrix.capture`

[`scenario.matrix.capture`](#gdd-node-scenario.matrix.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.matrix.capture"></a>

### `edge.verifies.scenario.matrix.capture`

[`scenario.matrix.capture`](#gdd-node-scenario.matrix.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.rebuild.snapshot"></a>

### `edge.exercises.scenario.rebuild.snapshot`

[`scenario.rebuild.snapshot`](#gdd-node-scenario.rebuild.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.rebuild.snapshot"></a>

### `edge.verifies.scenario.rebuild.snapshot`

[`scenario.rebuild.snapshot`](#gdd-node-scenario.rebuild.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.manifest.capture"></a>

### `edge.exercises.scenario.buildinput.manifest.capture`

[`scenario.buildinput.manifest.capture`](#gdd-node-scenario.buildinput.manifest.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.manifest.capture"></a>

### `edge.verifies.scenario.buildinput.manifest.capture`

[`scenario.buildinput.manifest.capture`](#gdd-node-scenario.buildinput.manifest.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.manifest.snapshot"></a>

### `edge.exercises.scenario.buildinput.manifest.snapshot`

[`scenario.buildinput.manifest.snapshot`](#gdd-node-scenario.buildinput.manifest.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.manifest.snapshot"></a>

### `edge.verifies.scenario.buildinput.manifest.snapshot`

[`scenario.buildinput.manifest.snapshot`](#gdd-node-scenario.buildinput.manifest.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.lock.capture"></a>

### `edge.exercises.scenario.buildinput.lock.capture`

[`scenario.buildinput.lock.capture`](#gdd-node-scenario.buildinput.lock.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.lock.capture"></a>

### `edge.verifies.scenario.buildinput.lock.capture`

[`scenario.buildinput.lock.capture`](#gdd-node-scenario.buildinput.lock.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.lock.snapshot"></a>

### `edge.exercises.scenario.buildinput.lock.snapshot`

[`scenario.buildinput.lock.snapshot`](#gdd-node-scenario.buildinput.lock.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.lock.snapshot"></a>

### `edge.verifies.scenario.buildinput.lock.snapshot`

[`scenario.buildinput.lock.snapshot`](#gdd-node-scenario.buildinput.lock.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.template.snapshot"></a>

### `edge.exercises.scenario.buildinput.template.snapshot`

[`scenario.buildinput.template.snapshot`](#gdd-node-scenario.buildinput.template.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.template.snapshot"></a>

### `edge.verifies.scenario.buildinput.template.snapshot`

[`scenario.buildinput.template.snapshot`](#gdd-node-scenario.buildinput.template.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.generator.snapshot"></a>

### `edge.exercises.scenario.buildinput.generator.snapshot`

[`scenario.buildinput.generator.snapshot`](#gdd-node-scenario.buildinput.generator.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.generator.snapshot"></a>

### `edge.verifies.scenario.buildinput.generator.snapshot`

[`scenario.buildinput.generator.snapshot`](#gdd-node-scenario.buildinput.generator.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.toolchain.snapshot"></a>

### `edge.exercises.scenario.buildinput.toolchain.snapshot`

[`scenario.buildinput.toolchain.snapshot`](#gdd-node-scenario.buildinput.toolchain.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.toolchain.snapshot"></a>

### `edge.verifies.scenario.buildinput.toolchain.snapshot`

[`scenario.buildinput.toolchain.snapshot`](#gdd-node-scenario.buildinput.toolchain.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.builder.snapshot"></a>

### `edge.exercises.scenario.buildinput.builder.snapshot`

[`scenario.buildinput.builder.snapshot`](#gdd-node-scenario.buildinput.builder.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.builder.snapshot"></a>

### `edge.verifies.scenario.buildinput.builder.snapshot`

[`scenario.buildinput.builder.snapshot`](#gdd-node-scenario.buildinput.builder.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.agent.discover"></a>

### `edge.exercises.scenario.buildinput.agent.discover`

[`scenario.buildinput.agent.discover`](#gdd-node-scenario.buildinput.agent.discover) → [`action.discover`](#gdd-node-action.discover) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.agent.discover"></a>

### `edge.verifies.scenario.buildinput.agent.discover`

[`scenario.buildinput.agent.discover`](#gdd-node-scenario.buildinput.agent.discover) → [`rule.discover`](#gdd-node-rule.discover) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.schema.discover"></a>

### `edge.exercises.scenario.buildinput.schema.discover`

[`scenario.buildinput.schema.discover`](#gdd-node-scenario.buildinput.schema.discover) → [`action.discover`](#gdd-node-action.discover) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.schema.discover"></a>

### `edge.verifies.scenario.buildinput.schema.discover`

[`scenario.buildinput.schema.discover`](#gdd-node-scenario.buildinput.schema.discover) → [`rule.discover`](#gdd-node-rule.discover) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.inventory.snapshot"></a>

### `edge.exercises.scenario.buildinput.inventory.snapshot`

[`scenario.buildinput.inventory.snapshot`](#gdd-node-scenario.buildinput.inventory.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.inventory.snapshot"></a>

### `edge.verifies.scenario.buildinput.inventory.snapshot`

[`scenario.buildinput.inventory.snapshot`](#gdd-node-scenario.buildinput.inventory.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.inventory.capture"></a>

### `edge.exercises.scenario.buildinput.inventory.capture`

[`scenario.buildinput.inventory.capture`](#gdd-node-scenario.buildinput.inventory.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.inventory.capture"></a>

### `edge.verifies.scenario.buildinput.inventory.capture`

[`scenario.buildinput.inventory.capture`](#gdd-node-scenario.buildinput.inventory.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.compiler.capture"></a>

### `edge.exercises.scenario.buildinput.compiler.capture`

[`scenario.buildinput.compiler.capture`](#gdd-node-scenario.buildinput.compiler.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.compiler.capture"></a>

### `edge.verifies.scenario.buildinput.compiler.capture`

[`scenario.buildinput.compiler.capture`](#gdd-node-scenario.buildinput.compiler.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.compiler.snapshot"></a>

### `edge.exercises.scenario.buildinput.compiler.snapshot`

[`scenario.buildinput.compiler.snapshot`](#gdd-node-scenario.buildinput.compiler.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.compiler.snapshot"></a>

### `edge.verifies.scenario.buildinput.compiler.snapshot`

[`scenario.buildinput.compiler.snapshot`](#gdd-node-scenario.buildinput.compiler.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.witness.snapshot"></a>

### `edge.exercises.scenario.buildinput.witness.snapshot`

[`scenario.buildinput.witness.snapshot`](#gdd-node-scenario.buildinput.witness.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.witness.snapshot"></a>

### `edge.verifies.scenario.buildinput.witness.snapshot`

[`scenario.buildinput.witness.snapshot`](#gdd-node-scenario.buildinput.witness.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.buildinput.witness.capture"></a>

### `edge.exercises.scenario.buildinput.witness.capture`

[`scenario.buildinput.witness.capture`](#gdd-node-scenario.buildinput.witness.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.buildinput.witness.capture"></a>

### `edge.verifies.scenario.buildinput.witness.capture`

[`scenario.buildinput.witness.capture`](#gdd-node-scenario.buildinput.witness.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.redirect.guard"></a>

### `edge.exercises.scenario.redirect.guard`

[`scenario.redirect.guard`](#gdd-node-scenario.redirect.guard) → [`action.guard`](#gdd-node-action.guard) · exercises

<a name="gdd-edge-edge.verifies.scenario.redirect.guard"></a>

### `edge.verifies.scenario.redirect.guard`

[`scenario.redirect.guard`](#gdd-node-scenario.redirect.guard) → [`rule.guard`](#gdd-node-rule.guard) · verifies

<a name="gdd-edge-edge.exercises.scenario.cache.snapshot"></a>

### `edge.exercises.scenario.cache.snapshot`

[`scenario.cache.snapshot`](#gdd-node-scenario.cache.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.cache.snapshot"></a>

### `edge.verifies.scenario.cache.snapshot`

[`scenario.cache.snapshot`](#gdd-node-scenario.cache.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.limit.discover"></a>

### `edge.exercises.scenario.limit.discover`

[`scenario.limit.discover`](#gdd-node-scenario.limit.discover) → [`action.discover`](#gdd-node-action.discover) · exercises

<a name="gdd-edge-edge.verifies.scenario.limit.discover"></a>

### `edge.verifies.scenario.limit.discover`

[`scenario.limit.discover`](#gdd-node-scenario.limit.discover) → [`rule.discover`](#gdd-node-rule.discover) · verifies

<a name="gdd-edge-edge.exercises.scenario.chain.accept"></a>

### `edge.exercises.scenario.chain.accept`

[`scenario.chain.accept`](#gdd-node-scenario.chain.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.verifies.scenario.chain.accept"></a>

### `edge.verifies.scenario.chain.accept`

[`scenario.chain.accept`](#gdd-node-scenario.chain.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.exercises.scenario.skill.discover"></a>

### `edge.exercises.scenario.skill.discover`

[`scenario.skill.discover`](#gdd-node-scenario.skill.discover) → [`action.discover`](#gdd-node-action.discover) · exercises

<a name="gdd-edge-edge.verifies.scenario.skill.discover"></a>

### `edge.verifies.scenario.skill.discover`

[`scenario.skill.discover`](#gdd-node-scenario.skill.discover) → [`rule.discover`](#gdd-node-rule.discover) · verifies

<a name="gdd-edge-edge.exercises.scenario.provider.align"></a>

### `edge.exercises.scenario.provider.align`

[`scenario.provider.align`](#gdd-node-scenario.provider.align) → [`action.align`](#gdd-node-action.align) · exercises

<a name="gdd-edge-edge.verifies.scenario.provider.align"></a>

### `edge.verifies.scenario.provider.align`

[`scenario.provider.align`](#gdd-node-scenario.provider.align) → [`rule.align`](#gdd-node-rule.align) · verifies

<a name="gdd-edge-edge.exercises.scenario.branch.guard"></a>

### `edge.exercises.scenario.branch.guard`

[`scenario.branch.guard`](#gdd-node-scenario.branch.guard) → [`action.guard`](#gdd-node-action.guard) · exercises

<a name="gdd-edge-edge.verifies.scenario.branch.guard"></a>

### `edge.verifies.scenario.branch.guard`

[`scenario.branch.guard`](#gdd-node-scenario.branch.guard) → [`rule.guard`](#gdd-node-rule.guard) · verifies

<a name="gdd-edge-edge.exercises.scenario.installation.guard"></a>

### `edge.exercises.scenario.installation.guard`

[`scenario.installation.guard`](#gdd-node-scenario.installation.guard) → [`action.guard`](#gdd-node-action.guard) · exercises

<a name="gdd-edge-edge.verifies.scenario.installation.guard"></a>

### `edge.verifies.scenario.installation.guard`

[`scenario.installation.guard`](#gdd-node-scenario.installation.guard) → [`rule.guard`](#gdd-node-rule.guard) · verifies

<a name="gdd-edge-edge.exercises.scenario.inventory.snapshot"></a>

### `edge.exercises.scenario.inventory.snapshot`

[`scenario.inventory.snapshot`](#gdd-node-scenario.inventory.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.inventory.snapshot"></a>

### `edge.verifies.scenario.inventory.snapshot`

[`scenario.inventory.snapshot`](#gdd-node-scenario.inventory.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.fresh.accept"></a>

### `edge.exercises.scenario.fresh.accept`

[`scenario.fresh.accept`](#gdd-node-scenario.fresh.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.verifies.scenario.fresh.accept"></a>

### `edge.verifies.scenario.fresh.accept`

[`scenario.fresh.accept`](#gdd-node-scenario.fresh.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.exercises.scenario.coverage.capture"></a>

### `edge.exercises.scenario.coverage.capture`

[`scenario.coverage.capture`](#gdd-node-scenario.coverage.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.coverage.capture"></a>

### `edge.verifies.scenario.coverage.capture`

[`scenario.coverage.capture`](#gdd-node-scenario.coverage.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.checks.accept"></a>

### `edge.exercises.scenario.checks.accept`

[`scenario.checks.accept`](#gdd-node-scenario.checks.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.verifies.scenario.checks.accept"></a>

### `edge.verifies.scenario.checks.accept`

[`scenario.checks.accept`](#gdd-node-scenario.checks.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.exercises.scenario.mode.snapshot"></a>

### `edge.exercises.scenario.mode.snapshot`

[`scenario.mode.snapshot`](#gdd-node-scenario.mode.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.mode.snapshot"></a>

### `edge.verifies.scenario.mode.snapshot`

[`scenario.mode.snapshot`](#gdd-node-scenario.mode.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.selection.snapshot"></a>

### `edge.exercises.scenario.selection.snapshot`

[`scenario.selection.snapshot`](#gdd-node-scenario.selection.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.selection.snapshot"></a>

### `edge.verifies.scenario.selection.snapshot`

[`scenario.selection.snapshot`](#gdd-node-scenario.selection.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.head.accept"></a>

### `edge.exercises.scenario.head.accept`

[`scenario.head.accept`](#gdd-node-scenario.head.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.verifies.scenario.head.accept"></a>

### `edge.verifies.scenario.head.accept`

[`scenario.head.accept`](#gdd-node-scenario.head.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.exercises.scenario.permission.accept"></a>

### `edge.exercises.scenario.permission.accept`

[`scenario.permission.accept`](#gdd-node-scenario.permission.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.verifies.scenario.permission.accept"></a>

### `edge.verifies.scenario.permission.accept`

[`scenario.permission.accept`](#gdd-node-scenario.permission.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.exercises.scenario.isolation.accept"></a>

### `edge.exercises.scenario.isolation.accept`

[`scenario.isolation.accept`](#gdd-node-scenario.isolation.accept) → [`action.accept`](#gdd-node-action.accept) · exercises

<a name="gdd-edge-edge.verifies.scenario.isolation.accept"></a>

### `edge.verifies.scenario.isolation.accept`

[`scenario.isolation.accept`](#gdd-node-scenario.isolation.accept) → [`rule.accept`](#gdd-node-rule.accept) · verifies

<a name="gdd-edge-edge.exercises.scenario.cases.discover"></a>

### `edge.exercises.scenario.cases.discover`

[`scenario.cases.discover`](#gdd-node-scenario.cases.discover) → [`action.discover`](#gdd-node-action.discover) · exercises

<a name="gdd-edge-edge.verifies.scenario.cases.discover"></a>

### `edge.verifies.scenario.cases.discover`

[`scenario.cases.discover`](#gdd-node-scenario.cases.discover) → [`rule.discover`](#gdd-node-rule.discover) · verifies

<a name="gdd-edge-edge.exercises.scenario.map.capture"></a>

### `edge.exercises.scenario.map.capture`

[`scenario.map.capture`](#gdd-node-scenario.map.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.map.capture"></a>

### `edge.verifies.scenario.map.capture`

[`scenario.map.capture`](#gdd-node-scenario.map.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.mode.capture"></a>

### `edge.exercises.scenario.mode.capture`

[`scenario.mode.capture`](#gdd-node-scenario.mode.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.mode.capture"></a>

### `edge.verifies.scenario.mode.capture`

[`scenario.mode.capture`](#gdd-node-scenario.mode.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.locator.capture"></a>

### `edge.exercises.scenario.locator.capture`

[`scenario.locator.capture`](#gdd-node-scenario.locator.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.locator.capture"></a>

### `edge.verifies.scenario.locator.capture`

[`scenario.locator.capture`](#gdd-node-scenario.locator.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.metadata.capture"></a>

### `edge.exercises.scenario.metadata.capture`

[`scenario.metadata.capture`](#gdd-node-scenario.metadata.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.metadata.capture"></a>

### `edge.verifies.scenario.metadata.capture`

[`scenario.metadata.capture`](#gdd-node-scenario.metadata.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.protect.guard"></a>

### `edge.exercises.scenario.protect.guard`

[`scenario.protect.guard`](#gdd-node-scenario.protect.guard) → [`action.guard`](#gdd-node-action.guard) · exercises

<a name="gdd-edge-edge.verifies.scenario.protect.guard"></a>

### `edge.verifies.scenario.protect.guard`

[`scenario.protect.guard`](#gdd-node-scenario.protect.guard) → [`rule.guard`](#gdd-node-rule.guard) · verifies

<a name="gdd-edge-edge.exercises.scenario.fault.guard"></a>

### `edge.exercises.scenario.fault.guard`

[`scenario.fault.guard`](#gdd-node-scenario.fault.guard) → [`action.guard`](#gdd-node-action.guard) · exercises

<a name="gdd-edge-edge.verifies.scenario.fault.guard"></a>

### `edge.verifies.scenario.fault.guard`

[`scenario.fault.guard`](#gdd-node-scenario.fault.guard) → [`rule.guard`](#gdd-node-rule.guard) · verifies

<a name="gdd-edge-edge.exercises.scenario.fault.align"></a>

### `edge.exercises.scenario.fault.align`

[`scenario.fault.align`](#gdd-node-scenario.fault.align) → [`action.align`](#gdd-node-action.align) · exercises

<a name="gdd-edge-edge.verifies.scenario.fault.align"></a>

### `edge.verifies.scenario.fault.align`

[`scenario.fault.align`](#gdd-node-scenario.fault.align) → [`rule.align`](#gdd-node-rule.align) · verifies

<a name="gdd-edge-edge.exercises.scenario.suite.capture"></a>

### `edge.exercises.scenario.suite.capture`

[`scenario.suite.capture`](#gdd-node-scenario.suite.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.suite.capture"></a>

### `edge.verifies.scenario.suite.capture`

[`scenario.suite.capture`](#gdd-node-scenario.suite.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.host.capture"></a>

### `edge.exercises.scenario.host.capture`

[`scenario.host.capture`](#gdd-node-scenario.host.capture) → [`action.capture`](#gdd-node-action.capture) · exercises

<a name="gdd-edge-edge.verifies.scenario.host.capture"></a>

### `edge.verifies.scenario.host.capture`

[`scenario.host.capture`](#gdd-node-scenario.host.capture) → [`rule.capture`](#gdd-node-rule.capture) · verifies

<a name="gdd-edge-edge.exercises.scenario.suite.snapshot"></a>

### `edge.exercises.scenario.suite.snapshot`

[`scenario.suite.snapshot`](#gdd-node-scenario.suite.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.suite.snapshot"></a>

### `edge.verifies.scenario.suite.snapshot`

[`scenario.suite.snapshot`](#gdd-node-scenario.suite.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

<a name="gdd-edge-edge.exercises.scenario.host.snapshot"></a>

### `edge.exercises.scenario.host.snapshot`

[`scenario.host.snapshot`](#gdd-node-scenario.host.snapshot) → [`action.snapshot`](#gdd-node-action.snapshot) · exercises

<a name="gdd-edge-edge.verifies.scenario.host.snapshot"></a>

### `edge.verifies.scenario.host.snapshot`

[`scenario.host.snapshot`](#gdd-node-scenario.host.snapshot) → [`rule.snapshot`](#gdd-node-rule.snapshot) · verifies

## Questions
