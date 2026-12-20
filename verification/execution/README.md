# Focused execution with reviewed continuation

[Ideal graph](gdd.json) · [Browse nodes](gdd-graph.md) · [Decisions and counterexamples](claims.md) · [PDD plans](records.json) · [Workspace](../workspace.json) · [Run guide](../../docs/focus.md) · [Docker Codex pilot](harness-pilot.md) · [Codex budget trials](codex-budget.md)

**Goal.** Finish an agreed change without turning every connected node into
another assignment. The owner and one lead decide what matters. The host can
continue from one ready package to the next without another prompt. A worker
can propose follow-up work. Only a new mandate authorizes it.

```mermaid
flowchart TD
    owner["Owner + lead · goal, order and limits"] --> mandate["Verify the mandate"]
    mandate --> next{"Which approved package is ready?"}
    next -->|ready| preflight{"Local host startup ready?"}
    preflight -->|yes or custom host| brief["Select contracts, files and checks"]
    preflight -->|blocked| decision
    brief --> reserve["Reserve shared tokens, time and attempts"]
    brief --> dispatch["Journal dispatch once"]
    reserve --> dispatch
    dispatch --> runner["Docker Agent or Codex CLI · isolated workspace"]
    runner --> settle["Settle usage and termination"]
    settle -->|complete| review["Host checks patch and integration"]
    settle -->|stopped| pause["Hold affected work and explain why"]
    pause -->|verified checkpoint and allowance| brief
    pause -->|independent work within budget| next
    pause -->|unknown spend or exhausted run| decision["Reconcile before further spending"]
    review -->|integrated| next
    review -->|failed| repair{"Approved ordering repair?"}
    repair -->|yes| next
    repair -->|needs decision or usage unknown| pause
    next -->|all integrated| gate{"Current evidence and authority?"}
    gate -->|yes| done["Accepted"]
    gate -->|missing| decision
    next -->|no eligible work| decision
```

The diagram shows the runtime loop. The model edges describe which decisions
depend on other contracts. The journal and explicit workplan ordering determine
when a particular package can start. Selection reads repairs published by a
previous decision. This feedback in the design graph is separate from the
cycle check on dependencies between packages.

For the [quote request](../../examples/agent-native/workflow.request.json)
one valid path is to reserve discount and tax together, integrate the results
individually, and only then start quote. If discount stops, tax can still
integrate. Quote waits. A fresh worker gets its own brief and a reference to
the verified packet. Prompt history is unnecessary for deciding readiness.

## GDD on GDD

At base `8fac31c`, impact from `decisions::action.authority` reached no
product. Impact from `decisions::action.gate` reached the CLI and reporting
library. Neither query could explain the effects on Docker Agent dispatch.

The registry links mandate to authority, selection to writer conflict,
progress to the strict gate and observation to evidence assessment. A change
to authority reaches all ten execution decisions, including local startup,
execution repair and observation. A change to evidence assessment reaches
observation. A change to repair reaches selection and the downstream
execution and monitoring decisions. A renderer-only change leaves the
execution decisions outside its affected set. Compare these sets separately
from implementation evidence.

```sh
model=verification/execution/gdd.json
gdd validate "$model"
gdd wiki "$model" --check --format text
gdd gaps "$model" --check
gdd pdd "$model" --scope action.mandate --scope action.next --scope action.brief \
  --scope action.reserve --scope action.dispatch --scope action.settle \
  --scope action.advance --scope action.preflight --scope action.repair \
  --scope action.observe --require-evidence --format text
```

The strict command exits 2 without current trusted evidence. All 21
postconditions are mapped to ten check plans. The established Verus
evidence covers its original decision functions.

