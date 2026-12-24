# Validation and acceptance scope

Run every command below from the repository root. See [installation and
controller qualification](../get-started/installation.md) for supported targets
and filesystem boundaries.

Release acceptance requires the same source to pass all three native host jobs
and all eight Linux Docker suites. Native inherited-stdio qualification must
cover both ordinary Rust launchers and CPython `Popen` / `CreatePipe` launchers,
alongside actual-binary suites. Every required launcher must pass; a passing
Rust launcher alone does not establish platform acceptance. Consult the
[source-specific CI
results](https://github.com/AraneaDev/theseus/actions/workflows/ci.yml).

A pull request that only changes `README.md`, `ROADMAP.md`, `CHANGELOG.md` or
files under `docs/` skips the native and Docker suites. The exception is
`docs/agents/mcp-server.md`, whose examples a unit test checks. Every push to
`main` runs all suites.

Run the shared CI checks locally before pushing, without registering a runner.
The optional [commit hooks](#commit-style-and-local-hooks) do not run them. Python 3, a native stable Rust toolchain with rustfmt and
clippy, and Node.js for the existing observer controls must be available. Use
Python 3.12 or newer on Windows and the checked Git-for-Windows Bash for the two
POSIX guest-script byte oracles.

| Native machine | Full local native validation |
| --- | --- |
| Linux | `python3 scripts/validate.py native` |
| macOS | `python3 scripts/validate.py native` |
| Windows (PowerShell) | `python scripts/validate.py native` |

Windows VT acceptance tests preserve all ten paste-delimiter splits as separate
`WriteConsoleInputW` batches into the real console reader, proving the first
batch was consumed without an event before submitting the second. A separate
required test sends the complete paste through the ConPTY pipe and checks the
literal Unicode/newline paste, controls, standalone Escape and mode restoration.
The public preview test also splits every payload boundary between complete paste
delimiters into two real pipe writes and checks that neither starts a run or quits.
On the Windows 26100 runner, the retained diagnostic showed that splitting the
raw pipe write after `ESC[2` lost that prefix before any native input record
reached the reader. These tests therefore make no claim that this ConHost
preserves VT sequences across arbitrary raw-pipe write boundaries; the diagnostic remains separate
from release acceptance.

## Docker acceptance

On Linux, also run `python3 scripts/validate.py docker` for all eight required
real Docker suites. This uses one trusted fixture build, one test precompile and
one shared 70-minute acceptance budget. Docker must be reachable; preparation
pulls `ubuntu:24.04` and records the exact image ID used for the MCP fixtures.
The server suite uses the real production `serve` binary over ordinary pipes. No
client, public MCP service, model or credentials are needed.

Full CI runs the three native host jobs and the Docker job in parallel. All four
jobs must pass on the same source. The shared Docker budget starts in the Docker
job itself.

## Receipts and required execution

The script prints its evidence directory (outside the source tree by default).
`--evidence /absolute/new-directory` chooses a retained location outside the
source tree. Receipts contain exact argv, exit codes, logs, compiler host, OS
version/build, source commit, tracked/untracked source-byte hash, dirty/diff
identity and pinned binary hashes. Missing tools/fixtures, artifact replacement,
source changes during validation, failed spawns and watchdog expiry fail
validation. Checked-in required case inventories in
`scripts/validation_cases.json` bind all eight Docker suites and filtered native
controls to named passing executions; zero-test or partial runs fail even when
Cargo returns 0. Not-run cases remain failures. CI invokes the same script
stages and uploads diagnostic logs even on failure. The additional Windows CI
observer uploads bounded in-flight close-model checkpoints; the native model
test itself runs locally too.

One machine validates its **native OS only**. Other native OS results are
recorded as `NOT_RUN`; cross-compilation and Linux containers do not establish
Windows or macOS runtime acceptance. Run the same source on those actual
operating systems for the required three-host gate. The [CI
results](https://github.com/AraneaDev/theseus/actions/workflows/ci.yml) record
that gate for each source revision.

## Trusted native fixtures

Application process tests require the trusted native fixture built by
`tests/support/build_host_fixture.py`. It copies the default-feature production
application before feature builds can replace Cargo output, then separately pins
the native host fixture, application test graph and supervised MCP fixture.
Cargo JSON artifact records and graph features identify each executable in an
owned temporary directory. `artifacts.json` records their
source/features/paths/hashes; CI rechecks all pinned hashes after workspace
tests so feature rebuilds cannot replace the binaries being exercised. Release
host features exclude test-support and the application test graph includes it.
Missing `THESEUS_HOST_TEST_FIXTURE` is a test failure. In PowerShell, set it
with `$env:THESEUS_HOST_TEST_FIXTURE = python
tests/support/build_host_fixture.py`. The fixture is a test tool and is not
installed as an application command.

CI explicitly runs Unix `pty_master_` mode controls, Windows actual-library
`conpty_legacy_crossterm` controls and the Windows
`conpty_backpressure_close_model` target with `--features test-support --lib` on
`theseus-host`, in addition to the native application targets. Ordinary cargo
test alone does not replace these required acceptance invocations. Python
version, guest byte-oracle output and raw guest-template bytes/counts/hashes are
retained. Windows preparers require Python 3.12 or newer. Two repository-owned
POSIX guest script oracles on Windows additionally require the checked
Git-for-Windows Bash; it is not used to launch Theseus or establish native host
behavior. Missing prerequisites fail. Default fixtures require no user
credentials, vendor clients, models, GUI session or nested VM; external
real-client tests have separate inputs.

## Native lifecycle boundaries

Cancellation registration is scoped to the active CLI/TUI run. Windows console
Ctrl-C and Ctrl-Break request cancellation; raw TUI Ctrl-C uses its existing key
handling. Console close, logoff, and shutdown still have Windows-imposed process
termination deadlines, so these events cannot guarantee completion of cleanup.
The TUI restores the terminal before joining outstanding engine work;
exceptional native cleanup can delay process return beyond the interactive quit
deadline. Cancellation bounds assume a healthy native kernel. If a kernel
operation does not resolve, its owned storage must remain retained; no hard
kernel-hang deadline or detached cleanup success is claimed. Host recovery
commands use POSIX shell quoting on Unix and PowerShell quoting on Windows.
Displayed non-Unicode paths may be lossy and are not exact copyable argv.

## Acceptance coverage

Regular tests include wide/narrow TestBackend behavior and actual Unix PTY
startup/error/restoration. Synthetic large-report public CLI PTYs reach records
beyond 65,535, filter-cache overflow, full Unicode detail, comparison difference
101 and logs beyond 64 KiB while checking offline Docker sentinels and unchanged
source bytes. These are UI fixtures, not a claim of a real 70,000-file
installation. Docker acceptance is opt-in locally and explicitly required in CI;
missing Docker is a failed prerequisite, never a passing skip. Healthy and
broken fixtures exercise all profiles/scenarios, stale PATH, permissions,
preservation, leftovers, baseline deletion, limits, and cancellation. Reinstall
acceptance covers both profiles, reset/duplicate settings, changed mode,
added/removed children, an installer rejecting an existing installation,
timeout, and cancellation during the second invocation. Interruption acceptance
covers the four profile/scenario combinations, actual partial bytes and retained
data, descendant stop, same-ID restart without setup or input recopy, invalid
readiness, early completion, recovery failures, transport errors, timeout and
cancellation before readiness, while stopped and during restart. Downgrade
acceptance covers both profiles and policies, real old-data readers, silent
reader omissions, lost records, changed binary/mode/link/configuration,
added/removed data children, wrong status/marker, unexpected success, missing
receipt/reference, transport failure, truncated output and timeout/cancellation.
Rollback acceptance covers both profiles and restoration policies, exact failure
and Changed evidence, complete mapped backup/restoration checks,
runtime/readers, source/backup corruption, baseline-root protection,
no-op/partial restoration, metadata/link/child changes, reference timing and
timeout/cancellation. Interrupted-rollback acceptance adds both
profiles/policies with same-ID stop and restart, original/immediate/fresh
reference boundaries, typed runtime/reader proof, faults that block restoration
and exact owned teardown. Default animation PTYs exercise frames, skips,
discarded input, opt-outs, active cancellation, signals, errors and terminal
restoration. All eight ignored Docker test binaries, including `mcp_docker` and
`mcp_server_docker`, are explicitly required in one CI job. Actual PTYs exercise
narrow live selection, new-report comparison visibility, offline viewing, and
terminal recovery.

## Separate real-artifact rehearsals

A separate real Phrourion 0.8.1 → 0.8.2 rehearsal passed all four matrix entries
and 32 declared checks, using actual binaries, controlled configuration and a
binary-copy install/remove recipe. This tests that declared cleanup contract; it
does not claim native Phrourion uninstall support. A same-artifact Phrourion
0.8.2 reinstall rehearsal also passed both profiles and 24 checks, including
stable binaries/configuration, runtime behavior, retention, and owned cleanup,
under that same binary-copy contract. Synthetic fixtures remain reproducible in
this repository; real binary artifacts/reports are local evidence.

## Regenerating screenshots

The workbench images in `docs/images/` are generated, not hand-edited. With
`tmux` on `PATH` (Linux or macOS), run from the repository root:

```sh
python3 scripts/screenshots.py            # build, then capture all quick scenes
python3 scripts/screenshots.py --live     # also a live run and its cancellation (needs Docker)
python3 scripts/screenshots.py --binary target/release/theseus --scenes preview,editor
python3 scripts/hero_gif.py               # the opening GIF, from a live run (needs Docker, rsvg-convert and ffmpeg)
```

Each scene runs the real binary with `--no-animation` in a detached 224×58 tmux
session, from a copy of the example inputs in `<tmp>/theseus-demo`, and converts
the captured ANSI screen to a self-contained 1920×1080 SVG. Both scripts fail if any image
would contain your home directory or user name. The report scenes use the
git-ignored saved run `examples/interrupted-rollback/.theseus-runs/1793309242520942542-1672854`
(or `--report-run DIR`). Without it the script records a new run of that example
in Docker, and skips the scenes if that fails. Converter tests run without tmux:
`python3 tests/support/screenshots_test.py` and
`python3 tests/support/hero_gif_test.py`.

## Commit style and local hooks

Commit subjects and pull request titles use Conventional Commits:
`type(scope): summary`, where the type is one of `feat`, `fix`, `perf`,
`refactor`, `docs`, `test`, `ci`, `chore` or `style`. The scope is optional and
`!` marks a breaking change. Check a subject by hand:

```sh
scripts/check-commit-style.sh "fix(tui): keep the selector in view"
```

The `Commit style` workflow runs the same script on every pull request title and
every commit subject in the pull request. Its job is named `title`.

The repository ships two optional hooks. Enable them once per clone:

```sh
git config core.hooksPath .githooks
```

`commit-msg` rejects a subject that does not match the style. `pre-commit` runs
`cargo fmt --all -- --check`, so it is fast and changes nothing. The full
validation above stays a manual step, and CI runs it on every pull request.

## Releases

Releases are managed by release-please (`release-please-config.json` and
`.release-please-manifest.json`). The configuration has one package, the
repository root, with the `rust` release type. Its strategy reads the root
`Cargo.toml` workspace members and writes the same version into the root
`Cargo.toml`, every member `Cargo.toml` and every workspace entry in
`Cargo.lock`, so all six crates always share one version and `--locked` builds
keep working. A commit under `crates/` counts toward the root release. Only the
root version gets a GitHub release and a `vX.Y.Z` tag. Do not add per-crate packages
or the `cargo-workspace` and `linked-versions` plugins: with them a root-only
release can bump member `Cargo.toml` files while leaving their `Cargo.lock`
entries at the old version. `feat`, `fix`, `perf` and `refactor` commits appear
in the changelog. The other types are hidden.

Leave `separate-pull-requests` at its default. The release gate recognizes the
single `release-please--branches--main--components--theseus` branch. Release
Please only prepares the PR. Its manual dispatch cannot publish.

On pushes and manual runs, a read-only job checks the manifest on current
main against the latest published GitHub release. While the versions differ,
the PR writer stays idle. A tag alone does not count as publication. If a
change landed during that interval, run Release Please on main after the
release appears or let the next qualifying push pick it up.

Only a push to main changing the manifest version can publish. The read-only
CI gate requires the exact merged release PR with its pending label and a
matching Cargo version. It checks all three host jobs, the eight-suite Docker
job and the separate sidecar job, including required steps, for this SHA and
run attempt. Missing, skipped, failed or duplicate results block publication.
The sidecar job verifies the named test in `scripts/validation_cases.json`
against Cargo's output. A run with zero matching tests fails.
Each native job packages the optimized CLI, extracts the archive, checks the
version and help output, and validates both bundled rollback recipes. The
write job checks each archive against its runner's digest before creating
the tag at the accepted commit. It verifies the tag, publishes the three
archives and `SHA256SUMS`, and updates the PR labels. It never adopts an
existing tag or looks up a newer branch tip.

Run `python3 scripts/release_gate_test.py` from the repository root with
Python 3.11 or newer. These offline checks include the workspace versions,
lockfile entries, latest changelog heading and vendored Crossterm inventory.
The main push gate runs them before issuing publication outputs. If acceptance
fails transiently, rerun the failed jobs of that push. Jobs that passed keep
their result and their tested download, because every attempt of a run uses the
same commit. A host job that runs again replaces its own download. If an
unpublished version needs a source fix,
retire its pending label and merge the fix through review. While automatic PR
preparation is paused, prepare a replacement release PR manually on the
release branch with the pending label and a fresh version across all release
files. Require the same checks and final main acceptance.
If the tag was already created, inspect the tag SHA, release and PR labels
before manual recovery. Never move a published tag.

The workflow opens release pull requests with the `RELEASE_PLEASE_TOKEN`
repository secret, which is a fine-grained personal access token with
contents and pull-request write access. Pull requests opened with the default
`GITHUB_TOKEN` start no workflows. The required CI and `title` checks would then
never run on the release pull request, and it could not be merged under branch
protection. Without the secret the workflow falls back to `GITHUB_TOKEN`.

## Related documentation

- [Installation](../get-started/installation.md): native architectures and host/guest distinctions.
- [MCP server](../agents/mcp-server.md): required ordinary inherited-pipe acceptance.
- [Evidence](../reference/evidence.md): interpreting report and command outcomes.
- [Roadmap](../../ROADMAP.md): capabilities outside the current contract.

[Documentation index](../README.md) · [Project README](../../README.md)

