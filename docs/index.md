---
layout: home
title: Theseus documentation
titleTemplate: false
hero:
  name: Theseus
  text: "Test an upgrade and roll it back."
  actions:
    - theme: brand
      text: Install
      link: /get-started/installation
    - theme: alt
      text: Run the example
      link: /get-started/first-run
---

Start with a disposable Linux container. Preview the commands, run the recipe and check what changed at each stage. The report stays available after the container is gone.

![Theseus report showing the stages of an interrupted rollback and the selected evidence record](./images/tui-report.svg)

## Inspect a failed upgrade

The [interrupted rollback example](../examples/interrupted-rollback/README.md)
stops an upgrade after it starts writing data. Compare a rollback that only
replaces the binary with one that also restores the original records.

- [Use the workbench](./guides/workbench.md) to review the plan before running a command.
- [Read the evidence](./reference/evidence.md) to check which files, logs and exit codes support the result.
- [Recover a run](./operate/recovery.md) to review what still needs cleanup.

For your own installer, start with the [recipe reference](./reference/recipes.md).
The [documentation index](./README.md) includes native targets, plugin checks and MCP workflows.
