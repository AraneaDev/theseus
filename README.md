<!-- aranea-top:start -->
<div align="center">

<h1><picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/media/banner-light.svg">
  <img src="docs/media/banner.svg" alt="Theseus: What survives a failed upgrade?" width="100%">
</picture></h1>

[Install](#install) · [Documentation](https://theseus.aranea.dev) · [Tool page](https://aranea.dev/tools/theseus)

[![Release](https://img.shields.io/github/v/release/AraneaDev/theseus?label=release&labelColor=191d26&color=00744a)](https://github.com/AraneaDev/theseus/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/AraneaDev/theseus/ci.yml?branch=main&label=CI&labelColor=191d26)](https://github.com/AraneaDev/theseus/actions/workflows/ci.yml)
[![Tested on Linux, macOS, Windows](https://img.shields.io/badge/tested%20on-Linux%20%7C%20macOS%20%7C%20Windows-5b3fe0?labelColor=191d26)](https://github.com/AraneaDev/theseus/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/AraneaDev/theseus?label=license&labelColor=191d26&color=5b3fe0)](LICENSE)
[![MCP Observatory](https://mcpobservatory.com/servers/github:AraneaDev/theseus/badge.svg)](https://mcpobservatory.com/servers/github:AraneaDev/theseus)

</div>
<!-- aranea-top:end -->

Theseus runs an installer in disposable Linux containers. Save the commands, logs and file checks from each stage so you can review a release after the containers are gone.

![A recorded session: the recipe preview, a live run of four scenarios, then the files one stage left behind](docs/images/hero.gif)

## Install

[Download the CLI](https://github.com/AraneaDev/theseus/releases/latest) for Linux x64, macOS Apple silicon or Windows x64. Starting with 2.1.1 each release includes archives, SHA-256 checksums and a rollback example. For older releases, use [the source installation](https://theseus.aranea.dev/get-started/installation).

Compare the archive's SHA-256 digest with its entry in `SHA256SUMS`. Extract it to a new directory and open that directory in your terminal. On Windows, use `.\theseus.exe` in place of `./theseus`.

```sh
./theseus --version
./theseus validate --recipe examples/interrupted-rollback/restore-data.toml
```

Validation works offline. Running a recipe requires Docker and a reachable daemon. The [installation guide](https://theseus.aranea.dev/get-started/installation) covers supported hosts, verification and upgrades.

## Check a rollback

Validation checks the recipe without running it. Follow the [interrupted upgrade example](examples/interrupted-rollback/README.md) to compare two repairs. One restores the binary. The other also restores the records. Check the saved evidence to see which repair preserves the data.

[Run your first recipe](https://theseus.aranea.dev/get-started/first-run) · [Read the evidence](https://theseus.aranea.dev/reference/evidence)

<!-- aranea-end:start -->

---

[Documentation](https://theseus.aranea.dev) · [Changelog](CHANGELOG.md) · [License](LICENSE)

See the other [Aranea tools](https://aranea.dev/tools).

<!-- aranea-end:end -->
