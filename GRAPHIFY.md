# Graphify → GDD

The Graphify adapter preserves the received artifact's bytes and indexes its nodes and relations as observations. An explicit mapping selects observations for an unaccepted GDD model proposal.

## Native CLI

Import the persisted `graphify-out/graph.json` produced by a standard
`graphify update .`. The current profile is the default.

```sh
gdd graphify import graphify-out/graph.json --output observations
gdd graphify validate observations
gdd graphify export observations --output recovered.graph.json
```

For the historical AST example, select the legacy profile. The example mapping
identifies records in this exact snapshot.

```sh
cargo run --bin gdd -- graphify import examples/graphify/raw.ast.json \
  --profile graphify-0.9.75-ast --output observations
cargo run --bin gdd -- graphify validate observations
cargo run --bin gdd -- graphify export observations --output recovered.graph.json
cargo run --bin gdd -- graphify propose observations \
  --mapping examples/graphify/mapping.json --output reviewed-proposal.json
```

`recovered.graph.json` contains the original bytes, including whitespace, unknown fields and order. Import, export and propose each require a new output name. The proposal command writes the same JSON envelope to the file and stdout. Its model defaults to `gdd/0.3`. Use `--format gdd/0.2` for a legacy model.

Rust compares numeric identities exactly, including finite values such as `1e-4000`. Python adapter 0.1.2 reports UNKNOWN when conversion to its numeric representation would lose the value. Both implementations revalidate supported historical observation bundles. The migration guide documents the native library calls and differences in projection capacity. [Rust migration guide](docs/rust-migration.md#observe-graphify-json-in-memory)

## Bundle and identity

| File | Content |
| --- | --- |
| graphify.raw.json | Exact copy of the received input; no normalization or sorting |
| observations.json | Agent-readable index, raw payload projections, revision-bound identities, producer claims, and binding candidates |
| import.report.json | Actual checks in `gdd-report/0.2`; model revision is null because import does not create an authoritative model |
| README.md | Meaning and trust boundary of the observation layer |

An observation record's canonical identity is `(artifact_revision, JSON Pointer)`, for example `sha256:…` and `/links/4`. The short `observation.edge.h…` ID is derived deterministically from this identity. The producer's own ID and its JSON type are preserved separately. New bytes or a new array order produce new snapshot identities; they are not stable symbol IDs across re-extraction.

Two identical relations each receive their own record. A `multigraph:false` flag is never used as a reason to deduplicate a raw array. Communities, `community=0`, top-level/nested hyperedges, and unknown metadata are preserved. Hyperedges are not expanded into a clique.

## Supported profiles

| Profile | Input contract |
| --- | --- |
| graphify-node-link-v1 (default) | Persisted `graph.json` with integer `graph.schema_version` equal to 1, `nodes`, `links`, boolean `directed`/`multigraph`, and object `graph`. Link order follows Graphify's serialized arcs. |
| graphify-0.9.75-ast | `nodes` and `edges` from the examined extractor. Nodes have id, label, file_type, and source_file; edges have source, target, relation, confidence, and source_file. A confidence score is optional. Raw source→target order has the direction declared by the AST profile when no directed flag contradicts it. |
| graphify-0.9.75-node-link | `nodes`, `links`, boolean directed/multigraph, and object graph from the JSON export. Hyperedges, communities, norm_label, extra fields, and commit claims are preserved. |

The current profile follows the persisted file schema and has been exercised
with Graphify **0.9.103** and **0.9.126**. New producer releases that emit the
same schema and satisfy its layout are accepted. Additional producer fields
remain in the original bytes. An unknown schema produces UNKNOWN at its
declared location before GDD projects records. The tested
[schema-1 export](examples/graphify/export.schema-v1.json) comes from Graphify
0.9.126. See the [upstream serializer](https://github.com/Graphify-Labs/graphify/blob/v0.9.126/graphify/export.py).

The unversioned legacy profiles retain the Graphify 0.9.75 contracts. Select
one explicitly for its corresponding fixture or capture. The producer source
hashes are retained in [producer-evidence.json](examples/graphify/producer-evidence.json).
Optional `--producer-version` and `--code-revision` values are
**unverified caller claims**. GDD records embedded producer claims at their
actual top-level or nested JSON Pointers. Conflicting claims or presence of
both `edges` and `links` yield UNKNOWN.

Strings, integers, and safely preserved finite numeric identities are supported without string coercion; `1` and `"1"` are different. Bool/null/object identities are invalid. In the Python adapter, numbers that the JSON projection would round to a different decimal value or cannot convert yield UNKNOWN before reference resolution; original bytes are preserved and can still be exported. The JSON constants NaN/Infinity are invalid and yield FAIL.

The raw projection supports JSON container depth up to 256: the root object/array counts as 1, each nested object/array adds 1, and scalars and keys do not count. Greater depth or exhausted runtime capacity yields UNKNOWN/FORMAT_UNSUPPORTED with a compact byte-identity index without producer records. The original is preserved for hash-checked export; compact depth indexes provide no verified producer projection or usable model proposals. Readable historical full deep indexes are assessed as UNKNOWN in the projection check. An index that the runtime cannot load at all cannot provide a verified original hash for export.

## What PASS means

The report keeps raw integrity, layout, nodes/references, direction, code candidates, and projection separate. Intact original bytes can have PASS while direction is UNKNOWN. FAIL takes precedence in the aggregate, but unresolved checks are retained.

The schema-1 exporter restores source-to-target order before serialization,
including on graphs with `directed:false` in NetworkX. GDD uses that order as a
producer assertion. For legacy node-link files with `directed:false`, direction
is UNKNOWN unless valid `_src`/`_tgt` markers supply it. The importer validates
marker completeness, endpoint agreement and consistency with `directed:true`.

Exit 0 means the requested import checks passed. Exit 2 means the input is preserved but a required property cannot be determined, such as direction or layout. Exit 1 means a known failure, such as ambiguous endpoints, corrupt bytes, or a modified index. Export can reconstruct intact bytes from input with an unknown/invalid layout; the accompanying report retains the original semantic result. A corrupt index/original hash cannot be exported through this operation.

Code candidates require the producer's file_type=code and a supported code-file extension. Documents/papers/images/knowledge are separate observations. This is candidate classification, not verified source existence or implementation evidence. `source_file/source_location` are unverified locator claims; an artifact hash is neither a source-file hash, Git revision, nor GDD model revision.

Raw-derived index fields are recomputed during validation. Changes to records, classifications, Pointers, or producer claims are detected against the original. Caller claims, however, are current inputs to the projection and are not authenticated; even coordinated changes to them provide no verified code or authority. `input_claims.trust` and binding-candidate status are always unverified. Preserve/pin the artifact revision through the project's trusted process when its identity must be compared with a previously accepted snapshot.

The adapter can preserve everything in the received input. It cannot reconstruct information that Graphify already removed before export. The actual fixture shows 5 raw AST edges and 5 in export with original_links, but only 3 through the simple builder/export path. This is documented in [the example](examples/graphify/README.md).

## Continue through agents

The agent reads observations.json and the original, clarifies desired behavior, and chooses the interpretation in a separate mapping document:

```sh
cargo run --bin gdd -- graphify propose examples/graphify/observations \
  --mapping examples/graphify/mapping.json --output reviewed-proposal.json
```

The mapping lists the project's id/title/goal, selected observations, desired model IDs/core types, and rationale. Relations require an explicit relation, ID, and endpoints. Types such as function/class do not automatically become action/entity. An observed calls edge does not automatically become a normative GDD edge.

Proposals default to a `gdd/0.3` candidate. Use CLI `--format gdd/0.2` or API `format="gdd/0.2"` when continuing a legacy model; `--format gdd/0.3` selects the current format explicitly. Unsupported targets are rejected. The mapping contract remains `gdd-graphify-mapping/0.2`.

The result is `gdd-graphify-proposal/0.2` with `status: proposed`, `model_candidate`, the explicit mapping, omitted observation IDs, and unverified binding candidates. The envelope version describes the proposal structure, while `model_candidate.format` identifies the selected GDD standard. The candidate is a valid GDD sketch with a provenance reference to raw input, role=observation/normative=false, and blocking contract questions. It receives no workflow state, accepted receipt, check evidence, or invented spec_revision.

Components receive no invented boundary rationale or interfaces, and actions receive no invented contracts or postconditions. An open question blocks implementation and acceptance; model validity is not readiness or evidence that the implementation satisfies intent. Resolve these omissions from trusted requirements during refinement.

The agent can then apply the proposal as an ordinary authorized model change under the project's existing mandate. Source promotion/model change must be visible; existing accepted requirements are not changed by import/propose. The source URI is relative to the proposal file's location; materialize model_candidate there or adjust the locator explicitly. A binding can only be registered as observed/checked once targets, implementation, model snapshot, and actual source/code revisions are known.

The root validator accepts an observations bundle directly. To include a model
in the report, supply the observations with `--graphify`.

```sh
cargo run --bin gdd -- validate examples/graphify/observations --profile import.graphify
cargo run --bin gdd -- validate examples/concert.gdd.yaml --profile model \
  --profile import.graphify --graphify examples/graphify/observations
```

For raw JSON, the validator uses the current persisted profile by default.
Select an alternative with `--graphify-profile` and supply an optional version
claim with `--graphify-producer-version`. A combined report uses the
model's scope and snapshot revision. Observation checks retain their own
diagnostics. Establishing a link to an implementation requires revision-bound
bindings and actual checkers.

## After a Graphify update

Run `graphify update .` to refresh the producer graph. Import that file to a new
observation directory and keep the previous capture. Each bundle retains the
bytes and record identities of its own snapshot. Compare the new and previous
captures against the same reviewed mapping. See the
[alignment workflow](docs/alignment.md#review-a-refactor).

Run the local producer check when evaluating a Graphify upgrade. It runs the
chosen executable against the small reservation fixture, edits the fixture and
checks the next export, expected calls, and byte recovery. It uses a temporary
directory and Graphify's code-only update.

```sh
cargo run --locked -p gdd-conformance -- graphify-live
# Supply both executables to exercise a version upgrade on the same graph.
cargo run --locked -p gdd-conformance -- graphify-live \
  --previous-producer /path/to/old/graphify --producer /path/to/new/graphify
```

## Library API and verification

The [Rust integration guide](docs/rust-migration.md#import-verify-and-recover-graphify-files)
shows how to call `gdd::graphify` for import, verification, export and proposal
generation. The [v0.8.0 API](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/GRAPHIFY.md) documents the
Python package at its release revision.

The [observation schema](schemas/observations.schema.json) and
[mapping schema](schemas/graphify-mapping.schema.json) describe the adapter’s
tool contracts. A proposal requires verified original bytes and a supported
projection. Supply a source locator that resolves from the candidate model.

```sh
cargo test --locked -p gdd
cargo run --locked -p gdd-conformance -- standard
cargo run --locked -p gdd-conformance -- graphify
```

The 58 standard cases include the two original import conditions. The
[adapter cases](conformance/graphify-cases.yaml) check projection and
byte recovery, including reference, precision, direction and integrity failures.
The [historical Graphify review](evidence/graphify-review.md) records the checks
executed on its original revision.
