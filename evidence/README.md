# Verification evidence and English presentation

The [December 25 critical review](critical-review/README.md) records
independent code and product findings, an acceptance counterexample and
18 paired implementation trials. Its [protocol](critical-review/protocol.md)
and [measurements](critical-review/measurements.csv) separate observed
costs from claims about larger projects. The [six repair checks](critical-review/repairs.md)
link the original failures to regression tests and their limits.
The [vision review follow-up](critical-review/vision.md) covers the next
six checks across Model, Verify and Coordinate, including an executable
PDD host and a comparison of scoped context on 30 actions.

The [decision checks](gdd-self/README.md) apply GDD and PDD to GDD's own
Rust code. They combine a formal proof, independent tests and isolated
changes to both the implementation and its contract.

The [complete tutorial review](tutorial-0.1/README.md) records the actual
graph-to-code-to-evidence journey, isolated assertion failure and currentness
controls, documentation cleanup and historical-note provenance. Its composed
verification preserves the first failed wheel-location check and corrected rerun.

The [stable-ID model comparison review](model-diff-0.1/README.md) records
`gdd diff`, conservative partial coverage, structural advisory controls,
archived-model comparison, full local conformance and an installed wheel. It
also links the separately scoped external-pilot and proposed-policy decisions.

The [second-runtime access trial](second-runtime-2026-10-20/README.md) preserves
Claude Code skill discovery and actual HTTP 401 failures before model execution.
Both journeys remain unverified; the repeatable preparation does not establish
second-runtime coverage.

The [read-only inspection review](inspection-0.1/README.md) records `gdd status`
and `gdd impact`, separate assessment and coverage contracts, explained dependency
witnesses, full local conformance, focused Python 3.11–3.14 checks and a fresh wheel.

The [static Python code-observer review](code-check-0.1/README.md) records
`gdd check-code`, current binding mappings, direct/transitive architecture
controls, focused Python 3.11–3.14 coverage, full local conformance and an
installed wheel. Observations remain separate from trusted implementation evidence.

The unreleased package 0.8.0 [CLI and first-use review](cli-first-use-0.8.0/README.md)
records the first issue-triage milestone, full local Python 3.11–3.14 coverage,
named conformance results, preserved offline artifacts and a fresh installed wheel.

The renderer 0.3.0 [Cytoscape migration review](viewer-cytoscape-0.3.0/README.md)
records fCoSE placement, overlapping community extents, preserved graph data,
one-file offline export and fresh integrated browser and installed-wheel checks.

The renderer 0.2.1 [layout review](viewer-layout-0.2.1/README.md) records
community-aware force placement, collision checks, preserved graph identity and
fresh before/after captures of the same concert model.

The package 0.7.0 repository-readiness work is recorded in
[the readiness review](repository-readiness.md): safe project start, installed
skill/CLI journeys, host helpers, current installation and conformance checks,
MIT licensing and concert archive recovery. Its raw receipts identify the actual
working-tree bytes and tested runtime; they do not replace earlier executions.

The English 0.5.1 verification is collected in [the localization review](english-review.md).
The repository's current prose, models, interface, generated graph and screenshot
presentations are English. Package 0.5.1 and renderer 0.1.4 identify that English GDD 0.2 release.
The subsequent GDD 0.3/package 0.6.0 verification is collected in
[the 0.3 review](gdd-0.3-review.md). Older execution reports remain tied to their
original source states.

Earlier reviews describe executions against earlier source states. Their dates,
results, tool versions, hashes and revision claims have not been rebound to the
translated sources. Their original bytes are available in the
[pre-English Git state](https://github.com/mikkelkrogsholm/gdd/tree/2ced75a5cdd4e5521282c5e9c596da7c2dc83aac).
Translated prose is an English presentation of those historical results.

The current historical screenshot paths contain new English reconstructions.
They are not the original review-round captures. The
[screenshot provenance map](english-screenshot-provenance.json) records each
original Git hash, replacement hash and fresh capture path. The
[text presentation map](english-presentation-provenance.json) similarly records
translated tracked artifacts without changing their old execution claims.

The already-English Graphify raw observations, producer assets, native-agent
model, native run event chain and application evidence retain their original
bytes. Proper names, technical identifiers and intentional Unicode test data
are data rather than translated explanatory prose.
