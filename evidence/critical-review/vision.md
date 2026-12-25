# Vision review · 25 December 2026

This second set of six findings concerns the handoff from Model to Verify
and Coordinate. The starting point was the working tree based on
`96d7f8c`, including the [first six repairs](repairs.md).

## What the tests challenge

Before changing the implementation we inspected the current graph, impact,
status and PDD plans, then extended the [claims](../../verification/adoption/claims.md),
[scenarios](../../verification/adoption/gdd.json) and
[plans](../../verification/adoption/records.json). All six new regression
cases failed on the earlier implementation. The table records the observed
failure and the expected behavior with the same inputs after repair.

| Scenario | Earlier observation | Required result and control |
|---|---|---|
| [phases](../../tests/rust_workflow_run.rs) | The host schema rejected a separate implementation mandate at acceptance. | Two applicable grants allow acceptance and replay. Removing either grant, changing its binding or denying implementation blocks approval. |
| [context](../../tests/rust_vision.rs) | A tax question failed discount readiness through a shared rule. | Discount keeps the shared rule and its own scenarios. A question on the rule, global coverage, a shared scenario or an explicit call still reaches the blocker. |
| [availability](../../tests/rust_vision.rs) | Withdrawing one decision emptied the entire queue. | Preview and actual dispatch admit only the independent package. With an ordering edge, a withdrawn prerequisite holds its successor even after integration. Restoring trust releases it. Packet drift stops both. |
| [receipts](../../tests/rust_adoption.rs) | Adding a historical pass hid a current trusted failure behind strict exit 2. | Keep FAIL and exit 1 with the ambiguity diagnostic. Untrusted failures and ambiguous successes remain UNKNOWN. Explicitly selecting a valid current success yields exit 0. |
| [ordering](../../tests/rust_workflow.rs) | Unordered overlapping reads and writes passed both planners. | Both report UNKNOWN until the reader and writer are ordered or a declared file snapshot is allowed. Check reverse and indirect ordering, directories, undeclared paths and disjoint names. |
| [capacity](../../tests/rust_focus.rs) | A ready first batch had no completion assessment. | One remaining attempt for three pending packages reports a shortage of two. Three attempts can suffice. A shortfall against full token reservations is a risk. A later oversized brief is visible before launch. |

The full suite also exposed a conflict with an older
[record test](../../tests/rust_records.rs). An untrusted replacement that
claimed to supersede a current failure used to make it UNKNOWN. The new
test requires FAIL, the exact original evidence reference and the selection
diagnostic. It retains UNKNOWN for a changed revision and PASS for a trusted
valid replacement. Only that test's fingerprint changed in the
[kernel verification policy](../../verification/policy.json). No kernel
proof source, previous receipt or archived event was rewritten.

## Measured scope

Both binaries read the same six current models. The installed 2.4.0 CLI
returned the full member graph for 22 of 30 individual actions. The
working tree returned it for 3 of 30, including two single-action graphs.
The sum of node counts across queries fell from 731 to 473. Discount in
the quote example fell from 20 to 7 nodes. The connected `action.next`
still includes 40 of 48 nodes. These counts measure context reach. They
cannot establish token savings or correctness for unrelated graphs.

To repeat with a specific binary, set `cli` to its absolute path. Count
rows where the last two columns agree.

```sh
for m in verification/gdd.json verification/*/gdd.json; do
  total=$(jq '.nodes | length' "$m")
  for id in $(jq -r '.nodes | to_entries[] | select(.value.kind == "action") | .key' "$m"); do
    n=$("$cli" context "$m" --scope "$id" | jq '.nodes | length')
    echo "$m $id $n $total"
  done
done
"$cli" context examples/agent-native/model.gdd.json --scope action.discount
```

For 0.2 projects the read query and local questions are focused while
archived work packets and PDD retain their older coverage. Review and
regenerate frozen 0.3 plans if a re-derived packet differs.

## Reproduce the checks

