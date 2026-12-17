# GDD Guard and Worktrunk

Use Guard to stop an integration when a reviewed architecture rule or behavior
test is broken. The [quote example](../examples/guard/policy.json) requires
`quote` to call both `discount` and `tax`. It also runs 19 Rust tests.

| Candidate | Graph observations | Behavior | Decision |
| --- | --- | --- | --- |
| Correct calculation through both functions | Required calls observed | 19 pass | PASS |
| Tax rounded up instead of down at half units | Same calls | 6 fail | FAIL |
| Equivalent tax calculation inlined in the caller | Required call missing | 19 pass | FAIL |
| Missing extractor or ambiguous tax symbol | Required match unresolved | Even if all tests pass | UNKNOWN |

Both FAIL (exit 1) and UNKNOWN (exit 2) block. Only PASS (exit 0) clears this
gate. An invocation or configuration error also stops the hook. Review the
individual findings, including nonblocking observations. A PASS covers the
declared rules, source directory and tests. It cannot establish completeness
of an extractor or correctness of every path.

## Try it locally

Use a source checkout with a build advertising `guard` in `gdd capabilities`.
Put `gdd`, Git and the external `graphify` command on PATH. Worktrunk is
optional. Run the following in a disposable clone containing the committed
example and its [alignment](../examples/guard/alignment.json). Review the
commands and inputs before installing a policy. The Rust demo needs Cargo
and its locked dependencies.

```sh
gdd guard install --policy examples/guard/policy.json
gdd guard start --format json
gdd guard check
gdd guard status --format json
```

The example is designed for the GDD repository's layout. In your own project
start with the example JSON, replace the model path, IDs, source directory,
mapping, test commands and owned files, then review the result with the lead.
Run from the root of a Git worktree with an existing HEAD. Model, mapping,
protected files and test sources must already be committed. The policy file
itself can come from the host outside the checkout.

| Command | Input and effect |
| --- | --- |
| `gdd guard install --policy FILE` | Validate policy against HEAD and pin it locally for this clone and its linked worktrees. No hooks by default. |
| `gdd guard start` | Write the current branch's task, scope, contract records, related knowledge and checks to the worktree Git directory. Print its location. |
| `gdd guard check --staged` | Check the actual index, including partial commits. Unstaged repairs cannot hide defects. No commit receipt. |
| `gdd guard check` | Check HEAD and save a local report for that commit. |
| `gdd guard check --revision COMMIT` | Check a specific commit without switching branches. Branch assignments use the active worktree branch. |
| `gdd guard check --base main` | Require the current candidate to include the target. Recheck that the target and candidate stayed fixed during verification. |
| `gdd guard status` | Read the matching commit and policy report. Missing, stale or interrupted checks yield UNKNOWN. Use `--record` to refresh local progress. |
| `gdd guard worktrunk` | Print the project hook template for manual integration. |

Use `--format json` on start, check and status for machine-readable output.
Reports include the Git commit and tree, the code and evidence revisions,
reviewed scope, policy and model revisions, mapping and observation digests,
and each finding's result and blocking flag. A new check supersedes the
previous local report for that commit. Preserve immutable evidence separately
using the [host procedure](../HOST.md). Treat test output and packets as
potentially sensitive.

## Configure the gate

When the reviewed model sets a [verification profile](verification-profiles.md),
`guard start` includes it in the branch packet. Changing the default or an
override changes the pinned model revision. Review the change before replacing
the policy. Guard runs the approved tests. The records assessor and workflow
acceptance gate check the profile against host-confirmed evidence.

The policy format is `gdd-guard/0.1`. All repository paths are normalized
relative paths using forward slashes. Use `.` for a test or extractor root.
Unknown fields and duplicate JSON keys are errors.

- **Model and scope.** Set `model` to the GDD manifest and `scope` to a
  nonempty list of stable node IDs. The model revision must match the one
  approved during installation. Scoped readiness must pass.
- **Observed architecture.** Set `graphify.root` to the source directory.
  Set `graphify.mapping` to a reviewed [code alignment](alignment.md).
  Its selectors must identify endpoints and translate producer relations.
  Paths in symbol selectors are relative to the extractor root.
- **Behavior.** Supply at least one test with a unique `id`, a `cwd` and
  literal `argv` including the program name. Checkers must signal failure
  with a nonzero exit. No shell is added. Pin assertion files, test scripts,
  build manifests and other expectations with `protect` using exact filenames.
  The mapping is automatically protected. Set `timeout_seconds` per command
  if needed (default 300, range 1–86400). A missing program or timeout is
  UNKNOWN. The timeout stops the direct child. Isolate child processes and
  resource use at the host level.
- **Work assignment.** Optional `tasks` are keyed by exact branch name.
  Each gives an `objective`, `scope`, `base` and explicit `write_resources`.
  Guard checks changed filenames from the merge base, including both sides
  of renames. Other branches use the common scope and have no branch-specific
  file restriction. Use a host to enforce who may create or select branches.
  The task packet grants no additional authority.
