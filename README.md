<div align="center">

# Theseus

<img src="docs/media/mark.svg" width="56" alt="">

**What survives a failed upgrade?**

[Install](#install) · [Documentation](https://araneadev.github.io/theseus/) · [Tool page](https://aranea.dev/tools/theseus)

[![Release](https://img.shields.io/github/v/release/AraneaDev/theseus?label=release&include_prereleases)](https://github.com/AraneaDev/theseus/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/AraneaDev/theseus/ci.yml?label=CI)](https://github.com/AraneaDev/theseus/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/AraneaDev/theseus?label=license&color=yellow)](./LICENSE)
[![Language](https://img.shields.io/github/languages/top/AraneaDev/theseus)](https://github.com/AraneaDev/theseus)
[![Last commit](https://img.shields.io/github/last-commit/AraneaDev/theseus?label=last%20commit)](https://github.com/AraneaDev/theseus/commits/main)
[![Platform](https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-364fc7)](#install)
[![Conventional Commits](https://img.shields.io/badge/commits-conventional-fe5196?logo=conventionalcommits&logoColor=white)](https://www.conventionalcommits.org/)
[![MCP Observatory](https://mcpobservatory.com/servers/github:AraneaDev/theseus/badge.svg)](https://mcpobservatory.com/servers/github:AraneaDev/theseus/security)
[![Status](https://img.shields.io/badge/status-source%20releases-blue)](#install)
[![Website](https://img.shields.io/badge/website-aranea.dev-0b7285)](https://aranea.dev/tools/theseus)

</div>

Theseus runs an installer in disposable Linux containers. Save the commands, logs and file checks from each stage so you can review a release after the containers are gone.

![An interrupted rollback and its evidence in the report viewer](docs/images/tui-report.svg)

## Install

Choose a [source release](https://github.com/AraneaDev/theseus/releases) and check the [CI results](https://github.com/AraneaDev/theseus/actions/workflows/ci.yml) for that revision. See the [installation guide](docs/get-started/installation.md) for platform limits.

From a source checkout with stable Rust, run the following commands at the repository root. Validation works offline once installed. Running a recipe requires Docker and a reachable daemon.

```sh
cargo install --path . --locked
theseus validate --recipe examples/interrupted-rollback/restore-data.toml
```

## Check a rollback

Validation checks the recipe without running it. Follow the [interrupted upgrade example](examples/interrupted-rollback/README.md) to compare two repairs. One restores the binary. The other also restores the records. Check the saved evidence to see which repair preserves the data.

[Run your first recipe](docs/get-started/first-run.md) · [Read the evidence](docs/reference/evidence.md)

[License](LICENSE) · [Changelog](CHANGELOG.md)
