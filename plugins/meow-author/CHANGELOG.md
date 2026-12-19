# meow-author

## 0.11.0

- The `write` skill's steps cite the rule they apply by its identifier, where they restated it.

## 0.10.3

- Fixes authoring checks and refreshes launchers, Pi packaging and the shared executable.

## 0.10.2

- Its launcher runs the shared executable, which now reads grouped requirements and runs `paw reset`; the unit itself is unchanged.

## 0.10.1

- Its launcher runs the build beside it in a checkout. An installed unit resolves its binary as before.

## 0.10.0

- Its launcher runs the shared executable, which now reads the record ADR-3090 describes; the unit itself is unchanged. This release retires epics and tasks. Before using it, run `paw upgrade` to preview and `paw upgrade --write` on a branch: `paw` refuses a record holding `tasks/` or `epics/` until then.

## 0.9.1

- Its launcher runs the shared executable, which now carries `serde_json` 1.0.154 and `sha2` 0.11.1; the unit itself is unchanged.

## 0.9.0

- Every unit's `requires.toml` now states its layer, the units it needs and, in a pack, the range of `meow-core` versions it works with, and the check fails a unit missing one.
- Its launcher stops on a Claude Code older than the version its `requires.toml` names, printing both versions.
- `meow-author check` excuses the prose gate's judge only where the gate's hook declares a timeout of at most 120 seconds.

## 0.8.0

- The shared executable the unit's launcher runs is now named `paw`; reinstall the unit, because an install from before this release keeps no binary under the old name.
- Each tool a prompt grants names the step that uses it in the unit's page.
- A test pins each subcommand's output to the words it opens with.
