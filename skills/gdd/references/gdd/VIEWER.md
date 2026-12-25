# Interactive GDD graph

## Explore a workspace

Open a [workspace](docs/workspaces.md) directory with `gdd-viewer gdd-index`.
Select a graph and choose **Open**, or a product and **Trace product**. Enter a
qualified ID, file path or function name in **Locate**. Inspect a node and choose
**Dependencies**, **Neighbors** or **Impact**. **Back** and **Overview** change
scope. Use the partial-results menu to inspect gaps and continue at a boundary.

Open a saved JSON query or impact report named `report.gddslice` directly
to browse offline. A detached slice shows only its captured scope. Its
continuations need the original index. Work and wiki overlays apply to
single-project views.

## Share a native view

To try the [concert reservation graph](examples/concert-0.3.gddview) with an
installed viewer, run `gdd-viewer examples/concert-0.3.gddview` from the repository root.
The [example gallery](examples/README.md#open-a-native-example) includes both concert model
versions, a product journey and the runnable concert application's graph.

To create your own view, build the CLI and desktop viewer from the repository root. Save a graph with
the Rust CLI, then open its file in the native viewer.

```sh
cargo build --locked -p gdd -p gdd-viewer
target/debug/gdd view examples/fragmented.gdd.yaml --scope component.notes --output notes.gddview
target/debug/gdd validate examples/fragmented.gdd.yaml --profile visualization --view notes.gddview
target/debug/gdd-viewer notes.gddview
```

Send the single `.gddview` file to a recipient with `gdd-viewer` for their
platform. Opening it works offline with the original model, fragments, declared
sources and extension files removed. The viewer reads passive UTF-8 JSON. Its
native graph, search and inspector work without Python, JavaScript or a browser.
[Native viewer controls and system requirements](crates/viewer/README.md)

To [follow a workflow](docs/work-overview.md) as it changes, open
`gdd-viewer MODEL --run RUN`. The progress dashboard shows assigned work,
reviews, blockers and graph targets outside the plan. Add `--host-context FILE`
to check evidence against the current code. Use `--work REPORT.json` for
a fixed capture on a matching model or saved view. Live runs require the
original model and a local journal.

Omit `--scope` for the whole graph, or repeat it to combine nodes' context
closures. The saved list and canvas include nodes in that closure and edges
whose endpoints both belong to it. The inspector can follow a connection
outside this scope and display the original source file, JSON pointer and
canonical node record. A scoped file contains the complete model and should
only be shared with someone who can read the whole model.

The inspector opens on **Model overview**. Read the project goal, expand
**Project fields**, inspect a declared source or question, or expand **Model
snapshot** for the captured asset paths and digests. The overview shows the
full graph counts and node types alongside the saved scope. Under **Current
view**, expand a count to see the canonical node and edge IDs visible, filtered
within scope, or outside the saved scope. Choose **Model overview** or press
Alt+Home from any record to clear the selection and keep the current drawing.

Select an action to follow the same ID across three inspector tabs.
**Model** shows the contract and links. **Verify** shows the effective
level, the action's strict PDD gate and individual method results.
**Coordinate** shows package assessments at capture. An action can have
open obligations even when a package passed. Open the original model and
its journal with `gdd-viewer MODEL --run RUN --host-context HOST.json`
to reassess the current checks. Saved reports cannot supply host trust.
The tabs are read-only. A saved graph alone cannot establish current test results.

For both a direct model and a saved view, select a node or edge to see its
declaring file and JSON Pointer. **Source references** and **Design references**
show the source ID, purpose and exact selector. Expand **Inspect source** to
read the source declaration, including its URI and any declared SHA-256 digest.
Source inspection uses the captured metadata and displays URIs as text.

The native **Perspective** selector works with a model file or a saved view.
Choose **User journey**, **Components**, or **Data model** to narrow the list
and drawing to the projection's canonical node and edge IDs. **All graph**
uses the complete saved scope. **Search graph** matches node IDs and the full
text of node and edge records, including descriptions, contracts and exact
numbers. A matching edge includes its eligible endpoints. **Kind** narrows
the node list and canvas. **Community** includes the community and its
direct `member_of` members, including shared members. **Relation** limits
the edges between the remaining nodes. Counts report visible nodes and edges
against the full model.

The graph opens with scenarios and their incident edges hidden unless a saved
scope seed is a scenario. **Show scenarios** displays the total scenario count
and toggles their visibility within the active filters. A matching search or
the `scenario` kind can reveal scenarios while the checkbox is clear.
**Reset filters** enables **Show scenarios**, restores All graph within the
saved scope, and turns folding off.

Enable **Fold communities** to draw each direct member inside its first visible
community by canonical ID. The node list keeps every matching node. Select a
figure to inspect its represented nodes, internal edge IDs and directed
bundles. Each bundle joins an ordered pair of figures and retains every
original edge ID. Click the arrow or count badge to inspect its edges and
follow their declared endpoints. A representative’s own self-loop remains a
drawn bundle. A loop on a folded member is internal to its figure. Folding
applies to the current window and follows the active filters and perspective.

In the inspector, a **Related perspectives** link reveals the selected node
in another lens and clears the filters when the node is in scope.
Expand **[Graph gaps](docs/gaps.md)** to inspect missing links, state transitions
and review questions. Select a finding to reveal its target. Perspective links
outside a saved scope remain available below the report. Journey steps show the user action and system response.
Actors show their goal.

Select a GDD 0.3 component to read its responsibility. Expand **Boundary
rationale and exclusions** to see its design rationale and excluded work.
Follow a public action and expand **Action contract** to read its declared
contract, including postconditions. GDD 0.2 components link their declared
interfaces. Missing declarations and explicitly empty lists are shown separately.

Select a GDD 0.3 community to inspect its **Derived public boundary** and follow
public action links by provider. Expand **Membership basis, calls and omissions**
to see which members account for each participating component, unresolved
members, inbound, outbound, internal and unresolved calls, and calls or
components omitted by the saved scope. Each community classifies calls
independently. Membership grants no permissions. The native viewer uses the
boundary saved in a scoped file even when filters or folding change.

The native artifact uses format `gdd-native-view/0.1`, generator name
`gdd-viewer`, generator version `0.1.0` and profile `gdd-viewer-native/0.1`.
Use the recommended `.gddview` suffix. The viewer also recognizes the format
identifier in a renamed file. The native schema and interpretation are
independent of the released HTML viewer.

| Field | Contents |
| --- | --- |
| `model`, `locations` | Complete GDD 0.2 or 0.3 manifest with merged fragment nodes and edges. Each record ID maps to its original file and JSON pointer. JSON numbers retain native precision. |
| `spec_revision`, `snapshot` | Revision and `gdd-snapshot/0.2` asset paths and SHA-256 hashes. External file contents stay with the source bundle. |
| `scope`, `manifest` | Sorted, deduplicated seed IDs, plus complete, disjoint `shown_nodes` / `omitted_nodes` and `shown_edges` / `omitted_edges` partitions. |
| `perspectives`, `boundaries` | Advisory `gdd-perspectives/0.1` payload for the complete graph, and `gdd-boundaries/0.3` for the shown nodes of a GDD 0.3 model. |
| `observation_inputs` | Empty array. |

Generation requires a valid model and resolved snapshot. The CLI publishes
only to an unused output path and prints a scoped `gdd-report/0.2` with
`integration.visualization` PASS after publication. Invalid models, unknown
scope IDs and occupied outputs return 1. Unavailable model inputs, unsupported
semantics and nesting capacity failures return 2.

To verify a received file against a source model, run the native
`gdd validate` command above. A PASS requires the saved generator, revision,
and complete bytes to match a fresh projection of that model at the saved
scope. The visualization check reports the saved scope. When you combine
profiles, the root report uses the validation scope supplied on the command line
or in its input package.

The native verifier reports FAIL for a changed revision or altered artifact.
An unavailable file, missing `--view`, unsupported generator or nesting limit
produces UNKNOWN. A historical HTML view selects the released HTML renderer
and produces UNKNOWN in the native verifier.

## Save the current native projection

Choose **Save view state…** in the toolbar or press Ctrl+Shift+S (Command+Shift+S
on macOS) from any pane. Enter a new file path such as `review.view-state.json`
and press Enter or choose **Save**. Relative paths use the directory from which
you launched the viewer. On success the window shows the saved path. An occupied
path leaves the existing file intact and the dialog open for another name.

The JSON captures the live perspective, search, filters and folding against
the model and scope already loaded in the window. The file requires a resolved
snapshot revision. For the same projection on your system clipboard, open
**Model overview → Current view → Projection details (JSON)** and choose
**Copy projection JSON**. The clipboard contains the 13 semantic fields, with
`spec_revision` set to `null` if the snapshot is unavailable.

| Released HTML manifest | Native export |
| --- | --- |
| **Download view manifest**, or read `#gdd-view-manifest` | **Save view state…** writes a JSON file. **Copy projection JSON** copies the fields displayed in the inspector. |
| `format: gdd-view-state/0.3` | `format: gdd-native-view-state/0.1` |
| `generator` with `gdd-viewer-html/0.1` | `generator` with name `gdd-viewer`, the native viewer package version and profile `gdd-viewer-native/0.1` |
| `spec_revision`, `observation_inputs`, `scope`, `artifact_scope` | Same keys. The artifact scope records the original shown and omitted partitions, before interactive filters. |
| `filters`, `folding`, `shown_nodes`, `shown_edges`, `omitted_nodes`, `omitted_edges` | Same keys. The four ID lists partition the entire captured model according to current visibility. |
| `glyphs`, `bundles`, `folded_internal_edges` | Same keys. Glyphs name their canonical members. Directed bundles name their edges. Folded internal edges identify edges represented within a single figure. |

Use the [native view-state schema](schemas/native-view-state.schema.json) to
check the file structure offline. Camera position, zoom, theme and node
coordinates stay in the window. To reopen the graph or run CLI visualization
verification, share the model or its portable `.gddview` file.

## Released browser viewer

For the HTML commands and Python API below, use the [pinned v0.8.0 checkout](INSTALL.md#install-from-source).
The released Python `gdd view` creates a standalone HTML file containing a validated GDD 0.2 or 0.3 model. Open the file in a browser; it works offline without a server, CDN, Graphify installation, or JavaScript packages. The released 0.8.0 development prerelease uses renderer 0.4.0 with profile `gdd-viewer-html/0.1` and supports version-dispatched GDD 0.2/0.3.

```sh
uv run gdd view examples/concert.gdd.yaml --output concert.html
uv run gdd view examples/concert.gdd.yaml --scope action.reserve --output backend.html
uv run gdd validate examples/concert.gdd.yaml --profile visualization --view concert.html
```

The output file must be new. An existing file or symlink is never overwritten. The model must load and validate with a known snapshot. Sketches can be displayed even when they lack implementation contracts; unresolved model references and unavailable extensions are rejected.

To inspect the concert model in the released browser viewer, download the
[v0.8.0 concert HTML file](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/examples/concert.graph.html)
and open it locally. It displays 38 nodes and 85 independent relations. The generated
HTML file sits outside the model snapshot. The agent edits the source model and
regenerates the view. The browser opens it read-only.

## Exploration

The initial view provides an overview without scenarios. The **Show scenarios (20)** checkbox, visible/total counters, and view manifest make the omission explicit. A search or selecting the `scenario` node type can also reveal scenarios. **Reset filters and folding** displays all nodes within the artifact's scope.

- Search node IDs, labels, descriptions, contracts, pseudocode, and relation records. A relation match includes both endpoints. Search combines with type and community filters.
- Select a node type, relation, or community. The community filter displays the community node and its direct members, including members of other communities. The relation filter limits edges and retains the selected nodes.
- Click a node to read its description, maturity, contract, pseudocode, machine, sources, questions, and all raw node fields. Inspector relations can be opened and followed to their endpoints, even when those endpoints are filtered out of the canvas.
- Click a connection to see each independent relation. Direction is shown with an arrow and with `from → to` in the inspector. `×N` groups multiple edges with the same projected direction; every canonical edge ID is preserved. Opposite directions and self-loops have separate tracks.
- Drag the background to pan, drag nodes to move them, and scroll or use the zoom buttons. **Fit** finds the current scope. Layout is view state.
- The object list contains both nodes and relations and supports Tab and Enter/Space. It is the keyboard alternative to the graph. All text data can be selected and copied.

On narrow screens, the graph, object list, and details are arranged sequentially. The view follows the browser's light/dark color theme and uses no continuous motion.

## Product perspectives

Choose **All graph**, **User journey**, **Components**, or **Data model** in the
Perspective selector. Each lens uses the same Python-derived
[advisory projection](docs/PERSPECTIVES.md), retaining primary concepts and direct
contextual neighbors with canonical node and edge IDs. It intersects with artifact
scope, search, type, relation and community filters. A model without journey or
component concepts has an explicit empty state. No extra model is inferred.

The inspector shows human actions and system responses, human roles and goals,
entity fields and rules, and relationship cardinality metadata. Follow canonical
relations from a journey step to its responsible component and data. **Related
perspectives** links reveal the same record in another lens, clearing other filters
within the artifact scope. Records outside the artifact scope remain inspectable
but are never added to the canvas. Reset selects All graph within that same scope.

The **Advisory gaps** list remains available in every lens. Select a gap to inspect
its canonical target and reveal it in All graph when within artifact scope. Missing
links are valid in sketches; gap counts never establish readiness, completeness
or implementation PASS. To try these browser controls, download the
[v0.8.0 product HTML file](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/examples/product/greenfield.graph.html)
and open it locally. The [partial sketch](examples/product/partial.gdd.json)
illustrates missing journey and component links.

## Communities and scope

Folding changes only the drawing. A figure lists the node IDs it represents. Internal relations not drawn as separate connections are counted explicitly and remain available in the community inspector and relation list. Overlap is preserved: a node is represented once in the first visible community by canonical ID; the inspector shows all its actual memberships. Parallel `member_of` edges do not change the number of distinct communities.

`--scope` uses the validator's context closure. For `action.reserve`, 34 nodes and 73 edges are available; 4 nodes and 12 edges are outside the scope. Browser filters can narrow this artifact scope, and reset returns to it. Generate without `--scope` to draw the entire model. The complete canonical model is preserved in HTML data for inspection and verification; scope is not redaction or access control.

Communities are grouping. Folding, search matches, and graph neighbors do not demonstrate independent work packages or implementation readiness. `refines` remains an explicit relation and does not automatically become community membership.

## Traceability and data contracts

The embedded `#gdd-data` is a `gdd-view/0.3` tool object:

| Field | Meaning |
| --- | --- |
| generator | Name, version, and exact renderer profile |
| spec_revision | Actual byte-based model snapshot |
| observation_inputs | Empty list in this renderer; no external observation layers are displayed |
| scope | Context-closure seeds; an empty list means the entire model |
| perspectives | Python-derived `gdd-perspectives/0.1` views, cross-links, data witnesses and advisory gaps |
| model | Combined model with all canonical records and fields |
| locations | Canonical ID → local file and JSON Pointer, including fragments |
| snapshot | Asset paths and hashes used for the model |
| text | Exact inspector text generated by Python, preserving integers beyond JavaScript precision as well |
| manifest | Complete, disjoint partition of displayed and omitted node/edge IDs for the artifact's scope |

The browser maintains `#gdd-view-manifest` as `gdd-view-state/0.3`. **Download view manifest** saves the same JSON. It identifies the model/generator/observation inputs, artifact scope, active perspective and other filters, folding rule, displayed/omitted canonical IDs, nodes represented by figures, directed relation bundles, and folded internal edges. Here, “displayed” means represented by the current projection; a folded member is still counted. Bundles and internal edges together cover each displayed edge exactly once.

The manifest describes semantic visibility; camera coordinates and node positions are not exported. The informative schemas [view.schema.json](schemas/view.schema.json) and [view-state.schema.json](schemas/view-state.schema.json) are tool contracts, not new GDD core documents. Schema validation alone proves neither ID partitions nor correct graph projection.

## Verification and trust boundary

`--profile visualization --view FILE` loads no active HTML. The validator reads the payload, compares the revision and canonical records/ID partitions, regenerates the entire file with the installed renderer, and compares exact bytes. Artifacts from prior renderer versions explicitly yield UNKNOWN. A known change or revision mismatch yields FAIL; missing input or an unknown renderer profile/version yields UNKNOWN. PASS applies to this concrete artifact and profile. Interaction and layout require the separate browser tests.

A valid model can exceed the renderer's JSON serialization capacity. This produces controlled `FORMAT_UNSUPPORTED` and CLI exit 2 before the output is opened. The generated payload is tested for reloading before publication. Parser, serialization, or regeneration capacity exhaustion during verification yields UNKNOWN; it is not an established artifact contradiction.

Labels, source metadata, and pseudocode are inserted with `textContent`. JSON escapes closing script tags; an embedded CSP permits only the renderer's known script digest and blocks networking. Source URIs do not automatically become active links. This is a revision check, not a signature or attestation of producer trustworthiness.

The view has no evidence overlays and does not display model validity, readiness, authorization, or implementation as a node-colored PASS. Maturity is the author's declaration. Sources are inspected separately from intention; raw Graphify observations, records, and external source-file contents are not visualized as extra vertices. Accepted GDD models developed from Graphify proposals can be displayed like any other GDD model.

The drawing engine is Cytoscape.js 3.34.4, with fCoSE 2.2.0 for layout. Each
visual affinity region is laid out with fCoSE in deterministic proof mode, then
regions are packed into rows for the current viewport. Affinities use explicit
communities first, then unique ownership and related scenarios/rules. For
positioning, a shared node uses its first affinity by canonical ID. This is a
layout hint only; all actual memberships remain independent in the drawing.
After fCoSE, deterministic separation reserves each glyph's actual caption
rectangle before packing, including labels that extend below node centers.

**Show community areas** toggles padded convex envelopes around visible members
and their community anchor. Names stay readable while zooming. Shared members
appear once, with segmented community-color rings and inclusion in each relevant
envelope. Numbered legend buttons highlight exact explicit members and open the
community inspector. The legend counts currently represented canonical members,
including folded members, deduplicating parallel membership edges.

An envelope may geometrically enclose a nonmember. It shows spatial extent, never
membership, containment, ownership or authorization. Highlight or inspect the
community to confirm explicit membership. Envelopes follow dragging, panning,
zooming and filtering; keyboard inspection remains available through the object
list and legend. Colors are accompanied by names and numbers.

The former 200-figure force cutoff is removed. Verification includes dense groups,
overlapping memberships and a bounded 300-node projection. This is not a general
large-graph performance guarantee. Use scope, filters, folding and zoom for a
readable subset. Filtering preserves retained positions; newly revealed figures
and folding reflow the layout. Camera, positions and area visibility are local
presentation state and do not modify the semantic manifest.

The locked vendor bundle and full notices are embedded in the same hashed script
as the viewer. No sibling JavaScript files, CDN, worker, or runtime npm dependency
is required. The CSP permits embedded data-URI glyph images and blocks external
images and network requests. GDD code remains MIT-licensed. The v0.8.0 HTML
viewer's [third-party notices](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/gdd_validator/viewer/vendor/THIRD-PARTY-NOTICES.txt)
cover the bundled components, including the Apache-2.0 JamaJS SVD component
within layout-base.

To smoke-test the released bundle, open a separate checkout of v0.8.0 from
the repository root and run its check with Node.js 20 or newer.

```sh
git worktree add --detach ../gdd-html-v0.8.0 0dbb10b8c193f55c9777405de3f4ae22ac2d0825
node ../gdd-html-v0.8.0/scripts/viewer-vendor/verify.mjs
```

The check loads the shipped bundle and exercises a headless fCoSE layout.
To rebuild and compare the output byte for byte, use the lockfile and build
scripts in that same checkout. [v0.8.0 rebuild instructions](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/scripts/viewer-vendor/README.md)

## Python API and checks

```python
from gdd_validator import render_view, verify_view, exit_code

report = render_view("examples/concert.gdd.yaml", "concert.html")
assert exit_code(report) == 0
report = verify_view("examples/concert.gdd.yaml", "concert.html")
assert exit_code(report) == 0
```

`render_view` and `verify_view` require a valid, resolved model; invalid model/scope arguments raise `ValueError`, and file-writing failures raise `OSError`. For valid model input, artifact verification returns a `gdd-report/0.2` report. The CLI handles errors without a traceback.

```sh
uv run pytest -q
uv run python conformance/run_visualization.py
# Separate development installation of Playwright + Chromium, or an already available runtime:
node conformance/run_browser.cjs
```

The browser harness uses installed `playwright`, starts headless Chromium, generates fresh fixtures in a temporary directory, and tests `file://` with networking disabled. `NODE_PATH` or `GDD_PLAYWRIGHT_MODULE` can specify an existing Playwright runtime; `GDD_BROWSER_EXECUTABLE` can specify local Chrome, and `GDD_PYTHON` an environment containing this package. The harness installs no browser. Reports and screenshots are saved under `evidence/visualization/`; `GDD_BROWSER_OUTPUT` selects another directory for new review rounds.

[The Cytoscape migration review](evidence/viewer-cytoscape-0.3.0/README.md) records
renderer 0.3.0 verification. [Earlier review rounds](evidence/review-loops/README.md)
and [the visualization review](evidence/visualization-review.md) retain their
historical execution results.


## GDD 0.3 boundary inspection

Renderer 0.3.0 supports both model versions. For 0.3 it shows component responsibility,
boundary rationale and exclusions, links to authoritative public actions, and derived
community boundaries with ownership-based participation, overlap and omitted calls.
These views are model context and grant no access or quality/acceptance status.
The [v0.8.0 concert 0.3 HTML file](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/examples/concert-0.3.graph.html)
preserves the released browser example. Open the [concert 0.3 saved graph](examples/concert-0.3.gddview)
with `gdd-viewer` to inspect the same model in the native application.
