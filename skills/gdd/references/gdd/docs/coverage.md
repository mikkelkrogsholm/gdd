# Has the project considered every requirement?

A graph can be internally consistent while missing a whole obligation. Start
with an independent list of questions. For each one, record the project's
decision, follow its links to the graph and inspect any current checks.

| Question | Where to look |
| --- | --- |
| What must we consider? | A versioned profile chosen independently of the project |
| Does it apply here, and why? | A product and release assessment stored next to the model |
| Where is the response described? | An action, blocking rule and postcondition, or a registered process source |
| What has actually been checked? | [PDD](pdd.md) results for the selected claims and host inputs |

Profiles are optional. The Rust library and CLI work offline, use the same
engine for every profile and require no AI service or proof tool. Choosing a
profile leaves GDD 0.2 and 0.3 validation unchanged.

## Try it on a real model

From a source checkout, run the following command using the [release policy](../examples/coverage/release.json)
and its [example assessment](../examples/coverage/release-assessment.json).

```sh
gdd coverage examples/pdd/model.gdd.json \
  --profile examples/coverage/release.json \
  --assessment examples/coverage/release-assessment.json \
  --require-mapping --format text
```

Both questions have decisions. One applies. The other concerns a radio
installer that the example product lacks. The applicable decision points to a
comparison that has a check plan and no recorded execution. Expect these totals.

```text
Decisions        2/2  PASS  (1 applicable, 1 justified exclusions)
Mapped           1/1  PASS
PDD evidence     0/1  UNKNOWN
```

Replace `--require-mapping` with `--require-evidence`. The command now exits
2. Remove the `--assessment` option to see the questions that would be missed
by inspecting the graph alone.

## Choose an EU profile

Select one or more catalogs for a specific release. Record decisions separately
for each role and jurisdiction. A shared control can support several reviews.
For example, the same restore drill might support both a personal data recovery
decision and a service continuity decision. Each has its own scope and rationale.

