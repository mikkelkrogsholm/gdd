# A change to GDD's own PDD report

This is a historical four-member experiment. Use the complete
`654bd4e0f9d30329dcd0e8cbd5fd8d0d987bc132` checkout for the replay below.
The [current review](../architecture/audit.md) uses additional members.
The renderer now also affects `adoption::action.verify`.

## Prediction recorded before the renderer edit

The [independent challenges](claims.md) predate the implementation. The
[workspace](../workspace.json) joins four local graphs with 58 records and
three products. All paths below start in the full source checkout.

A developer can read the check ID in PDD text but cannot tell two revisions
of the same plan apart. The JSON report already carries the digest. The
proposed change prints that digest and gives an explicit unresolved case.
The public library and CLI tests both failed on the missing line before
the change. Their negative cases are in
[the consumer tests](../../tests/rust_workspace_self.rs).

I captured the working files as index
`sha256:b17075bb592d3232af3ecb9d98f319c0a3f8d30a78843aa132d3c8dc30d4a0cc`
and ran the following query before editing `src/model/pdd.rs`.

```sh
gdd workspace impact before --scope reports::action.render --output prediction.gddslice
```

Open [the saved prediction](prediction.gddslice) in the native viewer.
Its SHA-256 is `5d01cfd153e19b07a6d5ec7d462915be3e1692c05fde4e03c0fb6204e7339605`.
It has two actions, two rules, four scenarios, two checks, no gaps and no frontier.

![The native viewer shows both test paths and the selected CLI consumer of Plan::text](prediction.png)

The screenshot shows the saved pre-edit slice reopened after the experiment.
Selecting the CLI action highlights the dependency on the renderer and the
review obligations that led to this consumer.

| Product | Review path from the renderer | Requirement | Test plan |
| --- | --- | --- | --- |
| Rust reporting API | `reports::action.render` | `reports::rule.render` | `reports::check.render` |
| Terminal reports | Follow `workspace/link.print` backwards to `cli::action.pdd` | `cli::rule.pdd` | `cli::check.pdd` |

Both normal and boundary scenarios of each action are in scope. The direction
of the call matters. The decision kernel supplies results to the renderer.
The workspace analyzer is a separate consumer of the local impact logic.
Neither should need a change. The graph selects review candidates. The
additional behavioral expectations come from the contracts. Both text modes
should gain exactly one line on the example. JSON, exit codes, local impact
and the workspace analyzer's dependency slice should stay stable, apart from
the workspace revision on a new publication.

## Observations

The renderer now prints one more line for the fixture in both modes.

```text
  Plan check.variant
  Check revision sha256:75ecb379e8933a526a8a38c0a14f1405ed7f750e7cfb8f26338fca217987fc67
```

The [second capture and comparison](comparison.json) produced index
`sha256:c82b191665a409f4a4cf79955587a629c51b625161f9b21eb6a9db7d71a42308`.
Exactly the two predicted actions returned `RECHECK`. Both named only
`reports::action.render` as a changed input. The other ten actions retained
their captured basis. The CLI consumer changed behavior without a source edit.

| Independent observation | Result |
| --- | --- |
| Direct Rust consumer of `Plan::text` | Both revisions of the same check ID matched their own canonical digest. An unresolved check remained explicit. |
| Separate CLI process | Exactly the line above was added. Planning exited 0 and strict mode exited 2 before and after. |
| JSON and local impact | Both comparisons were byte identical. |
| Workspace analysis | The dependency query for `workspace::action.impact` changed only its top-level workspace revision. |
| Earlier success | A separate test executed the renderer check in a subprocess, wrote a local host receipt and verified that repeated snapshots retained `CURRENT_LOCAL_CHECKS`. Removing trust or changing the tested source left no current PASS. |

The impact prediction and the index comparison share a model. Agreement
between them alone cannot test the model. The two consumer tests, binary
outputs and source hashes are the independent checks. Here are the raw
SHA-256 digests of the observed files and standard output.

| Input or output | Before | After |
| --- | --- | --- |
| `src/model/pdd.rs` | `f522518b82854141054c2479cda8df0c166bfd019d3eed92e6c79838259a04b1` | `be781d59eeb71882715cccdee3455fc3dcaee0e51fe3521fdeefa3ac05b646a7` |
| `src/cli/pdd.rs` | `2ce368b670338ea5785f52a49e21c724105607fd2111a09d0b7f300a35e7186f` | Same |
| PDD text | `68651ae14850504fcb614859b1191b516f48df0cac615ccd96c76752c94333f2` | `d658f7bbba2a3bb08ce106a83d07e963766e5e6bd848a5639c08cf7dd45c9076` |
| PDD JSON | `5db6937ab5bf10b19ceaac067b1a0b8cecbb7adca9b2f3f758d559474c82a655` | Same |
| Local impact | `9fd8e052ecce375dd70093ae4b3d2b29bbad190bc02fe1aed3b1f3fe6784255e` | Same |

## Replay without modifying the checkout

Use a full Git checkout with the baseline commit and Rust toolchain.
Run this block as a fresh POSIX shell script from the source root. The
scratch tree keeps today's workspace implementation in both runs. Only
the renderer starts at its earlier revision. The [subsequent review](review.md)
changed bound files. Compare the predicted action IDs and observed rechecks
on every run. Compare historical bytes only when replaying the recorded
input revisions.

