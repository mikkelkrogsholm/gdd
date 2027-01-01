# Blood support

Use `blood/0.1` for one self-contained [Blood](https://github.com/anomalyco/blood)
package. Compare the selected compiler's `--version` output with the Blood
`toolchains` list in `gdd capabilities`.

| Blood | Build | Store vintage |
| --- | --- | --- |
| [0.0.30](https://github.com/anomalyco/blood/releases/tag/v0.0.30) | a0f93d20 | 0a10e4f8 |
| [0.0.29](https://github.com/anomalyco/blood/releases/tag/v0.0.29) | 3a183ba2 | 0a10e4f8 |
| [0.0.28](https://github.com/anomalyco/blood/releases/tag/v0.0.28) | cfa97bf2 | b6a0044a |
| [0.0.27](https://github.com/anomalyco/blood/releases/tag/v0.0.27) | ec1d035d | b6a0044a |
| [0.0.26](https://github.com/anomalyco/blood/releases/tag/v0.0.26) | be87d287 | 33f2e756 |
| 0.0.25 | 39b35b9a | e480e909 |

Adjacent builds can share a store vintage. On upgrade, review the new binary,
update the compiler digest and contract hash, and collect fresh evidence.
GDD sets `BLOOD_TOOLCHAIN=local` for compiler subprocesses so the reviewed
`--compiler` takes precedence over checkout pins and environment overrides.
Check its identity with `BLOOD_TOOLCHAIN=local /path/to/blood --version`.
GDD records
the actual toolchain in each capture. GDD itself needs no Blood installation
to read an approved capture. See the [design graph](gdd-graph.md) and
[check plans](records.json). The roadmap baseline records the original plan.

## Choose a rule

Create a blocking targeted rule in GDD 0.3 that constrains an action.
Give it a whole-document contract reference to a normative input source
with format `application/json`. Pin its SHA-256 after replacing the compiler
placeholder below with the independently approved lowercase binary digest.

```json
{
  "format": "gdd-blood-policy/0.1",
  "implementation": "implementation.app",
  "compiler_sha256": "<64 hex digits>",
  "query": {"kind":"test","name":"pricing.price_is_correct"}
}
```

For type checking alone use `{"kind":"typecheck"}`. For a directed ban use
`{"kind":"ban_direct_call","caller":"pricing.total","file":"main.blood","callee":"pricing.price.quote"}`.
Use qualified names and a package-relative caller file. Keep each obligation separate.

## Capture and assess

Only the trusted host runs the compiler. Tests can execute project code.
Use an isolated, immutable copy, a reviewed toolchain and a frozen dependency
closure inside the package. External inputs, ambient configuration and
toolchain libraries are the host's responsibility. The observer hashes
all package files except the root Git metadata and checks the compiler
digest before and after execution. Keep the model and evidence outside
the package. Use a new output path on each run.

```sh
gdd capture-blood model.json --compiler "$(command -v blood)" --root pricing \
  --implementation implementation.app --scope rule.price --output capture.json
# Review the capture and pin its digest outside the candidate before use.
gdd check-code model.json --profile blood/0.1 --root pricing \
  --implementation implementation.app --scope rule.price --capture capture.json
```

Capture success records observations, including failed tests. The offline
reader checks the revision and the raw answers. It cannot authenticate
a forged capture. Keep the host receipt and selected capture together.
Exit 0 means PASS for the selected type check, fresh named test or direct ban.
Exit 1 reports an assertion failure or a matching direct call with a location.
Exit 2 means UNKNOWN, including stale inputs, refused tests and missing coverage.

### When a direct ban passes

For a frozen, single-package capture the host also collects
`map --outline` and `show --callers --all --kind calls CALLEE`.
Both endpoints must be distinct, uniquely identified functions in the
unskipped outline, with the caller in the reviewed file. GDD compares
the entire direct caller list to depth one of the full traversal. Both
must agree and omit the forbidden caller. A lone empty list, including
an older capture, leaves absence UNKNOWN.

[Blood's traversal](https://github.com/anomalyco/blood/blob/v0.0.30/compiler/drive/read/graph_map.blood#L189-L228)
visits the target first, so it cannot corroborate the absence of a self
edge. The [full graph path](https://github.com/anomalyco/blood/blob/v0.0.30/compiler/drive/read/graph_map.blood#L262-L273)
and the fast path share a compiler and its limitations. The result covers
static calls as Blood models them, including conservative candidates.
GDD checks the reported caller line against the current source bytes.
Contradictory traversals for the selected edge or a line beyond the end
of the source leave the rule UNKNOWN. An indirect path may still exist. This says nothing about runtime dispatch.

The real pricing fixture checks a direct edge, its removal, an indirect
replacement and restoration. Expected results are FAIL, PASS, PASS, FAIL.

For Guard, add the reader invocation to the mandatory behavior tests in
an existing package or Graphify policy. Include the package in the candidate
inventory. Guard blocks on any nonzero test exit. Keep the original report
to distinguish UNKNOWN from FAIL. In Focus the trusted host checks the
integrated candidate, holds the affected package on either outcome and
rechecks the complete inventory before acceptance. A capture is never a
PDD attestation by itself.

## Regression checks

Run `cargo test --locked -p gdd --test blood --test rust_guard_packages --test rust_focus`
for simulated captures, real Git candidates and simulated workers.
Run `BLOOD_BIN="$(command -v blood)" cargo test --locked -p gdd --test blood -- --ignored --exact real_pricing`
on the reviewed host to exercise the compiler, including the price mutation.

## Delivery order

| Package | Prerequisite | What must be demonstrated |
| --- | --- | --- |
| [Capture](claims.md#capture-a-revision) | None | A Rust reader consumes versioned host observations offline and detects stale inputs. |
| [Calls](claims.md#check-direct-calls) | Capture | A directed call violates a ban. Partial data cannot clear it. |
| [Tests](claims.md#verify-named-tests) | Capture | A named assertion fails on a controlled change and passes after restoration. |
| [Acceptance](claims.md#coordinate-acceptance) | Calls and tests | Guard, Focus and the skill respect current evidence and leave other projects usable. |

Calls and tests can proceed independently once the capture contract is
integrated. The [work request](request.json) is a planning template.
Replace its zero base revision with a host snapshot, review paths and
package limits, and regenerate the plan before any dispatch.

The separate [workspace](workspace.json) links the observer to the existing
[architecture](../architecture/README.md) and [execution](../execution/README.md)
graphs. Its declared links describe expected impact. They do not add Blood
as a dependency of the shipped CLI.

## First experiment to reproduce

With Blood 0.0.30 (a0f93d20), create a disposable package using
`blood new pricing`. Keep the generated greeting test. Add the following
function to a new file named `price.blood`.

```blood
namespace pricing.price
pub fn quote() -> u64 { 42 }
```

Append these declarations to `main.blood` in the existing namespace.

```blood
pub fn total() -> u64 { price.quote() }
test "price_is_correct" { assert total() == 42 }
```

Run from the package directory with a fresh compiler store outside it.

```sh
blood --db ../store --json check
blood --db ../store --json show --callers --kind calls pricing.price.quote
blood --db ../store --json map --deps
BLOOD_NO_VERDICT_CACHE=1 blood --db ../store --json test
```

The initial feasibility run found `pricing.total` as a direct caller.
The bare dependency query returned empty lists despite that call.
The two tests passed, changing 42 to 41 in the callee produced one failure,
and restoring 42 restored both passes. These observations motivate the
checks. They do not establish completeness, named evidence or stable JSON
across toolchains. Defer transitive reachability, effect analysis and formal
verification until their evidence contracts are defined separately.

## Check the design

From the repository root, use a fresh scratch directory.

```sh
m=verification/blood/gdd.json
scratch=$(mktemp -d)
gdd validate "$m"
gdd wiki "$m" --check
gdd gaps "$m" --check
gdd workspace build verification/blood/workspace.json --output "$scratch/index"
gdd workspace impact "$scratch/index" --scope architecture::action.capture --format text
gdd workflow plan "$m" --request verification/blood/request.json --output "$scratch/plan.json"
gdd pdd "$m" --scope action.accept --require-evidence --format text
```

Expect four obligations. The last command must return 2 (UNKNOWN) until
the trusted host has current execution evidence for all four.
