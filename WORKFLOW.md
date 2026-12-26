# GDD agent workflow 0.1

The workflow uses GDD 0.2 or 0.3 to prepare code work and track its
integration. Existing agents from any vendor can use it. The CLI
and Rust API produce plans and journal records. The host chooses and executes commands.

For an optional controller, [focused execution](docs/focus.md) reads this
same journal. Preview the next package briefs locally. With explicit approval,
`gdd focus run` starts Docker Agent or Codex CLI workers through an approved
local or custom host. The local host checks startup inputs and can apply a
reviewed scheduling repair. Focus is included in GDD 2.1. The journal and
standard workflow commands work with any host.

A lead agent chooses a bounded objective, implementation, code base, packages, and
file areas. The tool derives context, contracts, pseudocode, rules,
scenarios, source lineage, design references, extension semantics, and required
check plans. It checks each package's readiness and parallelism separately.
A community is grouping; it is not proof of independence.

If the project has selected a [requirement profile](docs/coverage.md),
look for unassessed duties and changed decisions before defining packages.
Revisit affected links and evidence after integration.

Before assigning work, use the [PDD plan](docs/pdd.md) to identify the
promises, assumptions, required methods and controls for each package.
Include their IDs in the deliverables and integration checks. Reconcile
them after integration using the combined code revision and trusted host
context. A worker cannot satisfy a claim by changing the expected outcome.

## Getting started

First work through the [graph-to-code tutorial](docs/tutorial.md): it builds and
checks one bounded scope before introducing orchestration. Use this page when
you need work packages, parallel execution or a persistent integration journal.
The [host guide](HOST.md) covers actual code snapshots and check receipts; the
[validation standard](standard/VALIDATION.md) defines the separate assessment gates.

For a read-only entry without a run, use `gdd status MODEL --scope ID`; supply
`--run DIR` explicitly to include existing package/attempt state and current
acceptance from the same `workflow status` assessor. Before changing a contract,
`gdd impact MODEL --scope ID` explains declared potential consequences without
dispatching work or assigning write ownership. Both support `--format text`.
See [inspection and coverage](docs/inspection.md).

```sh
gdd workflow plan model.gdd.yaml --request request.json --output plan.json
gdd workflow verify model.gdd.yaml --plan plan.json
gdd workflow create model.gdd.yaml --plan plan.json --run run
gdd workflow status model.gdd.yaml --run run
gdd workflow event model.gdd.yaml --run run --event dispatch.json \
  --host-context host.json --output dispatch-result.json
```

`plan --output` saves the plan itself and displays the report/plan on stdout. The
other commands save their complete JSON result. Existing destinations
are never overwritten. `create` atomically creates a new run directory; it accepts an
unready draft but rejects a modified or historical package. `status` is read-only.

For `create`, `event` and `block`, choose a new output file outside the
journal in an existing directory. The CLI reserves it before publication.
If reservation fails, the journal remains unchanged. If a pipe or file
write fails after publication, the diagnostic identifies the committed
revision. Inspect `gdd workflow status MODEL --run RUN` with the same host
context. Replaying the same event and idempotency key returns its receipt
without another worker packet. Check whether a worker started before
recording a block or approving a retry.

A request follows [workflow.schema.json](schemas/workflow.schema.json):

```json
{
  "format": "gdd-work-request/0.1",
  "id": "work.feature",
  "objective": "Implement the selected feature and its tests",
  "implementation": "implementation.app",
  "base_code_revision": "host-verified-code-revision",
  "packages": [{
    "id": "package.feature",
    "scope": ["action.feature"],
    "write_resources": ["src/feature.py", "tests/test_feature.py"],
    "read_resources": ["src/contracts.py"],
    "workspace": "../workspaces/feature",
    "deliverables": ["Implemented feature and regressions"],
    "integration_plan": "Review the patch and run shared checks"
  }],
  "serialized": [],
  "integration": {"owner": "actor.lead", "checks": ["check.feature"]}
}
```

The agent chooses filenames and runtime to match the repository. They are not derived from a
language-neutral action ID. `scope` is the implementation mandate;
`implementation_targets` includes its refinement. `context.nodes` is the
larger read context and must not become additional write ownership. The package contains
complete records and locators, as well as the original model snapshot. Local normative
assets are read from the model and checked against the snapshot; they are never executed.

Use literal project-relative POSIX paths for reads and writes. Patterns
such as `*.md`, an empty integration plan or a whitespace-only owner leave
readiness unresolved. A direct parallel plan and a workflow request apply
the same ownership rules. A known write conflict still fails the plan.

