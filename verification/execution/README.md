# Focused execution with Docker Agent

[Ideal graph](gdd.json) · [Browse nodes](gdd-graph.md) · [Decisions and counterexamples](claims.md) · [PDD plans](records.json) · [Workspace](../workspace.json) · [Run guide](../../docs/focus.md)

**Goal.** Finish an agreed change without turning every connected node into
another assignment. The owner and one lead decide what matters. The host can
continue from one ready package to the next without another prompt. A worker
can propose follow-up work. Only a new mandate authorizes it.

```mermaid
flowchart TD
    owner["Owner + lead · goal, order and limits"] --> mandate["Verify the mandate"]
    mandate --> next{"Which approved package is ready?"}
    next -->|ready| brief["Select contracts, files and checks"]
    next -->|ready| reserve["Reserve shared tokens, time and attempts"]
    brief --> dispatch["Journal dispatch once"]
    reserve --> dispatch
    dispatch --> docker["Docker Agent · isolated workspace"]
    docker --> settle["Settle usage and termination"]
    settle -->|complete| review["Host checks patch and integration"]
    settle -->|stopped| pause["Hold affected work and explain why"]
    pause -->|independent work within budget| next
    pause -->|unknown spend or exhausted run| decision["Reconcile before further spending"]
    review -->|integrated| next
    review -->|failed| pause
    next -->|all integrated| gate{"Current evidence and authority?"}
    gate -->|yes| done["Accepted"]
    gate -->|missing| decision
    next -->|no eligible work| decision
```

The diagram shows the runtime loop. The model edges describe which decisions
depend on other contracts. The journal and explicit workplan ordering determine
when a particular package can start. Do not iterate over every node in the graph.

For the [quote request](../../examples/agent-native/workflow.request.json)
one valid path is to reserve discount and tax together, integrate the results
individually, and only then start quote. If discount stops, tax can still
integrate. Quote waits. A fresh worker gets its own brief and a reference to
the verified packet. Prompt history is unnecessary for deciding readiness.

## GDD on GDD

At base `8fac31c`, impact from `decisions::action.authority` reached no
product. Impact from `decisions::action.gate` reached the CLI and reporting
library. Neither query could explain the effects on Docker Agent dispatch.

The new registry links mandate to authority, selection to the writer conflict
decision and progress to the strict gate. Predict that a change to authority
reopens all seven execution decisions. A renderer-only change must leave them
alone. A change to the strict gate also affects progress. Check the exact
sets separately from implementation evidence.

```sh
model=verification/execution/gdd.json
gdd validate "$model"
gdd wiki "$model" --check --format text
gdd gaps "$model" --check
gdd pdd "$model" --scope action.mandate --scope action.next --scope action.brief \
  --scope action.reserve --scope action.dispatch --scope action.settle \
  --scope action.advance --require-evidence --format text
```

The strict command must exit 2 without a trusted execution. All 14
postconditions have plans. No proof or historical execution is claimed for
them. The existing Verus evidence covers its original decision functions only.

```sh
index="$(mktemp -d)/index"
gdd workspace build verification/workspace.json --output "$index"
gdd workspace impact "$index" --scope decisions::action.authority --format text
gdd workspace impact "$index" --scope decisions::action.gate --format text
gdd workspace impact "$index" --scope reports::action.render --format text
cargo test --locked -p gdd --test rust_workspace_review --test rust_focus --test rust_workflow_block
cargo test --locked -p gdd --lib focus::
```

The workspace regression found the seven predicted actions for the authority
seed and no execution actions for the renderer. The registry links those
actions and checks to their Rust implementations. These bindings describe
which files to inspect when a decision changes.

The controller tests use real workflow events and a scripted host and
worker on Unix. They compare selection, resource limits, interruptions,
stale results and acceptance against the [predeclared cases](claims.md).
They do not attest a live model, a Docker installation, process isolation,
provider billing or the correctness of a production host. No recorded check
is upgraded by these local tests.

## Monitor a run

The [progress controls](progress.md) cover the read-only projection of
the journal and reservations. [Follow the example](../../docs/work-overview.md)
or run `cargo test --locked -p gdd --test rust_work_overview --test rust_focus`
and `cargo test --locked -p gdd-viewer -- live_progress work_report`.

## How to measure the intended benefit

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
