# Focused execution

Use this optional controller when you have agreed on a finite change and
want a lead to keep work moving without another prompt between packages.
For a single edit you can keep using ordinary [GDD workflows](../WORKFLOW.md).

**The owner and lead** choose the objective, workplan, order and limits.
**GDD** selects ready packages, reserves capacity, records each attempt and
checks the next transition. **Docker Agent or Codex CLI** works on one brief
at a time in a dedicated workspace. **The trusted host** observes the patch,
runs the checks, reviews integration and supplies current evidence.

A node in the ideal graph can be a rule, a screen or a scenario. It does
not automatically need a worker. Make one package for a reviewable change.
Use `serialized` in the workflow request to declare required ordering. Read
the [ideal graph and independent checks](../verification/execution/README.md)
for the reasoning behind these choices.

## Choose a local runner

```sh
gdd capabilities
gdd focus doctor
gdd focus doctor --format json
```

Doctor reports installed tools, Docker Engine reachability, native Docker
Agent provider setup, a generated Codex harness configuration and Codex CLI
login status. It starts no model, opens no login and prints no raw credential
or diagnostic output. A reported prerequisite describes the current
environment. Only a run can establish provider and model access.
The JSON report uses `gdd-focus-doctor/0.1`. Read `tools` for the
observations, `routes[].status` for the available prerequisites and
`preferred_docker_route` when the request calls for Docker Agent.

| Route | Selection in the Focus contract | Model and authentication |
|---|---|---|
| Docker Agent with a native model | `runner: docker` and an agent's `model: provider/model` | Docker Agent's provider configuration and credentials |
| Direct Codex CLI | `runner: codex` and an agent's `model: CLI-model-ID` | Codex CLI's existing login |
| Docker Agent with Codex | `runner: docker` and an agent's `harness.type: codex` | Codex CLI's existing login. Set `harness.model` to a CLI model ID or use the CLI default. |

When the operator wants Docker Agent and Codex is already authenticated,
check the Docker Codex route before setting up another provider. Its process
uses the local Docker Agent plugin and Codex CLI. Docker Engine reachability
matters when the chosen provider or supervisor uses it. GDD keeps the route
selected in the reviewed contract.

### Use Docker Agent with an existing Codex login

Put this agent definition in the contract's `agents` map and select its name
in the queue. [Try the complete quote contract](../examples/focus/quote-docker-codex.json).

```json
{
  "instruction": "Implement the selected work package and report the changes.",
  "harness": {"type": "codex", "model": "gpt-6.2-sol", "effort": "medium"}
}
```

Omit `harness.model` to use the Codex CLI default. Optional `harness.effort`
is `low`, `medium`, `high` or `xhigh`. GDD sets it in the guarded Codex
process, including on Docker Agent 1.159.0. Use the fields shown above for a
harness worker. Focus runs one harness per package. The GDD plan determines
parallel work and dependencies.