If one package reads a path another writes, choose which version the reader
needs. Order the writer first for the integrated version or the reader first
for its base. Indirect ordering counts. Unordered overlap, including a file
under a declared directory, leaves readiness UNKNOWN. Two readers can share
a file.

For an independent reader that accepts the isolated copy at dispatch, list
the exact file in both `read_resources` and `snapshot_reads` on that package.
For example, use `"snapshot_reads": ["src/contracts.py"]` with the read
declaration above. The host must provide that snapshot. This choice grants
no access to other files or directories and never relaxes write conflicts.

`serialized: [["package.a", "package.b"]]` means A must be integrated
before B is dispatched. `calls` and `depends_on` describe product contracts; they do not
automatically invent this work order. Independent packages can be dispatched from the same
code base. The host establishes actual isolation, permissions, and appropriate read-only
access. Shared-checkout subagents should remain read-only; concurrent code writers
must have isolated worktrees. Logical workspace paths prove no isolation.

[GDD Guard and Worktrunk](docs/guard.md) can provide per-branch context and
check the candidate after rebase. To require a fresh Guard check during
acceptance, the trusted host adds `--require-guard` to the `workflow event`
command for the `accept` event. This runs the approved tests again on HEAD.
The host code revision must match the policy's selected files. The ordinary
journal, authorization and evidence gates still apply.

## Shared project knowledge

When a project declares a supported wiki page, new plans use `gdd-workplan/0.2`. Requests, events and journal formats retain their existing versions. Each package with related wiki links contains `knowledge`, with its relevant pages, graph links, questions and deduplicated section excerpts. Read the preview at `knowledge.excerpts[link.excerpt_ref]` and use the source URI, selector and page digest to inspect a longer section. Reverification checks the frozen package against current inputs before dispatch. Existing 0.1 plans continue to use their original packet format. [Shared project wiki](docs/knowledge.md)

## Events and progress

For a [profiled project](docs/verification-profiles.md), each package carries
the effective `verification_levels` of its target actions. They are part of
the verified packet. Profile gaps block acceptance while independent
implementation work can proceed.

On an active run, inspect `available_packages` even when the aggregate
readiness result is FAIL or UNKNOWN. A local readiness issue holds that
package and its ordered successors, including when a prerequisite loses
its approval after integration. Shared plan errors and packet drift still
stop dispatch across the run. Dispatch and integration recheck authority
for the selected package. Resume requires the plan mandate. Acceptance
requires the whole plan and all applicable [host approvals](HOST.md).

All events require `expected_revision` from the latest status and a unique
`idempotency_key`. Dispatch example:

```json
{
  "type": "dispatch",
  "expected_revision": "sha256:...",
  "idempotency_key": "dispatch.feature.1",
  "package": "package.feature",
  "attempt": "attempt.feature.1"
}
```

| Event | Precondition and effect |
| --- | --- |
| `dispatch` | Current package/readiness, implementation authorization, and host-confirmed implementation/code base. Returns the package; the host transports it to the agent. |
| `block` | The host reports that the exact dispatched attempt stopped. Retains the attempt and reason, closes it to submissions and leaves the run active. |
| `submit` | The same dispatched attempt. Stores `summary`, `artifact_uri`, and `changed_resources` as worker claims. |
| `integrate` | Current submission, current authorization, review, and host-confirmed code/file result. Releases successors. |
| `retry` | Only unfinished attempts. The next dispatch requires an attempt token never used before. |
| `cancel` | Stops new development actions. Preserves code, artifacts, and late submissions. |
| `resume` | Explicit resumption with current gates and a host-confirmed code base. Restarts no agent. |
| `accept` | All packages integrated, current implementation evidence PASS, resolved acceptance questions, and acceptance authorization GRANTED. Terminal. |

