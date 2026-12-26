# Graph-Driven Development

GDD keeps people in control of architecture, quality and priorities while
AI agents implement the agreed design. Build the **ideal graph** with the
user. It records how the system should work and links each rule to its
source, affected actions and checks.

## One graph, three levels

1. **Model** · What should we build? Capture the intended behavior, dependencies
   and open decisions. Keep observations about existing code separate from
   approved requirements.
2. **Verify** · How do we know it works? Use Proof-Driven Development (PDD).
   Before coding, state what must hold and a counterexample the check should
   catch. Tie results to the revision tested. Missing evidence stays UNKNOWN.
3. **Coordinate** · What can start next? Use the workplan and journal to
   identify ready packages, dependencies and blockers. For approved agent
   runs, use GDD Focus to continue within the agreed limits after independent
   checks and integration.

Start at the level the request needs. A design discussion can end with
Model alone. Preserve the project's required checks at every level and
bring decisions outside the agreed scope back to the user.

## Finish the agreed work

Freeze scope, required checks and verification level before dispatch. Review
against that agreement. Record improvements and proposals separately. Hold
concrete contract failures and unresolved material risks. Recheck the fix
and affected dependencies, preserving every mandatory check. Stop at current
acceptance. A new review needs changed evidence, a new risk or a new mandate.

## Using GDD or contributing to it

If a user gave you this repository as a method for their own project, start
with [GDD.md](GDD.md) and use the [portable skill](skills/gdd/SKILL.md).
Follow the target project's instructions there. The guidance below applies to
changes in the GDD repository itself.

For a contribution, read [CONTRIBUTING.md](CONTRIBUTING.md). Use a focused
regression check, keep example revisions consistent and verify release assets
when changing the CLI, packaging or standalone skill.

## Repository language

All repository prose must be English: documentation, comments, user-facing
messages, example contracts and pseudocode, evidence summaries, and generated
visuals. Use English when adding or updating these artifacts.

Proper names, identifiers, and intentional Unicode parser/identity test data
retain their technical meaning. English prose does not imply ASCII-only data.

Changing model or normative asset bytes changes their revisions. Update current
snapshot and record references, regenerate derived artifacts, and run relevant
checks. Historical execution claims and digests remain tied to their original
Git state; identify translated presentations and reconstructed captures rather
than treating them as new executions. See [evidence](evidence/README.md).

## Local verification

Verification for the GDD repository runs locally. The maintainer has chosen
not to run CI on GitHub because it is too heavy. Do not add GitHub Actions
workflows unless the maintainer explicitly changes that direction. Run checks
appropriate to the change; full conformance, wheel and browser checks remain
available for local release verification. See [contributing](CONTRIBUTING.md).

## Disk use and cleanup

- The local Rust migration worktree has a shared 10 GiB limit for the checkout,
  build outputs, caches, and temporary files. In this worktree, run builds and
  tests through `gdd-work` and check free space with `gdd-work --status`.
- Check space before a large job and while it runs. If the remaining space may
  be insufficient, stop the job and reclaim space before continuing. Keep
  temporary files inside the budget, including when retrying a failed job.
- After every task, including failed or interrupted runs, remove the build
  outputs, temporary files, and disposable caches you created. Preserve user
  files and requested deliverables, then check disk usage again.
