# Graph-Driven Development

**Keep people in control of architecture, quality and priorities while AI agents build the software.**

In Graph-Driven Development (GDD), you and your agents build an **ideal graph**
of how the system should work. It links each requirement to the decisions
behind it, the code it affects and the checks that can catch a defect.
The graph lives alongside the code, so the next developer or agent can see why
a rule exists, which revision passed its checks and what remains open.

## One graph, three levels

| Level | Question | How it works |
| --- | --- | --- |
| **Model** | What should we build? | [Map the intended behavior](#how-the-method-works), its dependencies and the decisions people still need to make. |
| **Verify** | How do we know it works? | With [Proof-Driven Development (PDD)](#proof-driven-development-pdd), define what must hold and what would disprove it before coding. Check the integrated revision and record the evidence. |
| **Coordinate** | What can start next? | Split approved work into packages. [GDD Focus](#run-and-monitor-focused-work) uses dependencies, limits and independent checks to decide what can run in parallel, what must wait and where to resume. |

Start with **Model** alone to explore a new design or plan a rewrite.
Use **Verify** when you need evidence and **Coordinate** when you want to
organize the work. [Try all three on one action](#follow-one-action-through-all-three-levels)
without starting an agent. The project's required checks apply at every level.

[Start with an agent](#use-gdd-with-an-agent) · [Try the CLI](#try-the-rust-cli) · [Tutorial](docs/tutorial.md) · [Examples](examples/README.md) · [Reference](#read-contribute-and-extend)

**[Released tools 2.11.0](https://github.com/mikkelkrogsholm/gdd/tree/v2.11.0)** · [Changelog](CHANGELOG.md) · [Upgrade from 1.x](INSTALL.md#upgrade-from-1x) · [Draft standard 0.3](SPEC.md) · [0.2 compatibility](RELEASING.md) · [MIT](LICENSE)

**New in 2.7.** Check [Blood](verification/blood/README.md) functions against
direct call bans and verify named tests with Blood 0.0.25 through 0.0.30. For Rust,
[collect Cargo metadata](verification/architecture/layers/README.md)
and check the workspace inventory in one command. Run `gdd capabilities`
to see which relationships each observer can check.

The [three observers](verification/observers/tools.md) share one rule for
bans. A current violation fails the check. Absence passes only with
complete coverage of the selected relationship. Missing or conflicting
evidence about that relationship leaves it UNKNOWN.

## Use GDD with an agent

Open your project in a coding agent that can read GitHub repositories. Paste one of
these prompts. Replace the task with your own.

**Understand an existing system**

```text
Use https://github.com/mikkelkrogsholm/gdd/tree/v2.11.0 as your guide.
Read GDD.md. Work in my project. Map how reservations work today,
where the rules come from and which callers a change would affect.
Show me the graph and open questions. Leave the code unchanged.
```

**Build something new**

```text
Follow https://github.com/mikkelkrogsholm/gdd/blob/v2.11.0/GDD.md.
Build a local reservation service where each person can hold two seats.
Plan the checks first. Implement it, test the limit and cancellation,
and leave the model and results in this repository for the next agent.
```

**Continue an existing GDD project**

```text
Use the GDD skill. Change the limit to two active seats across all concerts.
Preserve existing reservations. Show which contracts and callers change.
Run the same checks before and after the change. Report what is still unknown.
```

**Keep implementation moving with Focus**

```text
Use the GDD skill to implement the agreed design. Use Focus to run the
reviewed workplan, and prefer Docker Agent with my existing Codex login
when preflight passes. Continue eligible packages after independent checks
and integration. Bring me changes in scope or unresolved blockers.
```

For regular use, [install the portable skill](INSTALL.md#install-the-standalone-agent-skill)
or point the agent at [SKILL.md](skills/gdd/SKILL.md) in a local checkout.
The [agent guide](GDD.md) also works without a skill loader. The CLI runs
locally. Your agent can plan changes, edit code and run your project's tests
through the host. GDD contracts can describe code in any language.

Check `code_observers` in `gdd capabilities` before choosing a built-in
check. `gdd check-code` can compare [static Python imports](docs/python-imports.md)
or [Rust workspace package declarations](verification/architecture/layers/README.md)
with a reviewed boundary. The Rust check reads a trusted Cargo capture.
For [Blood 0.0.25 through 0.0.30](verification/blood/README.md), use a trusted capture to
check a named test, a type check or a ban on a direct static call.
Read `traversal_unit` and `reach` before comparing results. Python follows
components, Rust follows continuous package paths and Blood checks one
direct function edge.
For other observed calls, [align a Graphify capture](docs/alignment.md) with
reviewed graph IDs. Use host-run tests or traces to establish what ran.

[See a handoff between two agents](docs/runtime-trials.md#rust-10-handoff)
that changed the same project in separate sessions, including the limits
of what their passing tests established.

## How the method works

Alice already has a ticket to each of two concerts. Can she reserve a third
ticket at a different concert that still has free seats? In the original
concert app she could. There was no personal limit. The new rule allows
**two active reservations per person across all concerts**. Cancellation
must free a seat and old bookings must survive the change.

```mermaid
flowchart LR
    A["Requirements<br/>and decisions"] --> C["GDD<br/>Intended behavior"]
    B["Existing code<br/>and observations"] --> C
    C --> D["PDD<br/>What would catch a defect?"]
    D --> E["Agent<br/>Change the code"]
    E --> F["Run checks<br/>on this revision"]
    F --> G["Evidence<br/>and open questions"]
    G --> C
```

1. **Capture the source.** Keep the request and its rationale in the [project wiki](docs/knowledge.md).
   Record what the existing code does today and where the new requirement differs.
2. **Model the decision.** Give the reservation action a stable ID. Link it to the
   rule, callers, data and scenarios. Review [the impact](docs/inspection.md) before editing.
3. **Choose the check first.** Try to reserve a third seat at a different concert.
   A test confined to one concert would pass under both policies and miss the defect.
4. **Build and verify.** Implement the change. Run the checks against the integrated
   revision. Store the results and assumptions so a later agent can tell what changed.

In the [concert experiment](examples/concert-app/README.md), the old policy failed
**8 of 10** checks for the new rule. The revised policy passed **all 10**.
The [replay](conformance/README.md#concert-policy-replay) also tests the transition
with existing data. [Original experiment and limitations](examples/concert-app/evidence/README.md)

### Graphify and existing code

If you already have a codebase, the optional [Graphify adapter](GRAPHIFY.md)
imports observations about the code and its dependencies. Use them to find
where the current limit is enforced. Keep the product decision about what the
limit **should** be separate. [Compare the two](docs/alignment.md) before
deciding what to keep, change or rewrite.

### Which products depend on this function?

[GDD Workspaces](docs/workspaces.md) lets teams keep their own graphs. A
workspace connects them across repositories and maps products to entry points.
Find a symbol, follow a call into another project and see which rules and tests
need review. Share a small slice with an agent or explore it in the native viewer.

Try it on GDD itself from a full checkout. This example starts at the
function that renders PDD reports and follows its callers.

```sh
work=$(mktemp -d)
gdd workspace build verification/workspace.json --output "$work/index"
gdd workspace find "$work/index" 'Plan::text' --graph reports
gdd workspace impact "$work/index" --scope reports::action.render --format text
gdd workspace impact "$work/index" --scope reports::action.render --output "$work/report.gddslice"
```

The current checkout also tracks how a user inspects an action. Its result
names the Rust reporting API, the CLI and the adoption graph's product. Open the saved file with `gdd-viewer "$work/report.gddslice"`.
To explore beyond the saved paths, open `gdd-viewer "$work/index"`.

In the [recorded change](verification/workspaces/experiment.md) both
predicted actions required a recheck. Ten others retained their basis.
An unchanged basis alone cannot establish that the code passed its tests.
[Repeat the two-repository example](docs/workspaces.md#reproduce-the-two-repository-example)
or [inspect the adversarial review](verification/workspaces/review.md).

### Check what agents actually build

[GDD Guard](docs/guard.md) checks an exact Git tree against a reviewed model,
code mapping and behavior tests. A [forbidden package dependency](docs/guard.md#require-a-rust-package-boundary)
or missing required call can block integration even when the tests pass.
A wrong calculation can fail with an unchanged graph.
Use it directly or install the optional Git or Worktrunk hooks. A trusted host
can require a fresh check for workflow acceptance. Review the policy, code
mapping and commands before enabling hooks. [Try the isolated Guard example](docs/guard.md#try-it-locally).

### Risk assessment

For each action, explain whether authorization, idempotency, boundary cases,
concurrency and atomicity matter. Link relevant risks to scenarios. What if
two requests arrive at once for the last available seat? The
[readiness check](standard/VALIDATION.md#4-scoped-readiness-profile) looks
for an assessment and the required scenarios. Running them is a separate step.

## Try the Rust CLI

Use Rust 1.95+ and Cargo. From a POSIX shell, clone the release and install the
CLI in a dedicated directory. [Other installation options](INSTALL.md)

```sh
git clone --branch v2.11.0 --depth 1 https://github.com/mikkelkrogsholm/gdd.git
cd gdd
cargo install --locked --path . --root "$HOME/.local/gdd-native"
export PATH="$HOME/.local/gdd-native/bin:$PATH"
gdd --version
gdd capabilities
```

### Follow one action through all three levels

From a source checkout, try the quote example. All three commands are read-only.

```sh
cd examples/agent-native
gdd impact model.gdd.json --scope action.discount --format text
gdd pdd model.gdd.json --scope action.discount --format text
gdd work model.gdd.json --run native-run --scope action.discount --format text
cd ../..
```

The quote depends on the discount. The journal records three integrated
targets. Without a trusted host context the verification count stays at zero.
[Repeat with the example context](docs/work-overview.md#replay-the-example).

### Inspect a model or start a project

Inspect the included concert model. These commands leave the example unchanged.

```sh
gdd status examples/concert-0.3.gdd.yaml --scope action.reserve --format text
gdd impact examples/concert-0.3.gdd.yaml --scope action.reserve --format text
```

The first command reports a valid model and a ready action. Authorization
and implementation are `UNASSESSED`. The second traces the dependencies
declared in the graph, including the booking screen.

Create a new project with a Markdown wiki and save a read-only graph view.

```sh
work=$(mktemp -d)
gdd init "$work/project" --wiki --project-id project.tickets --title "Ticket desk"
gdd validate "$work/project/gdd.json"
gdd view "$work/project/gdd.json" --output "$work/tickets.gddview"
gdd validate "$work/project/gdd.json" --profile visualization --view "$work/tickets.gddview"
```

Open `project/gdd-graph.md` inside the temporary directory or use the
[optional desktop viewer](crates/viewer/README.md). A new draft deliberately
leaves `action.main` open. The next command **exits 1** and explains what
needs to be defined before implementation.

```sh
gdd validate "$work/project/gdd.json" --profile readiness --scope action.main
```

[Follow the hands-on tutorial](docs/tutorial.md) to turn a draft into
working code, expose a deliberate bug and see what happens to evidence
after a later edit. It needs no AI account.

## What can you trust?

A graph can be valid while the code is wrong. GDD separates four questions.

| Question | What to inspect |
| --- | --- |
| Is the model consistent? | `gdd validate` checks the document and its relationships. |
| Is the work sufficiently specified? | `--profile readiness --scope ID` checks the selected contracts, dependencies and scenarios. |
| Is the action authorized? | The [host](HOST.md) supplies the actual project mandate and decisions. |
| Does this revision meet the contract? | `gdd pdd` shows the claims and checks. `--require-evidence` requires current, passing evidence. |

For a completed validation, `0` means the requested checks passed, `1` a known
failure or denial and `2` unresolved evidence without a known failure. Check
the [command contract](VALIDATOR.md) and parse the report. An inspection can
succeed while an unrequested assessment remains open. Missing checks never
become passing tests just because a plan exists.

### Proof-Driven Development (PDD)

For one change, use [the focused view](docs/pdd.md#read-only-the-current-change).
Repeat `--scope` for related targets. Every required check still counts.

Keep worker access small. The host can [verify a larger set of files](HOST.md#verification-inventory)
and reopen a decision when any selected source, test or contract changes.
[See how GDD checks its own architecture](verification/architecture/README.md).
[Blood support and verification criteria](verification/blood/README.md) ·
[Observer conformance and real tool checks](verification/observers/tools.md).

The [PDD example](docs/pdd.md) checks whether a package matches a device.
The answer must be true exactly when the two variant codes match. Inspect
the claim, its assumptions and a known defect the check must catch.

```sh
gdd pdd examples/pdd/model.gdd.json --scope action.match --format focus
```

The model and readiness checks pass. Required checks are `UNKNOWN` because
the example has a plan but no recorded result. Add `--require-evidence` and
the command exits 2. `gdd pdd` inspects evidence. The project runs the tests
or verifier separately.

### Verification profiles and interrupted work

Set a verification level for a project and override it for individual actions.
[GDD 2.0](docs/verification-profiles.md) supports `standard`,
`defensive`, `adversarial` and `high-assurance`. Check `gdd capabilities`
for `verification_profiles` before using this feature.

```sh
gdd init project --verification-profile defensive --wiki
gdd pdd verification/cli/gdd.json --scope action.pdd --format text
```

In the quote example, tax can proceed while a discount worker is blocked.
The combined quote waits for both. The host records the interruption with
`gdd workflow block` and reads `gdd work` for the next available packages.
[Walk through the interruption and recovery](docs/verification-profiles.md#continue-when-a-worker-stops).

### Run and monitor focused work

From a frozen workplan and an approved contract, Focus dispatches eligible
packages through a native Docker Agent model, Codex CLI directly or Docker
Agent with the existing Codex CLI login. Its trusted local host checks
startup inputs and reviews each change before releasing dependent work.
An approved lead can add a missing prerequisite between existing packages
and retry within the same allowance.

On supported Codex routes, select `codex_transport: app-server` to interrupt
at the observed gross-token limit. The limit is checked when Codex reports
usage, so a response can overshoot. Time limits apply independently. Enable
`retry_review` and `checkpoint_review` in the trusted local host policy to
recover reviewed changes within the original time and token allowance.
[Configure stops and recovery](docs/focus.md#continue-a-stopped-package)

For scoped text edits with host-run checks, select
`codex_transport: app-server-files` when Doctor reports it available.
This route also runs on servers where Codex cannot start its shell sandbox.
[Configure the file transport](docs/focus.md#use-approved-file-edits-with-host-run-checks)

```sh
gdd focus doctor
gdd focus preview MODEL --run RUN --contract CONTRACT
gdd work MODEL --run RUN --watch --format text
gdd-viewer MODEL --run RUN
```

Preview and monitoring are read-only. The dashboard shows assigned work,
blockers, budget and verification separately from integration.
[Try the quote example and configure execution](docs/focus.md) · [Follow a run](docs/work-overview.md)

### EU Cyber Resilience Act (CRA)

A graph can miss an entire requirement. The optional [CRA profile](src/coverage/eu-cra.json)
lets a manufacturer check whether the team has considered 139 questions for
a specific product and release. Run it offline on the same example.

```sh
gdd coverage examples/pdd/model.gdd.json --profile eu-cra --format summary
```

The example has no assessment, so the report shows **0/139 decisions**.
Add `--check` to require a reasoned decision for every question. It exits 2
here. [Start a CRA review](docs/coverage.md#start-a-manufacturers-cra-review)
to record what applies, explain exclusions and link decisions to software
checks or process documentation. GDD tracks the review. Establishing legal
conformity requires a separate assessment.

### Read the law behind a question

The [four EU catalogs](docs/coverage.md#choose-an-eu-profile) provide 293
questions across product security, personal data, organisational cybersecurity
and AI systems. `gdd coverage` works offline. The following commands explicitly
contact the EU Publications Office and send no project data.

```sh
gdd law show eu-cra art.14.2.a
gdd law show eu-gdpr art.25.2
gdd law show eu-nis2 art.21.2.e
gdd law show eu-ai-act art.14
gdd law check
```

The last command checks all four reviewed XML sources against the EU index.
[Save a source for offline use](docs/coverage.md#look-up-and-check-the-law)
or use the JSON report to flag changes before your next review.

### Custom requirement profiles

You can also [write your own catalog](docs/coverage.md#author-a-local-profile-or-use-the-library).
Try the included two-question release policy on the same model.

```sh
gdd coverage examples/pdd/model.gdd.json \
  --profile examples/coverage/release.json \
  --assessment examples/coverage/release-assessment.json \
  --require-mapping --format summary
```

```text
Decisions        2/2  PASS  (1 applicable, 1 justified exclusions)
Mapped           1/1  PASS
PDD evidence     0/1  UNKNOWN
```

Replace `--require-mapping` with `--require-evidence`. The same example
exits 2 because its promised check has no trusted result.

### How GDD checks itself with Verus

GDD models its own [decision rules](verification/gdd-graph.md). Verus checks
[seven Rust functions](src/decision.rs) used in production. Independent
[regression tests](tests/rust_decisions.rs) also compare graph traversal
across all 512 directed graphs on three actions. The proof covers specific
decisions under stated assumptions. The parser, host and wider application
need separate checks.

[Explore the seven self-models](verification/README.md) · [Architecture review](verification/architecture/audit.md) · [Earlier review and four rejected proof controls](evidence/gdd-self/review-2026-12-19.md)

## Read, contribute and extend

<details>
<summary>Find a tool by the question it answers</summary>

| What do you want to know? | Where to start |
| --- | --- |
| How does our code compare with the design? | Import a code map from [Graphify](#graphify-and-existing-code) to spot differences. |
| What could break if we make this change? | [Impact analysis](docs/inspection.md) traces dependencies. [Risk assessment](#risk-assessment) identifies scenarios to test. |
| Which other products depend on this function? | [Workspaces](#which-products-depend-on-this-function) follows dependencies across repositories and identifies the requirements and tests to revisit. |
| Did the agent follow the design? | [Guard](#check-what-agents-actually-build) checks the selected Git tree against the model and runs the project's behavior tests. |
| Can the team continue when one agent stops? | [Verification profiles](docs/verification-profiles.md) set the required test depth. The host can pause one assignment and continue independent work. |
| How do I keep agents on task? | [Use Focus](#run-and-monitor-focused-work) to preview eligible packages and run them within a shared allowance. |
| What is being built right now? | [Follow implementation progress](#run-and-monitor-focused-work) from the work journal in the native viewer or terminal. |
| Have we covered the relevant EU requirements? | Choose a [CRA, GDPR, NIS2 or AI Act review](docs/coverage.md#choose-an-eu-profile). Read the provision behind each question and check for source changes. |
| Can we prove a Rust function meets its contract? | See how GDD verifies its own decision rules with [Verus](#how-gdd-checks-itself-with-verus), an optional Rust verifier. |

</details>


| Goal | Start here |
| --- | --- |
| Plan a new project or resume work | [Agent entry](GDD.md) · [Portable skill](skills/gdd/SKILL.md) · [Tested environments](docs/runtime-trials.md) |
| Modernize existing software | [Graphify](GRAPHIFY.md) · [Compare observed and intended architecture](docs/alignment.md) · [Review a change](docs/model-diff.md) |
| Inspect a product | [Journeys, components and data](docs/PERSPECTIVES.md) · [Viewer](VIEWER.md) · [Open questions](docs/gaps.md) · [Implementation coverage](docs/gaps.md#implementation-coverage) |
| Review changes across repositories | [Workspaces](docs/workspaces.md) · [Guard and Worktrunk](docs/guard.md) · [Explore a workspace](VIEWER.md#explore-a-workspace) |
| Coordinate work across agents | [Workflow](WORKFLOW.md) · [Lead](agents/gdd-lead.md) · [Worker](agents/gdd-worker.md) · [Work packages](docs/work-overview.md) · [Issues](docs/issues.md) |
| Integrate GDD | [CLI and API](VALIDATOR.md) · [Schemas](schemas/README.md) · [Host](HOST.md) · [Python to Rust migration](docs/rust-migration.md) |
| Study the standard | [Specification](SPEC.md) · [Format](standard/FORMAT.md) · [Validation](standard/VALIDATION.md) · [Design principles](standard/DESIGN-PRINCIPLES.md) |
| Contribute | [Repository map](CONTRIBUTING.md#repository-map) · [Contributor guide](CONTRIBUTING.md) · [Repository rules](AGENTS.md) · [Open an issue](https://github.com/mikkelkrogsholm/gdd/issues/new/choose) · [Security](SECURITY.md) |
| Check a release | [Changelog](CHANGELOG.md) · [Compatibility and local verification](RELEASING.md) · [GitHub releases](https://github.com/mikkelkrogsholm/gdd/releases) |

GDD is [MIT licensed](LICENSE). The Rust tool release and the draft graph format
have independent versions. For the historical Python CLI and HTML renderer,
use [v0.8.0](https://github.com/mikkelkrogsholm/gdd/releases/tag/v0.8.0).