The host can [record an interruption](docs/verification-profiles.md#continue-when-a-worker-stops)
with `gdd workflow block`, or send the equivalent JSON through `workflow event`.

```json
{
  "type": "block",
  "expected_revision": "sha256:...",
  "idempotency_key": "stop.feature.1",
  "package": "package.feature",
  "attempt": "attempt.feature.1",
  "reason": "interrupted",
  "check": "check.feature"
}
```

Use one of `policy`, `interrupted`, `unavailable` or `needs-review`. The optional
`check` must belong to this package's required plans. Review partial work and
observe the current mandate before a `retry` returns the package to pending.
Use a new attempt on dispatch. The host must prevent concurrent writes by
an old worker. Blocking preserves the journal and cannot stop a process.

Submit contains an artifact URI and actual changed filenames. It can neither
contain host-trust fields nor grant implementation-PASS. Integrate must contain
`package`, `attempt`, `base_code_revision`, `code_revision`, `verified_resources`,
and `review: {reviewer, verdict: "PASS", evidence_uri}`. The host independently confirms
the patch, changed files, and review. The file list must match the submission and be
within the write area. The host supplies the resulting `code_revision` in its
separate host context. A worker's own hash claim cannot prove it.

For a supervised dispatch, wait for the worker to stop writing. Freeze
the submission into a separate candidate tree and record its file hashes.
Run the controls there with a dedicated build directory. Compare every
approved byte with the proposed integration before publishing it. A late
edit needs a new review. Preserve the previous run if integration has
already been recorded. Revalidate the actual base and every affected
assignment before continuing. A list of owned filenames alone cannot
detect a late change to their contents.

Two workers can start at C0. After the first integration from C0→C1, the second
integration must use C1→C2, even when the worker's original base was C0.

The run directory contains `run.json` and a hash chain of exclusively published
`events/000001.json`, etc. A concurrent head conflict can publish only one event.
The same key and an identical request recover the original receipt before the head check;
this returns current gates and **no new dispatch package**. A key with a changed
request is rejected. `status` shows dispatched attempts, so the lead can reconcile actual
agent delivery after an interruption. It never starts a replacement automatically.

Logs are local audit claims with tamper detection, not cryptographically authenticated
history. The host protects the filesystem and event calls. Even a historical
`accepted` status is reassessed: `acceptance_current` requires current gates and
explicit host context. The model, record files, and worker results are not sources
of host authority.

## Checks and changes

Check plans must cover each blocking rule × verification method exactly
once. V1 supports this GDD semantics: extra checks without required-pair coverage
or multiple selections for the same pair make the plan UNKNOWN. Accept pins the evaluator's
selections to the plan's check IDs; other host selections are rejected. The host performs the actual
checks and records existing GDD bindings/evidence with exact
check, model, implementation, and code revisions. Worker tests from C0 do not provide
integration proof for C2. See [the validator's host contract](VALIDATOR.md).

Model/asset changes or modified selected check plans require a new plan and a
new run. History is preserved. V1 has no automatic rebasing, merging, model editing,
or invalidation of already integrated jobs. Record-only history diagnostics
are still displayed; current scoped gates are assessed separately and use no historical
approval/evidence as current. Missing actual evidence yields UNKNOWN.

Rust callers use `gdd::workflow::{prepare_workflow, verify_workflow}` for
plans and `gdd::workflow_run::{create_run, run_status, advance_run}` for
journals. Plan preparation returns a report and optional artifact. For an
event, inspect `applied`, `replayed`, the report and the committed receipt.
A rejected gate publishes no event. Report exit codes are 0 for PASS/GRANTED,
1 for FAIL/DENIED and 2 for UNKNOWN/UNRESOLVED. The CLI returns 0 for a
committed or idempotently recovered event. Other diagnostics remain in its report.

## Agent instructions and actual example

Use [the lead guide](agents/gdd-lead.md) and [the worker guide](agents/gdd-worker.md)
directly in an existing agent runtime. They contain no vendor-specific
API. In the [quote example](examples/agent-native/README.md), the Rust
workflow executes the half-up baseline, integrates three bundled changes and
accepts the repaired implementation after 19 passing tests. The ten events
and their Cargo receipts are generated on each run. The example also links
the original agents’ Python delivery and its historical evidence.

Run the 20 named conformance cases with `cargo run --locked -p gdd-conformance -- workflow --output workflow-conformance.json`. The last case executes the Rust quote repair and checks its accepted journal.


## GDD 0.3 boundary context

Packets for 0.3 include relevant component responsibility/rationale/exclusions,
authoritative action postconditions, `boundaries` (the scoped derived public view),
and `design_review` (four advisory questions with applicable principle rules).
Components join actions/screens in locked_contracts. Member_of adds community context
without importing every member's internals. Omitted incoming calls remain visible.
Workflow verification rejects missing or changed derived fields and stale revisions.
Review execution and quality remain the host/agent's responsibility; existing
integration review.evidence_uri can refer to the revision-bound advisory artifact.
Precise blocking checks remain independent. Request/plan/event format remains 0.1,
and preserved 0.2 plans/runs keep their original semantics.

## Keep the worker packet separate from acceptance

Pin the reviewed [verification inventory](HOST.md#verification-inventory)
before planning. Use its complete revision for every integration. Workers
receive only their read and write resources. If a new input is needed,
review the selection and prepare a fresh base and plan. Reconcile the old
journal before dispatching more work. For checks requiring `gdd_inventory`,
supply the current integrated root and reviewed policy in the trusted host
context. A replay can return the original receipt after drift. Read
`status.acceptance_current` on replay or `acceptance_current` on workflow
status to determine whether that decision still holds.
