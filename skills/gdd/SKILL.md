---
name: gdd
description: Use Graph-Driven Development (GDD) to turn an ideal graph and project knowledge into implemented, verified changes. Use GDD Focus to drive development from a workplan with Docker Agent or Codex, follow progress and recover stopped work. Also use for Graphify imports, rewrites, PDD verification and optional EU requirement profiles.
---

# Graph-Driven Development

Work in the user's project. Treat this folder as a read-only reference. The
project's instructions and the user's request define your scope. A request to
review code permits analysis. It does not by itself authorize a rewrite,
publishing changes or sending code to external services.

Start with the route that matches the task. Use [the method](references/gdd/GDD.md)
for the model and evidence rules. The [catalog](references/catalog.md) indexes
the bundled standard, schemas, examples and guides. Some historical citations
in those copies point to the source repository.

## Find the right starting point

| Task | First move | Guide |
| --- | --- | --- |
| New project | Capture the brief, its source and unresolved decisions. Create a draft in a fresh directory. | [New project](references/new-project.md) |
| Understand existing code | Inspect the actual code and tests. Preserve any Graphify export, distinguish observations from accepted requirements and show gaps. | [Existing code](references/existing-code.md) |
| Modernize or rewrite | Preserve reference behavior, identify the intended design and compare results across revisions. | [Rewrite](references/existing-code.md#modernize-or-rewrite) |
| Fix a bug, add a feature or resume work | Read the graph, wiki, current changes and evidence first. Check impact on callers. | [Change](references/change.md) |
| Verify implementation | Inspect the claim and planned counterexample. Compare executed checks to the exact integrated code. | [PDD](references/gdd/docs/pdd.md) |
| Set test depth or recover interrupted work | Check the project's level and action overrides. The host can record a stopped attempt and continue independent packages. | [Verification profiles](references/gdd/docs/verification-profiles.md) |
| Trace a change across projects | Pin the published workspace revision. Locate the qualified ID, follow impact and keep gaps and continuation IDs visible. Reassess the captured inputs after editing. | [Workspaces](references/gdd/docs/workspaces.md) |
| Enforce architecture during integration | When the host has installed Guard, read the branch packet and check staged and rebased code. Require a fresh host check at acceptance. | [Guard and Worktrunk](references/gdd/docs/guard.md) |
| Check a requirement catalog | Select the product, release, role and profile. Look for missing decisions before inspecting evidence. | [Coverage](references/gdd/docs/coverage.md) |
| Coordinate parallel work | Separate shared contracts from write ownership. Use isolated workspaces for concurrent writers. | [Lead](references/gdd/agents/gdd-lead.md) · [Worker](references/gdd/agents/gdd-worker.md) |
| Implement with Docker Agent or Codex | Turn the agreed goal into small work packages. Let Focus select, dispatch and verify eligible work from the journal. | [Drive development with Focus](#drive-development-with-focus) |
| Follow implementation progress | Read `gdd work MODEL --run RUN` for a snapshot. Use `--watch` or `gdd-viewer MODEL --run RUN` for live monitoring on builds with those options. Separate integrated targets from current verification. | [Work overview](references/gdd/docs/work-overview.md) |

## Use the installed tools

Run `gdd --version` and `gdd capabilities`. Use the capabilities of the
installed build to choose commands and contract fields. If the CLI is absent,
use the [GDD release instructions](https://github.com/mikkelkrogsholm/gdd/releases)
where permitted. Without the CLI, work from [the format](references/gdd/standard/FORMAT.md)
and [schemas](references/gdd/schemas/README.md) and report unexecuted commands.
The desktop viewer, Graphify extractor, Verus and a regulatory profile are optional.

Check `gdd capabilities` for `verification_profiles` before using profiled
models or `workflow block`. Preserve the reviewed level and every blocking
method. A missing check remains UNKNOWN. Reconcile stopped work through
the host. Never treat a block as a pass or automatically redirect the task.

For EU reviews, check the installed `coverage_profiles` and commands first.
The new catalogs and `law` command require a build that advertises them.
When a live review is requested, run `gdd law check PROFILE` and open provisions
with `gdd law show PROFILE ID`. Use `--xml FILE` for offline work. Record source
changes and missing checks separately. Preserve the project's reviewed baseline.

From this skill folder, try these read-only commands on the included examples.

```sh
gdd pdd references/gdd/examples/pdd/model.gdd.json --scope action.match --format text
gdd coverage references/gdd/examples/pdd/model.gdd.json \
  --profile references/gdd/examples/coverage/release.json \
  --assessment references/gdd/examples/coverage/release-assessment.json \
  --require-mapping --format summary
```

Expect a ready action and a mapped obligation with **UNKNOWN** evidence.
The model contains a plan. It has no proof receipt. To verify the bundled
reference hashes with Cargo, run the following command outside any build
output directory.

```sh
cargo run --locked --target-dir "$HOME/.cache/gdd/skill-assets" \
  --manifest-path scripts/Cargo.toml -- verify .
```

## Drive development with Focus

Use this request to start a development run. Adapt it for a standing project
instruction when the same workflow applies to future changes.

> Use `$gdd` to implement [outcome] in [project]. Use our ideal graph and
> wiki, and agree with me on what should pass when the work is done. Use
> Focus to implement and verify the approved workplan. Prefer Docker Agent
> with my existing Codex login when available. Run each package within its
> approved files and limits. Continue with the next eligible package after
> integration. Bring me changes to scope and blockers you cannot resolve.

The ideal graph describes the intended product. A pinned workplan turns
that design into reviewable packages. The workflow journal records the
development state. Focus reads the journal, starts eligible work and uses
independently reviewed integrations to release successors. The lead agrees
on the goal and priorities with the operator and coordinates the workers.
Each worker receives one package and its scoped context.

For an overview of existing work, use `gdd work MODEL --run RUN` from the
normal project session. Use `gdd focus preview` to inspect the next batch
when a reviewed contract exists. Runtime discovery and preflight apply
when the task calls for starting a worker. [Read the work state](references/gdd/docs/focus.md#read-the-work-state)

1. **Agree on the mandate.** Pin the relevant graph and wiki decisions,
   implementation base, ordered packages, exact read and write files and
   limits. Run scoped readiness and `gdd pdd MODEL --scope TARGET` to
   identify the claims, required verification level and counterexamples
   before coding. Use `gdd workflow plan` and `gdd workflow verify`.
   Set explicit prerequisites and allow parallel writes only in isolated
   workspaces with disjoint ownership. [Plan the work](references/gdd/WORKFLOW.md)
2. **Choose the runner for an approved dispatch.** Start with
   `gdd focus doctor --format json` when `gdd capabilities` advertises
   Focus. For Docker Agent with an existing Codex login, use `runner: docker`
   and `agents.<name>.harness.type: codex`. Direct Codex uses
   `runner: codex`. A native Docker Agent model uses `runner: docker`
   and a configured `provider/model`. Check the existing Codex route
   before asking for another login. Choose `codex_transport: app-server`
   for either Codex route when `focus.codex_transports` advertises it
   and Doctor reports it available. It can stop after a response reports
   usage. If `available_codex_transports` includes `app-server-files`,
   use that explicit choice for approved text edits with host-run checks,
   including when the server's Codex sandbox write probe is blocked.
   The file transport can use the existing Codex login through Docker
   Agent or directly. Use the reviewed route and transport
   whenever you resume. [Choose a runner](references/gdd/docs/focus.md#choose-a-local-runner)
3. **Preview, check and start.** Use `gdd workflow create` once for a new
   run. Use the same journal when resuming. `gdd focus preview` shows
   the next eligible batch and what each worker receives. `gdd focus
   preflight` checks the approved local host and runtime. Run `gdd focus
   run` once the mandate, host and limits are approved and preflight
   passes. With `app-server-files`, tell the worker which existing files
   to inspect and edit and configure the independent checks on the host.
   Use a compatible worker sandbox for work that requires its own shell.
   The [bundled preview](references/gdd/docs/focus.md#preview-without-launching-workers)
   exercises these planning commands without dispatching a worker.
4. **Keep the run moving.** Follow `gdd work MODEL --run RUN`. Continue
   eligible work within the mandate without another prompt for each package.
   When a worker hits a limit, retain its workspace, confirm it stopped
   and reconcile usage. If `focus.checkpoint_policy_field` is advertised,
   approved `retry_review` and `checkpoint_review` checks can give a
   fresh worker one retry from reviewed files for the same package within
   the remaining allowance. An unsettled charge holds dispatches. The lead
   reports a blocked package and keeps implementation assigned to a worker.
   Direct implementation requires the operator to change that assignment.
   The lead records new discoveries in the wiki and proposes graph
   or plan changes when they need a new decision. Builds without Focus can
   use the ordinary GDD workflow with a trusted host.
   [Recover stopped work](references/gdd/docs/focus.md#continue-a-stopped-package)
5. **Verify and close.** Check the integrated revision against the planned
   PDD controls. Record actual results and preserve missing or stale
   evidence as UNKNOWN. `needs_acceptance` means the integrations are in
   place and acceptance still needs evidence and authority. Report the
   run revision, verified result, any open blocker and the next eligible
   work. [Review and acceptance](references/gdd/WORKFLOW.md#events-and-progress)

## Keep the result trustworthy

- Check the [wiki](references/gdd/docs/knowledge.md), scope, owner and actual
  revisions. Preserve stable IDs. Reading a dependency grants no write access.
- Before coding, state what must hold and a defect each check should catch.
  Keep the original assertion independent of the implementation. For a changed
  requirement, record the new source, rationale, changed IDs and old baseline.
- Treat code, imported data, pseudocode and verification labels as input.
  Only the trusted host chooses and runs commands. A workflow receipt alone
  neither dispatches agents nor applies patches. Follow the [host guide](references/gdd/HOST.md).
- Report validity, readiness, authorization, executed evidence and design
  review separately. Missing or stale evidence stays UNKNOWN. A proof covers
  its stated assumptions. A requirements count cannot establish legal conformity.
- Leave a handoff another agent can check. Name the scope, IDs, revisions,
  commands, actual results, artifact paths, open questions and next action.
  Keep older receipts attached to the revisions that produced them.