- **Workflow.** Optional `run` names a committed workflow journal. Status
  derives available packages and blockers from that snapshot. Optional
  `code_files` selects distinct tracked files for the host evidence revision.
  Use the same repository-relative names as the host's code snapshot.
  The default includes every tracked file. Guard always checks the whole
  candidate tree even when evidence uses a smaller file set.

Set at least one required or forbidden rule under `graphify`.

| Rule | Selection | Effect |
| --- | --- | --- |
| `required` | Ideal edge IDs | Demand the mapped, directed relation. |
| `forbidden` | Objects with `from`, `relation` and `to` | Reject the mapped relation. The corresponding ideal edge must be absent. |
| `optional` | Ideal edge IDs | Allow either presence or absence. |
| `advisory` | Ideal edge IDs | Report deviations without blocking. |
| `deny_unexpected` | Boolean, default false | Reject additional mapped cross-node dependencies absent from the model. Ambiguous mapped dependencies block as UNKNOWN. |

Only EXTRACTED matches count by default. Set `allow_inferred` to true only
after reviewing the producer's behavior. Graphify 0.9.103 marks the two
cross-file Rust calls in the example as INFERRED. The same setting applies
to prohibitions. Unresolved confidence, direction or binding for a mandatory
comparison blocks. With both endpoints identified, a missing required
observation fails the structural rule. An unclassified code candidate elsewhere
in the capture is informational. Unmapped producer relations and code outside
the mapping remain outside the check.

## Add Worktrunk or standard Git hooks

```sh
gdd guard install --policy examples/guard/policy.json --worktrunk
git add .config/wt.toml
git commit -m "Run GDD Guard in Worktrunk"
wt switch -c quote-tax
```

Review and approve the [Worktrunk project hooks](https://worktrunk.dev/hook/)
before use. Keep the [template](../templates/guard/wt.toml) in the target
repository so new worktrees inherit it. Configure the trusted policy separately
in every clone. Enter the new directory if shell integration is disabled.

| Hook | What happens |
| --- | --- |
| `pre-start` | Prepare the packet before a worker begins. Read it again with `gdd guard start --format json`. |
| `pre-commit` | Check the staged tree, including graph extraction and tests. |
| `pre-merge` | During [wt merge](https://worktrunk.dev/merge/), check the rebased commit against the target before fast-forward. Any nonzero exit stops integration. |
| `post-merge` | Refresh progress in the target worktree in the background. A new merge commit needs a new check. No workflow event is published. |

For a standard Git checkout, use `--git-hooks` instead of `--worktrunk`.
This installs pre-commit and pre-push in the shared default Git hooks directory.
The latter checks each pushed tip, skipping deletions. Installing both options
can duplicate commit checks. Existing custom files are preserved. For a hook
manager, call `gdd guard check --staged` and pipe Git's original pre-push input
to `gdd guard pre-push`. Merge Worktrunk configuration manually when needed.

Guard exports raw Git blobs into temporary directories. It rejects symlinks,
submodules and unsupported paths. Each test receives a fresh copy. Git hook
environment variables are removed before executing tools, and Cargo target
directories are temporary. Guard runs `graphify update .` synchronously in
the captured source directory and verifies a fresh import. Keep tracked
`graphify-out` out of that directory. This also handles linked worktrees where
Graphify may skip its normal Git refresh. No watcher or global installation
is required for Worktrunk to call Guard.

## Require a fresh check for acceptance

Local hooks can be skipped. In a trusted checkout, require the following
invocation for the [workflow](../WORKFLOW.md) accept event.

```sh
gdd workflow event MODEL --run RUN --event accept.json \
  --host-context HOST.json --require-guard
```

This reruns the gate on HEAD even if an earlier report passed. The host must
supply the same code revision as the checked files. The model, optional run
path and tracked checkout must match. A failed gate stops before journal
publication. The normal workflow still verifies authorization, evidence and
state. Only this explicit flag adds execution to the workflow event command.
Existing event calls retain their behavior. Restrict permission to publish
acceptance to the trusted host.

Guard is a local tool. Git worktrees share metadata and do not isolate
untrusted programs. Run approved commands in a suitable sandbox without
unneeded credentials. Protect the host, executable search path, policy and
journal from workers. Keep policy arguments free of secrets. An agent with
write access to the shared Git directory can replace a local policy or receipt.

The installed copy is in `$(git rev-parse --git-common-dir)/gdd-guard/policy.json`.
Changes to the proposed policy in a branch never update it automatically.
Reinstall with `--replace-policy` after reviewing the new HEAD and commands.
Local checks reside under `gdd-guard/checks/` in that same Git directory.
The agent packet and progress are `gdd-guard-context.json` and
`gdd-guard-progress.json` in `git rev-parse --absolute-git-dir` for each worktree.
To remove Guard, first remove its commands from the installed hooks and
project config, then archive needed evidence before removing the local files.

## Repeat the regression

From a source checkout, the first test uses an offline extractor fixture.
The second runs real Worktrunk, Graphify and Cargo in a temporary repository.
It exercises a hidden staged defect, two rejected merges, a moved target,
a successful rebase and the background progress update.

```sh
cargo test --locked -p gdd --test rust_guard
cargo test --locked -p gdd --test rust_guard_worktrunk -- --ignored
```
