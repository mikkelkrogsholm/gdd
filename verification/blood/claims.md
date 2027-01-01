# Blood support

## Capture a revision

The trusted host runs Blood separately from the Rust reader. For this
adapter, select Blood 0.0.25 (39b35b9a, store e480e909), 0.0.26
(be87d287, store 33f2e756), 0.0.27 (ec1d035d, store b6a0044a),
0.0.28 (cfa97bf2, store b6a0044a), 0.0.29 (3a183ba2, store 0a10e4f8) or
0.0.30 (a0f93d20, store 0a10e4f8). Reject mixed or unknown build and store
identities. Use the explicitly selected local compiler even when a checkout
requests another toolchain. Pin the tool digest, command arguments,
workspace, selected package manifests, dependencies, lock state and source
inventory. Bind raw output, exit status, query scope and coverage to that
revision. Reject ambiguous identities. Reading a capture must never invoke
a compiler. Absent tools leave unrelated projects usable.

Run a two-module fixture with a known call. Change only the callee body,
then only the tool identity. Neither old capture can support a new verdict.
Place a sentinel executable on the reader's search path and require zero calls.

## Check direct calls

Resolve reviewed caller and callee bindings against the same capture. A
trusted direct call is a witness against a matching ban. Only a complete
answer for the selected relation and scope can establish absence. Preserve
source location and direction. An outline, type reference or module
dependency alone cannot establish a call. No runtime reachability claim.

Compare an explicit call from pricing.total to pricing.price.quote with the
reverse query, a same-named symbol in a different module and a type-only
reference. Truncate the caller list and replace the dependency map with
an empty response. Neither can establish absence. For two distinct functions in one frozen package, remove only the call
and restore it. Require FAIL, PASS, FAIL. For PASS require both unique
function bindings in an unskipped outline and exact agreement between
direct callers and depth one of the full traversal. Reject missing,
inconsistent, ambiguous or partial coverage as UNKNOWN. Exclude self
edges from absence because the traversal marks the target visited first.
This claim covers only Blood's static calls relation.

## Verify named tests

Assess host-run type checks and named tests separately. The host must bind
the required test identities, observed outcomes and compiler to the same
source revision. A fresh execution is required for this first profile.
A passing aggregate without attributable results is insufficient. Preserve
failure and distinguish a refused run from an assertion failure.

Run the price example at 42, change the return value to 41 and restore 42.
Require the price assertion to pass, fail for the expected reason and pass
again. Compare with the unchanged greeting test. Remove just the price test,
reuse an old verdict and supply only a green type check. None can discharge
the test obligation. Use a named isolated run if aggregate JSON lacks detail.

## Coordinate acceptance

Expose the optional profile only after its supported relations and limits
are verified. Reuse existing Guard policy, package selection and trusted
acceptance. The skill must distinguish compiler observations from accepted
requirements. No automatic installation, additional worker or weaker check.

Use two dependent packages and one unrelated package. A forbidden call holds
the dependent package. An independent package remains eligible. Changing
the callee after approval invalidates dependent evidence. Restoring current
evidence permits acceptance once. Repeating the command cannot launch a
new worker. Compare Python, Rust and unprofiled runs without Blood installed.
