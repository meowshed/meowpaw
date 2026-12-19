# meow-checks

## 0.15.4

- Runs the shared executable from meow-full 0.3.0, which drops the `paw route-guard` and `paw route-prompt` subcommands; the unit itself is unchanged.

## 0.15.3

- Refreshes launchers, cache resolution, Pi packaging and the shared executable.

## 0.15.2

- Its launcher runs the shared executable, which now reads grouped requirements and runs `paw reset`; the unit itself is unchanged.

## 0.15.1

- Its launcher runs the build beside it in a checkout. An installed unit resolves its binary as before.
- With no binary, `evidence`, `state`, `tree`, `local` and `doctor` exit 3 and name the cause where they printed a usage line.

## 0.15.0

- Its launcher runs the shared executable, which now reads the record ADR-3090 describes; the unit itself is unchanged. This release retires epics and tasks. Before using it, run `paw upgrade` to preview and `paw upgrade --write` on a branch: `paw` refuses a record holding `tasks/` or `epics/` until then.

## 0.14.1

- Its launcher runs the shared executable, which now carries `serde_json` 1.0.154 and `sha2` 0.11.1; the unit itself is unchanged.

## 0.14.0

- Every unit's `requires.toml` now states its layer, the units it needs and, in a pack, the range of `meow-core` versions it works with, and the check fails a unit missing one.
- Its launcher stops on a Claude Code older than the version its `requires.toml` names, printing both versions.

## 0.13.0

- The shared executable the unit's launcher runs is now named `paw`; reinstall the unit, because an install from before this release keeps no binary under the old name.
- A test pins each subcommand's output to the words it opens with.
