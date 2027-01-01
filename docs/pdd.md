# Proof-Driven Development in GDD

Start each change by asking **what must remain true, and how would we know if it stopped being true?** Write the answer before changing the implementation. Keep the answer connected to its source, to the action that promises it and to the checks that can challenge it.

GDD uses this discipline in every language. A mathematical proof covers a precise proposition under stated assumptions. Tests exercise selected inputs and environments. A review may be needed for a design decision. Keep these distinctions visible through delivery.

For a production example, [follow a decision inside GDD](../verification/README.md).
The [contract](../verification/wiki/decisions.md) says when an earlier result
can still count. A Verus proof checks the decision given the facts. Independent
Rust tests check how GDD obtains those facts from records and current inputs.

## Read only the current change

`gdd pdd MODEL --scope action.restore --scope action.retention --format focus`
shows the target contracts, global rules, failures and gaps. Related gates
remain visible by rule, method, result, plan ID and revision. Read `--format text`
for their full controls or JSON for machine use. All formats use the same
assessment. A strict check still needs `--require-evidence` and trusted inputs.

| Observation | Next decision |
| --- | --- |
| Current PASS | Reuse only for the covered claims, input revision, environment and trust decision. |
| FAIL | Inspect the failing assertion and its consequence. Consider a simpler invariant before editing. |
| Required UNKNOWN | Inspect missing evidence, stale inputs, mapping or authority. Keep acceptance closed and continue independent work. |
| Future idea outside the approved plan | Record for prioritization. Never infer permission to dispatch from a gap. |

A shared plan appears once in expanded detail. Map each postcondition to
an assertion. One approved host execution may supply all those observations
when the plan and revision match. Verify coverage and controls before using
the receipt. Preserve per-rule outcomes. The CLI starts no checks and
never converts a repeated plan ID into a pass.

## Work through a decision

Use an optional [coverage profile](coverage.md) to check which requirements
were considered, including questions that have no corresponding action yet.
PDD then evaluates declared claims on the selected implementation.

An operator and a technician can both ask whether a package matches a device variant. They must get the same answer. The comparison must return true **if and only if** the two variant codes match.

| Before writing code | In the graph or the host |
|---|---|
| What does the action promise? | `action.match` has two unsigned byte inputs. Its first postcondition defines the result. |
| Where does that promise apply? | `rule.variant` constrains the action on both entry points. |
| What could go wrong? | A check that only accepts two sevens passes the example pairs (7, 7) and (7, 8). It fails (8, 8). Keep this defect as a negative control. |
| What can be established? | A verifier can prove the comparison for all input pairs. A Python test can also enumerate this small finite domain. |
| What remains outside? | Verify decoding, routing, authorization and installation independently. |

From a source checkout, build the default CLI and inspect the [example model](../examples/pdd/model.gdd.json).

```sh
cargo build --locked -p gdd --bin gdd
target/debug/gdd pdd examples/pdd/model.gdd.json --scope action.match --format text
```

Read the postcondition, assumptions, exclusions, scenarios and negative control. The model and scoped readiness pass. Required checks are `UNKNOWN` until the host supplies current evidence. This command works without a verifier installed.

## Map claims before implementation

If the model uses [verification profiles](verification-profiles.md), read
the effective level for each target action. Each postcondition must meet
that level independently. `gdd pdd` reports the level next to the action
and missing coverage under `gaps`. Strict mode, the records assessor and
workflow acceptance apply the same minimum.

1. Preserve the authoritative action contract. Write the preconditions, promised results, error cases and effects. Record any unresolved interpretation as a question.
2. Connect a blocking rule by `constrains` and scenarios by `verifies` and `exercises`. Each name in `rule.verification` is required. Choose a method the implementation host can support. Give independent checks distinct labels.
3. Identify the precise claims, their assumptions, how to challenge them and what falls outside each method. Decide which remaining risks need another rule, scenario or integration check. An exclusion documents a boundary. It does not waive an obligation.
4. Bind an immutable `check` to the model revision, scope, method, environment and negative controls. Give the worker these expectations with the work package. Check for weakened postconditions, stronger preconditions, missing call paths or extra trusted code separately from the implementation diff.
5. On the integrated code run the selected checks and isolated negative controls. The [host](../HOST.md) verifies coverage and provenance, attaches the actual code snapshot and records results under fresh IDs. Reconcile stale evidence before delivery.

