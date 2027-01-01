# Changelog

Package versions identify distributed tools. GDD document formats, portable
view formats and renderers have independent versions.

## Unreleased

## 2.11.0 — January 1, 2027

The CLI, library, viewer, conformance runner and skill move to 2.11.0.
The draft standard stays at 0.3. Existing 0.2 models remain supported.

### Added

- Use `gdd pdd --format focus` to read related targets together. Shared
  plans appear once in detail while required checks retain their verdicts.
  Focus and the skill distinguish evidence gaps from permission to edit.

## 2.10.0 — January 1, 2027

The CLI, library, viewer, conformance runner and skill move to 2.10.0.
The draft standard stays at 0.3. Existing 0.2 models remain supported.

### Added

- Support [Blood 0.0.30 and 0.0.29](verification/blood/README.md) alongside
  0.0.25 through 0.0.28. Capture sets `BLOOD_TOOLCHAIN=local` so checkout
  pins and ambient toolchain selection cannot redirect the approved compiler.

## 2.9.0 — December 31, 2026

The CLI, library, viewer, conformance runner and skill move to 2.9.0.
The draft standard stays at 0.3. Existing 0.2 models remain supported.

### Added

- Support [Blood 0.0.28 and 0.0.27](verification/blood/README.md) in
  `capture-blood` and offline `check-code`. Both versions share a store
  vintage. GDD checks their distinct build identities and retains support
  for 0.0.25 and 0.0.26.

## 2.8.0 — December 29, 2026

The CLI, library, viewer, conformance runner and skill move to 2.8.0.
The draft standard stays at 0.3. Existing 0.2 models remain supported.

### Added

- List exact supported Blood toolchains in `gdd capabilities`.
- Support [Blood 0.0.26](verification/blood/README.md) alongside 0.0.25.
  Captures preserve the exact toolchain identity. Upgrades require a new
  approved compiler digest and fresh evidence.

## 2.7.0 — December 28, 2026

The CLI, library, viewer, conformance runner and skill move to 2.7.0.
The draft standard stays at 0.3. Existing 0.2 models remain supported.

### Added

- [Blood 0.0.25 support](verification/blood/README.md) with trusted
  `capture-blood` and offline `check-code --profile blood/0.1`. Verify
  type checks, fresh named tests and direct static call bans. An empty
  caller list alone cannot clear a ban.
- [Observer conformance](verification/observers/tools.md) with shared
  decisions and permanent counterexamples. `gdd capabilities` reports
  traversal units and reach for Python components, Rust workspace
  packages and Blood functions.
- [Trusted Cargo collection](verification/architecture/layers/README.md)
  with `capture-cargo --cargo`. A changed manifest or lock inventory
  during collection stops publication. External `--metadata` imports
  still require the host to verify freshness independently.

### Fixed

- A heading ordinal on a whole-document Python binding now leaves the
  affected mapping unresolved. Blood call checks reject impossible source
  lines and contradictory evidence about the selected edge.

## 2.6.0 — December 27, 2026

The CLI, library, viewer, conformance runner and skill move to 2.6.0.
The draft graph standard stays at 0.3. Existing 0.2 models remain supported.

### Added

