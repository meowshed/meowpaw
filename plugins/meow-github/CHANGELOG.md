# meow-github

## 0.19.2

- Runs the shared executable from meow-full 0.3.0, which drops the `paw route-guard` and `paw route-prompt` subcommands; the unit itself is unchanged.

## 0.19.1

- Resolves decisions and defects from the directories declared in `.meowpaw/profile.toml` instead of fixed paths.
- Unifies guard shell parsing to close hook bypasses and refreshes launchers and the shared executable.

## 0.19.0

- `meow-github retire --base <rev>` closes as not planned the open issue of each decision and defect deleted since `<rev>`.

## 0.18.1

- Its launcher runs the build beside it in a checkout. An installed unit resolves its binary as before.
- With no binary, `project`, `sync` and `upgrade` exit 3 and name the cause where they printed a usage line.

## 0.18.0

- `project` and `sync` map one decision or defect to one issue, and take no epic. A task's issue is no longer projected.
- `meow-github upgrade` closes the issues of archived tasks after the record's upgrade has merged, and leaves a live record's issue and any unmapped issue alone.
- This release retires epics and tasks. Before using it, run `paw upgrade` to preview and `paw upgrade --write` on a branch: `paw` refuses a record holding `tasks/` or `epics/` until then.

## 0.17.1

- Its launcher runs the shared executable, which now carries `serde_json` 1.0.154 and `sha2` 0.11.1; the unit itself is unchanged.

## 0.17.0

- Every unit's `requires.toml` now states its layer, the units it needs and, in a pack, the range of `meow-core` versions it works with, and the check fails a unit missing one.
- Its launcher stops on a Claude Code older than the version its `requires.toml` names, printing both versions.
- Its page opens with how it serves GitHub as the code host and GitHub Issues as the tracker.
- `meow-github protections` prints which of six protections are in force on the trunk the profile declares, and changes none of them.
- `irreversible-guard` asks before each merge, release and issue or pull request write in a session a person attends, and asks again for the next one.

## 0.16.0

- The shared executable the unit's launcher runs is now named `paw`; reinstall the unit, because an install from before this release keeps no binary under the old name.
- A test pins each subcommand's output to the words it opens with.
