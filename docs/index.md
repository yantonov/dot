# dot documentation

## Using dot

- [Installation](../README.md#installation) covers automatic and manual setup.
- [Mechanics](../README.md#mechanics) explains where links go, when backups are created, and how to preview changes with `--dry-run`.
- [Technical notes](../README.md#technical-notes) describe which files and directories dot manages.
- [Windows symlinks](windows.md) explains how to resolve permission errors and why hard links and junctions cannot replace symlinks.

## Working on dot

- [Architecture](architecture.md) maps commands to source files and explains how operations share traversal and logging.
- [Coding conventions](conventions.md) covers Rust patterns, test helpers, CI, and releases.
- [Architectural decisions](DECISIONS.md) records accepted and rejected approaches and the reasons behind them.
- [Agent instructions](../AGENTS.md) lists the files to read before each kind of change and the checks to run before finishing.
