# Install and start

- [Install the Rust CLI](#install-the-rust-cli-and-viewer) for local checks.
- [Build from a development checkout](#build-from-a-development-checkout) for unreleased features.
- [Upgrade from 1.x](#upgrade-from-1x) to use verification profiles and record interrupted work.
- [Use the agent skill](#install-the-standalone-agent-skill) with an existing coding agent.
- [Migrate an integration](docs/rust-migration.md) or [replay Python 0.8.0](#install-the-tagged-python-cli).

## Install the Rust CLI and viewer

Use Rust 1.95+ and Cargo. The following POSIX shell commands use a separate
install directory. If you have the release source, start in its root directory
and skip the clone. The CLI works on its own. The viewer is optional.

```sh
git clone --branch v2.5.0 --depth 1 https://github.com/mikkelkrogsholm/gdd.git
cd gdd
```

Check for an older installation with `command -v gdd`. Keep historical Python
environments separate when reproducing an old result. Cargo needs network access for the first
build unless its registry and locked dependencies are already cached. For a
cached build, set `CARGO_NET_OFFLINE=true` in the environment.

```sh
GDD_INSTALL_ROOT="$HOME/.local/gdd-native"
cargo install --locked --path . --root "$GDD_INSTALL_ROOT"
export PATH="$GDD_INSTALL_ROOT/bin:$PATH"
gdd --version
gdd capabilities
```

Expect `gdd 2.5.0` and a JSON report named `gdd-capabilities/1`. Set the same
PATH in the shell that launches your agent. If another installation still wins,
check `type -a gdd` and the agent's environment. Keep the release, its agent
skill and the project model format visible in handoffs.

To upgrade a 2.x installation, use the same commands and update the portable
skill from this release. Existing models and journals remain readable.
Before resuming, verify the frozen plan with the matching CLI and trusted
host context. If a 0.3 packet's scoped context has changed, preserve the
old journal and review a new plan. Check [overlapping reads and writes](WORKFLOW.md)
and [phase-specific approvals](HOST.md#plan-dispatch-and-integrate).
Use [Focus](docs/focus.md#read-the-work-state) to inspect the next batch
and remaining work.

Run `gdd focus doctor` to check the available routes before enabling
[App Server](docs/focus.md#enable-observed-gross-token-stops). The CLI and
the skill use the reviewed run contract and the capabilities of the installed
tools.

For desktop use, install the viewer from the same checkout.

```sh
cargo install --locked --path crates/viewer --root "$GDD_INSTALL_ROOT"
gdd-viewer --version
```

To run the repository's verification suites, install the optional runner
from the same full checkout.

```sh
cargo install --locked --path crates/conformance --root "$GDD_INSTALL_ROOT"
gdd-conformance --version
```

The extracted `gdd` Cargo source package contains the CLI and Rust library.
From its directory, run `cargo install --locked --path .` to install the CLI,
or use that directory as a path dependency in a Rust project. Install the
desktop viewer from a full checkout using the viewer command above.

Initialize a new draft and check the model. The model check should exit 0.
The scoped readiness check should exit 1 because the draft still has an open
question about the work in `action.main`.

```sh
GDD_PROJECT="$(mktemp -d)/my-project"
gdd init "$GDD_PROJECT" --project-id project.my-project --title "My project"
gdd validate "$GDD_PROJECT/gdd.json"
gdd validate "$GDD_PROJECT/gdd.json" --profile readiness --scope action.main
```

For a draft with a linked project brief, add `--wiki` to the initialization command. Open `wiki/project.md` for the working notes or `gdd-graph.md` to browse the graph. [Project wiki guide](docs/knowledge.md)

Save a view, verify it against the model, and open it on a desktop with OpenGL
(X11 or Wayland on Linux). A recipient with the native viewer can open the
single saved file offline. See the [native viewer guide](crates/viewer/README.md)
for navigation and system requirements.

```sh
gdd view "$GDD_PROJECT/gdd.json" --output "$GDD_PROJECT/graph.gddview"
gdd validate "$GDD_PROJECT/gdd.json" --profile visualization --view "$GDD_PROJECT/graph.gddview"
# Desktop only
gdd-viewer "$GDD_PROJECT/graph.gddview"
```

The [Rust graph-to-code tutorial](docs/tutorial.md) takes a fresh draft through
implementation, a failing subtraction control, evidence review and a later edit.

## Build from a development checkout

To try work after the latest release, build the CLI and viewer together from
the root of a full development checkout.

```sh
cargo build --locked -p gdd -p gdd-viewer
target/debug/gdd capabilities
```

Look for `focus` in the capability report. Use `target/debug/gdd` and
`target/debug/gdd-viewer` for the [Focus](docs/focus.md) and
[live progress](docs/work-overview.md) guides. The reported package version
can match the latest release before a version bump. Keep the Git revision
with handoffs that use a development build. Contributors follow any
[build limits in their checkout](AGENTS.md).

## Upgrade from 1.x

Existing GDD 0.2 and 0.3 models, records and `.gddview` files can stay in
place. To try the upgrade alongside your current installation, run the
following from a directory outside the existing checkout.

```sh
git clone --branch v2.5.0 --depth 1 https://github.com/mikkelkrogsholm/gdd.git gdd-2.5.0
cd gdd-2.5.0
GDD_INSTALL_ROOT="$HOME/.local/gdd-2.5.0"
cargo install --locked --path . --root "$GDD_INSTALL_ROOT"
export PATH="$GDD_INSTALL_ROOT/bin:$PATH"
gdd --version
gdd capabilities
```

Check for `gdd 2.5.0` and `verification_profiles` in the capabilities report.
Install the viewer and runner from the same directory if you use them.
Update the agent skill separately, then restart the agent so it sees the new
skill and PATH. Update all readers before adding a profile or recording the
first `block` event. To replay older work, restore the previous PATH and skill
with the matching model and journal from before that change. The
[1.1.0 installation instructions](https://github.com/mikkelkrogsholm/gdd/blob/v1.1.0/INSTALL.md)
remain available. Rust callers should [update matches and struct literals](docs/rust-migration.md#upgrade-a-rust-integration-from-1x).

- **[Verification profiles](docs/verification-profiles.md)** are optional.
  Try `gdd init demo --verification-profile defensive` in a fresh directory.
  The host can record an interrupted attempt with `gdd workflow block`
  independently of the selected level.
- **Workspaces** can use a published directory or a detached `.gddslice`.
  Rebuild development indexes from their source registries before relying on
  reviewed pins or host assessments. [Try Workspaces](docs/workspaces.md).
- **Guard** runs only when invoked or configured. Review its policy and
  external tools before [installing any hooks](docs/guard.md).
- **Coverage** includes four EU profiles. The catalog review works offline.
  [Source lookup](docs/coverage.md#look-up-and-check-the-law) can read a
  saved XML archive or contact the EU Publications Office.

## Install the standalone agent skill

The fastest route is to point an agent at [GDD.md](GDD.md) or the local
[SKILL.md](skills/gdd/SKILL.md) and give it a task and target project.
No global configuration is needed. The skill includes references, an asset
verifier and examples. Install the CLI separately to run checks.

For a portable copy, extract `gdd-skill-2.5.0.zip` from the
[release assets](https://github.com/mikkelkrogsholm/gdd/releases/tag/v2.5.0) into a fresh
directory. Compare the SHA-256 digest of the downloaded archive with the
corresponding line in `SHA256SUMS` before using it. Set `GDD_SKILL_COPY` to
the absolute path of the extracted `gdd` directory. Alternatively, copy the
same files from a clean checkout.

```sh
GDD_SKILL_COPY="$(mktemp -d)/gdd"
cp -R skills/gdd "$GDD_SKILL_COPY"
```

Keep `SKILL.md`, `agents/`, `references/` and `scripts/` together. Exclude
any local build directory `scripts/target` if you have run Cargo there.
To check the reference index and try the bundled model, run

```sh
cargo run --locked --target-dir "$HOME/.cache/gdd/skill-assets" \
  --manifest-path "$GDD_SKILL_COPY/scripts/Cargo.toml" -- verify "$GDD_SKILL_COPY"
gdd pdd "$GDD_SKILL_COPY/references/gdd/examples/pdd/model.gdd.json" \
  --scope action.match --format text
```

Expect a valid, ready action with UNKNOWN evidence. The index checks the copied
reference files. It cannot authenticate the release or validate a project's
behavior.

For automatic discovery, place that folder under the skill directory supported
by the chosen runtime. For example, to create a fresh local copy under
`~/.agents/skills` without replacing an existing skill, run

```sh
mkdir -p "$HOME/.agents/skills"
dest="$HOME/.agents/skills/gdd"
mkdir "$dest" && cp -R "$GDD_SKILL_COPY/." "$dest/"
```

If that name already exists, compare the two versions before replacing your
local copy. Start a new agent session and give it the project and task. For
example, ask it to use `$gdd` to explain the impact of a proposed change.
For an agent without skill discovery, provide the full path to
`$GDD_SKILL_COPY/SKILL.md` in the prompt. Keep the project itself outside
the skill directory.

## Agent runtimes and verified scope

See [runtime trials](docs/runtime-trials.md) for what has actually been exercised.
The task guides work with local files. Tool execution, permissions and installed
skill discovery depend on the host. A full checkout is required to reproduce
the test hosts and some historical examples.

## Install the tagged Python CLI

The Python distribution is named **gdd-validator** and installs the **gdd**
command. Install tagged source or the verified wheel from the
[v0.8.0 GitHub development prerelease](https://github.com/mikkelkrogsholm/gdd/releases/tag/v0.8.0).
You can also build a wheel locally; no package is published to PyPI. Package 0.8.0
requires Python 3.11 or later. Local verification runs on macOS;
[verification records](evidence/model-diff-0.1/README.md) distinguish the full-suite
Python version from the focused compatibility matrix. No GitHub Actions CI is configured.
The current standard is draft GDD 0.3, with explicit GDD 0.2 compatibility.
The 0.8.0 development prerelease includes Cytoscape.js/fCoSE, overlapping
community areas and product perspectives in renderer 0.4.0. The required
JavaScript and license notices are bundled in each exported HTML file; CLI users need no Node.js installation.

### Install from source

To reproduce the [historical Python tutorial](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/docs/tutorial.md),
use the v0.8.0 checkout for the CLI, examples and commands. The original Python
concert and quote experiments and the Graphify fixture-generation script also
have their tooling in that checkout. From a clone,
create a separate worktree and install the locked environment with
[uv](https://docs.astral.sh/uv/getting-started/installation/).

```sh
git worktree add --detach ../gdd-python-v0.8.0 0dbb10b8c193f55c9777405de3f4ae22ac2d0825
cd ../gdd-python-v0.8.0
uv sync --locked --dev --python 3.12
uv run --no-sync gdd --help
uv run --no-sync gdd validate examples/concert-0.3.gdd.yaml
```

`uv sync` creates a local `.venv` and installs the source plus locked test
dependencies. The example validation should exit 0. You can also use a normal
virtual environment and `python -m pip install -e .`; this installs the CLI and
runtime dependencies, while `uv sync --locked --dev` is the reproducible route
for the repository's development checks.

### Install a local wheel

From the v0.8.0 worktree above, build a wheel into a fresh location.
The verifier replays the Python tutorial bundled in that checkout.

```sh
GDD_BUILD_DIR="$(mktemp -d)"
uv build --wheel --out-dir "$GDD_BUILD_DIR"
uv run --no-sync python conformance/verify_readiness_wheel.py "$GDD_BUILD_DIR"/*.whl --output "$GDD_BUILD_DIR/installed-wheel.json"
```

The verifier creates a fresh environment, installs the wheel, and runs outside
the checkout without `PYTHONPATH`. It compares source, console and module CLI
results for current and legacy models, replays the native legacy example,
checks safe initialization, and compares the complete installed asset inventory
against exact source bytes. The resulting JSON is evidence for that local run.

For your own installation, create an environment outside the checkout. Set
`GDD_WHEEL` to the absolute path of the built wheel or the wheel downloaded from
the GitHub release. Check a downloaded wheel against its accompanying SHA256SUMS
before installation:

```sh
GDD_WHEEL="/absolute/path/to/gdd_validator-0.8.0-py3-none-any.whl"
GDD_ENV_DIR="$(mktemp -d)"
python3.12 -m venv "$GDD_ENV_DIR/venv"
"$GDD_ENV_DIR/venv/bin/python" -m pip install "$GDD_WHEEL"
cd "$GDD_ENV_DIR"
"$GDD_ENV_DIR/venv/bin/gdd" --help
"$GDD_ENV_DIR/venv/bin/python" -m gdd_validator --help
```

These shell examples use POSIX paths. On Windows the environment executables
are under `venv\Scripts` instead of `venv/bin`. Runtime schemas, viewer files,
starter templates and the standalone GDD skill are included in the wheel.
Running the CLI does not require an LLM account or agent service.

### Create a draft project

With the Python `gdd` command, choose a project directory that does not exist:

```sh
gdd init ./my-project --project-id project.my-project --title "My project"
gdd validate ./my-project/gdd.json
gdd validate ./my-project/gdd.json --profile readiness --scope action.main
gdd view ./my-project/gdd.json --output ./my-project/graph.html
```

Initialization creates `gdd.json`, `SOURCES.md` and `records.json`. It refuses
an existing directory and repeated initialization exits 1 without overwriting
files. The model check should exit 0. The readiness check should exit 1 because
the scaffold is a draft with an unresolved scope question. The view should exit
0; open the generated HTML file in your browser. Continue with
[the v0.8.0 Python tutorial](https://github.com/mikkelkrogsholm/gdd/blob/0dbb10b8c193f55c9777405de3f4ae22ac2d0825/docs/tutorial.md)
in that checkout to refine and implement a scope.

For validation reports, exit 0 means the requested checks passed; exit 1 means
a FAIL or DENIED result; exit 2 means unresolved or unsupported assessment.
Read the JSON checks and their dimensions, particularly when FAIL and UNKNOWN
occur together. [VALIDATOR.md](VALIDATOR.md) documents commands and links the
canonical assessment and trust contracts.

### Historical Python skill

From an installed wheel you can instead copy the included skill asset. This
example uses the environment created in the wheel-installation recipe above:

```sh
GDD_SKILL_COPY="$(mktemp -d)/gdd"
"$GDD_ENV_DIR/venv/bin/python" -I - "$GDD_SKILL_COPY" <<'PY'
from importlib.resources import files
from pathlib import Path
import shutil
import sys
source = Path(str(files("gdd_validator").joinpath("skill")))
shutil.copytree(source, Path(sys.argv[1]))
PY
```

For a copy from the tagged v0.8.0 wheel, use its bundled Python verifier.

```sh
"$GDD_ENV_DIR/venv/bin/python" -I "$GDD_SKILL_COPY/scripts/verify_assets.py"
```

## Optional browser checks

For the Rust concert app, use the [native browser tests](CONTRIBUTING.md#browser-checks).
Use the [pinned Python v0.8.0 worktree](#install-from-source) for all commands below. Its generated HTML file opens offline. Its browser
conformance harness needs Node.js 24 or later, Playwright 1.64.1 and the corresponding
Chromium build. Install these test-only dependencies into a fresh location:

```sh
GDD_BROWSER_DIR="$(mktemp -d)"
export GDD_PYTHON="$PWD/.venv/bin/python"
export GDD_PLAYWRIGHT_MODULE="$GDD_BROWSER_DIR/node_modules/playwright"
export PLAYWRIGHT_BROWSERS_PATH="$GDD_BROWSER_DIR/browsers"
export GDD_BROWSER_OUTPUT="$GDD_BROWSER_DIR/results"
npm install --prefix "$GDD_BROWSER_DIR" --no-audit --no-fund --save-exact playwright@1.64.1
node "$GDD_PLAYWRIGHT_MODULE/cli.js" install chromium
node conformance/run_browser.cjs
```

Run these commands from that Python worktree’s root after its source installation.
On supported Linux systems use `install --with-deps chromium` to install
required OS packages as well; that step may need administrator access.
[Playwright's browser installation documentation](https://playwright.dev/docs/browsers)
describes those dependencies. `GDD_BROWSER_EXECUTABLE` can optionally select
an existing compatible Chromium executable. `GDD_PYTHON`,
`GDD_PLAYWRIGHT_MODULE`, `PLAYWRIGHT_BROWSERS_PATH` and `GDD_BROWSER_OUTPUT`
make the test environment explicit and keep reports outside tracked evidence.
[VIEWER.md](VIEWER.md) explains what the browser checks assess.

For the Rust checkout, [CONTRIBUTING.md](CONTRIBUTING.md) describes the local
workspace tests, desktop viewer checks and native distribution verification.
