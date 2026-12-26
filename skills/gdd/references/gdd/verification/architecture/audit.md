# GDD architecture review

[Target and work order](README.md) · [Decision contracts](claims.md) ·
[Self-model registry](../workspace.json)

## What the comparison covers

The code baseline is Git `4d79348720b271e3798754f46abb8b8a6e9c5b08`
(GDD 2.5.0). Both comparisons use the same code. The revised graph describes
intent, including work yet to start. An observed name cannot settle whether
the implementation meets a contract.

Graphify 0.9.103 extracted **4,912 nodes and 15,171 links** from an isolated
export of all 324 tracked Rust files. The exporter scanned 323. The omitted
file was `crates/conformance/src/concert_archive/build/tests.rs`. Two example
files yielded no symbols. There were 809 nodes without file locations.
Historical Python fixtures, shell fixtures, prose and private files were
outside the Rust scan. The graph contained 4,499 call edges (3,279 extracted,
1,220 inferred), 3,982 imports, 2,962 references, 2,630 containment links,
746 methods, 337 cases and 15 implementation edges.

The original graph.json digest was
`sha256:14b44fda36eabd84bd8a3ea3fa2d933acc186a9eba2e88be38efdf9fdbdaef9a`.
The GDD import returned **UNKNOWN** for code classification (4,103 code
candidates, 263 non-code and 546 unclassified). Raw integrity, layout,
identities, edge indexing, direction and projection passed. Export recovered
identical bytes. Schema 1 preserves producer arc order even with
`directed:false`. Runtime direction and completeness remain unproved.
The disposable capture was removed. Regeneration can change serialization
and extractor output. Compare the selectors and discrepancies on each run.

| Measure | Released model | Revised target |
|---|---:|---:|
| Linked graphs | 6 | 7 |
| Actions | 30 | 43 |
| Check plans | 27 | 40 |
| Actions with a reviewed code location | 30 | 41 |
| Files with at least one workspace binding | 55 | 76 |

The two missing action bindings are deliberate. Neither the common typed
fact boundary nor the Rust declaration adapter has been built. Keep both
visible as planned. The extra graph binds existing behavior at seven other
locations, some of which cover only part of the target.

| Area | Tracked Rust files | Workspace-bound files before → after | Review decision |
|---|---:|---:|---|
| CLI | 13 | 3 → 4 | Surface optional routes through one discovery contract. |
| Core model including code checks | 37 | 8 → 13 | Keep Python behavior. Extract rule assessment from language-specific capture. |
| Python observer | 5 | 0 → 1 | Preserve the target-specific API and negative cases. |
| Graphify | 5 | 0 → 1 | Keep provenance and ambiguity. Reuse the alignment implementation. |
| Guard | 6 | 1 → 5 | Keep policy separate from Git input selection and journal approval. |
| Workspaces | 6 | 6 → 6 | Describe shared slice semantics without prescribing call structure. |
| Focus | 14 | 8 → 8 | Retain separate reservation, launch and settlement obligations. |
| Other library modules | 34 | 6 → 9 | Bind wiki, structural gaps and coverage. Retain tracker state as advisory. |
| Viewer | 33 | 5 → 5 | Reopen verification and work displays on provider changes. |
| Conformance harness | 68 | 0 → 0 | Separate test tooling. No runtime coverage claim. |
| Root integration tests | 50 | 17 → 23 | Bind representative controls and test the plans separately. |
| Examples, docs, verification, evidence and skill tooling | 53 | 1 → 1 | Keep examples and historical evidence separate from production behavior. |

## Material discrepancies

- **Preserve behavior.** All 30 released action selectors matched a code
  candidate. The reviewer used repository paths, Rust function labels and
  member-qualified IDs. The 41 target action selectors also matched.
  Across all 81 target node selectors, two method names needed qualification
  and two `.validate()` selectors matched multiple symbols. The registry now
  names the methods. The replay uses the reviewed producer IDs for
  `Node::validate` and `Edge::validate`. The 38 check-file bindings belong
  to the ledger. They are outside Graphify node alignment.
- **Separate intent from calls.** The action-only comparison exposed three
  Focus links. In `src/focus/mod.rs`, `Job::report` constructs a brief for
  an eligible item. In `src/focus/runner.rs`, `run_with` can ask
  `continuation::consider` about repair. Both calls support existing
  prerequisites. A third call to `Job::dispatch` maps to three actions.
  Preserve the distinct checks and their shared location. Four further
  code links between rule or scenario locations in the wider alignment
  describe implementation details, not new public dependencies.
