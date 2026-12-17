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

**Source check.** The profile uses EUR-Lex CELEX `02024R2847-20241120`,
English FORMEX `CL2024R2847EN0000030.0001.xml`, production sequence
`000.003.0`. The profile's `source_sha256` covers the exact extracted XML
bytes. Each `selector` is an XPath relative to the `CONS.ACT` root. Check the
file digest and require each selector to resolve once when maintaining this
profile. Read the surrounding provisions, definitions and exceptions before
adopting a question. The CLI treats selectors and source addresses as data.
It neither downloads nor evaluates them. A maintainer can supply an updated
local profile without waiting for a new CLI.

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
same name as a built-in, use an explicit path. The current CLI embeds `eu-cra`.

The [schema](../schemas/coverage.schema.json) describes the three portable
formats. The Rust library offers `coverage::Profile::parse`,
`coverage::Assessment::parse`, `coverage::draft` and `coverage::assess`.
Pass a graph captured once with `bundle::load`. The final flag to `assess`
requests a comparison. The caller chooses `Gate::Inspect`, `Gate::Assessment`,
`Gate::Mapping` or `Gate::Evidence` when reading the report exit code.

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