- Enable [structured review](docs/focus.md#review-findings) per local Focus
  review command. Keep improvements and proposals in the receipt. Hold risks,
  malformed reviews and contract violations for resolution. Check
  `acceptance_current` before relying on a recorded acceptance.
- Trace architecture checks through fresh Cargo builds, exact test outcomes
  and retained review, chain and execution artifacts.

- Define a complete [verification inventory](HOST.md#verification-inventory)
  separately from each Focus assignment. Require fresh inputs for PDD,
  acceptance and subsequent status checks with the optional `gdd_inventory` key.
- [Check implementation coverage](docs/gaps.md#implementation-coverage)
  against the inputs used by workspace comparisons. GDD exercises the
  observer, branch identity and Graphify regressions on compiled copies.
- Check [Rust workspace boundaries](verification/architecture/layers/README.md)
  with reviewed Cargo metadata, pinned declaration bans and continuous
  package witnesses. The CLI can prepare a capture without running Cargo.
- Share typed, revision-bound facts across Python imports, Rust package
  declarations and reviewed Graphify observations. Keep existing import
  and alignment reports available.
- Select package bans in [Guard](docs/guard.md) with an approved external
  capture and reviewed manifest bindings. Package-only policies require
  no Graphify installation.
- Use `gdd focus brief` for one authorized dispatch in a host-supervised
  workflow. The command preserves the assigned base and required checks.
- Add the [architecture graph and independent controls](verification/architecture/README.md)
  to the verification workspace and portable skill.

### Fixed

- Stop Focus startup on changed verification inputs. Protect executable
  status in Guard and compare Unix execute bits in workspace bindings.
  Reinstall older policies with protected files after reviewing HEAD.
- Track consumers of shared verification code and independently pin
  mutation identities and their execution harness.
- Recheck the complete verification selection on Guard's materialized HEAD
  and bind Unix execute bits in code snapshots. Refresh inventory receipts
  generated with the previous policy digest.
- Verify private Focus copies before dispatch, retain empty selected roots
  and stop review on the first change to selected inputs.
- Check the reviewed Rust diff against both self-verification maps. Require
  a separate failure and successful restoration for each real mutation
  before writing architecture evidence.
- Recheck Guard when the branch, resolved task base, integration target
  or selected capture changes. A worker's pre-merge report no longer
  appears current on the integration branch.
- Pin the selected Git tree once for workspace reads. Staged Guard checks
  respect the active index while named repository reads ignore foreign
  Git settings.

## 2.5.0 — December 25, 2026

The CLI, library, viewer, conformance runner and portable skill ship
together. The graph standard remains draft 0.3 with explicit 0.2 support.
Before resuming an existing run, [verify its frozen plan](INSTALL.md).
Preserve the journal and review a new plan if the scoped packet changes.

### Added

- Follow one action through **Model**, **Verify** and **Coordinate** from
  the CLI, portable skill and native viewer. Inspect the effective profile,
  current evidence and existing work without starting a worker.
- Discover the built-in Python import observer and host-run checks via
  optional `code_observers` and `pdd` fields in `gdd capabilities`.
- Report [whole-plan completion risks](docs/focus.md#read-the-work-state)
  alongside the next Focus batch, including remaining attempts, reservation
  shortfalls and oversized briefs. The estimates use the current revision.
- Declare [isolated file snapshots](WORKFLOW.md) with `snapshot_reads`
  and provide a separate [implementation mandate](HOST.md#plan-dispatch-and-integrate)
  when checking approval-backed implementation questions during acceptance.

### Fixed

- Keep scoped questions and 0.3 check plans focused on the selected
  contracts. Retain trusted current failures alongside ambiguous historical
  receipts or missing historical snapshots.
- Continue independent workflow packages when a local prerequisite is
  withdrawn. Require ordering or explicit isolated file snapshots when
  a parallel reader overlaps a writer.
- Check delivery and policy bindings on approvals that resolve questions.
- Reserve workflow output before publication and identify committed
  revisions on delivery errors. Apply the same path and integration
  ownership checks to workflow and parallel plans.
- Carry trusted readiness decisions into Focus preview, preflight and
  execution. Separate captured package results from the action's strict
  PDD gate in the viewer.
- Report incomplete record anchors on the local graph page as broken
  during `gdd wiki --check`.

### Maintainer checks

- Separate CLI commands, bundle capture and viewer projection. Use typed
  workflow assignments and retain the existing plan and journal formats.
- Exercise bounded reads and complete impact across 500 synthetic Git
  repositories in the optional [workspace test](docs/workspaces.md#repeat-the-controls).

## 2.4.0 — December 20, 2026

The CLI, library, viewer, conformance runner and skill ship together.
Existing GDD models and workflow journals can be used without migration.
The file transport is an explicit choice in a reviewed Focus contract.

### Added

- Both Codex Focus routes can use `app-server-files` for approved text
  edits and independent host-run checks. Doctor, preview and preflight
  identify the file transport for servers with an unavailable Codex shell
  sandbox. [File transport](docs/focus.md#use-approved-file-edits-with-host-run-checks)
- The standalone skill guides agents through read-only monitoring and
  reviewed execution with the file transport. [Focus workflow](skills/gdd/SKILL.md#drive-development-with-focus)

### Fixed

- Show settled Focus accounting when the last package integrates and
  acceptance is pending, including when all allowed attempts have been used.
- Check that the Linux Codex sandbox can write in a disposable workspace
  and preserve an outside file before a shell-capable Codex transport
  reserves tokens. Doctor and preflight surface the host failure without model
  calls. [Preflight](docs/focus.md#reuse-the-local-host)

## 2.3.0 — December 20, 2026

The CLI, library, viewer, conformance runner and skill ship together.
Existing GDD models and workflow journals can be used without migration.
App Server and checkpoint retries are enabled in the reviewed run
contract and local host policy.

### Added

- Both Codex Focus routes can use App Server to interrupt the active turn
  when observed gross usage reaches its reservation. Record the cached,
  uncached and output counts separately. An interrupted turn may still
  need usage reconciliation. [Codex budgets](docs/focus.md#codex-budget-enforcement-and-accounting)
- The local Focus host can retry a stopped package once from an independently
  reviewed partial patch within the original allowance. Successors wait for
  ordinary verification and integration. [Continue a stopped package](docs/focus.md#continue-a-stopped-package)
- The standalone skill includes a development request and a runnable Focus
  preview. The local checks compare the bundled guide with its source and
  exercise its commands against the current CLI. [GDD skill](skills/gdd/SKILL.md#drive-development-with-focus)

### Fixed

- Require the Codex rollout guard for direct and Docker Codex Focus runs.
  Preflight checks support before reservations. Keep gross usage and the
  cached input, uncached input and output parts of a complete Codex receipt.
  Hold unknown usage after a native budget stop and preserve worker files
  for independent review. [Budget and recovery](docs/focus.md#codex-budget-enforcement-and-accounting)

## 2.2.0 — December 19, 2026

### Added

- Discover local Focus routes with `gdd focus doctor` and capabilities.
  Run Docker Agent with a guarded Codex CLI harness using its existing login.
  Review the selected worker route and configuration in preview and preflight.
- The portable skill guides agents through runtime discovery, a pinned workplan,
  preflight and independent verification. Existing models and workflow journals
  remain usable. [Focus guide](docs/focus.md) · [Pilot results](verification/execution/harness-pilot.md)

## 2.1.1 — December 19, 2026

### Fixed

- Resolve [Markdown heading selectors](docs/knowledge.md#use-a-design-section-in-a-screen-contract)
  in pinned screen design contracts, including DESIGN.md prose. Readiness
  reports missing and ambiguous headings. The file hash and existing graph
  format continue to identify the design source and its revision.

## 2.1.0 — December 19, 2026

This minor release adds optional focused execution and live progress
monitoring. Existing GDD 0.2 and 0.3 models and workflow journals can be
used without migration.

### Added

- [Focus](docs/focus.md) previews briefs from a frozen workplan and runs
  approved packages through Docker Agent or Codex CLI. The local host
  snapshots source files, checks startup inputs and independently reviews
  changes. An approved lead can add a missing prerequisite between existing
  packages and retry within the same allowance.
- [Live run monitoring](docs/work-overview.md) in the native viewer and
  `gdd work --watch` shows assignment, blockers, budget, integration and
  verification. Evidence guidance lives in the extended progress report
  and preserves the released Rust `WorkCheck` layout.
- The native viewer shares its light and dark themes across the graph,
  progress dashboard, workspace and save dialog. Graph targets can show
  current work status.

### Fixed

- Focus recovers interrupted workspace preparation and supports reviewed
  manual retries. Execution and monitoring reconcile the same dispatches
  against the token ledger. Missing usage stays reserved after a started
  process, and a confirmed launch failure settles at zero.
- Evidence authoring rejects superseded check plans and validates the host
  context with unique negative-control names. The decision proof host
  records the same Rust compiler version it uses to build the tests.
- Workspace JSON export rejects slices that exceed the detached reader's
  nesting limit. The source package carries the Focus evidence test used
  by its workspace bindings.

[Repository review and verification results](evidence/gdd-self/review-2026-12-19.md)

## 2.0.0 — December 17, 2026

This major release changes the public Rust workflow API. [Upgrade from 1.x](INSTALL.md#upgrade-from-1x)
without rewriting existing GDD 0.2 or 0.3 models.

- Add optional [verification profiles](docs/verification-profiles.md) for
  GDD 0.3. Set a project default and exact action overrides. Inspect levels
  in PDD, Guard and workflow packets. Require coverage per postcondition
  in records and acceptance. Flag lowered levels in model comparisons.
- Record a stopped attempt with `gdd workflow block` or the `block` event.
  Keep independent packages available, preserve the journal and require
  explicit review and a fresh attempt to resume. The work overview and
  native viewer surface the reason and the verification level.
- Rust consumers matching `PackagePhase` exhaustively must handle `Blocked`.
  [Update struct literals](docs/rust-migration.md#upgrade-a-rust-integration-from-1x)
  for PDD actions, package states and the work overview. Upgrade readers
  before using profiles or recording blocks in shared journals.

## 1.1.0 — December 17, 2026

This minor release upgrades the Rust CLI and library, native viewer,
conformance runner and portable agent skill. [Upgrade from 1.0](https://github.com/mikkelkrogsholm/gdd/blob/v1.1.0/INSTALL.md#upgrade-from-10)
without migrating GDD 0.2 or 0.3 models.

- Add opt-in [GDD Workspaces](docs/workspaces.md) for cross-repository
  dependency queries, product impact, revision comparison, bounded agent
  reads and native exploration. Open a published directory or a detached
  `.gddslice` in the viewer.
- Trace changes from rules, scenarios and test plans to affected products.
  Recheck changed endpoint pins, expose unresolved interfaces and withhold
  local assessments when bound files fall outside the checked snapshot.
  [Review the controls and limits](verification/workspaces/review.md).
- Add [GDD Guard](docs/guard.md) with checks for staged files and committed
  trees, reviewed graph rules, behavior tests, optional Git and Worktrunk
  hooks, agent packets and `workflow event --require-guard` for acceptance.
- Add GDPR, NIS2 and AI Act review catalogs alongside CRA. Discover the
  reviewed EU sources with `gdd capabilities`. Use [gdd law](docs/coverage.md#look-up-and-check-the-law)
  to save verified XML, read an individual provision and identify new
  consolidations or changed elements. Existing coverage checks remain offline.
- Show the selected check revision in PDD text reports. The JSON report
  and evidence gate keep their existing contracts.

Workspaces follows declared links and selected files. Rebuild indexes made
with development builds before relying on pin or binding checks. Guard
requires a trusted local policy and its selected tools. No hooks are
installed by a package upgrade.

## 1.0.0 — December 2026

The first stable Rust tool release includes the CLI, library, native viewer,
conformance runner and portable coding-agent skill. The graph standard stays
at draft 0.3. Existing 0.2 inputs retain explicit validation and replay.

**Moving from 0.8.0.** The Rust tools replace the Python distribution on
this branch. Use [the migration guide](docs/rust-migration.md) for library
integrations and [the historical tag](https://github.com/mikkelkrogsholm/gdd/releases/tag/v0.8.0)
to replay the Python wheel and HTML renderer. Save new native views as
`.gddview`. The old starter ZIP is available in the tagged Python tree.

- Discover the installed package with `gdd --version` and supported commands,
  graph formats and profiles with `gdd capabilities`.
- Start from one [agent guide](GDD.md) and a [self-contained skill](skills/gdd/SKILL.md).
  Carry the same graph across planning, code changes, rewrites and handoffs.
- Check the installed tools from a fresh recipient with 40 controls, including
  PDD, independent requirement catalogs and the difference between mapping
  and executed evidence. See [the release checks](RELEASING.md).

- Add optional [requirement profiles](docs/coverage.md) to the Rust CLI
  and library. `gdd coverage` supports local catalogs, an offline EU CRA
  manufacturer review, revision comparisons and separate thresholds for
  decisions, mapping and PDD evidence.

- Model GDD's own decision rules in [verification](verification/README.md).
  Share verdict, evidence, approval and write-conflict decisions between
  the production code and an optional Verus run. Challenge the results
  with isolated defects and separate Rust tests.

- Incorporate Proof-Driven Development into the method and agent guides.
  Inspect claim mappings and current evidence with `gdd pdd`. Enable the
  optional `verus` Cargo feature for a separate, single-file Rust host.
  The default CLI and existing validation profiles require no proof tool.

- Install the CLI and library from the Rust source checkout, build the desktop
  viewer with Cargo, and run the local conformance and distribution checks
  through `gdd-conformance`. The [Python v0.8.0 source](https://github.com/mikkelkrogsholm/gdd/tree/0dbb10b8c193f55c9777405de3f4ae22ac2d0825)
  remains available for its Python API, HTML viewer, wheel and historical checks.

- Add a standalone Rust tool to synchronize skill references from a checkout and
  verify their hashes in a copied skill directory.

- Restore the no-descriptor `gdd check-code` invocation using the shipped
  CPython 3.11.15 Linux aarch64 reference build. The optional
  `--python-runtime` flag selects a caller-supplied build descriptor.
- Add `gdd::host::execute_check` for version 0.1 receipts with the native
  producer's crate version, operating system and architecture.

## 0.8.0 — November 2, 2026

Package: `gdd-validator` 0.8.0, a GitHub development prerelease. Standard:
draft GDD 0.3 with full explicit 0.2 support. Viewer renderer: 0.4.0;
profile: `gdd-viewer-html/0.1`. No PyPI publication.

- Add offline viewer lenses for user journeys, components and domain data with
  canonical cross-perspective navigation and advisory gap inspection. Renderer
  0.4.0 emits `gdd-view/0.3` and `gdd-view-state/0.3`; prior renderer artifacts
  explicitly verify as UNKNOWN under this renderer, with historical evidence retained.

- Add the optional hashed `gdd.product` 0.1.0 extension and advisory
  `gdd perspectives` / Python projections for connected human journey, component
  and domain data views, with partial sketches and stable-ID refactoring examples.

- Complete the small graph-to-code tutorial with real Python tests, host-captured
  receipts and current evidence assessment; simplify first-use navigation and
  relocate historical working notes with preserved original provenance.

- Add `gdd diff` and `diff_models` for read-only comparison of declared model
  fields by stable ID, with JSON/text, explicit partial coverage and advisory
  structural weakening indicators.

- Add read-only `gdd status` and `gdd impact` with Python APIs, deterministic
  JSON/text projections and separate informative tool envelopes. Status composes
  existing assessments and explicit optional run state; impact explains declared
  reverse dependency consequences with witnesses, supporting context and current
  record pointers. Neither command edits models, dispatches work or grants trust.

- Add `gdd check-code` and the Python `check_code` API for explicit static
  Python import constraints, current binding records, shortest violating paths
  and conservative UNKNOWN coverage. A separate `gdd-code-observation/0.1`
  envelope preserves the existing report/evidence trust boundary. Include
  copied concert controls, independent conformance, CLI and installed checks.

- Make JSON/YAML loading independent of interpreter recursion thresholds with
  an explicit 256-container consumer limit. Greater depth remains UNKNOWN;
  the GDD format and historical executions are unchanged.
- Classify symlink loops consistently across Python versions while retaining
  missing-source UNKNOWN and bundle containment checks.
- Default Graphify proposal candidates to GDD 0.3; `--format gdd/0.2` retains
  the previous candidate contract and exact legacy fixture serialization.
  Proposals remain unaccepted sketches without invented boundary decisions.
- Name missing readiness fields and locate existing fields or their nearest
  existing parents, retaining diagnostic codes and aggregate results.
- Add a small executable planning tutorial and a local check entry point with
  focused, full, explicit interpreter-matrix and installed-wheel release modes.
- Remove the stale package version from the Graphify guide and synchronize
  the portable skill guidance.

- Replace the custom SVG physics/rendering engine with pinned Cytoscape.js 3.34.4
  and fCoSE 2.2.0. Layout runs within visual affinity regions, followed by
  deterministic packing, without the earlier 200-figure solver cutoff.
- Display numbered community names, transparent overlapping extent envelopes,
  shared-node color rings and a keyboard-accessible exact-member legend.
  Community extents are visual hints; explicit memberships remain authoritative.
- Preserve canonical graph payloads, directed relation bundles, folding, scope,
  inspector text and downloaded semantic manifests. Filtering retained figures
  preserves their positions; newly revealed figures reflow the layout.
- Keep one-file offline export with an embedded locked vendor bundle, complete
  third-party notices, restrictive CSP and no runtime build/CDN dependency.
- Extend browser checks for actual canvas interaction, overlapping community
  containment, readable headings, stable layouts and a bounded 300-node fixture.

- Preserve detailed FAIL/UNKNOWN diagnostics and unresolved exit statuses for
  product projections and viewer input; handle parser/projection capacity without
  tracebacks or partial output. Protect input and normative assets from output
  overwrites, preserve exact custom data, and keep projection order deterministic.
- Accept explicitly scoped global product rules without targets or invented
  entity links; retain explicit targeted-rule checks. Refresh current product and
  concert demos while preserving historical renderer artifacts and executions.
- Adopt full explicit GDD 0.2 validation and legacy replay throughout package
  0.x, independent contract versioning and documented Python verification policy.
  Installation remains Python 3.11+; each release records actual interpreter and
  platform coverage. Package 1.0 criteria remain under discussion, not adopted.

## 0.7.0 — October 14, 2026

- Package: `gdd-validator` 0.7.0. Standard: draft GDD 0.3, with explicit 0.2
  compatibility. Viewer renderer: 0.2.0.
- Add safe `gdd init PATH --project-id ID --title TITLE` scaffolding. A new
  project is structurally valid and remains unready until its scope is refined.
- Include starter templates and a self-contained GDD agent skill in the wheel,
  with a synchronization check for copied reference guidance.
- Document source and local-wheel installation, agent-skill installation,
  fresh-project and existing-code entry paths, and optional browser dependencies.
- Document local Python 3.11/3.12, core, conformance, installed-wheel and optional
  Chromium checks. Remove the initial GitHub Actions workflow following the
  maintainer's decision to keep verification local.
- Extend installed-wheel verification with source/module/console parity,
  current and legacy CLI checks, actual legacy replay and no-overwrite controls.
- Add opt-in host helpers for actual code snapshots, command receipts and
  checked-binding records, with explicit execution and trust responsibilities.
- Curate the concert reference and preserve its complete original subtree in a
  byte-indexed, verified recovery archive.
- Record the maintainer-selected MIT license in LICENSE and package metadata.
- Establish the first annotated package tag, contribution/fork/PR guidance,
  GitHub issue and pull-request templates, and manual release instructions.

Local repository preparation is complete; actual independent journeys and
verification are recorded in [the readiness review](evidence/repository-readiness.md).
This is the first tagged GitHub development release. The package has not been
published to a registry.

## 0.6.0 — inspected baseline

- Introduce GDD 0.3 design boundaries, component and entity contracts,
  communities and advisory design review, alongside explicit GDD 0.2 support.
- Add boundary derivation, workflow checks and installed legacy replay controls.
- Use viewer renderer 0.2.0 for both GDD 0.2 and 0.3 models.

This is a summary of the baseline package scope, not a reconstructed publication
history. Preserved execution evidence retains its original revisions and Git
identity.