```sh
index="$(mktemp -d)/index"
gdd workspace build verification/workspace.json --output "$index"
gdd workspace impact "$index" --scope decisions::action.authority --format text
gdd workspace impact "$index" --scope decisions::action.evidence --format text
gdd workspace impact "$index" --scope decisions::action.gate --format text
gdd workspace impact "$index" --scope execution::action.repair --format text
gdd workspace impact "$index" --scope reports::action.render --format text
cargo test --locked -p gdd --test rust_workspace_review --test rust_focus \
  --test rust_focus_local_host --test rust_workflow_block --test rust_work_overview
cargo test --locked -p gdd --lib focus::
```

The registry links all ten decisions and check plans to their Rust
implementations. These bindings identify which files to inspect when a
decision changes.

The controller tests use real workflow events and a scripted host and
worker on Unix. They compare selection, resource limits, interruptions,
stale results and acceptance against the [predeclared cases](claims.md).
They do not attest a live model, a Docker installation, process isolation,
provider billing or the correctness of a production host. No recorded check
is upgraded by these local tests.

| Newly modeled decision | Reproducible checks |
| --- | --- |
| [Local preflight](gdd-graph.md#gdd-node-action.preflight) | `rust_focus_local_host` checks missing source and checker inputs, zero launches and reservations on failure, and reviewed progression after restoration. |
| [Runtime selection and the guarded Docker Codex launch](claims.md#local-preflight) | `rust_focus_local_host` observes an authenticated CLI with no Docker provider, rejects unsupported configuration, observes the guarded arguments, and checks reuse of reservations after missing or repeated execution. |
| [Codex budget and stopped-worker recovery](codex-budget.md) | `rust_focus_local_host` refuses an unavailable runtime guard. It retains partial work after a budget or time stop, preserves accounting and observes zero lead calls for the interrupted package. |
| [Execution repair](gdd-graph.md#gdd-node-action.repair) | `rust_focus_local_host` exercises the missing quote dependency, the durable restart cut, out-of-scope and cyclic requests, a missing termination attestation, missing usage and an overrun. |
| [Observation](gdd-graph.md#gdd-node-action.observe) | `rust_work_overview` checks evidence categories and revision matching. `rust_focus_local_host` checks settled and held totals on the real CLI and read-only capture. A viewer frame replay checks stale startup and pending acceptance. |

## Monitor a run

The [progress controls](progress.md) cover the read-only projection of
the journal and reservations. [Follow the example](../../docs/work-overview.md)
or run `cargo test --locked -p gdd --test rust_work_overview --test rust_focus`
and `cargo test --locked -p gdd-viewer progress_displays_the_current_startup_block_and_clears_it_after_dispatch`.

## How to measure the intended benefit

The [Codex CLI quote pilot](codex-pilot.md) records a paired token comparison
and a stopped-run replay with the same model and acceptance tests.

Compare the same starting commit, tasks, model, tools and independent acceptance
checks. Alternate order and report cached input, fresh input, output, all
attempts, total elapsed time, acceptance rate and human interventions. Divide
the cost of **all** attempts by independently accepted tasks. Zero completions
is a failed experiment. Compare the compact brief and the full packet before
changing session reuse. A smaller prompt alone cannot establish a saving.

## Design references

- [Docker delegation](https://docs.docker.com/ai/docker-agent/concepts/multi-agent/) gives specialists a separate task. Handoffs carry prior conversation history.
- [Parallel workers](https://docs.docker.com/ai/docker-agent/tools/background-agents/) need separate workspaces when writing. A wait timeout leaves a task running.
- [Native budget limits](https://docs.docker.com/ai/docker-agent/configuration/budget/) apply between turns. A final turn can exceed a limit. New runtimes can reset the accounting. An external [Codex CLI harness](https://docs.docker.com/ai/docker-agent/features/harnesses/) is outside that loop.
- [Stripe's bounded repair cycle](https://stripe.dev/blog/minions-stripes-one-shot-end-to-end-coding-agents-part-2) and [Aider's ranked context](https://aider.chat/docs/repomap.html) illustrate separate controls on effort and input size.