```sh
set -eu
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
mkdir "$scratch/tree"
cp -R Cargo.toml Cargo.lock src crates verification tests schemas docs examples extensions templates "$scratch/tree/"
git show f09f9f08965388dd8b0454c01d532d883532694f:src/model/pdd.rs > "$scratch/tree/src/model/pdd.rs"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$scratch/target}"

capture() {
  phase=$1
  cargo build --locked --manifest-path "$scratch/tree/Cargo.toml" -p gdd --bin gdd
  bin="$CARGO_TARGET_DIR/debug/gdd"
  "$bin" workspace build "$scratch/tree/verification/workspace.json" --output "$scratch/$phase" > "$scratch/$phase.index"
  "$bin" workspace query "$scratch/$phase" --scope workspace::action.impact > "$scratch/$phase.control"
  "$bin" impact verification/gdd.json --scope action.evidence > "$scratch/$phase.local"
  for format in json text; do
    "$bin" pdd examples/pdd/model.gdd.json --scope action.match --format "$format" > "$scratch/$phase.$format"
    rc=0
    "$bin" pdd examples/pdd/model.gdd.json --scope action.match --format "$format" --require-evidence > "$scratch/strict" || rc=$?
    test "$rc" = 2
    cmp "$scratch/strict" "$scratch/$phase.$format"
  done
}

capture before
"$bin" workspace impact "$scratch/before" --scope reports::action.render --output "$scratch/forecast.gddslice"
"$bin" workspace impact "$scratch/before" --scope reports::action.render --format text > "$scratch/impact"
printf 'cli::action.pdd\nreports::action.render\n' > "$scratch/expected"
awk '/^action / {print $NF}' "$scratch/impact" | LC_ALL=C sort | cmp "$scratch/expected" -
cp src/model/pdd.rs "$scratch/tree/src/model/pdd.rs"
capture after
"$bin" workspace compare "$scratch/before" "$scratch/after" --output "$scratch/actual.json"
"$bin" workspace compare "$scratch/before" "$scratch/after" --format text > "$scratch/changes"
cat "$scratch/changes"
awk '/^RECHECK / {print $2}' "$scratch/changes" | LC_ALL=C sort | cmp "$scratch/expected" -
test "$(grep -c '^UNCHANGED ' "$scratch/changes")" = 10
cmp "$scratch/before.json" "$scratch/after.json"
cmp "$scratch/before.local" "$scratch/after.local"
diff -u "$scratch/before.text" "$scratch/after.text" || test $? = 1
diff -u "$scratch/before.control" "$scratch/after.control" || test $? = 1
if grep -q 'sha256:b17075bb592d3232af3ecb9d98f319c0a3f8d30a78843aa132d3c8dc30d4a0cc' "$scratch/before.index" &&
   grep -q 'sha256:c82b191665a409f4a4cf79955587a629c51b625161f9b21eb6a9db7d71a42308' "$scratch/after.index"; then
  cmp verification/workspaces/prediction.gddslice "$scratch/forecast.gddslice"
  cmp verification/workspaces/comparison.json "$scratch/actual.json"
fi
```

## Independent multi-repository control

The [two-repository exercise](../../docs/workspaces.md#reproduce-the-two-repository-example)
ran with the terminal on commit `82e60007bce2a2eb9c74905c7b91e2db20cae51b`.
The library moved from `421bc1637113c19a522078bccb0a14c1de533f38` to
`1a98de2bd7907ccc47698096c122ee3d9a936f97`. The two graphs in that repository
shared a commit in each capture. Only the renderer and CLI changed basis.
These are temporary fixture commit IDs. New runs create new commits.

The [scale control](../../tests/rust_workspace_scale.rs) created 300 independent
Git repositories with different commits but identical local action IDs. The
first fixture renamed `model.gdd.json` to `gdd.json` and unexpectedly returned
zero current checks. The snapshot includes the filename. A separate regression
now requires the old plan and its exclusion reason to stay visible in the
member metadata. Restoring the original fixture name preserved its revision.

The corrected index was
`sha256:77558f962993186fe34d3707424ae36239255a640cf095a8a008db32f8a2e71a`.
After removing all 300 source repositories, a one-hop read used two member
catalogs and two node bodies plus the shared root. A reverse traversal with
the node limit raised to 2,000 returned 1,500 nodes. The complete witness
contained all 300 actions in reverse order. The result included 3 products,
300 requirements, 600 scenarios and 300 check plans. This is a local synthetic
chain with identical small contracts. It establishes no production latency
or coverage guarantee for an organization's actual software.

## Evidence boundary

The [decision kernel](../README.md) has its own existing formal proof
scope. No new Verus proof is claimed here. The workspace traversals were
tested against all 512 three-vertex directed graphs, including self calls.
The checks used independent local Git repositories and a separate
300-directory stress fixture. The three new ledgers contain plans only.
Every implementation verdict in the recorded comparison is `UNKNOWN`.
The fresh positive host test is isolated and does not attest the entire
workspace. External consumers, dynamic calls and unmodeled dependencies
remain open. Re-run the [test and planning instructions](../../docs/workspaces.md#repeat-the-controls)
before relying on a new revision.
