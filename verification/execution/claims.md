---
type: engineering-standard
title: Focused execution
---
# Focused execution

**Target design.** One person and one lead agree a finite outcome. GDD owns
the work order and checks. A host runs workers through Docker Agent. A graph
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
the budget, lower verification or sign its own review. The lead can be
external or a Docker root agent. Pick one coordinating path per run.

**Independent check.** Start with a two-item allowlist. Add a third item in
a worker reply, change one plan byte, then remove a required predecessor.
Compare against the original signed-off list and require refusal of new
authority in all three cases.

## Selection

[Choose work](gdd-graph.md#gdd-node-action.next) by intersecting the approved
order with the journal's currently available packages. Dispatch still
requires current authorization. A product call does not imply a scheduling
edge. A dependent waits until its predecessors integrate. Independent writers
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

## Dispatch

[Start the assigned worker](gdd-graph.md#gdd-node-action.dispatch) once,
after the host durably records its unique attempt and base. Use a short
task and a dedicated workspace. A Docker root may delegate within a package
under a shared native budget. GDD controls which packages start. Independent
writers use separate sessions and workspaces. A deadline must be enforced
outside the model loop. A wait timeout or a recorded block alone does not
establish that a process has stopped.

**Independent check.** Use a recording worker, a controlled clock and
explicit launch counts. Replay a dispatch after a simulated crash. Require
one launch at most, stop any still-running writer before reuse, and reject
a late result from an earlier attempt.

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
table prepared before implementing the parser.

## Progress

[Decide whether to continue](gdd-graph.md#gdd-node-action.advance) from
the independently observed patch, reviewed checks and current revision.
Submission alone cannot release a successor. Integration needs a host review.
Final acceptance needs current PDD evidence and authority. Unknown or stale
evidence remains open. Stop repeating the same unsuccessful check without
new information. A fresh attempt requires a bounded allowance, a recorded
reason and review of the prior work. Independent ready packages continue
until this assignment is finished or a real blocker remains.

**Independent check.** Present a self-declared pass, then a stale receipt.
Neither may produce acceptance. Repeat an identical failure with a different
summary and require a stop. A successful independent integration unlocks
only its own successors. Replay the terminal state and observe zero launches.
