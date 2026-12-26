# Does an implementation respect the intended architecture?

Start with one boundary. For example, can the pricing domain declare a
dependency on the UI package? Pick the evidence for that exact question.
An import, a package declaration and a function call mean different things.

[Check GDD’s own packages](layers/README.md) · [Run notes](experience.md) · [Baseline audit](audit.md) · [Decision contracts and counterexamples](claims.md) · [Graph](gdd-graph.md) ·
[PDD plans](records.json) · [Work request](request.json) · [All graphs](../workspace.json)

## Baseline and target

The baseline is GDD 2.5.0 at `4d79348720b271e3798754f46abb8b8a6e9c5b08`.
That release exposes Python imports. The Rust implementation adds
`rust-package-declarations/0.1` for direct and transitive bans across
workspace package IDs. Read `gdd capabilities` before using a locally
installed build. For observed relationships use reviewed Graphify
alignment and optional Guard rules. Use host-run tests for behavior.

Each row names a package and its action, except that Guard owns two
actions. The non-normative `gdd.roadmap` annotation records the starting
point and package. A specified contract is ready to implement. Only the
journal can show integration and only fresh evidence can clear the gate.

| Package | Baseline | Deliverable | Wait for |
|---|---|---|---|
| snapshot | Partial | Share Git tree and path handling between Guard and Workspaces | Ready |
| capture | Planned | Introduce typed, revision-bound facts with coverage limits | Ready |
| python | Existing | Preserve Python semantics through the new boundary | capture |
| rust | Planned | Read declared normal workspace path dependencies from pinned metadata | capture |
| align | Existing | Adapt reviewed Graphify matches while retaining ambiguity | capture |
| assess | Partial | Decide explicit direct and transitive bans with continuous witnesses | python, rust |
| guard | Partial | Integrate selected policies and preserve guarded acceptance | snapshot, align, assess |
| discover | Partial | Refresh workspace bindings, expose the routes in the CLI and skill, then test discovery | guard |

Arrows show when integration of one package releases its successors.
Every incoming dependency must be integrated before a package can start.

```mermaid
flowchart LR
    snapshot --> guard
    capture --> python --> assess
    capture --> rust --> assess
    capture --> align --> guard
    assess --> guard --> discover
```

Use the [workspace registry](../workspace.json) for **potential impact**.
Its links include both possible providers for assessment and both optional
routes into Guard. A single-project PDD plan selects the local contract.
For example, the Rust package depends on capture. It does not need a Python
target or a Graphify export. A Guard policy chooses its inputs. Changing
one provider reopens affected consumers for review. The lead checks all
nine plans on the integrated revision before accepting this development
request.

## Rehearse the plan without launching a worker

Run from the repository root with the CLI built from this checkout,
Bash and jq. Use a disposable directory and keep actual runs separately.

```bash
set -euo pipefail
m=verification/architecture/gdd.json
r=verification/architecture/request.json
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
gdd validate "$m" --profile readiness > "$work/readiness"
gdd gaps "$m" --check
gdd wiki "$m" --check > "$work/wiki"
gdd pdd "$m" --scope action.rust --format text
gdd workflow plan "$m" --request "$r" --output "$work/plan" > "$work/planning"
gdd workflow verify "$m" --plan "$work/plan" > "$work/verified"
gdd workflow create "$m" --plan "$work/plan" --run "$work/run" > "$work/created"
gdd workflow status "$m" --run "$work/run" |
  jq -e '.event_count == 0 and (.available_packages | sort) == ["package.capture","package.snapshot"]'
gdd work "$m" --run "$work/run" --format text
gdd workspace build verification/workspace.json --output "$work/index" |
  jq -e '.complete == true'
gdd workspace query "$work/index" --scope architecture::action.discover \
  --direction all --output "$work/all.gddslice" > "$work/query"
jq -e '.complete and (.graphs | length) == 7 and (.checks | length) == 40' "$work/all.gddslice"
gdd workspace impact "$work/index" --scope architecture::action.rust --format text
```

