---
type: engineering-standard
title: Architecture checks
---
# Architecture checks

A developer should be able to ask whether a change respects a reviewed
boundary, see a witness or a reason for uncertainty, and keep freedom inside
the boundary. Each section is a target contract. The [roadmap](README.md)
separates today's tools from the work still owed. Pin the fixture, policy
and expected decisions before changing an observer. The reviewer owns the
oracle and runs the public entry point on the integrated revision.

## Capture facts

[Capture](gdd-graph.md#gdd-node-action.capture) is the common, typed
boundary for built-in adapters. Preserve producer, profile version, relation,
direction, endpoint identities, locations, coverage limits and input
fingerprints. Bind facts to the implementation, inventory and configuration.
Keep model, rule selection and mapping revisions with the assessment.
Treat external claims as observations. Data cannot choose a verifier, execute
a program, approve a requirement or issue a receipt.

**Independent check.** Supply a literal fact and verify every field after a
round trip. Change the inventory during capture, change just the profile,
then supply duplicate endpoints, a foreign source and an unknown relation.
Expect explicit uncertainty for affected rules, stable unrelated results,
zero executed helpers and no reuse of the previous success.

Use an independent list of files and the actions they must invalidate.
A component location alone is insufficient if comparison does not reach
it. Remove a scenario binding and require a gap. Reject a stale index,
an unknown action and incomplete traversal. Repeating a file under a
different action must not substitute for the expected action.

For the reviewed host and regression inputs, compare separate before and
after publications and check the predicted actions. Include changes to
the snapshot implementation, inventory tests, acceptance tests and real
mutation cases. Submit the reviewed paths to the implementation gap check.
Removing a path from the expectations must leave an unmapped change.

Compare Unix execute permissions independently of content hashes on trusted and untrusted bindings. Reject impossible mode values. Changes to the shared suite or host must reopen all nine consumers. Changes to a mutation must reach Guard, alignment and discovery.

For every reviewed test target, change its source alone and require
RECHECK for each plan consuming it. Check the owning action even when
another action already reaches the same file. Shared Focus inputs must
pass both coverage maps. Removing one owner must fail the impact check.

For every target in the reviewed suite, require a coverage expectation
for each consuming plan and test the complete changed-path set. Removing
an expectation must raise UNMAPPED_CHANGE even when bindings remain.

Treat Cargo manifests, the lock, verifier source, review schema, inventory
policy and skill build inputs as change triggers. Change each separately
and require every consuming action to reopen in the workspace comparison.

## Preserve Python imports

[The Python adapter](gdd-graph.md#gdd-node-action.python) must retain
`python-imports/0.1`, target selection, the legacy public API and the CLI
contract. The target describes CPython. Never execute the interpreter or the
inspected modules. Keep source exclusions, unsupported syntax and ambiguous
roots visible.

**Independent check.** Freeze outputs from the released binary on a local
three-module fixture. Compare direct and transitive paths, exit codes,
locations and diagnostics under the default and an explicit target. Include
a side-effect sentinel, an invalid descriptor and an omitted local root.
Keep the sentinel absent. Reject fallback to a different target.

## Observe Rust packages

[The planned Rust adapter](gdd-graph.md#gdd-node-action.rust) reads a
reviewed, host-supplied Cargo metadata format 1 snapshot. The first question
is whether one workspace package **declares** a normal, unconditional,
non-optional path dependency on another member. Use workspace membership,
package identities and manifest paths. Resolve renamed dependencies through
the package identity. A path outside the captured root or an ambiguous
member cannot supply an affirmative match. Record the manifest set, lock,
Cargo version, capture options and source root identity. Reject drift
between the snapshot and the inspected inventory. GDD runs no Cargo command
on submitted source.
The Python report keeps its current runtime schema. A versioned declaration
report carries Cargo inputs. Never invent a Python runtime for Rust.

**Planned interface.** Reserve `rust-package-declarations/0.1` for
`check-code`. Select the rule with `--scope` and supply the approved
metadata and inventory with a separate `--capture` argument. Reject
`--python-runtime` for this profile.

**Model opt-in.** Keep the 0.3 rule's category `architecture`, blocking
status, targeted action and verification method. Omit the optional core
`rule.constraint`. Pin one local JSON file as a normative input source
with its byte digest. On the rule, reference it with purpose `contract`
and selector `whole-document`. This is the planned companion file for a
direct ban in an example project.

```json
{"format":"gdd-package-policy/0.1","project_id":"project.price",
 "rule_id":"rule.no_ui","profile":"rust-package-declarations/0.1",
 "relation":"declares_package","policy":"forbid","reach":"direct",
 "from":"component.domain","to":"component.ui"}
```

Projection and ordinary readiness validate the core graph and source
pin. They make no declaration verdict. The opt-in checker validates the
companion schema, exact project and rule, endpoints, profile and digest.
Require an unambiguous match. Keep `declares_package` invalid inside a
core constraint. Reject a missing, duplicated, foreign or stale policy as
an input to the requested check. Never fall back to checking imports.
The installed Guard policy selects rule IDs and the approved capture.
`guard start` lists those IDs. Guard evaluates the same pinned policies
on the candidate and rechecks them at guarded acceptance. The rule's
independently reviewed PDD plan must still have current evidence.

In the reviewed implementation bindings, associate each member with a
single component using its literal root-relative manifest resource
(`domain/Cargo.toml`, `ui/Cargo.toml`) and whole-document selector.
Several manifests can belong to one component. Resolve each to exactly
one metadata package ID. A missing or conflicting binding in a relevant
path makes that path unresolved. A separate fully bound violation still
fails. Include the root manifest as a member only if Cargo does.
Guard must pin the selected implementation and the effective bindings
independently of the model revision. The operational ledger is outside
the model snapshot. A reviewed mapping digest must cover each selected
manifest, selector, component and binding revision. A valid rebind from
UI to another component at the same model and code revisions must block
until reviewed. Appending unrelated evidence must leave the digest stable.

**Independent check.** Hand-write a three-member workspace and a table of
expected directed pairs before capture. The trusted host may collect
`cargo metadata --offline --locked --format-version 1 --no-deps` in a
controlled copy. Rename one dependency, reverse one edge, introduce a
two-hop path and move one edge to dev, build, optional or target-specific
scope. Exclude these categories from the narrow declaration query and
return UNKNOWN for a request that needs them. Drop a member or change one
manifest after capture and require UNKNOWN. Check a sentinel build script
never ran. A declaration gives no information about imports, runtime calls,
trait selection or the resolved dependency set of a build.

## Align external observations

[Alignment](gdd-graph.md#gdd-node-action.align) accepts a validated
observation bundle and a reviewed, project-specific mapping of symbols and
relations. Preserve producer confidence and direction basis. A helper
without a mapping is a review candidate. Only an explicit boundary rule
can make an unexpected relation blocking. No observed edge rewrites intent.

**Independent check.** Supply an annotated pair of tiny graphs with one
moved symbol and one unrelated private helper. Keep stable target IDs.
Duplicate a selector match, swap the source, tamper with the projection and
remove direction information from a legacy export. Demand ambiguity, rejection
or UNKNOWN as appropriate. Reject silent promotion to an authoritative call.
A shared function may implement several actions without proving any of them.

## Assess a boundary

[Assessment](gdd-graph.md#gdd-node-action.assess) takes one selected rule
and reviewed component bindings. Keep the existing Python import meaning.
Rust declaration rules need a distinct relation and an explicit
direct or transitive scope. Traverse only comparable, admitted edges.
Report the rule, endpoints and a source path for a forbidden witness.
For a ban, a trusted violation fails even with unrelated unknowns.
An absence claim needs complete coverage of the selected boundary.
Unresolved endpoints, stale inputs or an unsupported query yield UNKNOWN
unless an independent current violation already decides the rule.

For declarations, search on package IDs and map the endpoints of the
witness to components. Never join separate packages just because their
components agree. The selected adapter supplies the relation. The registry
records both possible providers for change impact. No Python input is
required for a Rust-only assessment or vice versa.

**Independent check.** Generate synthetic typed facts for all 512 directed
graphs on three named members, including self-loops. Compute positive-length
reachability by Boolean matrix closure starting with the adjacency matrix.
Compare direct and transitive bans on all nine ordered pairs per graph.
An isolated member clears a self-ban. A loop violates both bans and a
two-member return cycle alone violates the transitive self-ban. Also place
two different members in one component. An edge between them must violate
a direct ban inside that component. Reverse an edge, remove a binding,
substitute an import for a declaration, mix snapshots and add an unrelated
unknown to a witnessed failure. Check every reported hop against the fixture.
Map distinct B1 and B2 to one component. With only A → B1 and B2 → C,
a complete inventory must clear the transitive A → C ban. Add B1 → B2
and require a continuous three-hop witness.
Run a pinned policy through ordinary projection, readiness and workflow
planning. Test wrong project, wrong rule, changed pin, duplicate policy,
unknown component and an inline non-core constraint separately. No invalid
input may clear the selected check.

## Gate integration

[Guard](gdd-graph.md#gdd-node-action.guard) checks only the approved
candidate, policy, selected observers and independent behavior tests.
Existing Graphify policies keep their explicit required, optional,
advisory and forbidden semantics. An opt-in package ban cannot be discharged
by a call observation. Preserve the verdict and reasons for each check.
A blocking FAIL dominates UNKNOWN. Both stop integration. A successful
architecture check alone cannot create a PDD receipt or grant authority.
Use fresh materializations for approved checks. Invalidate the previous
commit report before running them. An interrupted or drifting candidate
cannot keep an earlier PASS.

**Independent check.** Hold tests green while introducing a banned package
edge. Then restore the edge set and break behavior. Both must fail. Supply
a stale assessment for the base, omit a required capture and make a
required mapping ambiguous. Each must block as UNKNOWN. Change only an
advisory and retain its diagnostic without blocking. Verify the journal,
integration decision and strict PDD result independently.
Toggle `deny_unexpected` and `allow_inferred` separately. An unexpected
mapped edge must follow the first flag, with inferred confidence admitted
only by the second. Mix a known failure with uncertainty and require FAIL.
Change only the policy or mapping between attempts, interrupt a recheck
and inspect the stored report. A stale host code revision at acceptance
is a mismatch (FAIL), distinct from a missing observation (UNKNOWN).
For package-only policies, check that `guard start` exposes the selected
rules without requiring Graphify. Bind the input capture digest to the
report. Replacing the capture while keeping commit and policy fixed must
invalidate a previously successful `guard status`. Bind the branch,
resolved task base and any integration target used to check the candidate.
Switch from an unrestricted branch to a restricted one at the same commit,
then separately move the task base without changing HEAD. Each change must
make the prior status UNKNOWN. Require a new ownership check to fail when
the new comparison includes an out-of-scope write. Status cannot authorize
acceptance.

Protect the Git executable flag alongside bytes. Change only the mode on a protected file in the index and in HEAD. Both must fail until restored.

## Discover the right check

[Discovery](gdd-graph.md#gdd-node-action.discover) must expose supported
questions, inputs, limits and next steps in help, capabilities and the
portable skill. Distinguish built-in observers, Graphify alignment, Guard
policy and host-run behavior checks. Only advertise profiles the installed
binary accepts. A Rust user can start with mapping and tests even when
native observation is unavailable. Reading help starts no worker.

**Independent check.** Give a fresh agent only a Rust boundary question
and the shipped skill. Require a usable route, the mapping or capture it
requires, and a correct account of residual uncertainty. Compare advertised
profiles with positive CLI fixtures, then try an unsupported language and
a runtime-call question. Fail on an invented profile, automatic approval,
unrequested tool execution or silent Python fallback.

The host runs the CLI assertions and verifies the discovery exercise
together. Build a disposable distribution from the integrated candidate.
Keep the prompt, response and evaluation with the evidence URI. Require
the independent reviewer, fresh session ID, candidate inventory revision,
CLI executable digest and tested skill revision to
match the host's record. Remove the session or replace only the skill
digest and require UNKNOWN. A CLI-only run cannot clear this plan.

Pin each plan's complete test membership independently of the execution
list. Require each target and test name to match the reviewed assignment
and each passing outcome exactly once. Drop the protected-mode test,
duplicate it or move it to another plan. No evidence may be issued.
Reuse an earlier review with the same skill and a different executable
or candidate. Refuse it before execution.

Run each Rust target separately. Disable a required Guard test and place
a passing namesake in another target. The original target must fail its
own name check before the host can attest any plan.

Bind the original review bytes to discovery. If the trusted review file
or its digest is missing or changes, reopen discovery on replay even
when the candidate, CLI, reviewer and session still match.

Before compiling, reject any remapping of a reviewed Cargo test name
to an alternate source. Cross-check package, kind, path and executable
against Cargo compiler messages. Build the host, CLI and selected tests
in a new build directory for each candidate. Insert a failing assertion
with an unchanged timestamp and require a failure. Record the executable
digest before and after each run and require the exact passing cases.
Trace each requirement through its plan and tests to the recorded result.
A changed chain or execution receipt must reopen all dependent plans.

Reject a review larger than 8 MiB before building the suite. Apply the
same trusted path and size checks during replay. Stage all evidence and
publish it together only after the combined verdict passes.

As permanent controls, introduce one defect at a time in a separate
source copy. Advertise the wrong Rust profile, replace the active branch
with a short commit ID and reject a valid Graphify source ID. The original
tests must pass before and after each experiment. Each defect must fail
its own assertion and reopen its action in workspace comparison. A change
to the portable skill also reopens discovery. Never issue a passing
receipt for a broken variant.

Require independent identities for all three injections. Delete or
duplicate just one case while keeping the aggregate test green. The host
must refuse to attest before writing any evidence. A failed build, a
different failed test or a missing restoration cannot discharge a case.

Independently pin each injection including the source, original expression, replacement, regression, diagnostic and restoration. Replacing the branch mutation with a status exit change must fail even if the same assertion fires.

## Accept guarded work

[Guarded acceptance](gdd-graph.md#gdd-node-action.accept) rechecks the
integrated HEAD with a matching host snapshot and a clean tracked tree.
An explicit Guard requirement adds a prerequisite to the existing journal
transition. Keep the delivery approval and strict PDD checks independent.

**Independent check.** Vary host revision, tracked dirt, approval, evidence
and expected journal revision one at a time. Even with green Guard checks,
missing authority or evidence must leave the journal unaccepted. Replay
an accepted event with its original key and count one committed acceptance.
Start from an actual integrated, unaccepted journal with valid approval
and a passing guarded candidate. Remove only the evidence for one required
check. Expect UNKNOWN and an unchanged journal head. Restore the evidence
and require successful acceptance. A missing journal cannot test this case.

These nine plans require a host-selected verification inventory. Use its
full revision for both integration and evidence. Recompute file membership,
hashes and the reviewed selection at the decision. Missing or changed inputs
must yield UNKNOWN even if a worker packet is unchanged. Check every
required plan independently. Confirm the trusted workspace covers bound
inputs before issuing records. Try an added source, a removed file, a stale
receipt and a reduced file set. Preserve the journal head on rejection,
then restore the bytes and require exactly one successful acceptance.

For a guarded acceptance, expand the host selection on the exact Git
candidate even when Guard uses an explicit evidence list. Keep the host
copy frozen and commit one extra input under a reviewed tree. Reject that
event without appending and accept once after restoring the tree.

A review command must leave the selected inputs unchanged before the next
command starts. Substitute a corrected implementation, run a passing
assertion and restore the faulty code. Never publish that result or release
its successors.

On Unix, change only an inventoried script's execute bits. The script must
fail to run without execute permission and the existing receipt must become
stale. Restore the original bits and require the original result. Preserve
ordinary file content hashes for binding checks.

## Read a Git candidate

Reconstruct the verification tree from the inventory alone. Run the
locked skill synchronizer offline in that copy. Changing its template
must change the revision and fail synchronization. Restore the template
and require the original revision and a clean check.

[Snapshot access](gdd-graph.md#gdd-node-action.snapshot) belongs to a
shared source boundary. Guard selects a commit or the Git index. Workspaces
selects a pinned commit in a named repository. Share literal path and raw
blob handling without importing Guard policy, hooks or reports into
workspace code. Resolve a reference once and never mix working files
into the captured tree. A missing blob or invalid path cannot produce a
complete capture.

**Independent check.** Prepare two disposable repositories with the same
relative paths. Give the commit, ordinary index, active partial-commit
index and working tree four distinct contents. Set `GIT_INDEX_FILE` for
the hook. Staged Guard must use that index. A named workspace must ignore
it and read the selected commit. Compare each selected snapshot with
literal expected bytes and Git object IDs. Move a branch between lookup
and read, change a checkout filter,
try an invalid path and pass a foreign repository environment. Require
consistent frozen bytes or explicit failure. Check both consumers and
ensure the shared layer has no policy dependency.

Keep worker visibility independent of verification. Hash all reviewed
input files and expand reviewed directory trees afresh. Compare against
an independently listed file set. Reject missing roots, linked inputs,
a new file in a covered tree and a narrower worker list. Keep the extra
files out of the brief and the worker's writable area.
