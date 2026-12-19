# Focused execution with Docker Agent

Use this optional controller when you have agreed on a finite change and
want a lead to keep work moving without another prompt between packages.
For a single edit you can keep using ordinary [GDD workflows](../WORKFLOW.md).

**The owner and lead** choose the objective, workplan, order and limits.
**GDD** selects ready packages, reserves capacity, records each attempt and
checks the next transition. **Docker Agent** works on one brief at a time
in a dedicated workspace. **The trusted host** observes the patch, runs the
checks, reviews integration and supplies current evidence.

A node in the ideal graph can be a rule, a screen or a scenario. It does
not automatically need a worker. Make one package for a reviewable change.
Use `serialized` in the workflow request to declare required ordering. Read
the [ideal graph and independent checks](../verification/execution/README.md)
for the reasoning behind these choices.

## Preview without Docker

Use a build whose `gdd capabilities` contains `focus`. From the repository
root, create a disposable journal for the recorded quote example.

```sh
cd examples/agent-native
scratch=$(mktemp -d)
gdd workflow create model.gdd.json --plan workflow.plan.json --run "$scratch/run"
gdd focus preview model.gdd.json --run "$scratch/run" --contract ../focus/quote.json
```

Creating the journal writes to the fresh directory. Preview reads the frozen
plan, current inputs and journal, without invoking the host, a worker or a
provider. The first deadline is illustrative until execution starts.

| Observed state | Next decision |
| --- | --- |
| New run | Prepare discount and tax together if both fit. |
| Discount stops and tax integrates | Leave quote pending. Record the reason for discount. |
| Both changes independently integrate | Dispatch quote with the updated base. |
| Quote integrates | Ask the host for current evidence and authorization. |
| Acceptance is recorded | Stop. Use workflow status with current host context to reassess an old decision. |

The discount brief includes the target action, four blocking rules,
required checks, negative controls, ownership, deliverables and revisions.
It omits 15 other node bodies. The compact UTF-8 input measured 6,393 bytes
against 23,758 for the original package. This measures a 73% reduction in
payload size **before** Docker instructions, tools, history and model turns.
It does not measure billed tokens. Reproduce the measurement with `jq`.

```sh
jq -cj '.packages[0]' workflow.plan.json | wc -c
gdd focus preview model.gdd.json --run "$scratch/run" --contract ../focus/quote.json |
  jq -cj '.batch[0].brief' | wc -c
```

A brief carries the plan and packet digests. It preserves applicable
verification levels and wiki pointers to the selected targets and rules.
A lead can look up the package by ID in the verified plan, check the digest,
and supply a missing section under review. History, additional page bodies
and other agents' conversations are excluded. Split the work or review a
larger limit if mandatory fields exceed `brief_bytes`. The controller never
silently cuts a check.

## Approve a contract

Copy [quote.json](../examples/focus/quote.json) outside worker access.
Pin `plan_revision` to the verified plan's `revision`. Approve the bytes of
the host executable and review the entire contract before starting.
The JSON format is `gdd-focus/0.1`. Unknown fields fail validation.

- List each package once in `queue`, with its assigned agent. Order breaks
  ties among packages that the workflow can currently dispatch. For a
  smaller goal create a smaller plan.
