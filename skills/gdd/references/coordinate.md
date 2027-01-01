# Drive development with Focus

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

Before planning, inspect `required_environment`. If it includes `gdd_inventory`,
approve the complete [host inventory](gdd/HOST.md#verification-inventory).
Pin its revision with `gdd focus snapshot --root SOURCE --inventory FILE`.
Give the local host the selection as `verification_inventory` and the expanded
`files`. Keep packet access separate. Recheck the retained integrated root
before using an old receipt. If a file outside the packet changes, verify
the new revision before accepting it. Check `acceptance_current` on resume.
Refresh old policy-only inventory evidence with the current host. Unix
execute bits affect the revision. Keep review inputs unchanged between
commands. If `guard.inventory` blocks acceptance, compare the selected tree
on HEAD with the retained root and reverify the integrated inputs. Supply
reviewed changes independently to [implementation coverage](gdd/docs/gaps.md#implementation-coverage).

For an overview of existing work, use `gdd work MODEL --run RUN` from the
normal project session. Use `gdd focus preview` to inspect the next batch
when a reviewed contract exists. Runtime discovery and preflight apply
when the task calls for starting a worker. [Read the work state](gdd/docs/focus.md#read-the-work-state)

1. **Agree on the mandate.** Pin the relevant graph and wiki decisions,
   implementation base, ordered packages, exact read and write files and
   limits. Run scoped readiness and `gdd pdd MODEL --scope TARGET --format focus` to
   identify the claims, required verification level and counterexamples
   before coding. Bundle changes with one owner, review and rollback boundary.
   Leave independently releasable work separate. Keep all required assertions
   and controls when sharing a host run. Use `gdd workflow plan` and `gdd workflow verify`.
   Set explicit prerequisites and allow parallel writes only in isolated
   workspaces with disjoint ownership. [Plan the work](gdd/WORKFLOW.md)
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
   whenever you resume. [Choose a runner](gdd/docs/focus.md#choose-a-local-runner)
3. **Preview, check and start.** Use `gdd workflow create` once for a new
   run. Use the same journal when resuming. `gdd focus preview` shows
   the next eligible batch and what each worker receives. Check
   `completion.status` separately. A ready batch can still leave too few
   attempts to finish. Inspect `readiness_blockers`, keep independent work
   moving and report any shortfall before increasing limits. If the CLI
   lacks `focus.completion_field` in capabilities, compare pending packages
   and remaining attempts yourself. Order overlapping reads and writes in
   the [plan](gdd/WORKFLOW.md) unless the reader explicitly accepts an
   isolated file snapshot. `gdd focus
   preflight` checks the approved local host and runtime. Run `gdd focus
   run` once the mandate, host and limits are approved and preflight
   passes. With `app-server-files`, tell the worker which existing files
   to inspect and edit and configure the independent checks on the host.
   Use a compatible worker sandbox for work that requires its own shell.
   The [bundled preview](gdd/docs/focus.md#preview-without-launching-workers)
   exercises these planning commands without dispatching a worker.
   For host-dependent questions, check `gdd capabilities` for
   `focus.readiness_context`. If absent, report the limitation before
   dispatch. When available, give preview the same `--host-context`
   as workflow status. Local preflight and execution use the approved
   policy's `implementation_context`. External `--host` runs can take
   `--host-context` for inspection. Each dispatch needs fresh host
   authority. Recheck withdrawn decisions before resuming.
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
   use the ordinary GDD workflow with a trusted host. For a separately
   approved host-supervised workflow, look for `focus.supervised_brief`
   in capabilities. After recording a dispatch, give the worker
   `gdd focus brief MODEL --run RUN --package PACKAGE --attempt ATTEMPT`.
   The host tracks usage. A run with a Focus ledger retains its own
   recovery path and cannot use this command.
   [Recover stopped work](gdd/docs/focus.md#continue-a-stopped-package)
5. **Verify and close.** Confirm the writer stopped. Review a frozen copy
   with its own build outputs, compare file hashes again before integration,
   and recheck any late edit before releasing dependent work. Preserve
   earlier attempts. Check the integrated revision against the planned
   PDD controls. Record actual results and preserve missing or stale
   evidence as UNKNOWN. `needs_acceptance` means the integrations are in
   place and acceptance still needs evidence and authority. For questions
   resolved by implementation approval, ask the host to retain the separate
   `implementation_policy` alongside its acceptance mandate and revalidate
   both [receipts](gdd/HOST.md#plan-dispatch-and-integrate). Report the
   run revision, verified result, any open blocker and the next eligible
   work. [Review and acceptance](gdd/WORKFLOW.md#events-and-progress)
