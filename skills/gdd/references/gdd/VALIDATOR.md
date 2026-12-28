# GDD validator for GDD 0.2 and 0.3

The validator loads version-dispatched GDD 0.2 and 0.3, checks the model, and assesses the structural readiness of a selected scope. It has a Rust API and CLI and writes reports in `gdd-report/0.2`. Pseudocode, extension code, and application tests are not executed.

Start with the [graph-to-code tutorial](docs/tutorial.md) for a complete worked
example, or [INSTALL.md](INSTALL.md) for setup. This page is the command and API
reference. The [validation standard](standard/VALIDATION.md) defines model,
readiness, authorization and implementation assessments; [HOST.md](HOST.md)
explains how actual checks become trusted evidence.

Install the native `gdd` CLI with [Cargo](INSTALL.md#install-the-rust-cli-and-viewer), then run the following commands from the checkout.

```sh
gdd validate examples/concert.gdd.yaml
gdd validate examples/concert.gdd.yaml --profile readiness --scope action.reserve
gdd validate examples/concert.gdd.yaml --profile readiness --scope screen.reserve
gdd validate examples/concert.gdd.yaml --profile records
gdd validate examples/concert.gdd.yaml --profile records --activity implementation --scope action.reserve
```

The five validations yield model-PASS, backend-readiness-PASS, screen-readiness-FAIL, implementation-UNKNOWN, and authorization-UNRESOLVED, respectively. The screen's missing design source is also retained as UNKNOWN. Records contain plans, not executed application evidence.

Repeat `--scope` and `--profile` for multiple selections. `--output report.json` saves the report in a new file; existing files are not overwritten. Validation exit 0 means all reported requested checks are PASS/GRANTED; 1 means at least one FAIL/DENIED; 2 means UNKNOWN/UNRESOLVED without a known failure. In Rust, `report.result("readiness")` aggregates the readiness checks with FAIL before UNKNOWN before PASS.

## Discover the installed CLI

`gdd --version` prints the package version. `gdd capabilities` emits
[`gdd-capabilities/1`](schemas/capabilities.schema.json) as JSON without
reading a project, running checks or connecting to a service. Inspect
`commands` for top-level commands, `model_formats` for accepted inputs,
`default_model_format` for new drafts, `graphify_profiles` for importer
profiles and `coverage_profiles` for built-in requirement catalogs. Each catalog
lists its ID, version and question count. Built-in EU catalogs also identify
the reviewed CELEX number, source page, XML archive and file digest.
Local catalogs stay project-specific.

The optional [GDD Guard](docs/guard.md) is a host command. It executes reviewed
checks in temporary Git snapshots. Standard validation and Graphify alignment
remain read-only assessments. A guard report is separate from authorization.

Use names as keys. Order is unspecified and readers should ignore extra fields.
For flags, run `gdd COMMAND --help`. A capability describes the CLI binary.
The availability of external checkers, agent permissions and evidence for a
specific project must be established separately.

## Compare a project to a requirement profile

`gdd coverage MODEL --profile PROFILE [--assessment FILE]` inspects
the whole selected catalog. `--init` creates a new undecided assessment.
`--diff` compares its baseline to the current catalog and traces affected
actions. Choose `--check`, `--require-mapping` or `--require-evidence` to
enforce progressively stronger checks. The command accepts the PDD host
options below. See [coverage](docs/coverage.md) for output, exit codes,
trust boundaries and catalog scope. Select `eu-cra`, `eu-gdpr`, `eu-nis2`,
`eu-ai-act` or a local profile file.

## Read and compare official sources

`gdd law fetch PROFILE --output FILE` saves a verified English FORMEX source.
`gdd law show PROFILE ID [--xml FILE] [--format text|xml|json]` reads a
reviewed provision. `gdd law check [PROFILE] [--format text|json] [--output FILE]`
checks one or all built-in EU sources. With a profile and `--xml FILE`,
it compares only the supplied file. Without a local XML file these commands
contact the EU Publications Office. See the [schema](schemas/law.schema.json)
and [source checks](docs/coverage.md#look-up-and-check-the-law) for the exit
codes and the limits of change detection.

## Inspect proof obligations

`gdd pdd MODEL --scope ID [--format json|text] [--output FILE]` derives a
language-neutral plan. Add `--host-context FILE` for trusted evidence and
`--code-root DIR --file PATH` for a fresh snapshot. Repeat `--file` as needed.
Planning mode reports gaps without failing a valid planning request.
`--require-evidence` also requires mapped target postconditions, declared
methods, scoped readiness and current passing checks. This extra project
gate leaves `validate` unchanged. See [PDD](docs/pdd.md) for the annotation,
API example and exit codes.

## Read status and potential change consequences

```sh
gdd status model.gdd.yaml --scope action.reserve --format text
gdd impact model.gdd.yaml --scope action.reserve --format text
```

`status` composes existing assessments and optional explicitly selected workflow
state; it keeps model validity, scoped readiness, authorization and implementation
evidence separate. Next actions trace to diagnostics or absent inputs. `impact`
explains declared potential callers/dependents with directional witnesses and
keeps supporting context distinct from write ownership. Both are read-only and
JSON-first; text is an optional projection of the same result. Their local tool
contracts are `gdd-status/0.1` and `gdd-impact/0.1`, not core report profiles.
See [inspection, exact coverage and exit policies](docs/inspection.md).

To review an actual model change, use `gdd diff BASE HEAD --format text`.
It compares loaded declarations by stable IDs, separates byte revisions from
structural changes and flags possible weakening for review. Incomplete inputs
stay visible and cannot establish absence-based deletions. The separate local
contract is `gdd-model-diff/0.1`; see [model comparison](docs/model-diff.md).

## Follow a dependency across projects

The optional [workspace commands](docs/workspaces.md) publish an index of
independently versioned graphs. Read `overview` or `find` before requesting a
scoped `query` or `impact`. Use `compare` to reassess the captured inputs of
each action across two publications. An exit of 2 marks incomplete coverage.
An exit of 0 can still carry changed inputs or unknown local evidence. Existing
model validation, authorization and evidence gates stay local to each project.

## Create a draft project

`gdd init PATH --project-id project.example --title "Example"` creates
`gdd.json`, `SOURCES.md` and empty `records.json` in a new directory whose parent
already exists. It validates before publishing and refuses existing files,
directories and destination symlinks. Repeated initialization exits 1 and
preserves the original bytes.

Successful initialization exits 0 and emits a `gdd-init/0.1` receipt with the
manifest path and actual draft revision. Its model is PASS and readiness is
deliberately FAIL: unresolved scope and missing contracts still need refinement.
The starter supplies no workflow mandate, accepted input or execution evidence.
See [installation and skill setup](INSTALL.md).

## Supported checks

The JSON/YAML consumer accepts at most 256 nested containers, counting a root
mapping or sequence as one. Greater depth yields `FORMAT_UNSUPPORTED`/UNKNOWN. This is a consumer
resource limit, not a declaration that deeper GDD documents are invalid.
Symlink loops are invalid local paths (FAIL); genuinely missing inputs remain
unavailable (UNKNOWN). See [consumer input limits](docs/consumer-input-limits.md).

| Profile/operation | Implemented |
| --- | --- |
| init | Valid, explicitly unready GDD 0.3 draft; exclusive publication with no overwrite or seeded authority |
| representation | YAML 1.2 with JSON scalars and JSON; safe built-in tags; no custom tags, anchors, aliases, merge keys, duplicate keys, invalid Unicode, or infinite numbers; local schemas and loading within the bundle root, including symlinks |
| model | Directed multigraph without edge collapse; identities/references, endpoints, ownership, refinement/realization, machines, abstract types, source lineage, and declarative extensions |
| readiness | Fixed-point closure; contracts, interfaces/data, five risk assessments, error outcomes, scenarios, applicable rules, scoped questions, and normative local contract/design sources |
| records | Project/ID/supersession checks; current check plans, immutable check hash, scope, revision matching, bindings, environment, and host-verified evidence; authorization against separately trusted host input |
| context | Candidate package compared with authoritative closure, including edge IDs, sources/lineage, questions, and extensions; structural readiness also runs |
| parallel | Separate plan assessment of completeness declarations, base, locked contracts, read/write files, declared isolation, integration owner/checks, and serialization |
| import.graphify | [The Graphify adapter](GRAPHIFY.md) validates the persisted graph schema or a selected historical profile, raw integrity, multiedges, references, direction, and observation projection. Unsupported schemas and unclear direction yield UNKNOWN |
| visualization | [Offline renderer](VIEWER.md); `--view FILE` checks the exact artifact/profile against the current model revision. Without input/with an unknown profile: UNKNOWN |
| capture-blood | Run a pinned Blood compiler on a trusted isolated host. Named tests can execute project code. |
| capture-cargo | Collect and seal on a trusted host with `--cargo`, or import independently verified external metadata. |
| check-code | Check [static Python imports](docs/python-imports.md), [Rust package declarations](verification/architecture/layers/README.md) or [Blood observations](verification/blood/README.md) against reviewed contracts. |

Extensions use exact manifest versions and byte hashes. The generic declarative Draft 2020-12 profile checks `data_schema`, endpoints, and context/dependency/effect, including targets of active local schema references. There is no implicit substitutability with core kinds. Custom implementation readiness requires a separate profile and therefore yields UNKNOWN. Remote schema references are never fetched. Schema/data depth exceeding the runtime validator's capacity yields UNKNOWN. `--unsupported-extension example.sensors` makes missing consumer support explicit.

The Rust validator preserves finite numeric literals and compares model bounds
with exact arithmetic within its 10,000-digit budget. Unsupported comparisons
yield `FORMAT_UNSUPPORTED`/UNKNOWN. Unquoted NaN and Infinity literals yield
FAIL. See [numeric validation differences](docs/rust-migration.md#numeric-validation-differences)
for examples and the Python v0.8.0 behavior.

Declared imports edges are checked against architecture constraints in the model. A direct prohibition applies to the specific edge; a transitive prohibition applies to nonempty import paths, including cycles. A contradiction yields CONSTRAINT_INVALID. This proves no actual import relationships in the implementation and does not turn the graph into a complete allowlist.

Readiness scopes are implementation targets: component, entity, action, screen, or machine. Rule/scenario/community cannot alone constitute an implementation-ready scope. An empty ordinary readiness scope assesses all targets, including custom nodes with unknown readiness semantics. A child includes ancestors and necessary contracts; a parent scope includes its decomposed children. Distant rules can expand read context. Communities or hop counts do not limit obligations.

An action's owner or a common targeted rule alone does not pull sibling
actions into the question gate. Direct dependencies, global rules and
scenarios shared with the selected action still apply. See the
[context rules](standard/AGENT-PROTOCOL.md).

## Observe Rust package declarations

Prefer `gdd capture-cargo --root . --cargo "$(command -v cargo)" --output capture.json`
on a trusted frozen host. This compares the manifest and lock inventory
before and after collection. Manual `--metadata` import cannot detect changes
between producing the input and handing it to GDD.

Select `rust-package-declarations/0.1` with an explicit rule scope and an
approved `--capture`. Use a targeted architecture rule referencing one
digest-pinned policy file. A ban follows actual package IDs and returns
a continuous witness for a violation. Passing this check establishes only
the selected declaration boundary. Missing inputs leave it UNKNOWN.
See the [working example](verification/architecture/layers/README.md)
for the trusted capture steps and the limit on supported dependency kinds.

## Assess Blood observations

Select `blood/0.1` with one targeted rule and a reviewed capture from
`gdd capture-blood`. The reader checks the package inventory offline.
A named test requires a fresh individual result. A direct call can violate
a ban. PASS for absence requires unique distinct functions, an unskipped
outline and matching direct and full traversal results within one package.
An empty list alone stays UNKNOWN. See the [policy format
and host workflow](verification/blood/README.md).

## Observe actual Python import relationships

Contracts and PDD work across languages. Use `gdd capabilities` to discover
the optional `pdd` and `code_observers` fields. The latter lists built-in
observers, their applicable language, supported grammars and target options.
For a Rust project use `gdd pdd MODEL --scope ID` to locate the required
checks and ask the trusted host to run the approved Rust tests. A successful
test run still needs current evidence for a strict assessment.

```sh
gdd check-code model.gdd.yaml --root src --implementation implementation.main --profile python-imports/0.1 --records current.records.json --scope rule.api_boundary --output new-observation.json
```

This separate operation reads current binding records, inventories Python source
and compares static imports with explicit direct/transitive architecture rules.
The default target is the shipped CPython 3.11.15 Linux aarch64 reference
build. Supply `--python-runtime target-runtime.json` to analyze another build.
It reports shortest violating paths, exact source positions, incomplete coverage
and advisory unclaimed/undeclared code. The required profile and root define the
bounded interpretation; unsupported/dynamic input stays UNKNOWN. Missing model
imports edges are not prohibitions. No project modules or pseudocode are executed.

The output is `gdd-code-observation/0.1`, not a new `gdd-report/0.2` profile or
trusted implementation evidence. It records actual bytes and binding digests;
the existing host boundary still governs execution evidence and acceptance.
See [Python profile, mappings and limitations](docs/python-imports.md) and the
informative [output schema](schemas/code-observation.schema.json).

## Revisions and work packages

Readiness diagnostics name missing contract, behavior, boundary and interface
details in stable order. Locations identify an existing field or its nearest
existing parent in the owning document, including included fragments. The
messages describe obligations; they do not fill in contract content. The
[tutorial](docs/tutorial.md) demonstrates the refinement loop.

```sh
gdd snapshot examples/concert.gdd.yaml --output snapshot.json
gdd context examples/concert.gdd.yaml --scope action.reserve --output context.json
gdd validate examples/concert.gdd.yaml --profile readiness --package context.json
gdd validate examples/concert.gdd.yaml --profile readiness --parallel-plan plan.json
```

A snapshot uses raw bytes, normalized asset paths, and the standard's SHA-256 profile. Records, reports, and the snapshot file itself are excluded. Errors in a record file do not change the computable model revision. Missing normative model assets yield an unknown revision. Historical record targets are never rebound to the current model; this version does not load historical snapshots, and dependent checks become UNKNOWN.

With unresolved global validation, `snapshot` and `context` emit a diagnostic
report rather than a reading artifact. Inspect its `format` and assessment
dimensions. Current scoped workflow gates can pass independently of unrelated
historical UNKNOWN results. [HOST.md](HOST.md) explains preserving frozen
revision bundles and reading artifacts without rebinding historical claims.

`context` emits an ID manifest with `format: gdd-context/0.2`, `spec_revision`, `scope`, `nodes`, `edges`, `sources`, `questions`, and `extensions`. It points to complete contracts in the original bundle. It is the context part of a work package; deliverables and the concrete agent task still need to be specified by the orchestrator.

The parallel plan's tool format is `gdd-parallel-plan/0.2`. Each package has `id`, `scope`, `base_revision`, `write_resources`, `read_resources`, `locked_contracts`, `workspace`, and `integration_plan`. The top level has `packages`, `serialized` with `[before, after]` pairs, and `integration: {owner, checks}`. Missing plan obligations yield UNKNOWN. Exact POSIX file paths are normalized before overlap checking; a terminal `/`, `.`, or `..` owns the directory's subtree. Globs do not prove disjointness. Declared workspace isolation is a structural claim that the orchestrator must establish. Plan-PASS grants no authorization, action readiness, or runtime guarantee.

The [validator input schema](schemas/validator-inputs.schema.json) describes the tool’s host, package, parallel-plan and import-audit envelopes.

## The host's trust boundary

Without host input, an accepted receipt provides no authority or proof of execution. The CLI flag `--host-context host.json` is an **explicit attestation boundary**: the calling user/host takes responsibility for the trusted claims in the file. The validator never reads this file automatically from the model. Do not use host context supplied by untrusted model/source content.

The opt-in [Rust host helpers](HOST.md) capture actual snapshots, execute
caller-selected argv and append checked records. The validator never invokes
them automatically from graph content or method labels.

Authorization requires a `policy` with `revision`, `actor`, `activity`, `spec_revision`, `scope`, `requirement`, `authorities`, and `basis`. An empty policy scope covers the project. A bounded scope cannot grant whole-project permission. `requirement` is explicit, standing, or none. Current trusted denials also apply under standing/none. Acceptance additionally requires the host's `implementation` and `code_revision`. `trusted_decisions` identifies receipts whose identity and authority the host has actually verified. Unrelated, untrusted, or invalid supersession cannot revoke a denial. Invalid used record identities or current references cannot provide positive semantic results; unrelated record errors are reported separately.

For evidence evaluation, the host supplies `implementation`, `code_revision`, `supported_methods`, `trusted_evidence`, `verified_bindings`, `environment`, and `negative_controls`. These are attestations of performed checks, including raw output/provenance and the actual environment. They are not instructions to execute checks. Environment names from the check plan must appear in the evidence with the same host-verified values. A frontend binding does not satisfy a backend check's mapping requirements. A binding directly to a rule ID can specify explicit test mapping; otherwise, rule targets and constraint endpoints must be covered.

Multiple active plans/evidence receipts are ambiguous without selection. `check_selection` is `{rule_id: {method: check_id}}`; `evidence_selection` is `{check_id: evidence_id}`. Trusted evidence supersession must match check, implementation, spec/code revision, and cover the previous scope. Verified binding supersession requires the same implementation and revisions, with covering targets. Current evidence scope must reference existing model IDs; extra scope provides no extra verification. Exceptions never change FAIL/UNKNOWN into PASS; the tool does not interpret a policy-defined exception as automatic acceptance.

When the selected plan has several active receipts and no explicit
selection, `EVIDENCE_SELECTION_REQUIRED` prevents a pass. A trusted current
failure still yields FAIL if it independently meets the observation
requirements. An old failure on its own cannot fail the current revision.
For approval-backed implementation questions during acceptance, provide
the [separate implementation policy](HOST.md#plan-dispatch-and-integrate).

A separate record file can be assessed with `gdd validate records.yaml --model model.yaml --profile records`. A file already listed in the manifest's `record_files` is loaded once.

## Sources and known limitations

Whole-document and line-range are supported for text/plain, text, markdown, text/markdown, JSON/YAML, and DESIGN.md alpha, as well as complete OKF 0.2 text assets. JSON Pointer resolves in JSON/YAML or DESIGN.md's YAML frontmatter; all raw DESIGN.md bytes, including prose, are included in the hash. This does not certify the external format's own conformance. Markdown-heading and opaque selectors are preserved with UNKNOWN. Unknown contract formats yield UNKNOWN. External URIs are not materialized automatically.

Source lineage follows source+revision identities. Missing historical input revisions yield UNKNOWN; earlier self-revisions are not automatically cycles. ID reuse and immutable log changes over time require preserved history, which this file-based checker does not establish on its own. Domain truth, actual scenario coverage, complete effect declarations, authenticity of authority, and application behavior require review or trusted checkers, respectively.

## Verification and API

```sh
cargo test --locked -p gdd
cargo run --locked -p gdd-conformance -- standard --output validator-conformance.json
```

The Rust conformance runner checks the 58 named standard cases. The
[Rust API example](docs/rust-migration.md#validate-a-scope) validates a selected
scope and reads the report and exit code. See [CONTRIBUTING.md](CONTRIBUTING.md)
for other local checks and [the v0.8.0 Python reference](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/VALIDATOR.md)
for the released Python library.

The [agent workflow](WORKFLOW.md) is a separate tool layer for preparing work
and tracking integration. For an executed parallel-work example, see the
[quote example](examples/agent-native/README.md).


## GDD 0.3 boundary and advisory checks

Legacy 0.2 manifests/fragments use preserved schemas and semantics. New 0.3
manifests/fragments require matching versions; records/extensions/report/snapshot
and existing workflow envelope versions remain unchanged.

The model checker rejects exports owned by a different component, resolved calls to
another component's private action, and broad principle rules marked blocking or
using another category. Unknown ownership/interfaces remain valid sketches.
Readiness requires relevant component responsibility/rationale/exclusions, unique
public providers and resolvable call consumers, and action postconditions. Nonblank
text is structurally checked; the quality of its content requires review.

`gdd boundaries MANIFEST` derives public interfaces, community membership basis,
call classification, unresolved inputs and explicit omitted calls. It writes no
intent. Rust callers use `gdd::boundaries::boundary_view(&bundle, scope)`.
The optional scope identifies the read-context IDs used for the assessment.

`gdd design-review MANIFEST --review FILE --implementation ID --code-revision REV
--scope NODE` checks the advisory envelope and its applicability to host-supplied
identities/scope. Repeat scope as needed. A missing scope selection reports only the
review's declared scope. COMPLETE returns 0, INVALID 1, UNKNOWN 2. Findings do not
change blocking acceptance checks. The tool does not inspect code or verify that a
review actually occurred. Its schema is [design-review](schemas/design-review.schema.json).
Run the named cases with `cargo run --locked -p gdd-conformance -- design`.
