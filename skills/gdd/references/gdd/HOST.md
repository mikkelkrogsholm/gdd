# Portable host execution and evidence

The GDD CLI prepares and validates models, work packages and run journals. Your
existing agent runtime owns reasoning, actual edits, command execution, review
and trusted policy. The Rust `gdd::host` API executes caller-selected checks,
captures code snapshots and authors evidence from reviewed receipts. For the
released Python equivalents, see the [v0.8.0 host guide](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/HOST.md)
and [pinned Python installation](INSTALL.md#install-from-source).

For a complete small example before using these API details, follow the
[graph-to-code tutorial](docs/tutorial.md). It runs real local tests and records
their evidence using the helpers below.

These helpers are **explicit trusted-caller operations**. The validator and CLI
never invoke them from graph content, pseudocode or a check method label. The
caller must already have authorization for the selected command and edits.
Worker results and externally supplied receipts do not grant host trust.

The [Focus controller](docs/focus.md) uses Docker Agent or Codex CLI. Choose
the [local host with approved checks](docs/focus.md#reuse-the-local-host) or
the [custom host protocol](docs/focus.md#trusted-host-protocol) for preparation,
inspection, integration and acceptance. The operator owns isolation,
observed changes, independent checks and recovery. Preview reads the run
without calling the host.

## Choose a scope and actual code base

Refine the intended slice, assess readiness, and preserve the model snapshot.
Choose the implementation identity and actual files independently of graph
labels. The manifest may live in `gdd/` while application files live elsewhere;
code resources are relative to the caller-selected project root.

```rust
use gdd::host::{CodeSnapshot, snapshot_code};
use std::{io, path::Path};

fn capture(root: &Path) -> io::Result<CodeSnapshot> {
    snapshot_code(root, &["src/domain.py", "src/cli.py", "tests/test_domain.py"])
}
```

The result contains selected paths, SHA-256 content hashes and a
deterministic revision. Paths are explicit, relative and normalized. Globs,
duplicates, missing files and symlinks are rejected. An empty list represents an
explicitly empty initial code base. Include all implementation and verification
files relevant to the change. Keep the output receipt outside the selection.

The `files` map holds hexadecimal content hashes without a prefix. A
selection without executable inputs retains `gdd-code-snapshot/0.1` and
its revision hashes the canonical file map. On Unix a selection with
execute bits uses `gdd-code-snapshot/0.2`. Its revision hashes the canonical
object with exactly `format`, `files` and `execute_bits`. The latter maps
each executable path to its nonzero numeric `mode & 0o111` value. For
example, a script with mode 0755 contributes 73. Always use the returned
`revision`. This check does not capture ownership, ACLs or mount flags.

Create immutable check plans in the model's separate records document after the
normative model is finalized. A check names its actual current spec revision,
target rule scope, method, required environment and selected negative controls.
See [the records schema](schemas/records.schema.json) and
[evidence applicability](VALIDATOR.md). A method string does not execute anything.

## Preserve history and reading artifacts

Preserve an earlier model and its records as a frozen revision bundle. A new
specification can use its own ledger, as in the separate A/B journey. Never
rewrite old IDs or bind historical targets to the new graph to obtain PASS.

This validator does not load historical snapshots. Mixing records from old spec
revisions into the current ledger can therefore make global model assessment
UNKNOWN while current scoped readiness and acceptance pass. In that state,
`gdd snapshot` and `gdd context` return a diagnostic report instead of their usual
artifact. Inspect the `format` field and dimensions before consuming output.
A verified workplan includes a current byte snapshot and scoped package context;
preserve those reading artifacts separately from the global historical report.
Strict PDD still reports the current obligations when unavailable record
history is the only uncertainty in the model. A current failure takes
precedence. Missing history prevents a strict pass.
See [the snapshot limitation](VALIDATOR.md) and [workplan format](WORKFLOW.md).

## Plan, dispatch and integrate

Use the [work-request format](WORKFLOW.md#getting-started) with the observed
baseline code revision, concrete scope, read/write paths, workspace, deliverables,
integration owner and check IDs. Work order belongs in `serialized` only where
there is an actual implementation dependency. Keep context and write ownership separate.

The host context is a separate JSON document selected by the caller. Supply:

- `implementation` and current `code_revision`;
- `policy`: `revision`, `actor`, `activity`, current `spec_revision`, `scope`,
  `requirement`, `authorities`, and the actual mandate's `basis`;
- any `trusted_decisions` only after independently verifying those decisions.

Working mode and approval requirements follow the project and user. A graph label,
copied example or starter does not choose those policy values. Update `activity`
for implementation versus acceptance; preserve any denials or required decisions.

For a resolved blocking question, its referenced decision must be accepted,
current, valid, unsuperseded and included in the host's `trusted_decisions`.
Its explicit `scope` must contain every listed question target; naming only an
owning component does not expand that receipt's scope to its children. Use an
empty global scope only when the actual mandate permits it. A delegated actor
must be covered by the relevant trusted policy authorities. A source's human
author does not automatically supply that delegation.

Supply the matching host `implementation` and `code_revision` for every
decision that names them. Acceptance approvals require both. Approval
records also need the current policy revision, activity, model revision
and an authorized issuer. A standing mandate cannot make an earlier
delivery approval settle a new question. A trusted design decision with
no delivery binding can still resolve a design question. The host remains
responsible for checking trust and expiry before listing any ID.

When a question relies on **implementation approval**, keep that mandate
available during acceptance and later status checks. Put the acceptance
mandate in `policy` and the implementation mandate in `implementation_policy`.
Use the same policy shape with `activity` set to `implementation` for the
latter. List both independently verified decision IDs in `trusted_decisions`
when both phases require receipts. The validator checks each activity,
issuer, scope, revision and denial separately. A delivery grant cannot
replace a missing or withdrawn implementation mandate. Omit the extra
policy if no question depends on implementation approval.

For manually authored checks or decisions, `append_records` takes a fragment
with the shape `{"records": {"check.example": <actual check document>}}`, not a
bare record-ID map. Each record retains its own current revision and full schema
fields; never rewrite historical IDs after a model change.

```sh
gdd workflow plan gdd/gdd.json --request request.json --host-context host.json --output plan.json
gdd workflow verify gdd/gdd.json --plan plan.json --host-context host.json
gdd workflow create gdd/gdd.json --plan plan.json --host-context host.json --run run
gdd workflow status gdd/gdd.json --run run --host-context host.json
```

Each event names `type`, a unique `idempotency_key`, and the latest status's
`expected_revision`. `dispatch` additionally names `package` and new `attempt`.
Deliver its returned packet through the existing runtime or perform the bounded
work directly. No agent transport is inferred from the journal.

`submit` names the same package/attempt, actual summary, artifact URI and
`changed_resources`. Apply and review the actual patch, rerun relevant checks, and
only then `integrate` with `base_code_revision` equal to the latest run state,
the new actual `code_revision`, verified resource paths and a review containing
reviewer, PASS verdict and real evidence URI. Update host code revision to the
resulting combined snapshot. Use `gdd workflow event ... --event event.json
--host-context host.json` for each transition. The existing
[lead](agents/gdd-lead.md) guide and [event contract](WORKFLOW.md#events-and-progress)
describe cancellation, retry and reconciliation.

## Select the evidence for each claim

Read the [PDD plan](docs/pdd.md) before choosing a checker. The default
`gdd::pdd::plan` API works with any implementation language. Derive the
current revision from the complete selected input set, independently check
each promised method and preserve the original obligations. The optional
`verus` Cargo feature exposes `gdd::host::verus::verify` for a reviewed
single-file Rust library. Its host supplies the tool, policy and control.
No method name or annotation launches a command.

## Execute a host-selected check

Select the concrete argv from your own assessment and run it on the combined
code after integration. `gdd::host::execute_check` writes an exclusive
`gdd-host-check/0.1` receipt. Its `runner` identifies the producer with
`name` (`gdd`), `version` (the crate version), `os` and `arch` (the GDD
binary's target operating system and architecture).

```rust
use gdd::host::{CheckCommand, execute_check};
use serde_json::Value;
use std::{io, path::Path, time::Duration};

fn run_domain(root: &Path, python: &str) -> io::Result<Value> {
    let command = CheckCommand {
        argv: &[python, "-B", "-m", "unittest", "discover", "-s", "tests"],
        env: &[],
    };
    execute_check(
        root, &["src/domain.py", "src/cli.py", "tests/test_domain.py"],
        &root.join("evidence/domain.run.json"), command, Duration::from_secs(120),
    )
}
```

Pass the selected interpreter as `python`. Each argv entry must be a nonempty
UTF-8 string without NUL. The timeout must be positive and at most one day.
The child inherits the caller's environment, with any native key/value
overrides supplied in `CheckCommand::env`. Record the checker's observed
version separately when attesting the evidence.

Hosts supplying their own runner metadata can call
`execute_check_v01(root, files, output, command, timeout, &runner)` with a
`serde_json::Map<String, Value>`. This preserves the supplied object,
including historical `python` and `platform` fields. Both writers produce
receipts readable by `verification_records` and the released Python v0.8
reader.

Create the evidence parent directory first. The helper checks the selected
sources and reserves the output exclusively before starting the checker in
the canonical root. An existing receipt prevents repeated effects. The
returned JSON is also written to the receipt. It contains the literal argv,
working directory, runner, UTC times, stdout, stderr, execution status, exit
code, result, reason, initial snapshot and before/after revisions.

Exit 0 reports PASS and exit 1 reports FAIL. Other codes, signals, timeout
and failure to start report UNKNOWN. A Unix signal has a negative exit code.
A timeout sets `executed` to true and a failure to start sets it to false.
Both have a null exit code. Completed output uses UTF-8 replacement and
normalizes CRLF and CR to LF. Partial output on timeout keeps its line endings.
Changed or missing selected sources give UNKNOWN, including after exit 0.
An unresolved final snapshot has a null after revision. Capture or receipt
I/O errors return an error and retain any existing reservation.

A passing test process still does not establish adequate test coverage. The host
must verify the assertions and run declared negative controls on isolated code
copies. Preserve the mutated-code results separately; they are not current-code
PASS evidence. Real source import checks require a concrete language/checker
profile; model `imports` edges establish only intended architecture.

## Append verified records and supply trust

To append a new binding and evidence record, call `verification_records` and
`append_records` from `gdd::host`. This example
assumes the host ran the check described above, verified its coverage and
performed the named negative control. Supply the checker version and runtime
description observed during that run.

```rust
use gdd::host::{append_records, snapshot_code, verification_records, Attestation};
use serde_json::json;
use std::{collections::BTreeMap, io, path::Path};

fn record_check(root: &Path, python_version: &str, python_runtime: &str) -> io::Result<()> {
    let files = ["src/domain.py", "src/cli.py", "tests/test_domain.py"];
    let baseline = snapshot_code(root, &files)?;
    println!("Selected code revision {}", baseline.revision);

    let environment = BTreeMap::from([("python".to_owned(), python_runtime.to_owned())]);
    let checker = json!({"name": "stdlib.unittest", "version": python_version});
    let controls = ["actual-isolated-mutation".to_owned()];
    let options = Attestation {
        root,
        implementation: "implementation.app",
        binding_id: "binding.domain.v1",
        evidence_id: "evidence.domain.v1",
        test_resource: "tests/",
        checker: &checker,
        environment: &environment,
        verified_negative_controls: &controls,
    };
    let fragment = verification_records(
        &root.join("gdd/gdd.json"), "check.domain",
        &root.join("evidence/domain.run.json"), &options,
    )?;
    append_records(&root.join("gdd/records.json"), &fragment)
}
```

A completed checker records boolean `executed: true` and exit codes 0 (PASS)
or 1 (FAIL). A file binding uses the selected file's SHA-256 digest.
A directory binding hashes the canonical map of selected descendants, keeping
their paths relative to the snapshot root. The binding preserves the supplied
resource spelling, including a directory's trailing slash.

Use new IDs. The helper verifies current check/spec identity, the receipt's source
freshness, explicit test-resource hashes and required metadata. A PASS or FAIL is
preserved; UNKNOWN cannot become a completed verification record. `append_records`
uses an exclusive writer lock and atomic replacement, validates the document and
refuses replacement of any existing ID. A stale lock must be reconciled, not deleted
blindly. No helper decides that an assertion or a listed control was adequate.

The returned `fragment["host"]` contains only implementation/evidence trust fields;
it has no operational policy or authority. Merge fragments from actually reviewed
checks by combining their verified binding/evidence/method/control lists, matching
environment values, and explicit selections. Preserve the caller's independent
policy and current implementation/code revision. Do not simply overwrite one
check's trust with another. Evidence from a different code/spec revision cannot be
reused for the new one.

Evaluate implementation with ordinary `--profile records`. Evaluate authorization
separately with `--profile records --activity acceptance`. With all packages
integrated and actual current checks verified, supply the merged host context to
the run's `accept` event. Inspect `acceptance_current` with that same context.

This API reduces record-writing mistakes; it does not authenticate a receipt,
approve its own execution, choose a project policy, certify KISS/DRY, or bypass
the standard's separate readiness, authority and evidence assessments.

## Retained review

A check that requires `review_digest` binds the lowercase hexadecimal
SHA-256 of the exact review bytes. Provide the same digest in the host
environment and the absolute path of a retained regular file in the
trusted host field `verification_review`. The file must be at most 8 MiB.
Missing, unreadable, substituted or symlinked files leave the check
UNKNOWN. The host can relocate the file while preserving the original
bytes. Never resolve a review path from a model or evidence record.
A matching file does not establish who performed the review.

## Retained execution evidence

The architecture plans also require `chain_digest` and `receipt_digest`.
Each binds the lowercase hexadecimal SHA-256 of one retained file.
Use the absolute host fields `verification_chain` and `verification_receipt`
to select them. The same 8 MiB bound and regular file requirement apply to
all three inputs, including rejection of symlinks in path components.
Replaying a missing or changed chain or receipt leaves every dependent
plan UNKNOWN. These keys are reserved for this behavior in required
environments. Other checks need no extra files. Use the
[architecture procedure](verification/architecture/README.md) to trace
GDD's own test cases. Retain the trusted host record separately.

## Verification inventory

A plan with `"required_environment":["gdd_inventory"]` requires a fresh
snapshot on every assessment. Merge the key into any existing requirements.
Approve the selection outside worker control. For example, save this as
`inventory.json` in the trusted host configuration.

```json
{"format":"gdd-inventory/0.1","files":["Cargo.toml","Cargo.lock"],"trees":["src","tests"]}
```

Use relative POSIX paths, distinct non-overlapping selections, existing
directories and regular files. Every file below a tree counts, including
hidden and newly added files. Keep build outputs and mutable evidence outside.
Use a frozen, isolated checkout. The host checks membership twice during
capture. A filesystem scan cannot freeze concurrent writers.

1. Parse the reviewed object as `gdd::host::VerificationInventory`. Capture
   `inventory.snapshot(root)?` before and after the checks. Use its full file
   set and revision for the journal, execution receipt and evidence. A narrow
   packet defines worker access only.
2. Pass `inventory.identity()` as the `gdd_inventory` environment value to
   `host::verification_records`. It binds the policy independently of the files.
   Preserve the same value in the trusted context. Set the top-level
   `verification_inventory` in that context to
   `{"root":"/absolute/integrated/copy","policy":INVENTORY_OBJECT}` with the
   actual object substituted. Never take that path or policy from the ledger.
3. At acceptance or reuse, select the candidate under review. An explicit
   `--code-root` with repeated `--file` arguments also relocates the tree check.
   Changed bytes, Unix execute bits, membership or a missing selection keep inventory
   evidence UNKNOWN. Supplying the old digest alone cannot restore PASS.

The inventory identity now hashes the canonical object
`{"policy":INVENTORY_OBJECT,"snapshot":"gdd-code-snapshot/0.2","unix_execute_bits":true}`
on Unix. Other platforms use `false`. Reissue inventory evidence created
with the old policy-only digest, even for selections without scripts.
Historical content-only receipts cannot establish earlier permissions.
For explicit lists without a required inventory, recapture executable
inputs before relying on old evidence.

The host still owns selection completeness and the trustworthiness of tests.
A dependency outside every selected path is outside this guarantee. Plans
without the key keep their existing host behavior.