- **Remove accidental coupling.** `src/workspace/build.rs` and
  `src/workspace/validate.rs` directly import Git or path helpers from
  Guard. Extract a shared boundary in `package.snapshot`. Two other
  inferred calls to `Report::add` at baseline lines 144 and 459 of
  `build.rs` are false matches to local closures at lines 119 and 447.
  Reject those edges. Changing Gate policy should not require workspace
  code to import Guard.
- **Bind status to its inputs.** At the baseline, `src/guard/mod.rs` checks
  ownership using the branch and its task base. `src/guard/progress.rs`
  tests receipt freshness against the candidate and installed policy alone.
  At a fixed commit a different branch can therefore display a stale PASS.
  The isolated experiment below reproduced it. Guarded acceptance performs
  a fresh check. Keep the fix and drift controls in `package.guard`.
- **Simplify the model.** Keep the 500-repository numbers in a regression
  scenario. The invariant is bounded reading and complete declared impact
  within limits. Workspace impact and comparison share traversal with
  slicing. The viewer can open detached slices. Replace the three blanket
  `calls` assumptions with `depends_on`, retain edge identities and model
  the slice's upstream capture. Preserve the independently pinned decision
  kernel. Its gate consumes the evidence verdict at the contract level.
  The two Rust functions need not call each other directly.
- **Prioritize a boundary over line counts.** The largest source files were
  viewer frame tests (1,975 lines), Focus host tests (1,373), the viewer
  coordinator (1,006) and `src/model.rs` (1,002). Keep independently tested
  scenarios. Move language-specific constraint handling behind the shared
  policy boundary as part of assessment. Review viewer layout extraction
  when changing its behavior. Size alone does not justify deleting code.
- **Keep uncertainty visible.** A missing selector is a review lead.
  The released CLI calls the report renderer even though the capture does
  not connect their selectors. Source inspection at `src/cli/pdd.rs`
  justifies retaining the workspace link. No complete source-to-requirement
  coverage percentage, behavioral proof or safe-to-delete list follows
  from this sample.

## Reproduce the status discrepancy

In a disposable Git repository, import the baseline `examples/agent-native`
and `examples/guard` directories, commit them on `main` and install the
example Guard policy locally without hooks. Use GDD 2.5.0 and Graphify.
These are observed failures of status freshness, still open at the baseline.

| Change at constant HEAD | Cached status | Fresh check |
|---|---|---|
| On an unrestricted branch commit only `notes.md`. Run `gdd guard check`, then create and switch to `quote-tax` at that commit. | PASS, current, previous branch in receipt | FAIL, `guard.ownership` on `notes.md` |
| In that copy set the task base `main` to HEAD. Recheck on `quote-tax` for PASS, then restore the original base while staying on `quote-tax`. | PASS, current, unchanged branch | FAIL, `guard.ownership` on `notes.md` |

Use `gdd guard status --format json` before each fresh check. Both
comparisons use the same policy and candidate. The unrestricted run passed
all 19 quote tests. A branch or base change must invalidate the cached
verdict even when those tests remain green.

## Check the impact prediction

Starting from the revised registry in a disposable copy, query impact
from `architecture::rule.guard`. The predicted actions were
`architecture::action.guard`, `architecture::action.accept`,
`architecture::action.discover` and `adoption::action.commands`. Append a
comment to the bound file `src/guard/architecture.rs`, rebuild the index
and compare it with the original. Exactly those four conclusions became
RECHECK, with no gaps. This exercises declared propagation for changed
bytes. It does not show a behavioral change. The regression lives in
`tests/rust_workspace_review.rs` as
`guard_policy_change_reopens_only_its_declared_consumers`.

## What is verified

The revised workspace is reachable from `architecture::action.discover`
with `--direction all`. The traversal reached all seven graphs, 43 actions,
40 rules, 40 checks, 20 components and 104 scenarios. The workspace build,
local model and readiness checks, wiki links and gap checks passed. The
eight-package draft validated with zero events. The Rust package requires
only the capture and Rust checks locally. Weakening a generated control
invalidated the packet.

In a fresh source copy the draft regenerated byte for byte. The base
check rejected a one-byte source edit and an unexpected output file,
then passed after restoration. The offline slice opened in the native
viewer. Its 247 IDs matched the union of the
seven member node and check registries. The separate 500-repository
regression read two nodes and two catalogs for a one-hop query. Reverse
impact found all 500 checks and five products in that synthetic chain.

An isolated model with a pinned JSON package policy passed projection,
readiness and workflow planning on GDD 2.5.0. A changed pin and a literal
`declares_package` core constraint failed validation. The tests in
`tests/rust_architecture.rs` preserve this distinction. Policy semantics,
the future adapters and branch-aware Guard status still need implementation.

