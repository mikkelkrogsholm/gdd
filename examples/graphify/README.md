# Existing code → Graphify → GDD proposal

[code/reservation.py](code/reservation.py) is a small source fixture. Graphify
produced the captures from this file using local code extraction.

| Artifact | Nodes | Edges | Production |
| --- | ---: | ---: | --- |
| [raw.ast.json](raw.ast.json) | 3 | 5 | extract_python |
| [export.directed.json](export.directed.json) | 3 | 5 | directed build + to_json(original_links) |
| [export.undirected.json](export.undirected.json) | 3 | 5 | undirected build + to_json(original_links) |
| [export.collapsed.json](export.collapsed.json) | 3 | 3 | simple graph + to_json without original_links |
| [export.schema-v1.json](export.schema-v1.json) | 3 | 3 | Graphify 0.9.126 `graphify update` in a temporary directory containing only `reservation.py` |

The three parallel reserve→Reservation records in the 0.9.75 AST are
parameter_type-reference, return_type-reference, and calls. The collapsed
export demonstrates loss before the adapter's input.
[producer-evidence.json](producer-evidence.json) describes the historical
0.9.75 captures and their input and producer hashes.

The schema-1 capture has SHA-256
`bda4f7a9f0074c75649f6de6878b543fc884ff6e46cfc14ad6cc6dcef7af3f6d`.
It records serialized caller-to-callee order despite `directed:false`.
Reproduce the process with the
[local producer check](../../GRAPHIFY.md#after-a-graphify-update).

[The observation bundle](observations/observations.json) is the importer's actual output from raw.ast.json. [mapping.json](mapping.json) is an explicit, informative interpretation of the module, reserve, and the constructor. It is used for the [unaccepted proposal](observations/proposal.json), which contains GDD sketches and open contract questions. It is not an automatically generated accepted standard model.

Use the [installed Rust CLI](../../INSTALL.md#install-the-rust-cli-and-viewer)
from the repository root. Choose new paths for the recovered graph and proposal.

```sh
gdd validate examples/graphify/observations --profile import.graphify
gdd graphify export examples/graphify/observations --output recovered.json
gdd graphify propose examples/graphify/observations \
  --mapping examples/graphify/mapping.json --output proposal.json
```

To reproduce the original extraction, use the [v0.8.0 producer script](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/conformance/generate_graphify_fixture.py)
in a separate checkout. Set `GRAPHIFY_PYTHON` to the absolute path of an
interpreter with `graphifyy==0.9.75`, `networkx==3.7`, `tree-sitter==0.25.2`
and `tree-sitter-python==0.25.0`. The script rewrites the producer artifacts
and evidence in that checkout.

```sh
GDD_PRODUCER_TREE="$(mktemp -d)/gdd"
git worktree add --detach "$GDD_PRODUCER_TREE" 0dbb10b8c193f55c9777405de3f4ae22ac2d0825
(
  set -e
  cd "$GDD_PRODUCER_TREE"
  "$GRAPHIFY_PYTHON" conformance/generate_graphify_fixture.py
  git diff -- examples/graphify
)
```

Graphify is not a runtime dependency of the GDD adapter. See [GRAPHIFY.md](../../GRAPHIFY.md) for profiles, direction, trust boundaries, and the agent workflow.
