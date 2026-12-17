# Agent runtime trials

The GDD skill uses a portable `SKILL.md` entry and bundled references. That
format is a portability design; it does not establish successful execution on
every agent runtime.

For the native tool release see the [Rust handoff](#rust-10-handoff).
The table below records earlier Python wheel trials.

| Runtime | Observed scope | Evidence |
| --- | --- | --- |
| Native Codex agents | Installed-wheel fresh-project and existing-code journeys, including bounded changes and controls | [Repository readiness](../evidence/repository-readiness.md) |
| Claude Code 2.1.186 | Project-local skill discovery verified; both actual journey attempts blocked by HTTP 401 before model/tool execution | [October 20 trial](../evidence/second-runtime-2026-10-20/README.md) |

Claude Code's local authentication status reported an existing first-party login.
Its model requests rejected that token. The maintainer subsequently clarified
that they have no Claude subscription available here. These are separate facts;
a locally cached login does not establish usable service access. No login
changes, subscription purchase, runtime installation or fallback paid route was
performed. Issue #10 remains open.

## Rust 1.0 handoff

Two separate Codex agents used a copied skill and a local development build of
the Rust 1.0.0 CLI in isolation. Each received the project directory and a task.
The second agent had the first agent's files and handoff, with no prior chat
history. Neither used a repository checkout of GDD, an external service for
project data, a Graphify export or a desktop UI.

The synthetic Python project began with a one-function policy allowing two
book renewals when no hold was outstanding. It contained a short requirements
file and two tests. The baseline was `may_renew(renewals, has_hold)`, returning
`not has_hold and renewals < 2`.

| Task | Result | Control |
| --- | --- | --- |
| Allow three renewals and establish a model | The agent created `action.renew`, `rule.renewal` and four scenarios. Ten input combinations passed. | The checks rejected the old limit, a fourth renewal and an ignored hold. |
| Deny suspended members while preserving existing callers | The next agent retained both IDs, added two scenarios and an optional `suspended=False` parameter. Thirty combinations passed. | The checks rejected five variants including an ignored suspension and an incorrect default. |

Both revisions passed scoped readiness and wiki checks. The first agent also
demonstrated an evidence pass using a local context it supplied. Replaying
both revisions without that context gave **UNKNOWN** for strict PDD, even
with the Python tests passing. The second agent kept the previous results
as history. Membership-aware callers still have to supply the suspension flag.
This trial exercised continuity on one local example. It did not test a real
membership lookup, a production system or a second agent runtime.

Between runs, the skill gained a missing invoice example and more explicit
guidance about independently trusted execution. The copied invoice model
also passed `gdd wiki --check`. To repeat the handoff, provide the baseline
above to a fresh agent with the first task, then start a separate session on
its resulting directory with only the second task. Check the stable IDs and
run the tests independently. Preserve old evidence when revisions change.

## Claude Code project-local setup

This setup was tested for **skill discovery only**, with the installed wheel
built from GDD commit `b5bfcce`. It is not a verified development journey.
After installing a tagged Python wheel using [INSTALL](../INSTALL.md#install-a-local-wheel), enter a fresh project
and copy the installed asset:

```sh
mkdir -p .claude/skills
"$GDD_ENV_DIR/venv/bin/python" -I - <<'PY'
from importlib.resources import files
from pathlib import Path
import shutil
source = Path(str(files("gdd_validator").joinpath("skill")))
shutil.copytree(source, Path(".claude/skills/gdd"))
PY
```

Keep the entire folder, including `references/`. In Claude Code, start with
`/gdd` followed by the software brief and the authorized scope. For a bounded
noninteractive run, `--setting-sources project` retains project skill discovery
while excluding personal settings. `--setting-sources ''` hid the project skill
in the tested version. The runtime's initialization event listed `gdd` under
both `skills` and `slash_commands` after enabling project settings. This confirms
discovery, not that the model read the skill or completed its workflow.

The preserved [rerun harness](../evidence/second-runtime-2026-10-20/rerun.py)
creates an environment and two isolated projects outside the source checkout,
extracts the wheel's skill, copies explicit briefs, and records bounded runtime
calls only when `--run` is passed. It disables hooks, MCP servers and the
Agent/Task tools. Its prompts prohibit network calls, global configuration
changes and nested agents. These prompt boundaries are not an operating-system
sandbox. No runtime is installed by the harness.

## What remains to verify

Park #10 until the maintainer chooses an available second runtime with usable
service access. If Claude Code becomes the chosen available runtime, run the
prepared journeys and independently verify their artifacts. Do not interpret a
successful command exit or a runtime summary alone as passing the journey.

Both journeys must preserve sources, graph, derived view and scoped plan. The
existing-code journey must extract the actual local fixture through Graphify,
preserve raw round-trip bytes and map observations explicitly. Both must retain
fixed requirement-change red/green checks, an actual architecture violation and
repair, and honest current/unknown evidence. Any instruction repair must be
recorded and the affected journey rerun. A local synthetic application tests
portability; it is not the external-codebase value experiment in issue #9.