### A language-neutral mapping

The `gdd.pdd` convention lives inside the existing rule node's `annotations`. Each key matches a required method exactly. An example for a project using Python follows.

```json
{
  "annotations": {
    "gdd.pdd": {
      "byte_pairs": {
        "kind": "test",
        "claims": { "action.match": [0] },
        "assumptions": ["The input codes have already been decoded."],
        "outside": ["Exercise decoding and routing on the device."]
      }
    }
  }
}
```

Here `rule.verification` contains `"byte_pairs"`. The host chooses how to run it. The graph provides no executable commands. The [Python example](../examples/pdd/pairs.py) checks 65,536 ordered pairs through both paths. Run the independent Python integration test with Python 3 on PATH. It prepares the Python version of the model, runs the known defect and the candidate, records the actual test evidence, then checks that a source edit invalidates it.

```sh
cargo test --locked -p gdd --test rust_pdd python_exhaustive_check_and_drift -- --ignored
```

A TypeScript project could instead name a property test and a separate integration test. A C# project could bind its own checker. Each host remains responsible for its execution and coverage. The GDD tool itself is written in Rust.

| Mapping field | Meaning |
|---|---|
| `kind` | Declared approach, one of `proof`, `test`, `analysis` or `review`. A label alone cannot establish that a formal proof ran. |
| `claims` | Map of action IDs to distinct zero-based indices into `contract.postconditions`. A targeted rule must directly constrain the named action. A global rule may refer to any action. Use `{}` for a method that covers a different obligation. |
| `assumptions` | Explicit trusted inputs and prerequisites. Use `[]` when none have been identified. |
| `outside` | Properties the method leaves open. Use `[]` for an empty list. |

Indices are relative to the selected model revision. Review the mapping whenever the list changes. The contract is authoritative. A check plan, its evidence and a method annotation each have different roles. Annotating a rule changes the model revision, even though the annotation does not change standard validation semantics. Preserve the old model and evidence and issue current plans. An absent mapping appears as a planning gap. Existing 0.2 and 0.3 models remain readable.

## Inspect results and enforce a project gate

`gdd pdd MODEL --scope ID` reads the same context closure and uses the same blocking method selection, immutable check selection, supersession, host trust and evidence assessment as the records validator. Repeat `--scope` to include other targets. The command displays related action contracts as context. Only implementation targets need their postconditions mapped for the strict check. A missing check set leaves the implementation unknown.

- JSON output follows [gdd-pdd/0.1](../schemas/pdd.schema.json). Each obligation carries its rule, method, scenarios, optional declaration, selected plan, `check_revision` and actual assessment with diagnostics and any evidence references. `actions` identifies unmapped postconditions. `gaps` lists incomplete declarations. `other_checks` includes model and readiness diagnostics. The `evidence_gate` field shows the strict outcome even in planning mode. Use `--output NEW_FILE` to preserve a report.
- In planning mode a valid model can produce a report and exit 0 with open work. Use `--require-evidence` to require scoped readiness, declared methods, mapped target postconditions and current passing checks. A known failure exits 1. Unresolved evidence or mapping gaps without a known failure exit 2. Invalid inputs and command errors also give a nonzero exit.
- Supply `--host-context FILE` only from the trusted host. With `--code-root DIR --file PATH` the CLI recalculates the code revision from current files. Repeat `--file` for the full selected input set. Otherwise the host provides the current revision. Re-establish the environment and trust on each run. Replaying a historical context alone only assesses that historical combination.

For a 0.3 graph the scope follows the selected contracts. Sharing an owner
or a rule does not automatically add every sibling. If the contents of a
frozen package differ, review the change and prepare a fresh plan. The
0.2 format retains its broader PDD obligations and workflow packets for
replay. Scoped reading and blocking questions use the focused context
for both versions.

Multiple receipts for one selected plan need an explicit selection to
pass. Without one, a fully verified current failure still yields exit 1
alongside `EVIDENCE_SELECTION_REQUIRED`. Historical failures alone do not
establish a current failure.