The [adoption host](../README.md#cross-project-self-check) ran 32 named
tests covering 25 controls. Eight plans passed and all eight reverted to
UNKNOWN on code revision drift. Those receipts were disposable. Without
host evidence the checked-in plans remain UNKNOWN, including all nine new
architecture plans. This review does not extend the kernel proof.

## Independent review

Reviewers started from the checkout without earlier conversation history.
Each round followed a revised draft. These are review outcomes and design
decisions, separate from execution evidence.

| Round | Changes made after review |
|---|---|
| 1 | Link missing providers and consumers. Separate Guard, evidence and authorization. Include the graph in packaged sources and skill copies. |
| 2 | Clarify adapter handoffs and public semantics. Require continuous package paths and independent checks of scoped results. |
| 3 | Inspect raw cross-graph calls, pin the historical example, test a wider gap scope and add self-ban and branch drift challenges. |
| 4 | Assign binding updates to the final package. Separate release maintenance, cover alternate Git indexes and exercise retries on an edited draft. |
| 5 | Pin a companion policy and the reviewed bindings. Isolate missing evidence, capture replacement and reviewer provenance. |
| 6 | Separate the host's receipt ledger from the reviewed inputs. Document the clean checkout required by guarded acceptance. |
| 7 | Two fresh reviewers found no material issues in the handoff. Both independently confirmed the revised model revisions, planning digest and nine absent outputs. |

## Repeat the comparison

Use an isolated checkout with Git history, GDD, Graphify, Bash and jq.
Compare one extraction of the pinned Rust source with both sets of
model bindings. The original source scan used the
released CLI. In the capped development checkout use `gdd-work` for the
whole shell session. Run this from the checkout root.

```bash
set -euo pipefail
rev=4d79348720b271e3798754f46abb8b8a6e9c5b08
d=$(mktemp -d)
trap 'rm -rf -- "$d"' EXIT
mkdir "$d/base"
git archive "$rev" -- '*.rs' | tar -xf - -C "$d/base"
(cd "$d/base" && graphify update .)
git archive "$rev" verification | tar -xf - -C "$d/base"
raw="$d/base/graphify-out/graph.json"
gdd graphify import "$raw" --output "$d/obs" --producer-version "$(graphify --version | awk '{print $NF}')" \
  --code-revision "$rev" > "$d/import" || test $? = 2
jq -e 'all(.checks[]; .result=="PASS" or
  (.check_id=="graphify.code_candidates" and .result=="UNKNOWN"))' "$d/import"
gdd graphify export "$d/obs" --output "$d/recovered" > "$d/export" || test $? = 2
cmp "$raw" "$d/recovered"
# Inspect calls across graphs and unbound endpoints before filtering.
jq -c '.links[] | select(.relation=="calls") |
  select(.source=="src_cli_pdd_show" or
    ((.source|startswith("src_workspace_")) and (.target|startswith("src_guard_")))) |
  [.source,.target,.confidence,.source_file,.source_location]' "$raw"
git show "$rev:src/cli/pdd.rs" | sed -n '55,66p'
git show "$rev:src/workspace/build.rs" | sed -n '119p;144p;447p;459p'
for root in "$d/base" .; do
  registry="$root/verification/workspace.json"
  for key in $(jq -r '.graphs|keys[]' "$registry"); do
    model="$root/$(jq -r --arg k "$key" '.graphs[$k].model' "$registry")"
    jq --arg k "$key" --arg project "$(jq -r .project.id "$model")" '
      def locator:
        if .path=="src/workspace/validate.rs" and .symbol=="Node::validate" then
          {producer_id:"src_workspace_validate_node_validate"}
        elif .path=="src/workspace/validate.rs" and .symbol=="Edge::validate" then
          {producer_id:"src_workspace_validate_edge_validate"}
        else {symbol:{file:.path,label:(.symbol|split("::")|
          if length>1 then "."+last+"()" else last+"()" end)}} end;
      {format:"gdd-code-alignment/0.1", project:$project, source_id:"source.graphify",
       bindings:[.graphs[$k].bindings|to_entries[] | select(.key|startswith("check.")|not) |
          {id:.key, targets:[.key], selectors:[.value|locator]}],
       relations:{calls:"calls"}}' "$registry" > "$d/map"
    gdd graphify align "$model" --mapping "$d/map" --observations "$d/obs" |
      jq -c --arg k "$key" '[$k, (.current.bindings|map(.)|group_by(.state)|
        map([.[0].state,length])), [.current.bindings|to_entries[]|
        select(.value.state!="matched")|.key], [.current.observed_edges[]|
        select(.from_targets and .to_targets)|[.from_targets,.to_targets,.state]]]'
  done
done
for member in adoption workspaces; do
  gdd diff "$d/base/verification/$member/gdd.json" "verification/$member/gdd.json" --format text
done
```
