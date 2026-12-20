# Codex budget and stopped-worker recovery

## Incident

A reported Docker Codex run used 1,696,253 gross tokens against a 20,000
per-attempt reservation. Focus 2.2.0 read the usage at the end of the turn,
recorded the full charge and withheld integration. The report contained a
gross count. Actual plan usage and billing depend on the authentication,
account and provider. [Codex plan usage](https://help.openai.com/en/articles/11369540-using-codex-with-your-chatgpt-plan).

## What the installed Codex CLI does

The installed Codex CLI 0.177.1 was run against a scripted Responses
endpoint on localhost using a fresh state directory and synthetic inputs.
The mock emitted one tool request with controlled usage and a second response
if the CLI made another request. There were no authenticated model calls.

| Trial | Local requests | Result |
| --- | ---: | --- |
| Exec without the native guard | 2 | Completed with 22,000 gross tokens. |
| Exec with a 20,000 rollout allowance | 1 | CLI stopped after a first response using 21,500 gross tokens. Exec reported a failed turn with no terminal usage. |
| Exec with the same allowance and a mostly cached first response | 2 | Completed with 130,511 gross tokens, including 130,090 cached input tokens. |
| App Server with a 20,000 gross threshold in the test client | 1 | Emitted 130,011 gross tokens before turn completion, acknowledged `turn/interrupt`, and ended as interrupted. |

The App Server trial sent a single turn to an ephemeral thread and read
`thread/tokenUsage/updated`. It sent `turn/interrupt` for the same thread and
turn as soon as cumulative gross usage reached the threshold. In this trial
the second request never reached the local endpoint. The usage arrived after
the first response had already exceeded the threshold.
[App Server events and cancellation](https://learn.chatgpt.com/docs/app-server#interrupt-a-turn).

## Focus controls

Preflight requires a successful probe of the native Codex rollout guard for
both Codex routes. At dispatch, each worker gets the reviewed per-attempt limit.
Codex applies its native budget units and can stop further work between model
requests. Focus independently settles gross input and output, with separate
cached and uncached input counts. With `codex_transport: app-server`, Focus
also sends an interrupt when cumulative gross usage reaches its reservation.
An independent deadline terminates a stalled worker. A terminal receipt or
an independent checkpoint review can settle the charge. The reservation
stays held when usage is unknown. Provider-specific units and the time of the
first observation limit how closely the runtime can stay within the threshold.
[Pinned upstream native guard controls](https://github.com/openai/codex/blob/rust-v0.177.1/codex-rs/core/tests/suite/rollout_budget.rs).

The repeatable Rust controller tests substitute runtime commands. They
check preflight refusal, the exact guard configuration, foreign and repeated
meter events, a missing interrupt acknowledgement and preservation of
worker files through budget and time stops. They reject unknown or
underreported usage, an active prior writer, an extra file, stale inputs
and a modified checkpoint. Replay retains charges and applies the same
reviewed retry once.

```sh
cargo test --locked -p gdd --test rust_focus --test rust_focus_local_host
```

## Reuse a reviewed partial change

The built-in host retains the stopped workspace and its prepared base.
An operator can preapprove one checkpoint retry per package. The host
confirms termination, freezes changes to existing owned files, verifies
input identity and requires independent review and a settled charge. A
fresh worker receives that review's bytes and a new reservation. The lead
stays in its coordination role. The combined patch must pass ordinary
independent checks before dependent work can start.
[Checkpoint policy and procedure](../../docs/focus.md#continue-a-stopped-package).

## Installed runtime walk-through

A source build of Focus ran two dependent packages with Codex CLI 0.177.1
and Docker Agent 1.159.0. A localhost fixture emitted scripted Responses
events and wrote predetermined edits to each authorized scratch workspace.
Independent Rust executables verified both integrations. The operator's
fixture reviewer checked that the old writer stopped and settled usage
from the endpoint log. These runs used no authenticated model calls.

| Route | First attempt | After the stop |
| --- | --- | --- |
| Direct Codex | One response, 130,011 gross tokens against 20,000 reserved | Settled charge, one fresh retry from the preserved edit, then quote |
| Docker Codex | Same cache-heavy response and reservation | Same sequence and settled charge |
| Direct Codex | The fixture withheld its response past the five-second deadline | Writer stopped, reviewer confirmed zero emitted tokens, then retry and quote |
| Docker Codex | Same silent response and deadline | Same sequence |

In the budget trials the first response accounted for 129,990 cached input
tokens. The endpoint saw one request from the stopped attempt and one
from each of the two succeeding attempts. All four runs reached
`needs_acceptance`. The two independent reviews passed and restarting
added no dispatch. These tests establish runtime message handling and
journal order on the installed versions. Provider latency, billing and
the behavior of autonomously generated code require separate evidence.

## Live file transport

The file transport was first replayed through Docker Agent 1.159.0 and
Codex CLI 0.177.1 against a local Responses fixture. The real App Server
published the two package file tools to the model. The fixture read and
edited a single approved source file. The host independently verified the
result and integrated the example package after three scripted responses.

Two live runs on a private project's original source snapshot then used the
same reviewed three-file package. The server's shell sandbox probe was
blocked. The file session passed preflight and used the existing Codex
login. Both runs used Sol 6.2 with medium effort.

| Run | Gross reservation | Gross usage | Cached input | Uncached input and output | Observed result |
| --- | ---: | ---: | ---: | ---: | --- |
| First | 85,000 | 97,940 | 70,320 | 27,620 | Focus recorded the stop and retained the edits for review. The independently checked candidate passed. |
| Confirmation | 135,000 | 61,369 | 36,364 | 25,005 | Focus integrated the worker's patch after three host checks passed. Restarting added no dispatch or charge. |

The confirmation used a shorter instruction to batch reads and edits and
an explicit new allowance. The observed difference combines these changes
with ordinary variation. A budget stop preserves work for review. An
exhausted run needs a reviewed new allowance. It remains separate from a
retry that fits the original allocation.
