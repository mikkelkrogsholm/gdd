# From existing code to intended behavior

Read [GRAPHIFY](gdd/GRAPHIFY.md) and the existing project instructions. Inspect
actual code/local changes and retain its observed code revision separately from
the graph/artifact revision. Do not reset the checkout. Existing accepted intent
continues to govern until a visible authorized model change replaces it.

Use the [shared wiki](gdd/docs/knowledge.md) for the observed business behavior, requests for change and the reasons behind existing exceptions. Link one source section for each claim and preserve the original input. A question owned by the domain team can settle a conflict before the agent changes that behavior.

If no Graphify export or extractor is available, trace entry points, calls,
tests and data boundaries directly. Record source locations and confidence.
Use [the new model guide](new-project.md) to create a model when authorized.
Skip the import steps below in that case. No synthetic export is required.

If Graphify data already exists, preserve that file. If it must be produced, use
an available Graphify tool with known provenance; this skill installs no extractor
and assumes no implicit extraction route. For a standard versioned Graphify
export, use the default profile.

```sh
gdd graphify import graphify-out/graph.json --output observations
gdd validate observations --profile import.graphify
gdd graphify export observations --output recovered.graph.json
```

Use `graphify-0.9.75-ast` or `graphify-0.9.75-node-link` for the corresponding
legacy layouts. Compare recovered bytes to the preserved original and record the
hashes and actual result. An unsupported schema or unclear direction remains
UNKNOWN even when raw-byte integrity passes.
Producer revision/path/type claims are unverified observations, not source hashes,
GDD stable IDs, authority, or implemented contracts. The importer cannot recover
information lost before export.

Inspect `observations.json`. Select explicit observation IDs, proposed stable GDD
IDs/types, descriptions, and rationale in
[a mapping](gdd/schemas/graphify-mapping.schema.json). Select each proposed edge's
observation, stable edge ID, endpoints, relation, and rationale. A function is not
automatically an action; an observed call is not automatically an intended call.
Record omissions and material disagreements with the existing model.

A mapped edge must retain its observed endpoints and direction. For example,
module-to-function containment cannot be reversed into function-to-module
`owned_by`. Omit that observed edge with a reason and author the intended
ownership separately during refinement; retain the raw observation in the bundle.

```sh
gdd graphify propose observations --mapping mapping.json --output proposal.json
```

The adapter defaults to a `gdd/0.3` candidate. Select `--format gdd/0.2` (or
API `format="gdd/0.2"`) to continue a legacy model explicitly. The proposal and
mapping envelope versions stay `0.2`; `model_candidate.format` identifies the
selected standard. Preserve stable IDs and observations while refining the
candidate. Component boundaries/interfaces and action contracts/postconditions
must come from actual requirements; the adapter invents none. Model validity
alone does not establish readiness or authorize implementation.

The proposal is an unaccepted sketch. Review its interpretation under the current
mandate; imports and proposals do not change accepted requirements. Materialize
`model_candidate` relative to the proposal's original source URI, or explicitly
adjust that locator. Retain the observation source as non-normative provenance.
Verify source existence/code bytes independently before registering bindings.

When using a [requirement profile](gdd/docs/coverage.md), inspect its full
list for duties absent from the observed code. Record process responsibilities
and unanswered questions even when no existing action implements them.

Apply [PDD](gdd/docs/pdd.md) when turning observations into contracts.
Distinguish obligations to preserve, defects to correct, assumptions about
unseen paths and the evidence needed to check each decision.

Validate and show the proposed graph, resolve its scoped contract questions using
actual requirements and code, and refine a bounded implementation target through
[the new-project route](new-project.md). Report observation integrity separately
from model validity/readiness. Continue implementation only when its own mandate,
readiness, and prerequisites are established.

## Modernize or rewrite

Keep the requested scope. The existing graph describes the baseline. A target
design can preserve public behavior while changing components and languages.

1. Capture the old version, representative inputs, observed outputs, integration
   boundaries and known defects. Record which differences the owner accepts.
2. Design the intended graph from the requirements. Record why a boundary moves,
   keep stable domain IDs and identify contracts that callers still rely on.
3. Prepare independent checks for parity and for intentional changes. Include
   failure paths, stored data, migrations and rollback where relevant.
4. Use the [change guide](change.md) to implement and integrate. Compare the
   same inputs against both versions. Report exact matches, justified differences,
   failures and untested environments separately. Never silently replace a
   reference output with the new implementation's output.
5. Exercise a later change against the integrated result. Recheck old contracts
   and explain any remaining difference between observed and intended structure
   with the [alignment guide](gdd/docs/alignment.md).
