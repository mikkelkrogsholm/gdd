# Can GDD's core depend on its viewer?

Run this check on a frozen checkout of the GDD repository. The CLI must
remain usable without the native viewer. The [rule](gdd.json) forbids a
chain of declared normal, unconditional, non-optional workspace path
dependencies from the core to the viewer. The [policy](boundary.json)
names the two components and the direction. The [ledger](records.json)
associates the five member manifests with three components and describes
the separate PDD check.

## Capture on a trusted host

From the GDD repository root, choose a fresh directory outside the
workspace. Review the Cargo version, the workspace and the metadata before
trusting the capture. Only the host runs Cargo. Keep the workspace frozen
between collecting metadata, sealing the manifest inventory and checking
it. A digest cannot show that the producer told the truth.

```sh
set -eu
out=$(mktemp -d)
model=verification/architecture/layers/gdd.json
gdd capture-cargo --root . --cargo "$(command -v cargo)" --output "$out/capture.json"
gdd check-code "$model" --root . --implementation implementation.gdd \
  --scope rule.headless --profile rust-package-declarations/0.1 \
  --capture "$out/capture.json"
gdd pdd "$model" --scope action.check --format text
```

The host compares the workspace manifests and lock before and after Cargo
runs offline with `--locked --format-version 1 --no-deps`. A changed
inventory aborts capture. Keep the checkout immutable throughout. Equal
endpoints cannot exclude a transient edit followed by restoration.
External `--metadata` with `--cargo-version` remains available for reviewed
host output. It cannot detect metadata collected before a manifest change.
Never pair old metadata with a fresh inventory.

The expected result is PASS. Both the viewer and conformance checker
declare the core. The core declares neither. The independent PDD evidence
remains UNKNOWN until the host runs the controls and records its results.
The capture contains absolute producer paths and raw Cargo metadata.
Review it before sharing.

## Reuse the check

1. Choose a blocking, targeted architecture rule and its verification
   method. Pin one normative `application/json` policy by byte SHA-256
   with purpose `contract` and a whole-document selector. Keep the policy
   out of the core import constraint. Match project, rule and component IDs.
2. Select `direct` for one edge or `transitive` for a positive-length path.
   Give each relevant member one current implementation binding using
   its literal manifest path relative to the workspace root. After
   changing the model or the policy pin, refresh the spec revision on
   the bindings and check plan. Review any change in mapping.
3. Reproduce the capture in an approved frozen workspace. Pin the capture
   independently and compare it with the candidate. Keep every Cargo.toml
   file and the root Cargo.lock. The observer skips .git and target
   directories and rejects symbolic links. A changed lock, ambiguous
   mapping or missing member can leave a claim UNKNOWN. Both FAIL and
   UNKNOWN block a required check.
4. Reverse this example's rule in a disposable copy and renew its policy
   pin and model references. Expect FAIL with a viewer-to-core witness.
   Change just the lockfile with the previous capture. Expect UNKNOWN.

The profile does not select a feature set or target, run builds, inspect
imports, resolve traits or observe calls. Use [Graphify alignment](../../../docs/alignment.md)
for reviewed external observations and trusted host checks for behavior.
See [Guard](../../../docs/guard.md) to require this policy before integration.