Run in a local checkout. In the capped migration worktree prefix build
and test commands with `gdd-work`. Use a new directory for the index.

```sh
cargo build --locked -p gdd --bin gdd
cli="$PWD/target/debug/gdd"
"$cli" validate verification/adoption/gdd.json --profile readiness
"$cli" gaps verification/adoption/gdd.json --check
"$cli" wiki verification/adoption/gdd.json --check
"$cli" workspace build verification/workspace.json --output ../vision-index
"$cli" workspace impact ../vision-index --scope decisions::action.authority
"$cli" workspace find ../vision-index historical_receipts_cannot_mask_a_current_failure
cargo test --locked -p gdd --test rust_vision_host -- --ignored --nocapture
cargo run --locked -p gdd-conformance -- local-check
```

The [local host](../../tests/rust_vision_host.rs) runs a fixed list of
named tests and checks their output before issuing temporary evidence.
It checks the strict result again with only the requested code revision
changed. The checked-in plans alone must still yield UNKNOWN with
`gdd pdd verification/adoption/gdd.json --scope action.verify --require-evidence`.
The [workspace bindings](../../verification/workspace.json) map each
new scenario to its own test. Searching by all six names recovered the
expected scenario for each.

## Local results

The starting adoption model was
`sha256:f248a6f7891a5a5f96f76e9fb1dd6d354cacb8b25d081af6fe90a38582985444`.
The revised claims, including the isolated file option, produced
`sha256:2f7d17113ecfb3f025dfb5192684a417eda5b22a4ed087db29033c7f1c0ccb49`.
All six self-models passed readiness, gap and wiki checks. The four
reviewed scopes each had one required plan, zero mapping gaps and a
strict UNKNOWN without host evidence.

The Unix host ran 20 named tests on Linux ARM64 with Rust and Cargo
1.100.1. The input snapshot shared by the four checks was
`sha256:0dad15438015072afefe420cc2fe775cb8bd7f19f31a45052c01e30d6c4dbd33`.

| Scope | Plan controls | Current | Changed code revision |
|---|---:|---|---|
| `action.model` | 6 | PASS | UNKNOWN |
| `action.verify` | 3 | PASS | UNKNOWN |
| `action.coordinate` | 4 | PASS | UNKNOWN |
| `action.packages` | 4 | PASS | UNKNOWN |

During test development the wrong-activity case was rejected when parsing
the host input. The first test expected an ordinary declined event. The
PDD host withheld PASS. The permanent case checks `RECORD_INVALID`,
rejection of the write and an unchanged journal head.

These are local execution results for the reviewed inputs. The tests use
fixture workers and real journal transitions. They make no claim about
model spending or a new Verus proof. The test host discards its temporary
ledger after the run. Repeat the command to obtain a current result.

## Regression and distribution checks

- The full local check passed 20 steps. The workspace passed 515 tests
  with 11 opt-in tests skipped by default. Both skill suites passed all
  10 tests. Nine conformance suites matched 220 cases. Formatting,
  Clippy, skill synchronization and navigation checks passed.
- Three opt-in checks ran separately. The PDD host above, the exhaustive
  Python check with source drift and the 500-repository workspace
  experiment all passed.
- A temporary debug installation passed 40 installed CLI controls against
  the workspace binary. The local Rust quote demo went from Cargo exit
  101 to 0 with ten journal events and current acceptance. The headless
  viewer help check passed.
- The source archive contained 374 files. The unpacked adoption model
  passed readiness, gap and wiki checks. From the unpacked quote example,
  the installed CLI reported one eligible start and two missing attempts
  with a limit of one. The original contract allowed two starts with
  no known barrier. Neither preview wrote a journal event or reserved
  a worker.

No system installation or release was made. Cargo's local index flagged
the existing locked `serde`, `serde_core` and `serde_derive` 1.0.229 as
yanked. These offline checks used the existing lockfile and cached
dependencies. They do not establish availability on a fresh machine.
