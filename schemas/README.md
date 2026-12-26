# GDD 0.3 JSON Schemas and preserved 0.2 schemas

All schemas use JSON Schema Draft 2020-12 and can be used with an existing schema validator. They define representation, not a complete GDD validator.

[capabilities.schema.json](capabilities.schema.json) describes the
`gdd capabilities` response. Consumers can ignore extra fields and query
available interfaces without loading a model.

[workspace.schema.json](workspace.schema.json) describes the optional
[workspace manifest](../docs/workspaces.md). Publication also checks local
resource paths, identity collisions, link endpoints and any model pins.

[coverage.schema.json](coverage.schema.json) describes the optional profile,
project assessment and coverage report. The [guide](../docs/coverage.md)
explains revision checks, exclusions and evidence.

[law.schema.json](law.schema.json) describes the source passage returned by
`gdd law show` and the XML comparisons returned by `gdd law check` in JSON mode.
The [source guide](../docs/coverage.md#look-up-and-check-the-law) explains the
difference between checking a local file and checking the EU index.

The optional [verification profile](../docs/verification-profiles.md) is in
`project.verification_profile` of [gdd.schema.json](gdd.schema.json). The
[workflow schema](workflow.schema.json) covers the packet's effective levels
and the host's `block` event.

[pdd.schema.json](pdd.schema.json) describes the language-neutral
`gdd-pdd/0.1` projection and the optional method intent mapping under
`$defs/intent`. Resolve its check references using the bundled report schema.
See [Proof-Driven Development](../docs/pdd.md).

[model-diff.schema.json](model-diff.schema.json) describes the informative
`gdd-model-diff/0.1` comparison output. Exact declaration changes and advisory
structural indicators do not establish semantic weakening, historical ID reuse,
authorization or implementation evidence. See [model comparison](../docs/model-diff.md).

[status.schema.json](status.schema.json) and [impact.schema.json](impact.schema.json)
describe read-only project overviews and explained potential change consequences.
They are local tool contracts outside the core GDD formats. See
[inspection coverage](../docs/inspection.md); status is not a project-complete
verdict and potential impact is not write ownership or verified runtime behavior.

[code-observation.schema.json](code-observation.schema.json) describes the
informative `gdd-code-observation/0.1` static Python observer output. It is
outside the GDD core and does not extend `gdd-report/0.2` or establish trusted
implementation evidence. See [the Python profile](../docs/python-imports.md).

[architecture-observation.schema.json](architecture-observation.schema.json)
describes shared typed facts. [package-policy.schema.json](package-policy.schema.json)
describes a separate pinned declaration ban. See the [workspace
example](../verification/architecture/layers/README.md) for the corresponding
capture and Rust report. Validation of the outer format alone cannot
establish freshness, identities, or completeness.

| Schema | Document |
| --- | --- |
| gdd.schema.json | GDD 0.3 model manifest and safely loaded YAML/JSON |
| gdd-0.2.schema.json | Preserved GDD 0.2 model contract |
| fragment.schema.json | GDD 0.3 local node/edge fragments |
| fragment-0.2.schema.json | Preserved GDD 0.2 fragment contract |
| extension.schema.json | Declaration of custom kinds/relations and their data schemas |
| records.schema.json | Bindings, decisions, check plans and evidence |
| report.schema.json | Scoped check results and diagnostics |
| snapshot.schema.json | Byte assets and model snapshot identity |

[validator-inputs.schema.json](validator-inputs.schema.json) is an informative tool schema with `$defs` for host, package, parallel and import. It describes the [validator's](../VALIDATOR.md) API envelopes and is not a seventh normative GDD document format. It was derived from the [Python input schema helper](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/gdd_validator/validator.py).

[observations.schema.json](observations.schema.json) and [graphify-mapping.schema.json](graphify-mapping.schema.json) describe the [Graphify adapter's](../GRAPHIFY.md) observation bundle and explicit mapping to a proposal. These are tool formats outside the six GDD core documents. The original is preserved alongside the index; schema PASS alone does not verify integrity/projection.

Duplicate YAML keys, aliases, fragment loading, global ID collisions, reference resolution, endpoint kinds, state semantics, extension semantics, readiness and authorization require additional checks under [VALIDATION](../standard/VALIDATION.md). A schema PASS must not be presented as model PASS.

Schemas have local identifier URIs under `https://gdd.example/`; this is not a published service. Identifier references, including the two model versions in the view schema, resolve to included package assets through an offline registry; network retrieval is not required or authorized. Validation must be possible offline with the included files. `format: date-time` must be validated with format assertion enabled when checking exception expiry.

The selected Draft 2020-12 contract is described by [JSON Schema](https://json-schema.org/draft/2020-12). The concrete GDD fields and semantics are this draft's own proposals.

[native-view-state.schema.json](native-view-state.schema.json) describes the desktop viewer’s live semantic projection export. All references in this informative schema resolve within the same file. [Native view-state fields](../VIEWER.md#save-the-current-native-projection)

[view.schema.json](view.schema.json) and [view-state.schema.json](view-state.schema.json) describe the released HTML viewer's embedded payload and interactive visibility manifest. They are informative tool contracts. Model fields, exact records/ID partitions and renderer bytes are checked separately; view state does not change snapshot identity.

[workflow.schema.json](workflow.schema.json) describes the agent workflow's request, workplan, packet and event envelopes. It is an informative tool format (`0.1`), supports GDD 0.2/0.3. Complete derived plans are verified against current model bytes and selected check plans; schema alone proves neither package integrity, authorization nor execution.


Model/fragment 0.3 adds boundary responsibility/rationale/exclusions, action
postconditions and broad advisory principle labels. Other core envelopes remain 0.2
because their representation is unchanged. Schema alone does not establish interface
ownership, cross-component public calls, readiness or review execution.

[boundaries.schema.json](boundaries.schema.json) describes a derived, scoped public
view. [design-review.schema.json](design-review.schema.json) describes raw advisory
review claims. These are informative tool envelopes, not additional authoritative
registries. Workflow 0.1 packets derived from 0.3 include boundary projections and four
review topics; their bytes are checked against the authoritative model by workflow
verification. Legacy 0.2 packets retain their previous representation.
