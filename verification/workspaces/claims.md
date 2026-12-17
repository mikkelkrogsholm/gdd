---
type: engineering-standard
title: Workspace contracts
---
# Workspace contracts

## Baseline

The starting commit was `f09f9f08965388dd8b0454c01d532d883532694f` with
local Guard and regulatory catalog work already present. The original decision
model is `sha256:e47352a63944bcc4645391c56acaade33a7a36e848bbcb6c3d858570d7b28a6c`.
It remains an independent member. Replacing it would reissue the kernel plans
for an unrelated feature.

The original five-action PDD plan had model and readiness PASS, no mapping
gaps and evidence UNKNOWN. Its ledger contains only plans. The four baseline
Rust targets passed 21 cases. The optional Python case was skipped. No new
Verus run was claimed. Local impact from `action.evidence` found
`action.gate` via `edge.assess`. It rejected `cli::action.pdd` as a local ID.
Supporting context included other interfaces of the component. They are
not all callers. Graphify 0.9.103 extracted 140 nodes and 277 links from
copies of src/decision.rs, src/model/{impact,context,pdd}.rs and src/cli/pdd.rs
with the src prefix removed. Both show and Plan::text were present, but the
only calls edge from cli_pdd_show went to cli_pdd_hostargs_load.

## Decisions before implementation

Each repository keeps its own manifests. A workspace names graphs independently
of local project IDs, links reviewed endpoints and names products by roots.
A qualified node is a graph key and local ID. Bind a source revision, model,
ledger and reviewed code paths to a capture. A missing input must leave an
explicit gap or fail the operation. Static observations are leads for review.
Published slices should be usable without credentials to the source repositories.

## Independent challenges

| Claim | Falsifying observation | Independent check |
| --- | --- | --- |
| Identity and provenance | Two repositories both define action.run and a caller jumps to the wrong one, or an uncommitted edit changes a pinned result. | Initialize two Git repositories, commit fixtures, alter the working file and compare reported IDs, commit IDs and file hashes to Git and literal expected values. Also include two graphs from one repository. |
| Direction and impact | An upstream dependency is reported as a consumer, a cycle loses a caller or a shared rule makes unrelated actions consumers. | Enumerate all 512 adjacency matrices on three vertices. Use Boolean transitive closure, independent of production traversal. Check both orientations, exact reached sets and every witness step. Separately compare literal product, rule, scenario and check IDs. |
| Bounded reads | A one-hop query needs a distant repository, silently omits a neighbor or accepts a modified object. | Publish, detach sources, remove a distant object and query a small radius. Require an explicit boundary. Corrupt a needed object and require failure. Exercise at least 300 repository registrations. |
| Reassessment | A missing target looks complete, a removed dependency is forgotten, or a stale success survives a provider edit. | Compare independently prepared snapshots with one changed provider and one disconnected control. Break a pin, remove a link, alter a binding, and check the resulting classification. A plan alone never establishes implementation PASS. |
| Presentation | The native graph drops a qualified endpoint or invents a dependency for display. | Compare the viewer's node and edge IDs with a query result. Render a headless frame. |
| Use on GDD | The impact report cannot locate the actual CLI consumer of Plan::text or predicts a change to the unaffected workspace command. | Save the prediction before editing the renderer. Compare the public Rust result and actual CLI outputs before and after the edit, including JSON, text and strict exit behavior. |

The tests cover declared relationships, exact sampled inputs and finite graph
families. They cannot establish completeness of source discovery, compatibility
with an untested consumer, integrity of an untrusted publisher, or production
latency. A stable comparison is about the captured basis of a conclusion.
Implementation evidence, permission to act and a product release remain
separate decisions. No claim here extends the scope of the existing Verus proof.
