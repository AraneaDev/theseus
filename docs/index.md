---
layout: home
title: Theseus documentation
titleTemplate: false
hero:
  name: Theseus
  text: "Can your upgrade roll back?"
  tagline: "Test an installer in a disposable environment. Compare a clean install with an upgrade and check whether rolling back restores the original data."
  actions:
    - theme: brand
      text: Install
      link: /get-started/installation
    - theme: alt
      text: Run the example
      link: /get-started/first-run
---

<div class="kn-frame">
<img src="./images/tui-report.svg" alt="Theseus shows the stages of an interrupted rollback and the selected evidence record.">
</div>
<div class="kn-caption">The report links each stage to its recorded evidence. Use it to distinguish a failed check from an interrupted run.</div>

## Preview the standalone example

Start at the repository root after [installing Theseus and Docker](./get-started/installation.md).

```sh
cd examples/standalone
theseus validate
theseus
```

![The workbench preview shows the selected profile, scenario, environment and planned steps](./images/tui-preview.svg)

1. Press `p` to choose a profile and `s` to cycle through scenarios. Start with a clean install.
2. Check the **Will run** line and the environment in the [workbench](./guides/workbench.md). The preview waits for you to press `r` before executing the selection.
3. Repeat with the upgrade scenario. Follow the [first run](./get-started/first-run.md) to compare the executable version and retained data after each stage.

## What happens if the upgrade stops midway?

The [interrupted rollback example](../examples/interrupted-rollback/README.md) stops after the upgrade starts writing data. Compare a rollback that only replaces the binary with one that also restores the records.

- [Read the evidence](./reference/evidence.md) to match files, logs and exit codes to the result.
- [Recover a run](./operate/recovery.md) to check which resources still need cleanup.
- [Write a recipe](./reference/recipes.md) for your own installer.
- [All Theseus guides](./README.md)
