---
type: engineering-standard
title: Focused execution
---
# Focused execution

**Target design.** One person and one lead agree a finite outcome. GDD owns
the work order and checks. A host runs workers through Docker Agent or Codex CLI. A graph
node can describe a rule, a document or a test without ever needing a model
call. The unit of execution is an approved work package.

The graph describes decisions on captured facts. The host owns the journal,
workspaces, clock, processes, identity checks and independent observations.
Treat worker messages as proposals. Losing the host's records must never buy
another attempt. The following are acceptance criteria for future checks.

## Mandate

Choose the least demanding existing profile justified by consequences,
reversibility and independent review needs before approving work. A lower
default cannot waive a blocking method. Give each new control a concrete
fault to detect. Before adding a special case, try removing state or moving
the invariant to a single boundary. Keep fixes to the approved targets.

[Pin the job](gdd-graph.md#gdd-node-action.mandate) to one verified plan,
one run, an ordered list of approved packages, their implementation, a
reviewed worker definition and finite allowances. The user and lead can
approve a new plan. A worker can report a follow-up but cannot add it, edit
the budget, lower verification or sign its own review. The base predecessor
set is pinned. An approved lead can add a stricter ordering constraint
under [Execution repair](#execution-repair). A Docker root can delegate inside
its own package. Select one coordinator for the run.

**Independent check.** Start with a two-item allowlist. Add a third item in
a worker reply, change one plan byte, then remove a required predecessor.
Compare against the original signed-off list and require refusal of new
authority in all three cases.

## Local preflight

[Discover local execution](gdd-graph.md#gdd-node-action.preflight) before
choosing a contract. Observe installed commands, local authentication and
configuration through bounded, non-inference probes. Report the native Docker
provider, direct Codex and Docker Codex harness independently. A logged-in
Codex CLI is usable without a separate Docker model credential. A validated
configuration is evidence of compatibility, not a launch or authorization.

**Independent check.** Stub the runtime commands with an invocation trace and
put a distinct sentinel in every reported credential field. With Docker
installed, no provider and Codex logged in, expect the two Codex routes to be
visible. Reject a harness configuration in a separate run and require the
direct route to remain available. Compare the trace with the approved probe
list, require no model invocation and search the complete report for the
sentinels. Check the same journey with a fresh agent given only the operator's
ordinary request.

[Check the local host](gdd-graph.md#gdd-node-action.preflight) before the
first worker dispatch, lead call or checkpoint review of each invocation
with eligible work.
Apply the same control when resuming a waiting run. Use the approved
contract, exact source inventory and recorded code revision. Check the
workspace, selected runner and configured executables. Run the operator's
startup checks on a private copy. Publish a failed start result for the
captured revision before making a new reservation or launching a worker or lead.

Both Codex routes must confirm that the selected CLI accepts the configured
native rollout budget before dispatch. Discovery uses a local configuration
probe. It reports whether the guard can be configured independently of login.
A probe failure must prevent worker reservation and launch. The probe checks
configuration compatibility. The provider controls the native usage units.
When the contract selects App Server, check whether Codex accepts the
isolated startup configuration.

On Linux, shell-capable Codex transports must also show that Codex can
start its workspace-write sandbox. Run a fixed local command on disposable
files. Confirm a write inside the workspace and preserve a separate file
outside it. For the opt-in file transport, check that App Server accepts
the read-only, no-approval session and client-provided file tools. Neither
probe sends a model request. The operator still owns the worker workspace.

**Independent check.** Remove a required source file and then a checker
executable in separate runs. Require zero reservations, dispatch events and
worker starts in both cases. Restore the input and observe that the
dependent package starts only after its predecessor integrates.
Resume a waiting run with an eligible repair and a failing startup check.
Require no lead call, no additional charge and no journal event. Restore the
check and let the existing allowance cover the repair.
Run the same two Codex routes with an authenticated CLI that cannot enable the
guard. Expect zero dispatches and no new ledger. Re-enable the feature and
inspect the exact limit in both actual CLI argument lists.
Request App Server on both routes with an unavailable startup configuration.
Substitute a Codex that accepts its configuration but fails to start the
sandbox. Then simulate a zero exit with no write and an out-of-scope write.
On both routes require the sandbox diagnostic and zero dispatches or
reservations. Require a harmless inside write with the outside file intact
before the ready case can proceed.
On the same host, select the file transport explicitly. Require a ready
result with the file session probe and no invocation of the shell sandbox.
Return a writable thread policy and require a blocked result before dispatch.
Resume an eligible checkpoint with a failed startup check. Require no
new journal event, reviewer invocation or worker reservation until it passes.

The host can require a verification inventory covering more than the
packet resources. Reject a reduced selection before launch. A file used
only by independent checks must stay outside the worker copy. Recheck
the integrated inventory before final acceptance.

Preserve explicitly selected empty trees in every private host copy.
Recheck the pinned selection after every startup command. A changed input stops subsequent commands and prevents reservations, worker launches and lead calls. Missing trees block launch.
An empty reviewed directory grants the worker no extra resources.

## Selection

[Choose work](gdd-graph.md#gdd-node-action.next) by intersecting the approved
order with the journal's currently available packages. Dispatch still
requires current authorization. A product call does not imply a scheduling
edge. A dependent waits for its declared and approved added predecessors
to integrate. Independent writers
need distinct workspaces and disjoint write sets. After each completion,
advance independent ready work without asking the user to restart the loop.
When nothing can run, explain the outstanding dependency or stop.

**Independent check.** Use the quote example. Initially discount and tax
are available. Block discount and finish tax. Quote must wait. Integrate
discount after a reviewed retry and quote alone becomes available. Compare
with a handwritten table after each event, including a duplicate completion
and a pair of competing claims for the same package.

## Brief

[Build a bounded brief](gdd-graph.md#gdd-node-action.brief) from the frozen
packet. Carry the attempt, current base, objective, allowed files, target
contracts, verification levels, checks and deliverables. Preserve precise
references to the rest of the reviewed packet. Permit scoped reads without
granting new writes. Include neither earlier conversations nor unrelated
node bodies by default. If required information cannot fit, report the
shortfall before starting a worker. Byte size and billed tokens are distinct.

The lead can request a focused PDD projection. Keep every obligation,
method, status and gap visible. Expand the target claims and their controls.
List each selected plan once for the same revision, including shared plans.
Preserve separate assessments for every rule. A current pass needs no
repeat within its trust context. An unknown result calls for checking
evidence and scope before scheduling work. Neither related obligations nor
future proposals grant permission to edit. Workers must preserve the same
boundary. A shared run needs distinct assertions for each claim.

**Independent check.** Compare full and focused gates with missing, current
and stale evidence. A context-only failure still blocks. Map two claims to a
single restore check and inject both loss of a retained record and revival of
an erased record separately. Neither may pass. Keep every mandatory method.
Insert a unique sentinel in an unrelated node and a
different sentinel in a mandatory control. The first must be absent and the
second present. Measure serialized bytes independently. Reduce the limit by
one and check that no worker starts.

A supervised handoff requires the current ordinary journal dispatch and
the assigned attempt. Check a stale attempt, a mismatched model and an
existing Focus-owned journal. Keep the review inventory out of the brief.

## Reservation

[Reserve resources](gdd-graph.md#gdd-node-action.reserve) before launch.
Limit the entire assignment, including retries, worker sessions and their
children. Track attempts, cumulative tokens, elapsed time and reserved work
across restarts. A fresh worker session does not refill the assignment.
Count cached and uncached input and output as reported without double
counting. Retain the full charge even after an overrun. Unknown usage holds
the remaining shared allowance for reconciliation. Reject configurations
that cannot supply required accounting.

**Independent check.** Give two workers a shared allowance of 100 tokens.
Two concurrent reservations of 60 cannot both succeed. Settle the first
at 45 and restart. Exactly 55 remain. A second report of 65 exhausts the
allowance with 10 excess. A missing charge must never be treated as zero.
Change the package on a copy of a ledger while preserving the attempt ID.
The controller and monitor must reject the same mismatched journal.

## Dispatch

For a Docker Codex harness, use one coding CLI turn in the package workspace.
Route it through the same bounded Codex process configuration as the direct
runner. Pin the model and effort when specified. Treat external launcher
arguments as data. Reject additional turns and require the guarded process
to produce its own receipt. A native Docker team may delegate only to other
native agents in the approved package. The host still supplies the outer
isolation and independent write-scope review.

**Independent harness check.** Observe a substituted Codex command through
Docker Agent. Verify that only the trusted command and approved model reach
the CLI. Attempt a second invocation and require it to start no child.
Return a successful Docker result with the guarded receipt missing and
require Focus to hold the reservation and withhold the patch.

[Start the assigned worker](gdd-graph.md#gdd-node-action.dispatch) once,
after the host durably records its unique attempt and base. Use a short
task and a dedicated workspace. A Docker root may delegate within a package
under a shared native budget. GDD controls which packages start. Independent
writers use separate sessions and workspaces. A deadline must be enforced
outside the model loop. A wait timeout or a recorded block alone does not
establish that a process has stopped. Recover unreserved preparation
against the same base and owned files. A published retry requires a
fresh workspace and an independent confirmation about the earlier writer.

The file transport disables Codex shell execution and uses one read-only
App Server turn. Focus serves file reads and exact text replacements from
the frozen package's read and write lists. Use existing regular UTF-8 files,
reject links and ambiguous replacements, and keep edits in the attempt's
workspace. The operator's independent checks own test execution and
integration. Use the same observed gross usage, deadline and recovery
rules as the shell transport.

**Independent check.** Use a recording worker, a controlled clock and
explicit launch counts. Replay a dispatch after a simulated crash. Require
one launch at most, stop any still-running writer before reuse, and reject
a late result from an earlier attempt. Resume a local preparation before
its reservation. Review and retry a blocked local attempt with the same host.
On the file transport, send the same approved operation over direct Codex
and over Docker. Require the workspace edit and independent integration.
Send an undeclared path, a linked path, a read-only edit, stale text, and a
tool call for a different turn. Compare the workspace and outside sentinels.
Repeat a file request after a token stop. Require no further writes.
Replay one approved project package with a real worker and independent
checks. Record the attempt, usage and checker results.

## Settlement

[Classify a result](gdd-graph.md#gdd-node-action.settle) using the host's
usage, stream termination, elapsed time and change observations. Exit zero
can accompany a budget stop. A last normal response can already exceed a
limit. Neither condition grants success. A policy stop requires review and
must never trigger automatic redirection. A worker can propose separate
work. The proposal does not affect the current queue.

Enable Codex's own stopping guard for every launched worker. GDD reconciles
complete gross usage independently. Save uncached input, cached input and
output as separate counts. Keep a reservation held when a native budget stop
provides no complete terminal usage. Treat provider units and gross tokens as
separate observations. A provider response already in flight can cross the
planned amount before any usage is visible.

**Independent check.** Feed literal event transcripts with a normal finish,
a zero-exit budget stop, a normal overrun, missing usage, a truncated stream
and a proposed extra write. Compare their outcomes and charges against a
table prepared before implementing the parser. A Docker budget stop after
a later stream starts still requires a counter for that stream.
Replay a synthetic turn with two model responses against the real CLI and no
external inference. The first response uses 21,500 gross tokens and exceeds
20,000 native units. The first response in a second control is mostly cached
and stays within the native allowance despite using 130,011 gross tokens.
Expect the guarded CLI to prevent a second request only in the first case.
Require GDD to stop both overruns, keep unknown usage open on the early stop
and retain the full measured gross charge when the terminal receipt exists.

### Observe gross usage during a Codex turn

Select the App Server transport in the approved Focus contract. A private,
ephemeral thread uses the package workspace and approved Codex selection.
Only cumulative usage for its one matching thread and turn can authorize the
gross-token stop. Count cached input once. Send a single interrupt at or
above the threshold. Independently enforce the wall-clock deadline, including
when the server fails to acknowledge cancellation. A completed turn with a
valid meter can settle exact usage. After interruption or loss of the stream,
retain an observed lower bound separately and require independent settlement.

**Independent check.** Give the same synthetic package to direct Codex and
the Docker Codex bridge. Capture the App Server messages. Inject an unrelated
turn, repeated cumulative values and a cache-heavy overrun. Require exactly
one interrupt for the approved turn, preservation of the observed count,
and a hold when final usage is missing. In the deadline control, keep the
worker silent after its edit and require termination within the host's limit.
Compare with a real installed App Server against a local scripted endpoint
before drawing conclusions about its message order or cancellation latency.

## Progress

[Decide whether to continue](gdd-graph.md#gdd-node-action.advance) from
the independently observed patch, reviewed checks and current revision.
Submission alone cannot release a successor. Integration needs a host review.
Final acceptance needs current required-record evidence and authority. An
explicit verification profile also requires mapped postconditions at its
effective level. Unprofiled workflows retain their record-based acceptance
contract. The standalone strict PDD command can identify unmapped claims
in those workflows. Unknown or stale evidence remains open. Stop repeating
the same unsuccessful check without new information. A fresh attempt
requires a bounded allowance, a recorded reason and review of prior work.
Independent ready packages continue until the assignment finishes or a blocker remains.

Freeze the objective, scope, required checks and verification level at planning.
For optional structured review, retain improvements and proposals in the
review receipt for later prioritization. They grant no dispatch authority.
A blocker identifies a required check, an observation and a consequence.
Hold unresolved risks for a decision. A review cannot waive a failing check.

**Independent checks.** Use a fixed dependency pair and observe dispatches,
receipts and the journal independently of the reviewer. Five improvements
must allow integration. A contract violation must prevent it. Replaying a
finding adds no work. A proposed feature stays outside the queue. An
attempt to drop a check must fail. Exhaustion without evidence leaves
acceptance unknown. Current acceptance stops dispatch. Changing a required
input reopens the assessment without authorizing another worker.

A budget or time stop retains the local worker workspace for review. The lead
can coordinate a safe continuation within the approved plan. A new worker
requires a separate dispatch for the same package and a fresh reservation.
Partial files remain separate from the integrated code and the lead's inputs.

**Independent check.** Present a self-declared pass, then a stale receipt.
Neither may produce acceptance. Repeat an identical failure with a different
summary and require a stop. A successful independent integration unlocks
only its own successors. Replay the terminal state and observe zero launches.
Replay the unprofiled quote fixture with current trusted records. Its workflow
accepts while the standalone PDD report still identifies unmapped postconditions.
Make a worker edit an owned file before a native budget stop, a gross-token
overrun and a deadline. Verify its retained bytes, the unchanged integrated
revision, the pending dependent and zero lead calls across restart. In a
separate settled, reviewed retry, confirm that only the same package receives
a fresh attempt before its dependent can advance.

### Continue with a reviewed checkpoint

An opted-in local host can make one checkpoint retry per package. Wait for
the stopped-writer check before reading its files. Freeze only changed files
owned by that package, bind them to the previous attempt and input revision,
and independently review those bytes and the actual usage. A reviewed charge
must be at least the observed lower bound. Keep the reservation held if the
charge cannot be established. Publish retry authority only with enough time,
tokens and attempts left under the original contract. A new prepared workspace
uses the checkpoint only on matching inputs. The combined patch goes through
the ordinary independent review before integration and successor dispatch.

**Independent check.** Stop a worker after its first edit. Attest termination
and exact usage from the fixture, approve the partial bytes and require a new
worker to observe them in a different workspace. Repeat for time expiry. Fail
the host review, withhold usage, change a read input, add an unowned file,
alter the checkpoint after approval and replay a crash before the retry event.
Compare launch counts, ledger charges and journal order. The lead must receive
no implementation work in these controls.

Run each review on the pinned candidate. Recheck the selection between
commands. If preparation changes a verifier input, block integration
before a later command can mask the change. Never release a dependent
package from that submission.

## Execution repair

[Amend execution order](gdd-graph.md#gdd-node-action.repair) after a settled
worker attempt fails an independent local review. A pinned lead may add a
new acyclic edge between approved packages when the predecessor writes a
declared input of the failed package and can still change its result. The
host independently confirms the earlier writer has stopped. Product scope,
source contracts, write permissions and acceptance plans remain pinned.

Reserve lead usage under the existing deadline and allowance. Settle the
full reported usage, including an overrun. Unknown usage keeps a hold.
A confirmed launch failure settles at zero and leaves the branch for review.
Persist the decision before publishing the retry event. A restart may apply
that decision once. Unrelated ready work stays eligible when the accounted
lead result requires a decision on the failed branch.

**Independent check.** Omit the discount prerequisite and run quote first.
The Rust quote assertion fails. Expect the launch order quote, discount,
quote and exactly one lead call. Reconstruct the durable cut before the
retry event and repeat. Reject a self-edge, a package outside the mandate,
an unconfirmed stopped writer and an over-budget lead response. Test missing
lead usage and require a hold across restart. Use a missing lead interpreter
to confirm zero usage and continuation of independent work.

## Observation

[Report progress](gdd-graph.md#gdd-node-action.observe) from one captured
journal head for the CLI and native viewer. Show startup blockers,
dispatches, reviewed integrations, added dependencies and outstanding
decisions. Use current host evidence to distinguish verification and final
acceptance from integration. Aggregate worker and lead reservations from
the same ledger.
After every package is integrated, reaching the attempt ceiling or having
too little for another reservation is compatible with settled accounting
and pending acceptance. Preserve unknown charges and elapsed deadlines.

**Independent check.** Expose a missing input, then advance the journal and
require the old startup message to clear in wide and compact viewer frames.
After integration, show pending acceptance and missing attestation. Test
absent evidence, stale revisions and unconfirmed usage. The monitor must
leave the run files intact.
Finish with exactly the allowed number of attempts. Require settled
accounting alongside pending acceptance. Repeat with a blocked package
and insufficient remaining allowance. Require the budget status there.
