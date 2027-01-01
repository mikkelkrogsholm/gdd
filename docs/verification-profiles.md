# Verification profiles

A team can require a second check of a price calculation while keeping a
simple test for its display. If a worker stops, the host can record the
interrupted assignment, see what is still available and continue independent
work. These features work separately. A [workflow](../WORKFLOW.md) can
record a block even on a legacy project without a verification profile.

## Choose a level

Before freezing the plan, name a concrete failure, its impact and how hard
it would be to reverse. Choose the lowest adequate level per action.
Use `standard` for reversible presentation changes, `defensive` when a
specific bad input could slip through, `adversarial` when one method could
miss serious harm such as reviving deleted data, and `high-assurance`
when an independent review is also needed. These are examples. Respect
existing requirements and escalate disagreements before changing a profile.
A review alone cannot satisfy even `standard`.

Run `gdd capabilities` and look for `verification_profiles`. Older binaries
without this field need an upgrade. For a new GDD 0.3 project, run

```sh
gdd init project --wiki --verification-profile defensive
```

For an existing 0.3 project, add this object to the manifest's `project`
under the key `verification_profile`. Use the actual action IDs from your graph.

```json
{
  "format": "gdd-verification/0.1",
  "default": "defensive",
  "overrides": {
    "action.calculate": "adversarial",
    "action.publish": "high-assurance",
    "action.display": "standard"
  }
}
```

The override replaces the default for that exact action. It never removes
a method required by a blocking rule. Unknown IDs, other node kinds and
misspelled levels are errors. Omitting the profile preserves the existing
contract. The 0.2 schema is unchanged.

| Level | Minimum for each target postcondition |
| --- | --- |
| `standard` | A mapped test or proof with a selected plan. |
| `defensive` | A test or proof with a named negative control. |
| `adversarial` | Two distinct methods with negative controls. At least one must be a test. The other can be a test, proof or analysis. The methods together need at least two distinct control names. |
| `high-assurance` | All adversarial requirements plus a separate review method with `independent_reviewer` in its required environment. |

A control is an example of a defect the check must catch. For a rounding
contract, one test could detect rounding to the nearest unit instead of
rounding down. A second method could compare all small inputs to an
independent reference and detect a missing boundary case. Run any deliberate
faults on isolated fixtures. A review of these tests needs a reviewer who
was independent of the change.

A profile neither chooses a provider nor grants permission to run a test.
It has no network calls, model credentials or fallback routing. The host
decides which authorized workers, existing test tools and human reviewers
can perform the work. Limited verification cannot silently lower the agreed
level. A [coverage profile](coverage.md) answers a separate question about
which external requirements apply.

## Check the plan and the implementation

1. List every required method in the blocking rule's `verification` array.
   Map its `annotations.gdd.pdd` entry to the action and zero-based
   postcondition indices. Use the [PDD mapping guide](pdd.md#map-claims-before-implementation).
2. Bind each method to a current check record. Give its controls distinct,
   meaningful names. Declare the required environment. Run `gdd pdd` to
   inspect `actions[].verification_level`, `obligations` and `gaps` before coding.
3. Have the [trusted host](../HOST.md) verify the execution, provenance,
   control results, code bindings and environment on the integrated revision.
   For an independent review, the host verifies independence and supplies
   the same nonblank reviewer identifier in the evidence and host
   `environment.independent_reviewer`. Keep private details outside the graph.
4. Require the current evidence and the ordinary authorization checks at
   acceptance. Reassess after integration or any change to the inputs.

Try the real [GDD CLI model](../verification/cli/gdd.json) from a source checkout.

```sh
gdd pdd verification/cli/gdd.json --scope action.pdd --format text
gdd pdd verification/cli/gdd.json --scope action.pdd --require-evidence
```

The default is `standard` and the selected action is `defensive`. Its planned
control is `strict-and-planning`. Planning exits 0. The strict command exits
2 because the checkout contains no trusted execution for this capture.
See [how this was tested](../verification/profiles.md).

Profile gaps contribute UNKNOWN to the implementation assessment in records,
PDD, and workflow acceptance. A current FAIL still takes precedence.
The ordinary evidence requirements apply to **every** declared blocking
method. A missing method mapping, code revision, host confirmation or
required environment can prevent acceptance even if the remaining checks
meet the minimum. The tool checks names, mappings and host attestations.
It cannot establish that two differently named checks are logically
independent or that a human actually performed a good review.

Treat a profile edit as a model change. `gdd diff` reports lowered or removed
levels on retained actions. Recompute the snapshot, issue current check
plans, review any Guard pins and create a fresh workplan. Preserve earlier
receipts on the revisions they actually describe.

## Continue when a worker stops

Plan independently deliverable changes as separate packages. Declare
ordering only when a predecessor must integrate first. Persist the run
directory and the dispatch attempt **before** handing work to a worker.
The host can process a confirmed interruption even when no response arrives.
A delay alone does not establish that the worker stopped.

For example, the quote demo can calculate tax independently of discount.
The combined quote depends on both. If the discount worker stops after
dispatch, the host reads the current head and records that attempt.

```sh
head=$(gdd workflow status "$model" --run "$run" | jq -r .revision)
gdd workflow block "$model" --run "$run" \
  --expected-revision "$head" --idempotency-key stop.discount.1 \
  --package package.discount --attempt native.discount.1 --reason policy
gdd work "$model" --run "$run" --format text
```

Use the actual manifest, run directory, package ID and attempt token.
Use `policy` for a confirmed policy stop, `interrupted` for an interruption,
`unavailable` for an unavailable worker or service, or `needs-review` for a
handoff requiring review. An optional `--check ID` must name a required plan
in that package. The event suspends the whole attempt. It stores a reason
code and an optional check ID without provider text or private inputs.

| Package | Immediately after the block | Host action |
| --- | --- | --- |
| Discount | Blocked, attempt retained | Preserve partial files in isolation and review the stop. |
| Tax | Available, assuming current readiness | Dispatch with its own host authorization. |
| Quote | Waiting for both inputs | Wait for both integrations. |

The run stays active. The block produces no evidence and issues no new
dispatch. `gdd work` shows UNKNOWN for the blocked attempt unless a known
failure dominates. Previously captured checks remain visible. `gdd pdd`
evaluates the model and evidence separately from run state. Acceptance
requires all packages integrated and all required checks passing.

Read `available_packages` in `gdd workflow status` for the next structural
candidates. On a head conflict, re-read status and reconcile the attempt.
Retrying the exact same event with the same key returns the saved receipt.
A late submission from a blocked attempt is rejected. After resolving the
interruption, the host can publish a reviewed `retry` event, then dispatch
using a fresh attempt token and current code base. The old attempt remains
in the journal. Never automatically redirect restricted work to another
provider. A missing final check after integration stays UNKNOWN in the
evidence gate. The host must obtain current evidence before acceptance.

The host owns the interruption signal and the scheduling loop. GDD does
not monitor chats or start workers. Without a persisted dispatch, reconcile
the actual work first. Do not invent a historical attempt. See the
[workflow event contract](../WORKFLOW.md#events-and-progress) and the
[work overview](work-overview.md).
