# Codex CLI pilot for the integer quote

The pilot used Codex CLI 0.177.1 with `gpt-6.2-sol` and medium reasoning.
Both arms started from the same flawed Rust quote, used the same three
packages in the same order, and used a fresh Codex turn for each package.
The host applied only replacements within each package's write scope and
ran the same independent Rust tests. The seven expected baseline assertions
failed in both copies. Each resulting implementation passed the 19-case
acceptance suite and the independent oracle. Both workflow journals recorded
current acceptance after 10 events.

| Arm | Input tokens | Output tokens | Total tokens | Prompt bytes |
| --- | ---: | ---: | ---: | ---: |
| Focus, compact briefs | 56,043 | 963 | 57,006 | 38,014 |
| Manual scheduling, full workplan packets | 67,693 | 824 | 68,517 | 89,781 |

Focus used 11,511 fewer tokens, a reduction of 16.8% in this single paired
run. Both arms reported zero cached input tokens. These are CLI-reported
input and output counts, not billing receipts. Codex invocation time was
29.39 seconds with Focus and 25.24 seconds without, excluding the host's
review and testing. Run order was Focus first. The sample does not estimate
variance or establish a runtime improvement.

| Package | Focus tokens | Full packet tokens |
| --- | ---: | ---: |
| Discount | 18,084 | 22,011 |
| Tax | 18,081 | 22,011 |
| Quote | 20,841 | 24,495 |

The host used a temporary directory on the capped filesystem. Its
environment could authenticate and run Codex, but the worker's Linux
namespace could not start shell tools. Two preparatory turns consumed
223,197 tokens and produced no accepted changes. The measured comparison
used a fresh workflow for each arm. The host supplied the same relevant
source files in the prompt for both arms. Codex generated structured file
replacements without tools. The host checked the replacement paths and ran
Cargo separately. The comparison measures compact briefs under that
delivery mode. It leaves shell-based file editing in this environment
unverified.

## Stop and restart

In a fresh parallel run, the host stopped the discount process after 1.5
seconds. Codex had emitted `thread.started` and `turn.started`, and the stream
ended before final usage. Tax completed and integrated with a reported
18,074 tokens. The discount attempt retained a 45,000-token reservation and
quote stayed pending. Focus returned `reconcile` on both invocations. The
ledger was byte-identical across restart, with two launches and five journal
events. No approved charge can be inferred for the stopped turn.

Reopening the successful Focus run returned `accepted_recorded` with the
same 57,006 settled tokens and three launches.

## Repeat the controls

- Run `cargo test --locked -p gdd --test rust_focus` for the controller,
  including a completed Codex turn, an interrupted turn and restart.
- Use [the Rust replay](../../examples/agent-native/rust/README.md#replaying-the-repair)
  to prepare a controlled reference. Reconstruct the half-up baseline from
  the checked-in overlay. Keep the final reference files outside worker access.
- Use [the Focus host protocol](../../docs/focus.md#trusted-host-protocol) on
  a disposable project. Supply the same scoped source text and requested
  file outputs in both arms. In the manual arm send the frozen package
  records without Focus. Use the same model, effort, order and acceptance
  check. Save each run's terminal usage, attempts and disposition.
- Keep the stop trial separate from the comparison. Reopen its exact journal
  and compare worker launches and the ledger. Repeat the comparison in
  alternating order to measure run-to-run variation.