- Define named native agents with a `provider/model`, instructions and
  optional `tools: ["file"]`. The [ChatGPT provider](https://docs.docker.com/ai/docker-agent/providers/chatgpt/)
  in the example assumes a configured account and an available model.
  Choose a model approved by your host. GDD never signs in for you.
  For a model that supports named reasoning levels, set the agent's optional
  `thinking_budget` to `minimal`, `low`, `medium`, `high`, `xhigh` or `max`.
  GDD passes the value to Docker Agent. The provider determines which
  levels the model supports.
- Use one external lead to prioritize the plan. A package can use a Docker
  lead with one level of [delegation](https://docs.docker.com/ai/docker-agent/concepts/multi-agent/)
  to local `sub_agents`. Only the selected team is emitted. Delegates share
  the package workspace and native run budget. GDD starts parallel packages
  in different workspaces. External CLI harnesses, shell commands and arbitrary
  toolsets cannot be specified in this contract.
- Declare exact relative file names in the workplan. Avoid directory grants,
  glob characters, empty path components and traversal. Prepare only approved
  inputs. The official [file tool](https://docs.docker.com/ai/docker-agent/tools/file/)
  is limited to the workspace. GDD generates exact path rules for file reads,
  writes and edits and uses [restricted mode](https://docs.docker.com/ai/docker-agent/configuration/permissions/).
  The operator must independently isolate writes and check actual changes.

| Limit | Meaning |
| --- | --- |
| `total_tokens`, `tokens_per_attempt` | Reserve the entire per-attempt amount before a launch. Settle the cumulative native run count once, including delegated usage. |
| `max_attempts`, `max_parallel` | Count dispatches across the run, including reviewed retries. Start at most 1 to 16 concurrent workers per batch. |
| `total_seconds`, `attempt_seconds` | Persist an absolute wall-clock deadline, including pauses. Bound each worker by the shorter remaining interval. |
| `max_iterations` | Set the Docker iteration limit for each agent. |
| `brief_bytes` | Bound the compact JSON sent to one worker on stdin. |

All limits are positive integers. With 100 tokens remaining and a reservation
of 60, only one worker starts. A charge of 45 leaves 55, which cannot fund
another 60. [Docker budgets](https://docs.docker.com/ai/docker-agent/configuration/budget/)
are checked between turns. A final response can exceed its reservation.
GDD records the full charge, rejects the overrun and admits no work that
cannot fit. Use provider-side spending controls for a hard financial ceiling.
The external lead and the host's own costs are outside the worker counter.

## Trusted host protocol

**Execution starts local programs and can incur model charges.** Supply
an operator-controlled absolute executable path. The graph supplies no
commands. The host is a project-specific integration with your own checks,
workspaces and approval process. No production host is installed by GDD.

```sh
gdd focus run MODEL --run RUN --contract CONTRACT --host /absolute/path/to/host
```

Use a dedicated execution environment with a trusted `docker` on `PATH`,
an isolated Docker configuration and narrow credentials. Each worker must
see only its assigned checkout. Protect the host, runtime, control files,
other workspaces, credentials, temporary files and journal outside worker
reach. Use a supervisor to constrain descendants and disk use. A working
directory, a file allowlist and a timeout cannot provide OS isolation.

GDD invokes `HOST STAGE` directly. Read one JSON request from stdin,
return one JSON object on stdout and exit zero. The request contains
`format: "gdd-focus-host/0.1"`, `stage`, absolute `model` and `run` paths,
`workflow_revision`, `code_revision`, `contract_revision`, `deadline_ms`,
`assignment` and `workspace`. An assignment includes `agent`, `brief` and
`reserved_tokens`. Confirm the contract digest, observed base, package,
identity and permission before granting any write. Read the trusted
journal at the requested revision. Treat content from workers as untrusted.

| Stage | Host action and response fields |
| --- | --- |
| `prepare` | Create an isolated workspace on the current base. Return `attempt`, absolute `workspace` and implementation `host_context`. On retry, include `reviewed_attempt` naming the previous stopped writer. |
| `inspect` | Observe actual changes against the dispatched base. Return `attempt`, `summary`, `artifact_uri` and `changed_resources`, or `attempt` and `block` with `policy`, `interrupted`, `needs-review` or `unavailable`. |
| `integrate` | Independently check the submitted patch on the current integrated base and preserve review evidence. Return `attempt`, `verified_resources`, `review` with `reviewer`, `verdict` and `evidence_uri`, and `host_context` bound to the resulting code. Only `PASS` can release successors. |
| `accept` | Recheck the integrated result. Return `host_context` with current authority, code identity and trusted verification records. The assignment and workspace are null. |

Echo `assignment.brief.attempt` exactly for the first three stages.
The workspace is null at preparation. Parallel workers can share a starting
base. Reviews are serialized in approved order after the batch settles.
The host must account for prior integrations when the request's
`code_revision` differs from `assignment.brief.base_code_revision`.
Stage changes so a rejected journal transition can be reconciled before
publication. A failure during an external integration is not transactional.

See [host evidence](../HOST.md) and the historical
[implementation](../examples/agent-native/host.implementation.json) and
[acceptance](../examples/agent-native/host.acceptance.json) shapes. Never
reuse fixture evidence for new work. The
[offline controller tests](../tests/rust_focus.rs) exercise this protocol
with scripted programs. Run them with `cargo test --locked -p gdd --test rust_focus`
from a checkout. Process fixtures require Unix.

## Stop, resume and review

Keep [the progress dashboard](work-overview.md) open in another terminal
with `gdd-viewer MODEL --run RUN`. A terminal-only observer can run
`gdd work MODEL --run RUN --watch --format text`. Both show settled
charges separately from unsettled attempts. Observing cannot launch work.

The Rust entry points are `gdd::focus::preview` and `gdd::focus::run`.
The CLI prints a `gdd-focus-report/0.1` document. Exit 0 means a ready
preview or newly accepted run. Exit 2 means the reported state needs no
new launch. Invalid inputs and host errors fail the command.

| State | Operator action |
| --- | --- |
| `waiting` | Inspect package states and block reasons. Review submitted work or resolve a prerequisite. |
| `budget` or `deadline` | Inspect charges, attempts and time. A new allowance requires a new reviewed assignment. |
| `reconcile` | Halt new spending. Establish writer termination and recover actual metering independently. |
| `needs_acceptance` | Collect current authority and evidence. Running again only calls the acceptance stage. |
| `accepted`, `accepted_recorded` or `cancelled` | Stop. Recorded acceptance alone does not assert current evidence. |

The run directory holds a controller lock and private `focus.json` ledger.
Keep a single trusted journal writer. Reservations are saved before dispatch.
The host and contract stay pinned across restarts. A new Docker session
cannot reset the shared allowance. The controller reads the cumulative
`run` counter in native `budget_usage` events and the selected agent's
terminal stream status from [JSON CLI output](https://docs.docker.com/ai/docker-agent/features/cli/).
A zero exit, a worker's claim of success or an individual model count cannot
replace that pair. Raw event streams are excluded from the journal.

Never delete accounting to resume a run. A crash, timeout, malformed stream
or missing usage may leave a hold. The controller can stop its direct child.
The host must establish whether any descendants are still running, retain
artifacts for review and clean up workspaces. When accounting cannot be
recovered, preserve the run and review a new mandate with the potential
outstanding charge included. There is no automatic replacement or provider
switch. A known block holds its dependents. Independent eligible work can
continue within the allowance.

After reviewing an unfinished attempt and confirming the writer has stopped,
the lead can record a workflow `retry` with a reason. The next `prepare`
must acknowledge that exact attempt. A fresh dispatch consumes another
slot. The controller never requests its own retry. File a separate proposal
for newly discovered work and keep the original acceptance checks intact.
