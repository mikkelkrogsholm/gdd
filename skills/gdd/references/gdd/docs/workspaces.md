# GDD Workspaces

**Which products need review if I change a function?** Find the function
in a published workspace, follow consumers, then inspect the rules, scenarios
and test plans on each path. Save the prediction before editing. Compare the
two publications and run the selected tests against the integrated change.

A workspace is an optional tool layer over independent GDD 0.2 or 0.3 models.
One repository can own several models. A product can name entry points in
several repositories. The original model IDs, snapshots, workflows and
permission boundaries stay local. For one project keep using
[local inspection](inspection.md), `gdd impact` and [PDD](pdd.md).

## Try it on GDD

Start in a full source checkout. Use a fresh output directory for each
publication. With an installed CLI, check that `gdd capabilities` advertises
`workspace`. To use this checkout in a POSIX shell, run the following.

```sh
cargo build --locked -p gdd --bin gdd
export PATH="$PWD/target/debug:$PATH"
gdd workspace build verification/workspace.json --output gdd-index
gdd workspace find gdd-index 'Plan::text' --graph reports
gdd workspace query gdd-index --scope cli::action.pdd --format text
gdd workspace impact gdd-index --scope reports::action.render --format text
gdd workspace impact gdd-index --scope reports::action.render --output review.gddslice
```

The dependency query follows `cli::action.pdd` into `reports::action.render`,
then `decisions::action.gate` and `decisions::action.evidence`. Impact runs
upstream to the consumers of the changed renderer. The current registry also
includes the adoption graph's verification path. Compare the current slice
with the [original two-product experiment](../verification/workspaces/experiment.md).

