---
reader: someone choosing or running meow-unattended
answers: what posture meow-unattended prints, what its deny rules stop and what they don't
kind: reference
describes: [meow-unattended@0.7.2]
description: "Prints the posture an unattended run is held to from the [unattended] table a repository declares: the permission mode, the gates the run may decide, its release command and whether it may amend an approved record, with each deny rule and what the rules don't stop. It writes nothing, starts nothing and keeps nothing in context on every turn."
---

# meow-unattended

`meow-unattended plan` reads the `[unattended]` table in your repository's
`.meowpaw/profile.toml` and prints the posture a run is held to: the table with
each default filled in, each deny rule one a line, and what the deny rules
don't stop. It writes nothing and starts nothing. The run itself lives in the
Claude Code session, started by `/meow-loop:run`, and `meow-loop`'s hooks hold
it to the posture this unit prints.

## Install it

Add the marketplace and install the unit:

```bash
claude plugin marketplace add https://meow.retran.me/meowpaw/marketplace.json
claude plugin install meow-unattended@meowpaw
```

Installing this unit also enables `meow-core`, which ships the shared `paw` binary its launcher runs, and the platform keeps `meow-core` enabled while this unit is on, so you can't disable `meow-core` alone.

Its launcher stops on a Claude Code older than the version its `requires.toml` names, printing both versions, because the unit's behaviour was never seen on an older one.

## Declare the posture

A run's authority comes from this table and never from what a session would
default to:

```toml
[git]
trunk = "main"

[unattended]
permission_mode = "dontAsk"
gates = ["review", "merge"]
release = false
amend_approved = false
```

| Key               | Holds                                                                                           | Where it's absent  |
| ----------------- | ----------------------------------------------------------------------------------------------- | ------------------ |
| `permission_mode` | The mode the session must be in: one of `dontAsk`, `acceptEdits` or `auto`                      | unresolved, exit 3 |
| `gates`           | The gates the run may decide, each a step of the chain or `merge`; an empty list decides none   | unresolved, exit 3 |
| `release`         | The release command, run from the repository's root once after a merge, or `false` for none     | unresolved, exit 3 |
| `amend_approved`  | Whether the run may edit an approved requirement or decision in place, which the record forbids | `false`            |

The start command checks `permission_mode` against the mode the session is in
and refuses a mismatch with both modes named, because a run can't change the
session's mode and a mode it didn't declare is a posture nobody chose.
`bypassPermissions` is refused. `release = false` declares that the repository
has no release, and the run then releases nothing. `[git] trunk` has to be
declared, because the push rule needs a branch to protect.

## Print it

Run the launcher by its path in the installed unit, from the repository:

```bash
meow-unattended plan
```

It exits 0 for a resolved posture, 3 for an unresolved one and 2 for a usage
error, and it reports every refusal it finds before it exits, so one run names
every key a repository has to fix.

## What the deny rules stop

<!-- host-specific: claude -->

While a run is active, `meow-loop`'s guard denies:

- an Edit or a Write of `.meowpaw/**` and `.claude/**` in the work tree, so the
  run can't change its own posture or the session's settings;
- a `git push` whose text names the trunk or `HEAD`, or that names no branch,
  so the run lands work only through a pull request;
- an Edit or a Write of a file holding an approved requirement or decision,
  where `amend_approved` is `false`, a requirements topic file with one
  approved section included, so the run amends or withdraws an approved record
  only through a new one.

## The tools that need a person

<!-- host-specific: claude -->

While a run holds the session, this unit's hook denies each call to
`AskUserQuestion`, the one tool Claude Code names as needing a person, with a
reason telling the run to decide the question itself against the written
principles, and the denial joins the run's report. A run never waits on an
answer nobody will give. The hook denies the call and doesn't remove the tool,
because a plugin can't change the session's permission rules, and a deny rule
in the person's settings is the only way Claude Code removes a tool. In
`dontAsk` mode Claude Code denies the tool itself. An MCP tool marked as
needing a person matches no name the hook can list, so it passes the hook.

## Hooks

<!-- host-specific: claude -->

`guard` stops a question to a person while a run holds the session; the `meow-loop:run` skill says why, and no gate check holds the rule yet.

## What the deny rules don't stop

A Bash deny matches the command's text, so a push hidden in a script passes
it. A merge through the code host's interface needs no push, so no deny rule
stops it, and the checks the run makes before a merge hold it. A new record
whose front matter supersedes or withdraws an approved one retires it without
editing its file, and `paw withdraw` edits a topic file from Bash, so no deny
rule stops either of those.

## What it reports instead of a plan

Each refusal is a line starting `unresolved:` and the exit status is 3:

| State                                                  | Reported as                                                              |
| ------------------------------------------------------ | ------------------------------------------------------------------------ |
| No profile, or no `[unattended]` table                 | `unresolved: no [unattended] table in .meowpaw/profile.toml`             |
| The profile isn't valid TOML                           | `unresolved: the profile doesn't parse: <reason>`                        |
| A required key is missing                              | `unresolved: [unattended] <key> is not declared`, once for each          |
| `permission_mode` is `bypassPermissions` or not listed | `unresolved: [unattended] permission_mode <value> is refused`            |
| A gate outside the steps and `merge`                   | `unresolved: [unattended] gates names <value>, which is not a gate`      |
| `gates` isn't a list of strings                        | `unresolved: [unattended] gates <value> is not a list of strings`        |
| `release` is neither a string nor `false`              | `unresolved: [unattended] release <value> is not a command or false`     |
| `amend_approved` isn't `true` or `false`               | `unresolved: [unattended] amend_approved <value> is not true or false`   |
| The profile declares no `[git] trunk`                  | `unresolved: [git] trunk is not declared, so the push rule has no trunk` |

On a machine where the core unit's binary isn't found, the launcher reports
that and names `meow-core`, which ships the shared binary.

## What it costs you

The unit ships no skill, so it keeps nothing in context on every turn, and its
budget states zero characters. It runs the shared binary that `meow-core`
ships, and needs git on the machine.

## Read a subcommand's help

`meow-unattended --help` lists the subcommands, and `meow-unattended <subcommand> --help` names
what it determines, what you read to reach the same answer without the tool,
and the first word of each kind of line it prints. A test holds each
subcommand's output to those words.

## What it needs

<!-- host-specific: claude -->

Claude Code 2.1.283 or later, declared in
`plugins/meow-unattended/requires.toml`, git, and the `meow-core` unit.
