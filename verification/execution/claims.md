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
first worker dispatch or lead call of each invocation with eligible work.
Apply the same control when resuming a waiting run. Use the approved
contract, exact source inventory and recorded code revision. Check the
workspace, selected runner and configured executables. Run the operator's
startup checks on a private copy. Publish a failed start result for the
captured revision before making a new reservation or launching a worker or lead.

**Independent check.** Remove a required source file and then a checker
executable in separate runs. Require zero reservations, dispatch events and
worker starts in both cases. Restore the input and observe that the
dependent package starts only after its predecessor integrates.
Resume a waiting run with an eligible repair and a failing startup check.
Require no lead call, no additional charge and no journal event. Restore the
check and let the existing allowance cover the repair.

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

**Independent check.** Insert a unique sentinel in an unrelated node and a
different sentinel in a mandatory control. The first must be absent and the
second present. Measure serialized bytes independently. Reduce the limit by
one and check that no worker starts.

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

**Independent check.** Use a recording worker, a controlled clock and
explicit launch counts. Replay a dispatch after a simulated crash. Require
one launch at most, stop any still-running writer before reuse, and reject
a late result from an earlier attempt. Resume a local preparation before
its reservation. Review and retry a blocked local attempt with the same host.

## Settlement

[Classify a result](gdd-graph.md#gdd-node-action.settle) using the host's
usage, stream termination, elapsed time and change observations. Exit zero
can accompany a budget stop. A last normal response can already exceed a
limit. Neither condition grants success. A policy stop requires review and
must never trigger automatic redirection. A worker can propose separate
work. The proposal does not affect the current queue.

**Independent check.** Feed literal event transcripts with a normal finish,
a zero-exit budget stop, a normal overrun, missing usage, a truncated stream
and a proposed extra write. Compare their outcomes and charges against a
table prepared before implementing the parser. A Docker budget stop after
a later stream starts still requires a counter for that stream.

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

**Independent check.** Present a self-declared pass, then a stale receipt.
Neither may produce acceptance. Repeat an identical failure with a different
summary and require a stop. A successful independent integration unlocks
only its own successors. Replay the terminal state and observe zero launches.
Replay the unprofiled quote fixture with current trusted records. Its workflow
accepts while the standalone PDD report still identifies unmapped postconditions.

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

**Independent check.** Expose a missing input, then advance the journal and
require the old startup message to clear in wide and compact viewer frames.
After integration, show pending acceptance and missing attestation. Test
absent evidence, stale revisions and unconfirmed usage. The monitor must
leave the run files intact.
