# Track work on the graph

Use the model and an explicit run directory to see which packages can start
together, which must wait, and what the integrated code revision has passed.
A draft can contain unplanned areas. Plan the slice you are ready to build.

## Follow a run

Open the native viewer directly on the model and run directory while the
lead works. The terminal can follow the same run in parallel.

```sh
gdd-viewer MODEL --run RUN
gdd work MODEL --run RUN --watch --format text
```

Both readers check again after two seconds. They read local files without
starting agents, spending model tokens or writing events. Supply
`--host-context FILE` to reassess verification on each refresh. An unreadable
input stops the terminal command. The viewer clears the previous status and
retries. Reopen the model if its revision changes.

The viewer opens on **Implementation progress**. Choose a package state to
filter the list. Select a node link to inspect its contracts, blockers and
checks in the graph. **Open graph** shows the map with status stripes on
individual targets. Hover over a target to read its state. **Progress**
returns to the dashboard. The selected node and camera survive refreshes.

**Verify** derives the selected action's strict PDD gate and individual
method results. A live run uses the captured ledger and the host bound
to the integrated revision. A method can pass while missing mappings
keep the action UNKNOWN. **Coordinate** shows package assessments.
With `--work` these are historical, even when the graph revision still
matches. A check revision can change independently of the graph. A saved
report supplies no trust for a new check. Open the source model with
`--run` and current `--host-context` to reassess it.

Use `--watch` with the default JSON format to stream one compact JSON
object per change. Stop with Ctrl+C. Watching excludes `--output` and
`--refresh-issues`. Capture a one-time report for a colleague instead.

## Send progress to a log collector

For a collector that accepts newline-delimited JSON, pipe the watched stream
through this optional `jq` projection. It retains the project, revision, ID
of each attempt and observed state. It leaves out briefs, issue titles, paths,
diagnostics and free text. Inspect the remaining identifiers before forwarding
anything outside the project.

```sh
gdd work examples/agent-native/model.gdd.json --run examples/agent-native/native-run --watch |
  jq --unbuffered -c '{project_id, run_revision, plan_current, acceptance_current,
    packages: [.packages[] | {id, attempt, phase, verification}]}'
```

Treat each line as a snapshot. Replace the previous state for this project
and run, keeping the latest attempt ID even after a retry. The watcher can
skip intermediate events between polls. Reconnect with the same run directory
and compare `run_revision` to the journal head. Read the journal for a full
event history. Logging grants no authority to accept a result. In this example
the recorded work is integrated and the observer has no current acceptance.
The [restart test](../tests/rust_workflow_block.rs) reconnects at a block,
after a new attempt and after integration.

## What the counts mean

The graph totals cover **one run against the whole current model**. They
measure targets, with equal weight regardless of effort. They do not predict
time remaining or infer work performed outside this journal.

| Counter | What qualifies |
| --- | --- |
| Planned | An explicit implementation target of a package. A read dependency alone does not count. |
| Unplanned | A graph target outside this run, even if another project or run has implemented it. |
| Integrated | Every package implementing this target has a reviewed integration in the journal. Submission alone is insufficient. |
| Verified | Integrated, with all contributing package checks assessed PASS at the current, bound code revision. Final run acceptance is separate. |

Count distinct implementation nodes, including actions, entities, machines,
screens and extension kinds. Exclude rules, scenarios, communities and
components that own implementation nodes. A standalone component remains
a target. A narrow plan can finish one out of one package while only one of
three graph targets is integrated. Stale plans retain history without a
current graph percentage.

**Assigned** means the journal records a dispatch. It does not establish
process liveness. **Waiting** means a pending package cannot start yet.
**Blocked** denotes a recorded stop on an actual attempt. The activity list
shows up to six recent events in reverse journal order. Scoped reports
filter package rows and package counts. The graph, activity and budget
remain run-wide.

For [Focus](focus.md) runs the meter shows assigned worker names, settled
tokens, outstanding reservations, the shared limit and attempts. A hold
can represent an active or interrupted attempt. Unknown usage stays held.
The meter is advisory. If the private ledger cannot be matched to the
journal, the report withholds it and explains why. Saved reports include
the captured information, so review them before sharing.

CLI and viewer also show a local Focus startup result when it applies to the
captured journal head. If the run is active and all packages have integrated,
both show **Awaiting acceptance**. The status survives package filtering.
When usage is known and the deadline is open, the Focus meter shows settled
accounting even if the run has used its last allowed attempt.

## Replay the example

The included journal is complete. Open a live reader on it to inspect
the final state, or use these commands to capture the same head for later.

```sh
gdd-viewer examples/agent-native/model.gdd.json --run examples/agent-native/native-run \
  --host-context examples/agent-native/host.acceptance.json
gdd work examples/agent-native/model.gdd.json --run examples/agent-native/native-run \
  --scope component.quote --format text
gdd work examples/agent-native/model.gdd.json --run examples/agent-native/native-run \
  --host-context examples/agent-native/host.acceptance.json --output work.json
gdd-viewer examples/agent-native/model.gdd.json --work work.json
```

The saved example is the original integer quote run. At its initial journal
head discount and tax are independently available. Quote waits for both to
be integrated. At the saved final head all three packages are integrated. The
acceptance host file supplies the original checked revision and evidence for
that execution. The [Rust demo](../examples/agent-native/README.md) creates a
new run with its own receipts and files.

Use repeated `--scope` options to select any of several nodes. A package
matches its declared scope, its implementation targets and their owning
components. A known node can have no work assigned. The workplan declares
ordering explicitly. A call between components describes architecture and
creates no scheduling dependency on its own.

`available` means the workflow's readiness and ordering checks currently allow
the package to be considered. Actual dispatch also requires the host's
implementation authorization and code binding. A submitted package awaits
integration review. Integration updates the recorded code revision.
`acceptance_current` evaluates the complete run against the supplied inputs.

With [verification profiles](verification-profiles.md), `verification_levels`
holds the level pinned for each target action. A package in phase `blocked`
retains its attempt token and a reason under `blockers`. Its verification
stays UNKNOWN unless a known failure dominates. Independent packages can
remain available. A pending package waiting for a predecessor has no stopped
attempt of its own.

Per-package verification shows checks for global rules and rules that directly
constrain the package's implementation targets or owning components. Each
result names the applicable rule. Run acceptance also covers obligations from
the broader read context. Both use the check plans frozen in the journal. Without a host context the
report leaves verification unassessed except for stopped attempts. A mismatched model, implementation, code
revision or conflicting check selection leaves verification unknown. Admitted
evidence names the original record and code revision. A saved report captures
the stated journal head. Rerun the command to see later activity.

An evidence item can suggest a next action. **Evidence missing** means no
matching observation was found for the plan. **Evidence is out of date** means
the evidence or host context points at a different revision. **Host attestation
needed** means a trusted context must assess the package or confirm the
required provenance, environment, controls or implementation binding.

Rust callers use `gdd::work_overview::work_report` for the CLI capture.
Its `WorkReport` adds an optional `progress` member to
`gdd-work-overview/0.1`. The original `work_overview` Rust API and reports
remain usable. Use `WorkReport::retain_scope` to update package counts
when filtering the extended report. For the original API, use
`WorkOverview::retain_scope` to validate a graph-node selection and filter
packages, or `packages_for` to look up packages for a known viewer selection.
