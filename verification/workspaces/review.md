# Workspace review controls

## Challenges before the fixes

Starting from the [workspace registry](../workspace.json), the local PDD
plan was ready with seven obligations across the three new graphs. Its five
workspace checks remained plans. The working index was
`sha256:c82b191665a409f4a4cf79955587a629c51b625161f9b21eb6a9db7d71a42308`.
Impact from capture, slice and comparison selected all five workspace
actions, including the native viewer.

| Existing plan | Required behavior | Independent counterexample |
| --- | --- | --- |
| Capture | A published call must satisfy the endpoint and public interface rules of the provider. | Replace an action with a check, then make an action private while keeping the link. Neither publication may look complete. |
| Impact | Starting from a requirement or test must reach its subjects and their consumers. Sharing a rule alone must not join unrelated actions. | Use the renderer rule, its test and the decision graph's shared rules. Compare literal product and action IDs. |
| Slice and viewer | A detached slice must be internally consistent before display. | Mutate the saved prediction one fact at a time, including operation, direction, product roots, summaries, distance and completeness. |
| Compare | Removing a reviewed pin or editing a tested subject must reopen affected conclusions. A previously passing host snapshot cannot cover a replacement binding outside that snapshot. | Hold model and file content constant, remove only a pin, then compare in both directions. Redirect a binding after a real passing check. |
| Compare | Missing data cannot produce a clean comparison. | Remove a member or alter a required object and inspect both the command status and diagnostics. |

The initial CLI returned no products for `reports::rule.render` and admitted
a `calls` link from a rule to a check without gaps. Independent controls use
literal expected results and deliberately inconsistent inputs. A clean
projection does not prove that the declared graph is the complete system.

## What failed and what changed

| Risk | Reproduction and correction |
| --- | --- |
| Reusing a local success for different code | A real passing receipt survived redirecting the renderer binding to an unchecked file. The publisher now derives binding hashes from the host snapshot. Missing coverage suppresses assessments for the member and produces a gap. |
| Missing affected products | Selecting a rule, scenario or check stopped before its subject. Explicit review roots now reach the affected actions and their consumers. A review discovered on the way cannot spread impact to its other subjects. |
| Accepting an invalid dependency | A rule could call a check. Workspace links now use the core endpoint kinds. A cross-component call to a private 0.3 action also leaves a gap. |
| Losing a version condition | Removing a matching pin yielded `UNCHANGED`. Both pins now travel with the link and enter the consumer's comparison. An explicit JSON `null` previously disabled a pin and is now rejected. |
| Trusting inconsistent projections | A missing graph could leave a clean index. A detached prediction accepted an invalid revision or an action importing another action. Readers now check summaries, member identities, endpoints, witnesses, assessments and pins as those facts become available. |

The [mutation tests](../../tests/rust_workspace_review.rs) include both
directions of a pin change. They also remove the graph and its connection
summary together. Following the surviving caller then exits 1 without a
comparison. Bounded and explicitly incomplete publications remain readable
in every query direction. The [host test](../../tests/rust_workspace_self.rs)
checks successful reuse, a redirected binding and real source drift.

## Measured on GDD

The reviewed working index was
`sha256:7629543d2fe0a2adf5d4c357d90b2e60111fc925f872fd67e37e57ad3d4889ac`.
Starting at `reports::rule.render` reached the library and CLI products and
both check plans. Starting at `decisions::action.authority` reached no other
action despite the shared kernel rule.

The comparison against the starting index reopened the five predicted
workspace actions. It also reopened `reports::action.render` and
`cli::action.pdd`. The new host counterexample changed the file bound to
both tests, `tests/rust_workspace_self.rs`. All five decision actions
retained their basis. This explains the two additional rechecks and
shows the granularity of file hashes.

An additional control changed only `src/workspace/validate.rs` in a temporary
copy. Before updating the registry both captures had the identical revision
`sha256:2034d54c6d3ccaaf753d6b55260eff680e6d9a5feb53fedaf154b9e365dc2cf5`.
The helper was unbound. The registry now connects the relevant rules and
scenarios to validation, storage, Git capture, pin parsing, CLI selection
and the new regression tests. Repeating the single-file edit reopened the
five workspace actions and left the other seven unchanged. The
[isolated regression](../../tests/rust_workspace_assets.rs) repeats this
control without a viewer checkout. File coverage is still selective.

## Repeat and interpret

Run the [workspace controls](../../docs/workspaces.md#repeat-the-controls),
the [two-repository exercise](../../docs/workspaces.md#reproduce-the-two-repository-example)
and the [renderer replay](experiment.md#replay-without-modifying-the-checkout).
Build a fresh index as described in the guide, then run these queries.

```sh
gdd workspace impact gdd-index --scope reports::rule.render --format text
gdd workspace impact gdd-index --scope reports::check.render --format text
gdd workspace impact gdd-index --scope decisions::action.authority --format text
```

The five workspace obligations and the two reporting obligations still
have readiness `PASS` and evidence `UNKNOWN`. These exercises test sampled
behavior. They supply no new formal proof or release authorization. Rebuild
older indexes from their sources and keep historical captures separate.
Authenticate the publisher and pin the root for a reproducible read.
An internally consistent detached file can still omit facts.