Docker starts the harness through a private GDD launcher on PATH. The launcher
uses a fresh Codex turn with workspace-write, a deadline, the approved prompt
and the approved model selection. Codex actions use its own sandbox and
tools. Docker's native tool approvals, iteration limit and in-turn token
budget apply to its native model route. GDD reserves tokens before launch and
charges the terminal Codex usage. An interrupted or unconfirmed turn can retain
its reservation. The host checks changed paths and runs independent checks
before integration. Use the GDD CLI on a Unix host with a trusted supervisor
that protects the journal, source and other workspaces. [Docker's harness documentation](https://docker.github.io/docker-agent/features/harnesses/).

Provide writable CLI runtime state under the execution user. A read-only
home can report an existing login and still fail to start Codex. Keep
credential material outside package workspaces and use the CLI's approved
authentication in the supervised runtime.

## Preview without launching workers

Use a build whose `gdd capabilities` contains `focus`. From the repository
root, create a disposable journal for the recorded quote example. Use the Docker
Codex contract to preview that route. Use `../focus/quote.json` for the native
Docker route.

```sh
cd examples/agent-native
scratch=$(mktemp -d)
gdd workflow create model.gdd.json --plan workflow.plan.json --run "$scratch/run"
gdd focus preview model.gdd.json --run "$scratch/run" --contract ../focus/quote-docker-codex.json
```

Creating the journal writes to the fresh directory. Preview reads the frozen
plan, draft or approved contract and journal, without invoking the host,
a worker or a provider. The `execution` field identifies each selected
worker route. The first deadline is illustrative until execution starts.
A ready preview means the batch fits the plan and declared limits. Check the
actual runtime with preflight and review the contract before dispatch.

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
The JSON format is `gdd-focus/0.1`. Unknown fields fail validation. Set
`runner` to `docker` (the default) or `codex`. The selection is pinned
with the rest of the contract.

- List each package once in `queue`, with its assigned agent. Order breaks
  ties among packages that the workflow can currently dispatch. For a
  smaller goal create a smaller plan.
- With Docker, define native agents with a `provider/model`, instructions and
  optional `tools: ["file"]`. The [ChatGPT provider](https://docs.docker.com/ai/docker-agent/providers/chatgpt/)
  in the example assumes a configured account and an available model.
  Choose a model approved by your host. GDD never signs in for you.
  For a model that supports named reasoning levels, set the agent's optional
  `thinking_budget` to `minimal`, `low`, `medium`, `high`, `xhigh` or `max`.
  GDD passes the value to Docker Agent. The provider determines which
  levels the model supports.
- With Codex, use the CLI model ID, such as `gpt-6.2-sol`, and set
  `thinking_budget: "medium"` to pin the reasoning effort. Leave `tools` and
  `sub_agents` empty. GDD starts one fresh `codex exec --json` process per
  package and uses its existing CLI authentication. The host supplies a
  workspace compatible with the Codex sandbox. GDD selects workspace-write,
  unattended approvals and no user configuration. The host independently
  checks the exact changed paths before committing a patch.
- Use one external lead to prioritize the plan. A package can use a Docker
  lead with one level of [delegation](https://docs.docker.com/ai/docker-agent/concepts/multi-agent/)
  to local `sub_agents`. Only the selected team is emitted. Delegates share
  the package workspace and native run budget. GDD starts parallel packages
  in different workspaces. Shell commands and arbitrary
  toolsets cannot be specified in this contract.
- Declare exact relative file names in the workplan. Avoid directory grants,
  glob characters, empty path components and traversal. Prepare only approved
  inputs. With a native Docker model, the official [file tool](https://docs.docker.com/ai/docker-agent/tools/file/)
  is limited to the workspace. GDD generates exact path rules for file reads,
  writes and edits and uses [restricted mode](https://docs.docker.com/ai/docker-agent/configuration/permissions/).
  The operator must independently isolate writes and check actual changes.

| Limit | Meaning |
| --- | --- |
| `total_tokens`, `tokens_per_attempt` | Reserve the entire per-attempt amount before a launch. Settle the cumulative native Docker run count or the guarded Codex turn once. |
| `max_attempts`, `max_parallel` | Count dispatches across the run, including reviewed retries. Start at most 1 to 16 concurrent workers per batch. |
| `total_seconds`, `attempt_seconds` | Persist an absolute wall-clock deadline, including pauses. Bound each worker by the shorter remaining interval. |
| `max_iterations` | Set the Docker iteration limit for each agent. Codex runs one CLI turn, which can include several model requests and tool calls. |
| `brief_bytes` | Bound the compact JSON sent to one worker on stdin. |

All limits are positive integers. With 100 tokens remaining and a reservation
of 60, only one worker starts. A charge of 45 leaves 55, which cannot fund
another 60. [Docker budgets](https://docs.docker.com/ai/docker-agent/configuration/budget/)
are checked between turns. A final response can exceed its reservation.
GDD records the full charge, rejects the overrun and admits no work that
cannot fit. Use provider-side spending controls for a hard financial ceiling.
The external lead and the host's own costs are outside the worker counter.

With Codex, the per-attempt limit reserves capacity and is checked when the
turn reports usage. It cannot stop an in-flight turn at a token boundary.
Focus charges the full input plus output from a valid `turn.completed`
event. Cached input is already included in input tokens. A timeout, malformed
stream or failed turn without complete usage leaves the reservation held.
The wall-clock deadline still applies. On Linux and macOS GDD signals the worker's
process group on timeout, and the trusted supervisor remains responsible for
descendants outside that group.

## Reuse the local host

The built-in host is an opt-in way to run Focus on a local checkout. Use
it for changes to existing, explicitly inventoried files. Select sources,
manifests, lockfiles, fixtures and any other inputs required by your checks.
Keep the ordered workplan packages and their read and write lists specific.
The host copies only those files to each worker. New paths, missing paths
and writes outside the package's declared set require operator review.

1. Use `gdd focus snapshot --root SOURCE PATH [PATH ...]` with the exact
   inventory. Use its `revision` as the work request's `base_code_revision`.
   Create the workplan and run as usual.
2. Approve a Focus contract for that run. Use `gdd focus preview` to obtain
   its `contract_revision`. Copy the [host policy template](../examples/focus/local-host.json)
   and supply that revision, the same inventory and your current implementation
   host context. Relative directories are resolved beside the policy.
3. Keep the existing source and workspace directories, the run, and the
   worker's accessible files separate. Put the policy and each approved
   checker outside worker access. The caller supplies process and filesystem
   isolation, including during checker execution if it runs worker-authored code.
4. Give every package an independent review command. Use absolute executables
   with explicit arguments and a timeout in seconds. Commands start in a
   private copy of the input, with `GDD_FOCUS_CODE_REVISION`,
   `GDD_FOCUS_MODEL` and `GDD_FOCUS_RUN` set. A review needs exit zero and
   must leave the inventoried bytes unchanged. Optional `startup` commands
   can check project prerequisites such as the toolchain, fixtures or
   existing runner authentication.

```sh
gdd focus preflight MODEL --run RUN --contract CONTRACT --host-policy POLICY
gdd focus run MODEL --run RUN --contract CONTRACT --host-policy POLICY
gdd work MODEL --run RUN --watch --format text
```

The standalone preflight checks the source revision, workspace creation,
runner availability and configured commands. It does not write the journal.
Before the first dispatch or lead call of a resumed or new invocation, the
run repeats preflight and saves the result under `RUN/local-host/preflight.json`.
A failed startup makes no new reservation, starts no worker or lead and shows its reason
in the progress dashboard for that journal head.

Inspect submissions and checker output under `RUN/local-host/<attempt>/`.
Integrated bytes live under `RUN/local-host/snapshots/<hash>/`. The current
code revision in the GDD journal selects the snapshot. The host does not
modify the source checkout or create Git commits. Keep worker directories
until outstanding writers and artifacts have been reviewed, then reclaim
them under the configured workspace root.

An optional `acceptance` command uses the same command shape and returns a
current acceptance host context as JSON on stdout. GDD still checks authority,
bindings and required evidence. Omit it to stop at `needs_acceptance`.
To enable an automatic, reviewed retry, configure the local host and an
approved lead as described below.

Run `cargo test --locked -p gdd --test rust_focus_local_host` from the
checkout to replay the local pilot. It uses a recording Codex substitute
and independent Rust checks for discount followed by quote. It covers
missing startup inputs, a failed review, an extra write and a restart
after integration. It requires Unix and uses no model API.

## Repair the execution graph during a run

Supply a trusted executable as `--lead` when you start a local Focus run.
This hook is optional. It can be a deterministic program or a trusted
adapter to a main agent. The adapter may propose a prerequisite between
two packages already in the mandate. GDD checks that the prerequisite
writes an input the failed package reads, that it can still affect that
attempt, and that the edge is new and acyclic. The frozen product graph,
file permissions and acceptance plans stay pinned.

Configure `retry_review` in the operator's host policy with the same shape as
a review command. GDD appends two arguments to the configured command: the
previous attempt ID and its workspace path. The command must independently
confirm the writer has stopped before exiting successfully. Its receipt is
filed beside the failed review. Configure this before starting the run.

```sh
gdd focus run MODEL --run RUN --contract CONTRACT \
  --host-policy POLICY --lead /absolute/operator/focus-lead
```

GDD calls the lead once per completed worker with an independently failed
local review. The lead request on stdin has format `gdd-focus-lead/0.1`,
the `attempt`, failed `package`, `allowed_predecessors`, the absolute
`review` receipt path, `code_revision`, `workflow_revision` and
`reserved_tokens`. Its standard output must contain a single object:

```json
{
  "attempt": "focus.1",
  "tokens_used": 10,
  "decision": {
    "action": "add_dependency",
    "before": "package.discount",
    "reason": "The quote review depends on the integrated discount calculation."
  }
}
```

The adapter supplies actual usage, including zero for a deterministic
program. It can request a decision with `{"action":"needs_decision","reason":"…"}`
when the issue goes beyond this repair. Scope and requirement changes need
a reviewed workplan. An approved repair is saved in Focus accounting before
the retry event is published. Its predecessor must integrate before the
failed package can start again. Independent packages can still proceed.

The lead uses the same token allowance and deadline as the workers, with
one reservation equal to the existing per-attempt limit. Unknown usage
stays reserved. Restart with the same command to recover a published repair
and preserve its accounting. The operator's lead and retry reviewer remain
trusted executables outside the worker environment.

## Trusted host protocol

**Execution starts local programs and can incur model charges.** Supply
an operator-controlled absolute executable path. The graph supplies no
commands. The host is a project-specific integration with your own checks,
workspaces and approval process beyond what the built-in host provides.

```sh
gdd focus run MODEL --run RUN --contract CONTRACT --host /absolute/path/to/host
```

Use a dedicated execution environment with a trusted `docker` or `codex`
on `PATH`, the selected runner's isolated configuration and narrow credentials.
Each worker must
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

The execution commands print a `gdd-focus-report/0.1` document. Preflight
prints `gdd-focus-preflight/0.1`. Exit 0 means a ready preview, a passed
preflight or a newly accepted run. Exit 2 means the reported state needs no
new launch. Invalid inputs and host errors fail the command.

| State | Operator action |
| --- | --- |
| `preflight_blocked` | Repair the named source, workspace, runner or checker prerequisite. |
| `waiting` | Inspect package states and block reasons. Review submitted work or resolve a prerequisite. |
| `needs_decision` | Review the lead's reason. Independent packages have proceeded while eligible. |
| `budget` or `deadline` | Inspect charges, attempts and time. A new allowance requires a new reviewed assignment. |
| `reconcile` | Halt new spending. Establish writer termination and recover actual metering independently. |
| `needs_acceptance` | Collect current authority and evidence. Running again only calls the acceptance stage. |
| `accepted`, `accepted_recorded` or `cancelled` | Stop. Recorded acceptance alone does not assert current evidence. |

The run directory holds a controller lock and private `focus.json` ledger.
Keep a single trusted journal writer. Reservations are saved before dispatch.
The host and contract stay pinned across restarts. A new worker session
cannot reset the shared allowance. The controller reads the cumulative
`run` counter in native `budget_usage` events and the selected agent's
terminal stream status from [JSON CLI output](https://docs.docker.com/ai/docker-agent/features/cli/),
or the single completed turn from [Codex JSONL](https://developers.openai.com/codex/noninteractive).
The Docker Codex route uses the guarded CLI receipt and Docker process result.
The worker's prose and exit code cannot replace the corresponding usage
and completion evidence. Raw event streams are excluded from the journal.

Never delete accounting to resume a run. A crash, timeout, malformed stream
or missing usage may leave a hold. The controller can stop its direct child.
The host must establish whether any descendants are still running, retain
artifacts for review and clean up workspaces. When accounting cannot be
recovered, preserve the run and review a new mandate with the potential
outstanding charge included. There is no automatic replacement or provider
switch. A known block holds its dependents. Independent eligible work can
continue within the allowance.

After reviewing an unfinished attempt, record a workflow `retry` with a
reason. The next `prepare` must acknowledge that exact attempt. With the
local host, configure the trusted `retry_review` command to confirm the
previous writer stopped. The approved `--lead` path may also record the
retry for a supported repair automatically. A fresh dispatch consumes
another slot. Keep scope changes in a reviewed proposal with their own
acceptance checks.
