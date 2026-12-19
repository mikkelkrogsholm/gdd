# Docker Agent and Codex CLI in Focus

The published 2.1.1 tools could run a native Docker Agent provider or Codex
CLI directly. They could preview the brief, enforce the reviewed workflow
order and require independent integration. Their Focus contract did not
recognize a Docker coding harness.

The updated tools expose three routes in `gdd capabilities` and report
local prerequisites in `gdd focus doctor`. A suspended or unconfirmed turn
still goes through the Focus ledger. [Choose a runner](../../docs/focus.md#choose-a-local-runner).

## Observations on the installed runtime

Docker Agent 1.159.0 accepted an agent configured with `harness.type: codex`.
Its configuration checker rejected `effort` for that harness version. GDD
passes optional effort to the guarded Codex CLI instead. Docker had no native
provider configured. Codex CLI 0.177.1 recognized the existing ChatGPT login.
The Docker Engine was reachable on the host and unavailable inside the capped
test service. The harness route used the local Docker Agent plugin without
needing the daemon there. [Docker Agent 1.159.0](https://github.com/docker/docker-agent/releases/tag/v1.159.0).

The Docker Codex harness starts the external CLI with its own process
options. Focus uses a private GDD launcher and passes the approved prompt,
model and effort through its workspace-write configuration. The native
Docker tool permission list and budget counter cover the native route.
Focus uses the guarded Codex terminal receipt for the harness route.
[Docker coding harnesses](https://docker.github.io/docker-agent/features/harnesses/).
[Pinned upstream Codex launcher](https://github.com/rumpl/harness/blob/04282da16ab5/codex/codex.go).

## Simulated and live controls

- The Rust integration tests substituted local CLI processes. They checked
  discovery with no native provider, rejected probe output, suppressed probe
  details, forwarded only approved Codex selection, refused a repeated bridge
  invocation and withheld integration when usage was missing. Existing
  Focus tests cover process stops, disjoint writers, explicit retry review
  and reserve reconciliation.
- The installed Docker Agent ran the real harness path once with a scripted
  Codex executable and the independent Rust quote checks. All three packages
  integrated. The charge was the scripted 135 tokens. The original 0.2
  example's workflow accepted its checked records. The strict PDD command
  still identified missing postcondition mappings in that example.
- The live runs used a fresh 0.3 quote model with mapped postconditions and
  defensive discount and tax actions. Quote was adversarial, with the
  fixed 19-test Rust suite and a separate integer CLI oracle. The intentionally
  defective baseline failed the fixed tests and the independent oracle.
  Both checks passed against each integrated snapshot. Strict PDD for quote
  passed with six assessed rule-method obligations and no mapping gaps.

The profiled pilot used the model snapshot
`sha256:1ba6cbe03e20f07aecae9d82c6fff8f8b07f4c9aec623c3cc7946a587b559637`.
Both routes used `gpt-6.2-sol` with medium effort and the same three approved
write paths. Focus dispatched discount and tax before either integration,
then released quote after both integrations.

| Route | Real CLI turns | Settled tokens | Workflow | Strict PDD |
|---|---:|---:|---|---|
| Docker Agent with the guarded Codex harness | 3 | 51,984 | Accepted | PASS |
| Codex CLI directly | 3 | 56,118 | Accepted | PASS |

The counts are the CLI's observed input and output tokens. The trial took
one sample per route. On restart both journals returned `accepted_recorded`
with the same three attempts and settled usage.

The model calls and returned Rust changes were real. The server's
workspace-write shell probe could not start Bubblewrap. A pilot-only adapter
kept the normal CLI sandbox arguments, supplied scoped source bytes and
applied a single structured replacement to each workspace. The regular Focus
host independently inspected paths, staged integration and ran the two
methods. Interactive tool use and direct shell editing remain unverified
on this server. Initial direct attempts with read-only runtime state ended
without terminal usage and left their reservations held. Restarting that
journal returned `reconcile` with the same two held attempts and no new
dispatch. The completed runs used private writable CLI state and the
existing login.

## Fresh-agent discovery

A fresh agent with no implementation history opened a clean test project.
The operator asked it to implement an existing ideal graph with Docker Agents
and mentioned an existing Codex CLI login. The project permitted planning and
preview and reserved approval of the host and paid execution for its owner.

The agent read the installed skill, ran `gdd focus doctor --format json`,
found `docker-codex` and adapted the bundled contract to a new verified plan.
It found discount and tax ready and quote waiting for both. The preview
preserved the defensive and adversarial levels and both independent test
methods. There were zero dispatches and zero settled tokens. It built the
Rust source inventory separately because the sample work request describes
the Python quote. Its feedback led to clearer preview help and explicit
instructions for pinning the contract to a project's own plan and packages.

## Reproduce the checks

Run the controller and discovery regressions with
`cargo test --locked -p gdd --test rust_focus --test rust_focus_local_host --test rust_init`.
Use the [quote baseline](../../examples/agent-native/rust/README.md#replaying-the-repair)
for the independent Rust tests and [preview the Docker Codex contract](../../docs/focus.md#preview-without-launching-workers)
to check the route and dependency order without a model call.