If earlier records refer to unavailable snapshots, inspect `other_checks`
for `REVISION_UNRESOLVED`. When this is the only model uncertainty, the
report still lists current obligations and their results. A current FAIL
keeps strict exit 1. Otherwise missing history prevents strict success.
Preserve earlier ledgers in [frozen revision bundles](../HOST.md#preserve-history-and-reading-artifacts).

A strict result shows agreement with the declared plan and host evidence. Assess whether the chosen methods cover the real behavior separately. Delivery authority remains a separate decision under the [agent protocol](../standard/AGENT-PROTOCOL.md).

### Reassess the complete checkout

For a plan that must detect edits outside the worker brief, include
`gdd_inventory` in `required_environment`. Follow the [host procedure](../HOST.md#verification-inventory).
Use the same selection for every check on that revision. Recheck changes
to the policy even when it currently expands to the same files. Inspect
the [architecture plans](../verification/architecture/records.json) for a
working example. The ledger contains no trusted filesystem root.

## Optional Rust host with Verus

The `verus` Cargo feature exposes `gdd::host::verus::verify` and the `verus_host` example. The separate host runs one explicitly selected executable on two independently reviewed, self-contained Rust files. It uses the normal GDD ledger and receipt format. The default CLI never starts Verus.

Install the [Verus version in the example policy](https://github.com/verus-lang/verus/releases/tag/release%2F0.2026.12.13.c2ee748) and its matching Rust toolchain. Review [the contract](../examples/pdd/current.rs), [the defect](../examples/pdd/negative.rs), [the policy](../examples/pdd/policy.json) and [the check plan](../examples/pdd/records.json). Run on a fresh copy so the source example stays unchanged.

```sh
trial="$(mktemp -d)"
cp -R examples/pdd/. "$trial/"
cargo run --locked -p gdd --features verus --example verus_host -- \
  --model "$trial/model.gdd.json" --policy "$trial/policy.json" \
  --source "$trial/current.rs" --negative "$trial/negative.rs" \
  --verus "$(command -v verus)" --output "$trial/run" --id trial \
  --append-to "$trial/records.json"
target/debug/gdd pdd "$trial/model.gdd.json" --scope action.match \
  --host-context "$trial/run/host-context.json" \
  --code-root "$trial" --file current.rs --format text --require-evidence
```

The negative fixture must fail its postcondition. The three functions in the candidate must meet the reviewed specification. Inspect both raw receipts and `fragment.json` under `run/`. Omit `--append-to` to leave the ledger untouched. Reuse requires a new output directory and fresh record IDs. The example context selects just this check. A host combining several checks must reconcile their evidence, selections, controls and environment against one combined code snapshot.

To see stale evidence, replace the working copy of `current.rs` with `negative.rs` and repeat only the final `pdd` command. It must return `UNKNOWN` and exit 2. A fresh verification with the old policy must reject the changed bytes.

### Trust boundary and limits

The adapter deliberately supports a narrow verifier profile. Its caller supplies the executable path, a trusted policy outside the candidate's control and the actual source and isolated control. The policy pins the GDD model and immutable check revisions, implementation, function names, verifier version, both file hashes and the required negative control. The host uses `--no-cheating` and JSON output, checks full-crate coverage and the exact local function set, and rejects an unexpected version or control. A recognized failed postcondition produces a failed check. Missing tools, incomplete runs and unrecognized results produce no attested evidence. A failed proof alone need not imply an actual counterexample.

For another single-file library, name the method `verus`, declare the `verus` and `verus_policy` environment keys and one isolated negative control. Use `gdd::canonical_digest` on the check record and SHA-256 on the raw source files. The policy lists local function names relative to the fixed `gdd_subject` crate. A trusted host must review and issue a new policy for changed bytes. Never let the agent proposing the change silently replace its own policy.

This profile assumes a trusted installation, execution environment and independently checked self-contained inputs using Verus and its standard library. The adapter does not discover arbitrary modules, include files, build scripts, features or dependencies. For a full Cargo build, implement a host that covers every relevant input and the actual deployment configuration. Review the [Verus guarantees](https://verus-lang.github.io/verus/guide/verus-guarantees.html) and test the integration boundaries.

Run the optional integration tests explicitly with a trusted Verus path.

The test process must use the Rust toolchain required by the selected Verus
release. If the verifier uses a separate rustup installation, set `RUSTUP_HOME`
and `RUSTUP_TOOLCHAIN` for the test process. The `GDD_VERUS_RUSTUP_HOME`
option in the [decision verification guide](../verification/README.md)
belongs to the separate `verify_gdd` example.

```sh
GDD_VERUS="$(command -v verus)" cargo test --locked -p gdd --features verus \
  --test rust_pdd real_verus -- --ignored
```
