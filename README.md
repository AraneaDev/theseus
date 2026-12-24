<div align="center">

# Theseus

<img src="docs/media/mark.svg" width="56" alt="">

**What survives a failed upgrade?**

[Install](#install) · [Documentation](https://theseus.aranea.dev/) · [Tool page](https://aranea.dev/tools/theseus)

[![Release](https://img.shields.io/github/v/release/AraneaDev/theseus?label=release)](https://github.com/AraneaDev/theseus/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/AraneaDev/theseus/ci.yml?label=CI)](https://github.com/AraneaDev/theseus/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/AraneaDev/theseus?label=license&color=yellow)](./LICENSE)
[![Language](https://img.shields.io/github/languages/top/AraneaDev/theseus)](https://github.com/AraneaDev/theseus)
[![Last commit](https://img.shields.io/github/last-commit/AraneaDev/theseus?label=last%20commit)](https://github.com/AraneaDev/theseus/commits/main)
[![Platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-364fc7)](#install)
[![Conventional Commits](https://img.shields.io/badge/commits-conventional-fe5196?logo=conventionalcommits&logoColor=white)](https://www.conventionalcommits.org/)
[![MCP Observatory](https://mcpobservatory.com/servers/github:AraneaDev/theseus/badge.svg)](https://mcpobservatory.com/servers/github:AraneaDev/theseus/security)
[![Status](https://img.shields.io/badge/status-CLI%20downloads-blue)](#install)
[![Website](https://img.shields.io/badge/website-aranea.dev-0b7285)](https://aranea.dev/tools/theseus)

</div>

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

[License](LICENSE) · [Changelog](https://github.com/AraneaDev/theseus/blob/main/CHANGELOG.md)