For the [native viewer](../VIEWER.md#explore-a-workspace), use
`cargo build --locked -p gdd-viewer`, then `gdd-viewer gdd-index` or
`gdd-viewer review.gddslice`. The directory opens on products, graphs and
link counts. Select a product to trace its roots or locate `Plan::text`.
Zoom, inspect its declaration, source location and version, and switch to
its consumers with **Impact**. The saved slice also works on a disconnected
machine. The viewer opens local directories and files. Use the CLI to
retrieve a slice over HTTPS.

## Reproduce the two-repository example

This exercise splits real GDD model and source files between two temporary
Git repositories. They are graph fixtures. To build and test the actual
software, use the full checkout. The [example registry](../examples/workspaces/workspace.json)
puts the command in one repository and the reporting and decision graphs
together in another. Run this block in a fresh shell with the built CLI on
`PATH`. It creates local commits only and cleans up on exit.

```sh
set -eu
demo=$(mktemp -d)
trap 'rm -rf -- "$demo"' EXIT
cp examples/workspaces/workspace.json "$demo/"
mkdir -p "$demo/terminal" "$demo/library/kernel"
cp -R verification/cli "$demo/terminal/cli"
cp -R verification/pdd-output "$demo/library/reports"
cp -R verification/gdd.json verification/records.json verification/wiki "$demo/library/kernel/"
cp src/cli/pdd.rs "$demo/terminal/command.rs"
cp src/model/pdd.rs "$demo/library/report.rs"
cp src/decision.rs "$demo/library/decision.rs"
for repo in "$demo/terminal" "$demo/library"; do
  cp tests/rust_workspace_self.rs "$repo/tests.rs"
  git -C "$repo" init -q
  git -C "$repo" add .
  git -C "$repo" -c user.name=Demo -c user.email=demo@example.invalid -c commit.gpgsign=false commit -qm Initial
  git -C "$repo" rev-parse HEAD
done

gdd workspace build "$demo/workspace.json" --output "$demo/v1"
gdd workspace query "$demo/v1" --scope cli::action.pdd --format text
gdd workspace impact "$demo/v1" --scope reports::action.render --format text
printf '\n// New file revision for the demo.\n' >> "$demo/library/report.rs"
git -C "$demo/library" -c user.name=Demo -c user.email=demo@example.invalid -c commit.gpgsign=false commit -qam Revision
gdd workspace build "$demo/workspace.json" --output "$demo/v2"
gdd workspace compare "$demo/v1" "$demo/v2" --format text
```

Check the published member revisions against the two printed commit IDs.
The second publication should mark the renderer and the command for
`RECHECK`. The five decision actions retain the same basis even though the
library repository moved. A comment suffices because the binding measures
file bytes. The [self-experiment](../verification/workspaces/experiment.md)
measures a real behavior change.

## Set up an organization

1. Keep a reviewed [registry](../schemas/workspace.schema.json) in a
   host-controlled location. Give each repository a stable key and a path
   relative to the registry or an absolute path on the publisher. Use Git
   commit IDs for reproducible publication. A ref such as `HEAD` is resolved
   once per repository. `worktree` reads current files, including uncommitted
   edits. Stop writers during capture. It makes no claim to a Git commit.
2. Give each independent model a stable graph key, repository key and
   repository-relative manifest path. A fragment included by a manifest
   stays part of that model. Member paths use regular files and normalized
   POSIX names beneath the repository. Do not rely on symlinks, Git checkout
   filters, submodules or LFS expansion. The publisher reads selected raw
   blobs, declared model inputs and named code files from local repositories.
3. Add optional `bindings` from local node or current record IDs to
   `{"path":"src/report.rs","symbol":"Plan::text"}`. Symbols are reviewed
   labels. Search matches strings and whole-file SHA-256 detects byte changes.
   Bind the real test as well as the implementation. A label cannot establish
   that a symbol exists, that all calls were found or that a test ran.
4. Add directed `links` from consumers to providers, with a unique ID,
   relation, basis and reviewable source. An endpoint combines a graph key
   with a local ID, such as `reports::action.render`. Local project IDs may
   repeat. Renaming a graph changes its qualified identities. Optional
   `from_revision` and `to_revision` pin the endpoint **model snapshots**,
   separate from Git commits. Omit an unconstrained pin. An explicit `null`
   is invalid. Use `declared` for reviewed decisions. Keep
   `observed` and `inferred` links visible as leads with an explicit gap.
5. Define each product by a title and one or more qualified roots. A shared
   library may be a root of its own product as well as a dependency of others.
   Publish from a trusted checkout. Retain the immutable directory and record
   the printed root digest with the release. Publish a new directory after
   changing code, graphs, evidence, links or product definitions.

For examples of each field see [the demo](../examples/workspaces/workspace.json)
and [GDD's registry](../verification/workspace.json). The schema checks shape.
The Rust publisher also checks collisions, paths, local admission, endpoint
resolution, endpoint kinds and pins. A `calls` link must target an action.
Calls across a component boundary into a 0.3 graph must use its public
interface. A private or unresolved interface leaves a gap. Incompatible
endpoints remain visible as context with `--direction all`. They cannot
establish a dependency. Unknown repositories, vanished endpoints, missing
bound files and stale pins also prevent a clean publication.

## Answer a question from a slice

| Command | What it reads and returns |
| --- | --- |
| `overview INDEX` | Root metadata, repository revisions, model and ledger digests, graph sizes, link counts, products and publication gaps. |
| `find INDEX TEXT [--graph KEY] [--limit N]` | Case-insensitive substring search of qualified IDs, bound paths and symbols. Reads member catalogs only. Defaults to 50 results. Refine the query if truncated. |
| `query INDEX --scope KEY::ID` | Providers by default. Choose `--direction consumers`, `both` for either dependency direction at every hop, or `all` for every incident relation including review and ownership. |
| `impact INDEX --scope KEY::ID` | Potential consumers and their review obligations, including applicable global rules and eligible records. Each product lists its reached roots. |
| `compare BEFORE AFTER [--scope KEY::ID]` | Old and new input sets for each selected conclusion. Defaults to every action from either publication. Use a scope on large or remote indexes. |

Prefix each command with `gdd workspace`. Repeat `--scope` to select more
roots. JSON is the default. Query, impact and comparison support `--format text`
and `--output FILE`. A `.gddslice` is JSON output from query or impact.
Query and impact accept `--depth` in edges and `--limit` in node payloads
(default 1,000). Zero depth returns only roots and the outgoing boundary
for that traversal. Omit depth for transitive reachability.

* **Exit 0** means the requested graph operation completed inside the
  declared inputs. A comparison can still request rechecks. Implementation
  evidence can still be unknown.
* **Exit 2** means partial results. Preserve `gaps`, `frontier` and
  `truncated` where present. Each continuation names a qualified ID, parent,
  edge and direction. Continue with the same revision and operation.
* **Exit 1** covers invalid data, unknown roots, missing required objects,
  digest errors and other operational failures. Inspect stderr. A CLI syntax
  error can also exit 2 without a report.

A slice has a root revision, graph metadata for the returned nodes, full
declarations, source references, model locations, bindings and labeled
edges. Follow `nodes[id].via.parent` back to a root. The edge ID and
`reverse` flag give one shortest explanation even in cycles. Other traversed
edges are retained. The frontier contains unresolved or bounded neighbors
without their bodies. The viewer checks the declared operation, path lengths,
directions, reached product roots, summaries, revisions and gap status on
import. This detects internal contradictions. Only a trusted publication
can establish that the exported content matches the original index.
Treat reads as input to review. Write authorization
and integrated checks remain with each project.

### Partial retrieval and publication

The publisher writes `index.json` last in a staging directory and renames
it into a new destination. A root names one content-addressed catalog per
graph. Each catalog names content-addressed node objects containing their
incident links. A one-hop query needs only the root, touched catalogs and
returned node objects. Catalog and root sizes still grow with the number
of declarations. The current reader caches objects for one session.

A static HTTPS server can serve this directory unchanged. Get the expected
`sha256:…` root revision from a trusted channel. Pin both sides of a
remote comparison with `--expect-before` and `--expect-after`.

```sh
gdd workspace query "$INDEX_URL" --expect "$ROOT_REVISION" \
  --scope cli::action.pdd --depth 1 --limit 20 --output first.gddslice
```

Here the boundary is intentional, so expect exit 2 and a usable slice.
HTTPS reads require a pin, reject redirects and embedded credentials, and
verify each fetched object. The size limit is 64 MiB per object. A local
reader also accepts `--expect`. Detached reports require a trusted delivery
channel of their own. A digest identifies bytes. It cannot authenticate a
publisher or authorize a reader. Review source references, declarations,
record contents and diagnostics for sensitive data before sharing. Publish
separate indexes for separate access groups. Static object names provide
no access control.

### Reassess earlier conclusions

Local declared dependencies reuse the impact engine, including type
references, machine triggers and declared extension dependencies. Impact
follows reversed dependency and review edges. Starting at a requirement,
scenario or test plan also selects its subjects. For example, both
`reports::rule.render` and `reports::check.render` reach the renderer and
its CLI consumer. A rule discovered while inspecting an action does not
bring in unrelated actions that share the rule. A product is reported when
one of its roots is reached. Only declared entry points and edges can be
covered. Unlisted products, runtime callers and external integrations
remain unknown. See `unspecified_dependencies` and `omitted_records` on
members. Explicitly incomplete dependencies create a gap. Preserve manifest
filenames when moving a project. A rename changes the snapshot, so inherited
test plans can become historical even when every file's content is unchanged.
Read the omissions before concluding that a project has no checks.

Comparison builds the forward dependency closure plus the review obligations
of each visited subject on **both** sides. Removed links and deleted providers
therefore remain visible. Adding or removing a model pin changes the
consumer's basis even if both endpoints still resolve to the same bytes.
Rebuild pre-review publications before relying on pin or binding checks.
Earlier exports omitted endpoint pins and could attach a host result to a
file outside the checked snapshot. A reader cannot recover those omissions.
Inspect `changed_inputs`, old and new product
membership at the action, and the two member revision tables.

| Basis | Meaning |
| --- | --- |
| `UNCHANGED` | Selected declarations, relevant links, bindings, model and ledger revisions and captured assessments match. A new Git commit alone is insufficient to change that result. |
| `RECHECK` | At least one captured input changed. Re-run the relevant obligations. |
| `ADDED`, `REMOVED` | The subject exists on only one side. |
| `UNKNOWN` | The publication or closure has gaps. A publication gap conservatively affects the whole comparison, including disconnected subjects. |

Membership changes are shown separately. Unbound code is outside a
structural comparison. Each graph's model and ledger revisions cover the
entire member, which can conservatively trigger extra reviews. A new caller
alone does not change the provider's inputs.

On Unix each resolved binding also carries numeric `execute_bits` from
`mode & 0o111`, including zero. The content digest remains byte-based.
Changes to permissions reopen consumers, including in trusted builds.
Older publications and non-Unix hosts lack this observation. Rebuild both
sides on Unix before drawing conclusions about executable permissions.

By default no host testimony is supplied. An action's `evidence` is null
and implementation remains `UNKNOWN`, even when historical evidence exists.
A trusted publisher can pass `--trust HOSTS.json` to `build`. This file
is controlled separately from the graph and is keyed by graph name.

```json
{
  "reports": {
    "context": "reviewed-host.json",
    "files": ["src/model/pdd.rs", "tests/rust_workspace_self.rs", "examples/pdd/model.gdd.json", "examples/pdd/records.json"]
  }
}
```

The context path is relative to the trust file. Select the complete
repository-relative code snapshot used by the real check. For a trusted
member it must cover **every bound path**, including bound tests. A missing
file or uncovered binding leaves a publication gap and suppresses the
member's assessments. The publisher uses the same captured bytes for
bindings and the code revision, then runs the strict PDD assessment for
each action using the caller's context. It never executes a test from a
manifest. `CURRENT_LOCAL_CHECKS` requires unchanged inputs and current
local passes on both sides for every action in that basis. This is a narrow
statement about those local checks. Cross-system integration and release
approval remain separate. See [the host contract](../HOST.md).

## Repeat the controls

Use a source checkout, Git and Rust. In the budgeted development worktree
run these commands within `gdd-work` and check `gdd-work --status` first.

```sh
cargo test --locked -p gdd --test rust_decisions --test rust_pdd --test rust_planning --test rust_records
cargo test --locked -p gdd --test rust_workspace --test rust_workspace_self --test rust_workspace_review --test rust_workspace_assets
cargo test --locked -p gdd --test rust_workspace_scale -- --ignored --nocapture
cargo test --locked -p gdd-viewer workspace_frame
gdd pdd verification/workspaces/gdd.json --scope action.capture --scope action.compare \
  --scope action.impact --scope action.slice --scope action.view --format text
gdd pdd verification/pdd-output/gdd.json --scope action.render --format text
gdd pdd verification/cli/gdd.json --scope action.pdd --format text
for part in workspaces pdd-output cli; do
  gdd wiki "verification/$part/gdd.json" --check
done
```

The checked-in plans should be ready with no unmapped claims and
`UNKNOWN` execution. [Review the pre-implementation challenges](../verification/workspaces/claims.md).
The [adversarial review](../verification/workspaces/review.md) records
counterexamples and the regression controls for each fix.
The [workspace tests](../tests/rust_workspace.rs) compare forward and reverse
reachability with Boolean transitive closure over every three-vertex directed
graph. They also cover colliding IDs, switched Git revisions, a dirty checkout,
removed edges, an unavailable provider, digest tampering and a 300-member
directory chain where a one-hop read opens two catalogs and two nodes.
The [opt-in scale test](../tests/rust_workspace_scale.rs) creates 500
independent local Git repositories, checks every commit, removes the sources
and traces all 499 links in reverse. A limit of 2,000 nodes must leave an
explicit frontier. With `--limit 2500` it expects exactly 5 products,
500 rules, 1,000 scenarios and 500 plans. Its relationships are synthetic.
The [self-tests](../tests/rust_workspace_self.rs) include fresh host testimony
and source drift. The viewer test compares IDs and edge endpoints before
drawing headless frames. For the measured change and its limits
[replay the experiment](../verification/workspaces/experiment.md).

## Design limits

[Graphify](../GRAPHIFY.md) provides discovery leads. In the recorded sample
it found both ends of a Rust call and missed the call itself. Review such
links explicitly and preserve the source of each observation. The registry
does not infer dependency direction from matching names.

The Rust API exposes `gdd::workspace::{build, Reader, query, impact, compare}`.
Use `Reader::open`, `find`, `node`, `ids` and `loaded` for programmatic
inspection. `Slice::path` reconstructs a witness and `Slice::read` checks
the structure of a passive saved report. The initial storage layer uses
immutable files. A database such as [SurrealDB](https://surrealdb.com/docs/reference/query-language/statements/relate)
could support continuously updated relationships in a later service.
The present experiment needs reproducible snapshots and selective reads.
It does not measure live update latency, real organization-wide workloads,
authenticated HTTPS deployments or automated dependency discovery.

## Check what changes can invalidate

Use [implementation coverage](gaps.md#implementation-coverage) to compare
an independent list of expected file-to-action relationships with a current
index. Keep the map separate from the workspace bindings. For a trusted
member requiring [a verification inventory](../HOST.md#verification-inventory),
use a complete worktree and supply the full host file set. Publication
rechecks that member root. A sparse pinned Git selection cannot establish
the absence of added files and reports a trust gap for that context.
