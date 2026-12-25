# Contributing

Contributions are welcome: documentation, reproducible bug reports, conformance
cases, viewer improvements, adapter profiles and proposals for the method or
standard. You do not need to build a whole application to help.

## Choose a contribution

Search [existing issues](https://github.com/mikkelkrogsholm/gdd/issues) first.
Use the bug-report form for unexpected behavior, or the proposal form to explain
a workflow that GDD should support. Questions and small documentation fixes are
welcome too. For a larger feature or standard change, open an issue before
implementing it so we can agree on scope and compatibility.

Start with [README.md](README.md) and the complete [tutorial](docs/tutorial.md).
Keep changes bounded to a concrete user journey, validator defect or documented
contract. A small bug report should identify the input, command, actual result
and expected behavior; preserve diagnostic codes and include a minimal fixture
when possible. Do not include credentials or private source material.

Install the source using [INSTALL.md](INSTALL.md). The repository prose is
English, including comments, examples, generated visuals and evidence summaries.
Proper names, identifiers and intentional Unicode test data keep their technical
meaning. Prefer Markdown, JSON, YAML, JSONL, CSV or HTML for new deliverables.

## Repository map

| What you need | Where it lives |
| --- | --- |
| User journeys and working examples | The [tutorial](docs/tutorial.md), [task guides](README.md#read-contribute-and-extend) and [examples](examples/README.md) |
| CLI entry points and Rust API | [Command definitions in `src/main.rs`](src/main.rs), [command modules](src/cli), and [library exports](src/lib.rs) |
| Model, workflow and evidence | [Model validation and decisions](src/model.rs), [input and bundle loading](src/bundle.rs), and [the verified decision kernel](src/decision.rs) |
| Focus, progress and cross-repository work | [Focus controller and adapters](src/focus), [work reports](src/work_overview.rs), [workspace index](src/workspace), and [native viewer](crates/viewer) |
| File formats and conformance | [Specification](SPEC.md), [schemas](schemas/README.md), [named fixtures](conformance/README.md), and [integration tests](tests) |
| GDD's own design and evidence | [Self-models and PDD plans](verification/README.md), the [workspace registry](verification/workspace.json) and [retained evidence](evidence/README.md) |
| Getting started and organizing the Rust code | [Worklist, results and repeatable checks](docs/proposals/gdd-worklist.md) |
| Portable agent skill | [Skill instructions](skills/gdd/SKILL.md) and [generated references](skills/gdd/references/catalog.md). Change the source documents and regenerate these copies. |
| Earlier designs and releases | [Design history](docs/history/README.md), [experimental branches and archives](archive/experiments/README.md), and the [changelog](CHANGELOG.md). Retained redirects preserve citations. |

## Make a pull request

Fork the repository on GitHub, then clone your fork. Replace `YOUR-USERNAME`
below with your account name:

```sh
git clone https://github.com/YOUR-USERNAME/gdd.git
cd gdd
git remote add upstream https://github.com/mikkelkrogsholm/gdd.git
git switch -c contribution/my-change
```

Make one focused change, run the relevant local checks, and commit it with a
message describing the result. Push your branch to your fork and open a pull
request against this repository's `main` branch. Use the PR template to describe
the problem, behavior after the change, actual checks and any revision/evidence
impact. Link the issue when one exists.

Small fixes can go directly to a PR. Add a regression case for a behavior change;
documentation-only changes need link/command checks rather than new unit tests.
Include a meaningful negative or UNKNOWN case when changing a validator rule.
Do not add GitHub CI as part of your contribution: checks are intentionally local.

Keep discussion respectful and concrete. The maintainer reviews contributions;
review may request a smaller scope, clarification or more evidence. No CLA or
special commit-signing requirement is imposed. AI-assisted contributions are
welcome; contributors remain responsible for understanding and verifying them.

## Check a change

Run the local Rust checks from a source checkout with Cargo, rustfmt and Clippy
installed. Use quick mode while iterating and the full command to verify the
workspace and standalone skill together.

```sh
cargo run --locked -p gdd-conformance -- local-check --quick
cargo run --locked -p gdd-conformance -- local-check --output ../gdd-check
cargo run --locked -p gdd-conformance -- local-check --release --output ../gdd-native-release
```

Quick mode runs the scoped readiness and view CLI integration targets, the
headless native viewer frame tests, the bundled Focus preview regression and
both standalone skill asset checks (`sync --check` and `verify`).
Full mode checks formatting in both workspaces,
builds the workspace binaries, runs the workspace and standalone skill tests,
runs Clippy on all targets and features with warnings as errors, checks the
skill assets, and executes the nine named conformance suites. Each suite writes
its own JSON receipt.

Release mode runs every full check, then uses `cargo install --locked --path`
to install optimized builds of `gdd`, `gdd-viewer` and `gdd-conformance`
under the output directory's `install/` prefix. From outside the checkout it
runs the 40 installed CLI controls with the workspace-built `gdd` as their
reference, checks that the installed viewer loads and prints `--help` headlessly,
and runs the installed quote workflow demo through its failing baseline and
accepted repair. It retains the `gdd`, `gdd-tutorial-add` and `gdd-concert`
source archives and records their paths and SHA-256 digests in `summary.json`.
From fresh extractions outside the checkout it runs the locked root tests and
the opt-in tutorial test with a fresh build directory. The tutorial exercises
the checker, evidence review, scoped validation and source drift.
The release check then runs the same ten concert requirements against both
reservation policies. Phase A must produce the eight expected assertion
mismatches and two passes (Cargo exit 101). Phase B must pass all ten (exit 0).
Choose either `--quick` or `--release` for a non-default mode.

The command prints its new output directory and stops at the first failed
step. It saves separate stdout and stderr logs, plus a `summary.json` with
commands, working directory, host and toolchain, timings and exit status.
Omit `--output` to keep the results in a fresh system temporary directory.
Use `--checkout PATH` **before** `local-check` to build and test another
checkout. Relative output and `CARGO_TARGET_DIR` paths are resolved from the
directory where you start the runner. Builds default to the selected checkout's
`target/`. See [native distribution evidence](RELEASING.md#verify-the-native-distribution-locally)
for the source packages, installed binaries, verifier receipt and workflow journal.

### Individual Rust checks

Run the Rust in-memory Python import observer tests with
`cargo test --locked -p gdd --lib python_imports`. Its [Rust module](src/python_imports/mod.rs)
documents the target grammars, runtime module input and supported source encodings.

Run native tests with `cargo test --locked --workspace`. To execute the
[58 standard cases](conformance/README.md#standard-validator) and save their
full Rust validation reports in a new file, run
`cargo run --offline --locked -p gdd-conformance -- standard --output standard-run.json`.

To run the 20 named
Graphify adapter cases and keep their full Rust import reports, use
`cargo run --locked -p gdd-conformance -- graphify --output graphify-run.json`.
The suite and its precision expectation are documented in
[Conformance cases](conformance/README.md#graphify-adapter).

Run the 16 [native visualization artifact cases](conformance/README.md#visualization)
with `cargo run --offline --locked -p gdd-conformance -- visualization --output native-view-run.json`.

Run the 28 [native code observation cases](conformance/README.md#code-observation)
with `cargo run --offline --locked -p gdd-conformance -- code --output native-code-run.json`.

Run the 13 [native project status cases](conformance/README.md#project-status)
with `cargo run --offline --locked -p gdd-conformance -- status --output native-status-run.json`.

Run the 17 [native impact cases](conformance/README.md#declared-model-impact)
with `cargo run --offline --locked -p gdd-conformance -- impact --output native-impact-run.json`.

Run the 16 [native model diff cases](conformance/README.md#stable-identity-model-diff)
with `cargo run --offline --locked -p gdd-conformance -- diff --output native-diff-run.json`.

Run the 32 [native design boundary and review cases](conformance/README.md#gdd-03-boundaries-and-design-principles)
with `cargo run --offline --locked -p gdd-conformance -- design --output native-design-run.json`.
Use a new file path for each receipt.

To exercise a separately installed native CLI, run the
[40 installed CLI controls](conformance/README.md#installed-native-cli).

### Browser checks

To exercise the Rust concert app in Chromium, install a matching ChromeDriver
and run the following command from the repository root. The [concert app guide](examples/concert-app/README.md#run-the-native-concert-app)
describes the browser setup and coverage.

```sh
cargo test --locked -p gdd-concert --test browser -- --ignored
```

### Reproduce a Python check

The [v0.8.0 checkout](https://github.com/mikkelkrogsholm/gdd/tree/0dbb10b8c193f55c9777405de3f4ae22ac2d0825) contains the released Python tool,
test suite, wheel builder and HTML browser harness. Follow the
[pinned installation](INSTALL.md#install-from-source) and use the
[contributor commands from that revision](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/CONTRIBUTING.md).
For the intermediate Python packaging, synchronization and tests, see
[recovering migration sources](docs/rust-migration.md#recover-the-python-sources).

Keep tests focused on observable behavior and meaningful failure controls.
Use FAIL for a demonstrated violation and UNKNOWN for missing or unsupported
evidence. A passing schema check does not establish implementation quality,
operational authority or acceptance of a change.

## Preserve revisions and evidence

Changing model or normative asset bytes changes their revisions. Update current
snapshots and record references, regenerate affected derived artifacts and run
the relevant conformance checks. Keep original execution evidence tied to its
original Git state. Mark translations and reconstructed captures explicitly;
do not present them as new executions. [evidence/README.md](evidence/README.md)
describes the provenance policy.

The standalone skill contains synchronized reference copies. After changing
authoritative guidance, regenerate the skill, review the changes and run its
standalone tests. Run these commands from the repository root so Cargo builds
in the checkout's `target/` directory.

```sh
cargo run --locked --target-dir target --manifest-path skills/gdd/scripts/Cargo.toml -- sync
cargo run --locked --target-dir target --manifest-path skills/gdd/scripts/Cargo.toml -- sync --check
cargo test --locked --target-dir target --manifest-path skills/gdd/scripts/Cargo.toml
cargo test --locked -p gdd --test rust_focus the_portable_skill_preview_matches_the_current_cli
```

Use `--root PATH` for a different checkout. The index retains its source URL
and Git base unless supplied with `--repository URL` or `--git-base-revision REV`.
The hashes describe the actual working-tree bytes. Run `verify skills/gdd` with the same Cargo command to check the installed-file hashes.
The Focus regression runs the bundled guide's verify, create and preview
commands against the current CLI on an isolated copy. It requires the
documented route and dependency order with zero dispatches. The full local
release check runs it with the other workspace tests.

## Versions and releases

Explain the concrete problem, resulting behavior and validation in the pull
request. Include reproducible commands and material limits; a screenshot or
worker's PASS statement alone is insufficient evidence. Keep unrelated user
changes and historical fixtures intact.

[RELEASING.md](RELEASING.md) defines the active version, compatibility, tag,
local release-check and publication rules. Its linked policy proposal records
pending decisions without changing today's support. Describe user-visible
changes in [CHANGELOG.md](CHANGELOG.md)'s Unreleased section; the maintainer
assigns the release version.

The maintainer selected the [MIT License](LICENSE) for GDD's code and associated
documentation. Contributions are accepted under that license; preserve existing
third-party notices and provenance. Registry publication requires a separate
maintainer decision.
