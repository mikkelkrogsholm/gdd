# Observer conformance

[Ideal graph](gdd-graph.md) · [Requirements](claims.md) · [PDD plans](records.json) · [Work request](request.json)

The frozen request is a template. Replace its zero base with a Focus snapshot
of the [complete inventory](../architecture/inventory.json) before planning.
The five packages are serialized. Use a new run for a changed plan.

## Rule decisions

All three readers use `observation::BanCoverage` for static bans. A stale
input or contradiction about the selected edge makes evidence unusable.
Partial coverage permits a current independent witness. Only complete
coverage can clear a ban. Coverage is relative to the selected relation.
Each adapter retains its own raw evidence, bindings and graph traversal.
Named test results and type checks are separate from absence.

| Profile | Unit and claim | Independent comparison | Outside the claim |
| --- | --- | --- | --- |
| Python | A direct or transitive path between components | CPython 3.12 AST on conditional and function-local imports, plus a clean control | Runtime execution and dynamic loaders |
| Rust | A continuous package path, direct or transitive | Offline Cargo tree on an unconditional aliased path dependency, absent, present and absent again | Optional dependencies, function calls and trait dispatch |
| Blood | One direct static edge between functions | Known source edits and a second caller traversal on Blood 0.0.25 through 0.0.28 | Runtime reachability and absence of self calls |

The Python fixture can join two files in one intermediate component.
The Rust fixture cannot join disconnected packages in the same component.
The Blood fixture replaces a direct call with an indirect one. The direct
ban clears even though a runtime path remains. Blood's two queries share
one compiler. Their agreement cannot detect a shared compiler defect.

On the review host, CPython 3.12.3, Cargo 1.101.0 and Blood 0.0.25 were
available. The rust-analyzer proxy reported no installed binary. No
Rust semantic call analysis was verified. Cargo metadata alone cannot
substitute for a compiler's call graph.

## Repeat the controls

Run from the repository root with a local, reviewed toolchain. The explicit
host tests execute Cargo, Python and Blood in disposable fixtures.

```sh
m=verification/observers/gdd.json
gdd validate "$m"
gdd wiki "$m" --check
gdd gaps "$m" --check
cargo test --locked --offline -p gdd --test observer_contract --test rust_observation \
  --test code_check --test rust_boundary_rules --test rust_packages --test blood \
  --test rust_guard_packages --test rust_init
BLOOD_BIN="$(command -v blood)" cargo test --locked --offline -p gdd \
  --test observer_tools --test rust_packages --test rust_layers --test blood -- --ignored
gdd pdd "$m" --scope action.discovery --require-evidence --format text
```

The last command must return UNKNOWN until the trusted host supplies
current records and context for all five plans. Use the complete inventory,
record tool versions and the approved Blood binary digest, verify every
named control in the process receipt and retain the evidence outside the
candidate. See [host verification](../../HOST.md). The repository ships
plans so a checkout cannot approve itself.