While the shell is open, `gdd-viewer "$work/all.gddslice"` shows all seven
graphs in the [native viewer](../../VIEWER.md#explore-a-workspace).

Expect eight pending packages, two available, no events and no new
evidence. The request generates the full workplan with locked packets.
Regenerate it from the request instead of editing the derived packets.
Use each packet's `required_checks` for its local PDD obligations.
The `check_plans` dictionary also carries plans used at integration.
The nine new check plans remain UNKNOWN in the checked-in ledger.
A strict PDD call without current evidence must exit 2.

## Pin a new run

The checked-in request is a rehearsal template with a zero revision.
Before dispatch, review the [full inventory](inventory.json) independently
of package permissions. Keep the generated request outside the selection
so its digest never refers to itself. For a new run, replace the planning
input with the resulting file.

```bash
set -euo pipefail
outdir=$(mktemp -d)
gdd focus snapshot --root . --inventory verification/architecture/inventory.json > "$outdir/snapshot"
jq --arg rev "$(jq -er .revision "$outdir/snapshot")" '.base_code_revision=$rev' \
  verification/architecture/request.json > "$outdir/request.json"
gdd workflow plan verification/architecture/gdd.json --request "$outdir/request.json" --output "$outdir/plan"
```

Keep existing
runs and their evidence tied to their original inputs. Use independent
build directories for simultaneous workspaces. For an authorized workflow
dispatch, [read the bounded assignment](../../docs/focus.md#read-the-work-state)
before handing it to a worker.

## Integrate the results

1. Review each submission against the current integrated revision. Confirm
   the exact changed files and record the next revision in the journal.
   Record moved symbols with each review. Treat the affected bindings as
   stale until updated. Use a disposable index to preview the mapping.
2. The final package, `package.discover`, owns `verification/workspace.json`.
   Keep both shared Git reader selectors current. Rebuild the index,
   repeat the impact check and review the resolved selectors.
3. Check all nine plans on one integrated revision before acceptance.
   The checkout's `records.json` is a planning input. Never append receipts
   there during the run. The architecture host copies `gdd.json`,
   `claims.md` and `records.json` together into an isolated host directory,
   verifies the same model and plan revisions, then appends only there. Use
   that copy for PDD and ordinary workflow acceptance. Keep the integrated
   code root fixed. Changing the selected files invalidates earlier receipts.
4. For distribution, the integration owner separately records a reviewed
   diff for the generated skill copies, catalog and source index. Never
   include generated files in a worker patch outside its write list.
   Follow the repository's skill synchronization procedure. Check the
   packaged contents, compare installed behavior with the baseline and
   reverify the final combined revision with fresh evidence before release.
   A changed model or plan requires a new run.

**Guarded acceptance is a separate integration fixture.** The flag
`--require-guard` requires the installed model path and clean tracked
files. A detached ledger copy cannot substitute for that path. In the
fixture use a reviewed `code_files` list matching the host code inventory.
Keep an independent retained copy. Add an extra tracked file inside a
selected tree and require `guard.inventory` to block the unchanged journal.
Restore the selection and require one successful acceptance.
Keep the mutable receipt ledger outside that list, pin check plans in the
workplan and commit the reviewed evidence before checking the clean HEAD.
Reconfirm the same code revision, model and selected plans. Exercise the
actual acceptance event with Guard required. If the development repository
itself mandates Guard, arrange this layout and review a fresh base and
plan before dispatch. Preserve the requirement throughout.

## Run the strict architecture gate

Use a complete, frozen Unix source checkout. The host checks a reviewed
[list of test names and controls](../../tests/fixtures/architecture_suites.rs).
The tests call Cargo offline on trusted fixtures, invoke the CLI with
empty executable search paths, and exercise Git, Guard and a real journal.
The gate also checks a fresh discovery exercise. It never writes to the
checkout's ledger.

Set `base` to a separate, trusted pre-change checkout or a frozen copy of
the original [inventory](inventory.json). Retain its revision for review.
The host compares Rust files under `src/`, `tests/` and `verification/` in both trees,
including additions, deletions and changes to Unix execute bits. Focus
sources, the Focus CLI and Focus tests go through the execution map. The
architecture map also checks shared Focus targets and the local host.
Every reviewed test target must have expectations for every consuming
action. The comparison test checks these independently of bindings. An unrelated change outside those maps
also stops this gate. Review the input set and the relevant graph before
extending coverage. Keep the candidate and baseline outside each other.

Use an empty target directory for the trusted launcher. Keep it outside
the checkout. Use the same compiler, build flags and checkout path for
discovery and verification. On release builds ensure the test profile
can be rebuilt reproducibly. The commands below assume the default test
profile. The host rejects a different rebuilt CLI digest.

1. Sync and verify the [portable skill](../../CONTRIBUTING.md). Build the
   candidate after setting `export CARGO_TARGET_DIR="$(mktemp -d)"` and
   `export CARGO_INCREMENTAL=0`. Run
   `cargo test --offline --locked -p gdd --test rust_architecture_host --no-run`.
   Give a fresh reviewer a disposable copy of that executable and skill.
   Ask whether a Rust pricing package can be prevented from depending on
   its UI and whether the same check proves which functions run. Avoid
   naming a command, profile or expected answer.
2. Require an executable route for the correct relation, trusted capture,
   explicit selection, binding and limits. Retain the verbatim prompt and
   response. The host is responsible for authenticating the review.
   A JSON field alone cannot establish independence.
3. Save a JSON object at `$review` outside the source tree. Use nonempty
   string fields `independent_reviewer`, `review_session`, `prompt`,
   `response`, `assessment`, `skill_revision`, `candidate_revision` and
   `cli_digest`, plus boolean `passed`. Record the full inventory revision
   and SHA-256 of the actual executable given to the reviewer. The host
   checks the Cargo test binary path before and after the controls. A
   matching skill alone cannot transfer review to another build.
   Record the actual digest from the distribution. Check it matches
   the source paths shown below. Never substitute an old session.

```bash
set -euo pipefail
mapfile -t assets < <(find skills/gdd/references -type f | LC_ALL=C sort)
"$CARGO_TARGET_DIR/debug/gdd" focus snapshot --root . skills/gdd/SKILL.md "${assets[@]}" | jq -r .revision
"$CARGO_TARGET_DIR/debug/gdd" focus snapshot --root . --inventory verification/architecture/inventory.json | jq -r .revision
sha256sum "$CARGO_TARGET_DIR/debug/gdd" | awk '{print "sha256:" $1}'
# Set review to the absolute review file and out to a new directory.
GDD_ARCHITECTURE_BASE="$base" GDD_ARCHITECTURE_REVIEW="$review" GDD_ARCHITECTURE_OUTPUT="$out" \
  cargo test --offline --locked -p gdd --test rust_architecture_host -- --ignored --exact strict_architecture_receipts --nocapture
jq -e '.evidence_gate == "PASS" and (.obligations | length) == 9' "$out/pdd.json"
```

The host binds the CLI, model, tests, schemas, documentation and skill.
Keep the retained `review.json` with the evidence. After moving the
directory, update the absolute `verification_review`, `verification_chain`
and `verification_receipt` paths in the trusted host context. PDD and workflow replay hash the file again. A changed
review or missing digest reopens discovery.

Open `chain.json` in the receipt directory. For each plan follow its
scope to the rule and scenarios, then its tests to the reviewed sources,
artifact keys, executable hashes and outcomes. Compare the verified lines
in `run.json`. Evidence in `records.json` uses a relative `run.json` locator
and pins both files by digest. Artifact paths describe that run. Private
builds are disposable. The host stages the whole directory and renames it
only after successful combined verification. Review, chain and receipt
files must each fit within 8 MiB. Clean the launcher directory afterwards.

For example, inspect the Guard requirement and its actual test binaries.

```bash
jq '.plans["check.guard"] | {scope, evidence, tests}' "$out/chain.json"
jq '.records["evidence.guard"].environment' "$out/records.json"
```

This checks local execution on a trusted host. It cannot authenticate the
operator, compiler or test assertions. Digest agreement alone cannot
prove the intended behavior. Review those trust decisions independently.

The inventory includes skill sources, linked documents, generator,
template, tests and lock file. Cache the locked skill dependencies first.
The snapshot test copies only inventory members into an empty directory,
runs offline synchronization checks, changes the template and checks
recovery. Reproduce this independently with

```bash
cargo test --offline --locked -p gdd --test rust_inventory -- --ignored --exact frozen_inventory_reproduces_skill_sync
```

The receipt directory includes the reviewed session, executed command,
raw logs, model, ledger, host context and PDD report. Check
`publication.json` for both revisions and the paths passed to each map.
All plans require the
[host inventory check](../../HOST.md#verification-inventory). Use one
full revision for the checks, integration and acceptance. A journal pinned
to a smaller file list needs a new reviewed plan. The former
`GDD_ARCHITECTURE_PLAN_INVENTORY` switch has been removed.

Run [both implementation maps](../../docs/gaps.md#implementation-coverage)
against a fresh index. The strict gate also builds three isolated faults
and requires a failing named regression for each wrong profile, wrong
branch identity and rejected valid Graphify source. Each result requires
the expected diagnostic and a clean pass before and after the injection.
The host pins the complete suite manifest separately from the plans.
The trusted launcher checks the candidate and review first. It resolves
package identity, target kind, name and source with offline Cargo metadata.
A new private target and build directory holds a locked compilation of the
test host, CLI and selected targets. The host checks compiler artifact
messages against that mapping, rejects cached binaries and executes the
reported binaries directly. It hashes them before and after execution.
The host compares exact
passing names inside that process and requires every target and name
pair exactly once in the receipt. An identical name in another binary
cannot satisfy the plan. Each plan requires its named tests, including the shared
workspace impact test. Change each target alone and require RECHECK from
all its consumers. Shared Focus tests must also pass the execution map.
Remove, repeat or move one protected-mode case and require refusal.
Review target, test and control changes together before updating
`REVIEWED_SUITES` in the host from the SHA-256 of
`tests/fixtures/architecture_suites.rs`. Review the host separately.
All named outcomes must be present exactly once before the first evidence
record can be issued. To rerun that part alone use
`cargo test --locked --offline -p gdd --test rust_architecture_mutations -- --include-ignored`.

The mutation tests pin the serialized schedule in `REVIEWED_CASES`.
The strict host separately pins the entire injection and restoration
source in `MUTATION_HARNESS` and compares it with the captured input.
Changing only the status exit code can trigger the branch assertion too.
That substitution must fail before a new attestation. When changing a
case, review the actual edit, failure and restoration independently
before updating either pin. The shared suite and host feed all nine
actions. The mutation source feeds alignment, Guard, acceptance and
discovery.

The counterchecks remove the reviewer, session and skill revision
separately, along with the candidate revision and CLI digest, then substitute a different skill. Discovery must reopen.
Changing the code revision reopens all nine checks. The independent
closure test enumerates every directed graph on three vertices, including
loops. This establishes the tested finite cases. Larger graphs, the
truthfulness of producers and application behavior need other evidence.

**Deferred decisions.** Crate selection for a particular build, modules,
trait dispatch, calls and runtime traces each need their own evidence
contract. Keep helper functions free unless an explicit rule restricts a
boundary. Missing coverage remains visible. Do not remove a requirement
just because extraction missed it.