| Built-in catalog | Questions | Start with | English consolidation on EUR-Lex |
| --- | ---: | --- | --- |
| [eu-cra](../src/coverage/eu-cra.json) | 139 | A manufacturer, product boundary, release and support period | [Cyber Resilience Act](https://eur-lex.europa.eu/eli/reg/2024/2847/2024-11-20/eng) |
| [eu-gdpr](../src/coverage/eu-gdpr.json) | 50 | Purposes, data flows, controller and processor roles, rights and defaults | [General Data Protection Regulation](https://eur-lex.europa.eu/eli/reg/2016/679/2016-05-04/eng) |
| [eu-nis2](../src/coverage/eu-nis2.json) | 42 | An entity, services, suppliers, governance, resilience and incident handling | [NIS2 Directive](https://eur-lex.europa.eu/eli/dir/2022/2555/2022-12-27/eng) |
| [eu-ai-act](../src/coverage/eu-ai-act.json) | 62 | A particular use, model, system, role, risk classification and deployment | [AI Act](https://eur-lex.europa.eu/eli/reg/2024/1689/2026-07-27/eng) |

These are selected review questions. A count measures the scope of the catalog.
It cannot establish compliance, determine legal applicability or certify a release.
For NIS2 identify the applicable national transposition and sector rules, including
the competent authority and reporting process. For AI, document how each role
and application date was assessed. Using an AI coding assistant alone does not
classify the resulting product. Review exceptions, amendments and other binding
instruments with an appropriate specialist. Consolidated texts are reference
material. Consult the authentic acts in the Official Journal.

## Look up and check the law

Check `gdd capabilities` for the installed catalogs, CELEX identifiers, XML
archive links, digests and availability of `law`. The built-in catalogs work
with `gdd coverage` offline. The separate `law` command needs no model or
assessment. It accepts only built-in IDs. Without `--xml` it contacts the EU
Publications Office over HTTPS. It sends no project inputs. It runs once per
invocation and creates no persistent download cache.

Use the question ID from a coverage report. For example, look up the CRA
early warning provision or save the reviewed document for offline work.

```sh
gdd law show eu-cra art.14.2.a
gdd law fetch eu-cra --output cra.xml
gdd law show eu-cra art.14.2.a --xml cra.xml --format xml
gdd law check eu-cra --xml cra.xml
```

`fetch` saves the extracted XML to a new file only after checking its SHA-256.
`show` checks the same digest, requires a unique element for the selector and
verifies its exact byte range against the [section index](../src/coverage/law-sections.json).
Text mode normalises whitespace and list formatting. XML mode returns the
original element bytes. JSON includes both, the question, citation, XPath,
source and archive links. Read the surrounding paragraphs for qualifications.
The [source schema](../schemas/law.schema.json) describes both JSON reports.

### Detect changes during a review

Use the following commands in a local release check or a scheduled job.
Omit the profile from `law check` to check all built-ins. An explicit profile
limits requests to the act being reviewed.

```sh
gdd law check --format json --output source-check.json
gdd law check eu-gdpr && gdd coverage gdd.json --profile eu-gdpr --check
```

GDD queries the [Publications Office index](https://publications.europa.eu/webapi/rdf/sparql)
for the latest dated consolidation of the act. It requests the English FORMEX
archive for that CELEX identifier even if the date has stayed the same.
It compares the document digest and the XML elements addressed by the reviewed
selectors. `--xml FILE` compares an uncompressed English consolidation
(`CONS.ACT`) offline and sets `live` to false. This cannot tell you whether
another version has been published. The original Official Journal format
(`ACT`) has a different structure and yields `UNKNOWN`. Comparing a file
in a different language can flag every passage as changed.

| Result | Exit | Interpretation |
| --- | ---: | --- |
| `MATCH` | 0 | All selected documents, identities and elements match their reviewed versions. |
| `CHANGED` | 1 | A new consolidation was found or the XML of the selected act differs. Inspect `changed` and `unresolved` IDs. |
| `UNKNOWN` | 2 | Evidence is insufficient, for example after an outage, an older index result or an unreadable XML document. |

A known change takes precedence over unavailable checks. A newer CELEX identifier
can establish a change even if the download fails. Inspect the error field for
incomplete comparisons. Command and file errors can also exit nonzero without a
report. Each archive and XML input is limited to 8 MiB. The reader accepts a
single matching English document, rejects DTDs and uses only the bundled
element paths, identifier predicates and one-based positions.

Markup or whitespace changes can also change the digest. A new duty may fall
outside every existing selector. A list position may move. Review the full
document even if the list of changed IDs is empty. The index can lag legislation
and does not monitor every amendment, national act, implementing act or change
in effective dates. Source status is independent of evidence for the software.

The commands leave catalogs and assessments unchanged. When a new source is
approved, update the catalog version, source, digest, CELEX and archive together.
Review each selector and the questions against the changed act. The JSON
`section_sha256` map records the exact elements for comparison with the index.
Refresh only the reviewed profile's map after independent inspection. Run
`cargo test --locked -p gdd --test rust_law -- --ignored` for the opt-in live
check, then [compare the revised profile](#review-a-profile-update) against the
saved assessment. Never accept a source automatically because it is newer.

## Start a manufacturer's CRA review

Select the product boundary, release, economic operator role and relevant dates
first. Record them in the project brief. Use a separate assessment for each
review scope. From a project containing `gdd.json`, run

```sh
gdd coverage gdd.json --profile eu-cra --format text
gdd coverage gdd.json --profile eu-cra --init
gdd coverage gdd.json --profile eu-cra --check --format text
```

Inspection is read-only. `--init` creates `coverage/eu-cra.json` beside the
manifest. It starts every question as `undecided` and refuses to overwrite a
file. Use `--assessment PATH` to select another file, including for different
products that share a repository. Create custom parent directories first.
Commit assessments with the project. Keep the captured profile and
`spec_revision` intact while editing the `decisions` map.

The [eu-cra profile](../src/coverage/eu-cra.json) is a community review aid for
manufacturers. It asks 139 questions, including 22 for Annex I, covering the
general risk-based property, the 13 points in Part I(2) and the eight
vulnerability handling points in Part II. It also covers selected matters
such as classification, reporting, support, user information, technical
documentation, conformity routes and corrective action. A single question
may group several legal duties. The total counts questions in version 0.1.0.

Under Article 13(3) and (4), manufacturers assess how Annex I applies to
the product and how they meet the requirements. They document a clear
justification for essential requirements they consider irrelevant. Consult the
[consolidated regulation](https://eur-lex.europa.eu/eli/reg/2024/2847/2024-11-20/eng),
the Commission's [manufacturer guidance](https://digital-strategy.ec.europa.eu/en/policies/cra-manufacturers)
and [reporting guidance](https://digital-strategy.ec.europa.eu/en/policies/cra-reporting).
The review includes future duties. It never uses the system date to waive them.
In particular, assess the different timing of reporting and general obligations
under Articles 69 and 71.

**Boundary.** The catalog does not decide whether the Act applies to a project,
classify a product, evaluate legal sufficiency or certify compliance. Review
other roles such as distributor, importer or open-source software steward
separately. Check secondary acts, applicable standards, procedural details,
special regimes, changes in law and real organisational practice. Select and
approve a suitable catalog independently of the team proposing the change.

The CRA profile uses EUR-Lex CELEX `02024R2847-20241120`,
English FORMEX `CL2024R2847EN0000030.0001.xml`, production sequence
`000.003.0`. The profile's `source_sha256` covers the exact extracted XML
bytes. Each `selector` is an XPath relative to the `CONS.ACT` root. Check the
file digest and require each selector to resolve once when maintaining this
profile. Read the surrounding provisions, definitions and exceptions before
adopting a question. The offline coverage command treats selectors and
source addresses as data. A maintainer can supply an updated local profile
without waiting for a new CLI. The separate law commands only evaluate
selectors from the built-in catalogs.

## Record the project's reasoning

Use one decision per stable ID. A proposed interpretation remains undecided
until it has the authority required by the project. A claim link in the
release example looks like this.

```json
{
  "release.match": {
    "status": "applicable",
    "rationale": "Both entry points compare the same decoded variant codes.",
    "links": [
      { "action": "action.match", "rule": "rule.variant", "postcondition": 0 }
    ]
  }
}
```

For an organisational duty, a link such as `{"source":"source.disclosure"}`
can point to a source registered in the GDD manifest. A source link establishes
that a reference exists. Check its content, revision and execution separately.
To verify a process using PDD, model the required outcome as an action contract
and use an appropriate host-attested review or other method. Every link on the
decision must be covered to pass verification. A source-only link always leaves
execution unknown. Keep background citations in the rationale or wiki.

| Report status | What to do |
| --- | --- |
| `missing` | Supply a decision for a question absent from the review. |
| `undecided` | Investigate the open question. Record what is missing. |
| `applicable` | Give the interpretation and rationale. Map each applicable response. |
| `not_applicable` | Explain the product facts behind the exclusion. The profile must permit it. Leave links empty. |
| `invalid` | Resolve a missing rationale, forbidden exclusion or contradictory links. |
| `stale` | Review the old decision against the new scope, model or question. |

Only the three input choices `applicable`, `not_applicable` and
`undecided` can be written as decision values. GDD checks presence, references
and consistency. A plausible sentence can still be wrong. Check the substance
of the reasoning independently, especially exclusions.

## Decide which result should block a change

By default the command returns JSON and exits 0 after a successful inspection,
even with unresolved work. Use `--format summary` for totals and open items
by status, `--format text` for individual questions, or `--output FILE` to
preserve a new report. Choose one threshold for automation.

| Option | Condition for exit 0 |
| --- | --- |
| `--check` | Every current question has an admissible, reasoned decision and the reviewed revisions match. |
| `--require-mapping` | All of the above, plus at least one applicable question and valid links for each. |
| `--require-evidence` | All of the above, plus matching PDD claims and a passing strict PDD result for every linked action. |

An assessed failure exits 1. An unresolved threshold exits 2 unless a known
failure takes precedence. Input and command errors also exit nonzero. Read the
report and stderr. An empty set of applicable items provides no positive
implementation evidence. The two stronger checks remain unknown in that case.
Unresolved model history also prevents a pass. Review the diagnostics with
`gdd validate MODEL`.

Each claim selects a zero-based index into `contract.postconditions`. The rule
must be a required blocking rule for the action. Verification also requires a
PDD method on that rule explicitly naming the postcondition. A passing test on
some other action, rule or postcondition cannot replace it. The CLI reuses
the selected action's full PDD gate and method records. Coverage runs no
checker and accepts no verdict in the assessment file.

Pass `--host-context FILE` only from the caller that verified the environment,
bindings and evidence. To check a live source tree use `--code-root DIR` and
repeat `--file PATH` for **all** snapshot inputs, relative to that directory.
A saved host context alone describes a historical combination and cannot
detect later edits to files it no longer reads. See [host trust](../HOST.md).
Protect the expected profile, accepted decisions and host inputs from changes
by the code author. Hashes identify content and do not authenticate its author.

## Review a profile update

```sh
gdd coverage gdd.json --profile next-profile.json \
  --assessment coverage/eu-cra.json --diff --format text
```

Use a new version of the same profile ID. The supplied profile controls the
denominator. The saved copy enables comparison by ID. New questions are
missing. Changed questions require fresh decisions. Removed questions remain
visible with their earlier rationale and links. Source, source digest or scope
changes reopen all retained decisions. A changed GDD specification revision
also reopens all decisions, including exclusions. Even a metadata-only change to
the profile requires adopting the new baseline before `--check` passes.

`--diff` limits text to changes and adds [declared impact](inspection.md)
for linked actions still present in the current graph. JSON retains every
current item, removed items, revision digests and optional impact records.
Impact cannot discover undeclared runtime calls. Review deleted actions
against the old graph. For code changes alone, refresh evidence against the
current code snapshot.

Preserve the old assessment in version control. Run `--init --assessment
next-review.json` with the new profile. Reconcile decisions using the
comparison, verify the updated mappings and adopt the new file through the
project's ordinary review process. GDD never silently carries a decision forward.

## Author a local profile or use the library

Copy the [small catalog](../examples/coverage/release.json) and choose a stable
ID and version. Identify the source, scope and excluded material. Give each
question its own stable ID, precise reference and text. Set `allow_exclusion`
only where justified exclusions are possible. The default is false. Use
`--profile PATH` with a local JSON or YAML file. For a project policy with the
same name as a built-in, use an explicit path such as `./eu-cra`.

The [schema](../schemas/coverage.schema.json) describes the three portable
formats. The Rust library offers `coverage::Profile::parse`,
`coverage::Assessment::parse`, `coverage::draft` and `coverage::assess`.
Pass a graph captured once with `bundle::load`. The final flag to `assess`
requests a comparison. The caller chooses `Gate::Inspect`, `Gate::Assessment`,
`Gate::Mapping` or `Gate::Evidence` when reading the report exit code.

Use `coverage::law::find(id)` for a built-in source. Its `profile()` supplies the
same catalog used by the CLI. `show(id, bytes)` and `check_xml(bytes)` work
locally. Only `download()` and `check_live()` make HTTP requests.

## Check GDD's own five decisions

Inspect the [decision profile](../examples/coverage/decisions.json) and its
[review](../examples/coverage/decisions-assessment.json). Run on the source
model to see five mapped decisions awaiting execution.

```sh
gdd coverage verification/gdd.json --profile examples/coverage/decisions.json \
  --assessment examples/coverage/decisions-assessment.json --format text
```

Then run [GDD's verification host](../verification/README.md) using the
reviewed toolchain. With `run` set to that fresh output directory, inspect
the host's model, ledger and context together.

```sh
gdd coverage "$run/gdd.json" --profile examples/coverage/decisions.json \
  --assessment examples/coverage/decisions-assessment.json \
  --host-context "$run/host-context.json" --require-evidence --format text
```

The first four items depend on production decision proofs. The fifth uses
bounded graph tests. The profile assesses those properties only. It makes no
CRA claim about GDD and no formal claim about the coverage implementation.
