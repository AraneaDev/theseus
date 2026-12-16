# Installation and controller scope

## Download the CLI

Choose the archive for your controller and download `SHA256SUMS` from the
[same GitHub release](https://github.com/AraneaDev/theseus/releases/latest).
Binary downloads start at 2.1.1. The CLI includes the terminal UI. The
archives also contain both interrupted rollback recipes and their inputs.
The separate native integration helper and development fixtures require a source build.

| Controller | Archive suffix | Check the downloaded file |
| --- | --- | --- |
| Linux x64 (Ubuntu 24.04) | `x86_64-unknown-linux-gnu.tar.gz` | `sha256sum FILE` |
| macOS 15 Apple silicon | `aarch64-apple-darwin.tar.gz` | `shasum -a 256 FILE` |
| Windows x64 (Server 2025) | `x86_64-pc-windows-msvc.zip` | `Get-FileHash FILE -Algorithm SHA256` |

Replace `FILE` with the archive path. Compare the digest with the matching
line in `SHA256SUMS` before extracting. The Windows and macOS binaries are
not signed by Aranea. Follow your system's software policy.

Open the extracted directory and check that the version matches the release.
In PowerShell use `.\theseus.exe` instead of `./theseus`.

```sh
./theseus --version
./theseus validate --recipe examples/interrupted-rollback/restore-data.toml
```

Keep each version in its own directory. To upgrade or roll back, change which
directory you use or put on your PATH. Before removing a directory, finish
active runs, clean up Docker resources and save your recipes and run evidence.
Theseus runs Linux guests through Docker. See [your first run](first-run.md).

## Build from source

Run these commands at the root of the source checkout.

Theseus targets native Linux, macOS and Windows controllers with a current
stable Rust toolchain:

```sh
cargo build --workspace --release --locked
cargo install --path . --locked
theseus --help
```

Docker CLI and a reachable Docker daemon are required for execution and cleanup.
Validation and saved report viewing work offline. Docker access is configured by
you; Theseus does not change daemon settings or user groups. Recipes are
intended for maintainer-controlled inputs. A container is not a hostile-code
sandbox.

## Pin, upgrade, roll back and uninstall

Choose a tag from [source releases](https://github.com/AraneaDev/theseus/releases)
and check the full [CI run](https://github.com/AraneaDev/theseus/actions/workflows/ci.yml)
for its commit. The historical v1.0.1 release had a failed Windows check.
Use a fresh checkout for each version. In the following commands, replace
`TAG` with the chosen tag, including the leading `v`.

```sh
git clone --branch TAG --single-branch https://github.com/AraneaDev/theseus.git theseus-TAG
cd theseus-TAG
git rev-parse HEAD
git status --short
```

Compare the full commit ID with the accepted CI revision and confirm the status
output is empty before installing. Keep the prior checkout and its commit ID.
The CLI version alone cannot identify a rebuild from a different commit.

1. Before switching versions, finish active runs and resolve outstanding
   cleanup with the version that created the resources. Preserve private run
   evidence and recipes separately.
2. Run `cargo install --path . --locked` from the chosen checkout. Check
   `theseus --version` and `theseus validate --recipe examples/standalone/theseus.toml`.
   Confirm your shell resolves the intended executable.
3. To roll back, repeat the install and checks from the prior clean checkout.
   Keep the newer reader available for newer evidence formats.
4. To remove a Cargo installation, run `cargo uninstall theseus`. If you used
   a custom Cargo install root, supply that same `--root` for removal.
   Uninstalling the CLI leaves recipes, saved runs and Docker resources in
   place. Complete cleanup before uninstalling.

## Native controllers and release qualification

Release acceptance requires the same source to pass all three native host jobs
and all eight Linux Docker suites, plus the separate private daemon job. Native inherited-stdio qualification must
cover both ordinary Rust launchers and CPython `Popen` / `CreatePipe` launchers,
alongside actual-binary suites. Every required launcher must pass; a passing
Rust launcher alone does not establish platform acceptance. Consult the
[source-specific CI
results](https://github.com/AraneaDev/theseus/actions/workflows/ci.yml).

Default push and pull-request CI requires the full application workspace on:

| Runner | Native architecture / Rust host | Filesystem qualification |
| --- | --- | --- |
| Ubuntu 24.04 | x86-64 / `x86_64-unknown-linux-gnu` | Local Linux filesystem |
| macOS 15 | arm64 / `aarch64-apple-darwin` | Local APFS; strict roots reject aliased ancestors |
| Windows Server 2025 | x86-64 / `x86_64-pc-windows-msvc` | Local NTFS for writable evidence |

Each native job asserts its compiler host and records the compiler, image and
actual OS version/build. The Windows runner has reported build 26100; the runner
label alone does not establish runtime acceptance. Release acceptance requires
all three native jobs and all eight Ubuntu Docker gates on the same source.
Execution on Windows builds before 26100 remains unverified. Other
architectures, network filesystems and native macOS/Windows guest environments
are outside this initial scope.

Unix private creation, no-follow traversal and sync-error propagation remain in
effect. Windows evidence uses retained identity/reparse checks, file flushing
and atomic publication on local NTFS; this is not a claim of power-loss
directory persistence. Strict macOS fixture roots use recorded canonical
temporary ancestry; normal-root alias acceptance and strict-root rejection are
tested separately. Native names are filesystem qualified: Linux tests include
invalid UTF-8 and Windows tests include unpaired UTF-16, while APFS rejects
invalid UTF-8 creation. Stored report and artifact references remain validated
UTF-8 with POSIX `/` paths. Windows input execute permissions are declared guest
data; see [input materialization](../reference/recipes.md#inputs-and-execution).

Native CLI and PTY/ConPTY tests cover actual application input, resize, errors,
terminal mode restoration, EOF and owned cleanup. Windows records exact active
input/output mode words for default and adverse starting profiles before harness
cleanup. Its real pressure/EOF/job/close tests also use a controlled
blocking-close **MODEL** to check drain/join ordering; that model does not
establish older-kernel behavior. The Linux-only first-scene `LD_PRELOAD`
write-error injection is supplemental; native engine-error restoration remains
required on every host. The MCP server has a separate ordinary inherited-pipe
qualification and actual binary suite; the coupled terminal transport does not
establish that acceptance. Release acceptance requires same-source
Linux/macOS/Windows inherited-stdio qualification and actual-binary suites;
consult the source-specific [required CI
results](https://github.com/AraneaDev/theseus/actions/workflows/ci.yml). Native
guest adapters, service/session/GUI or VM behavior and external real-client
prerequisites remain separate acceptance work; Linux Docker tests do not
establish them.

## Related documentation

- [First run](first-run.md): validate a recipe and explicitly start a run.
- [Validation](../contribute/validation.md): run the required native and Docker gates.
- [Recipes](../reference/recipes.md): guest images, input permissions and environment.
- [MCP server](../agents/mcp-server.md): inherited-pipe qualification is a separate contract.

[Documentation index](../README.md) · [Project README](../../README.md)

