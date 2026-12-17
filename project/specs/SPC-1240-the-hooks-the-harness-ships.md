---
id: SPC-1240
artifact: spec
status: live
revised: 2026-12-13
states:
  [
    REQ-1426,
    REQ-2710,
    REQ-2712,
    REQ-2714,
    REQ-2716,
    REQ-2718,
    REQ-2720,
    REQ-2722,
    REQ-2724,
    REQ-2726,
    REQ-2727,
    REQ-2728,
    REQ-2730,
    REQ-2798,
    REQ-5200,
  ]
---

# The hooks the harness ships

## Scope

This covers every hook a unit of the harness declares in Claude Code: how it
answers, how much work it does, what it never does, how it is declared, what it
does when its program is missing, and the check that holds all of it. It is a
contract across the units that ship hooks: each unit's own specification states
what its hook checks, and this one states what every hook keeps.

The text of a prompt hook belongs to the specification of how the harness
writes a prompt, and how a Pi package's extension stands in for a hook belongs
to the specification of the Pi packages.

## Boundary

| Surface                                | What it is                                                                   |
| -------------------------------------- | ---------------------------------------------------------------------------- |
| `plugins/<unit>/hooks/hooks.json`      | The unit's hooks: the event, the matcher, the command and its timeout        |
| `plugins/<unit>/bin/<launcher>`        | The launcher a hook's command runs, with one subcommand                      |
| `plugins/meow-core/hooks/`             | The two scripts `meow-core`'s `SessionStart` hooks run, which need no binary |
| `plugins/<unit>/README.md`, `## Hooks` | One sentence per hook saying what it stops                                   |
| `meow-author check`                    | The check that fails a hook breaking a rule below, run in the `lint` stage   |

The hooks the units declare:

| Unit              | Event                                           | Subcommand           | What it stops                                                                                                     |
| ----------------- | ----------------------------------------------- | -------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `meow-core`       | `SessionStart`                                  | `write-root`         | Nothing: it records where the unit is installed                                                                   |
| `meow-core`       | `SessionStart`                                  | `reply-shape`        | Nothing: it hands the model the reply shape                                                                       |
| `meow-flow`       | `SessionStart`                                  | `status --waiting`   | Nothing: it reports what waits at a gate                                                                          |
| `meow-flow`       | `UserPromptSubmit`                              | `route-prompt`       | Nothing: it marks the turn boundary and slash-command exemptions for `route-guard`                                |
| `meow-flow`       | `PreToolUse` on Bash, Edit, Write, NotebookEdit | `route-guard`        | A write or Bash call before visible assistant text in the current turn reports the route                          |
| `meow-git`        | `PreToolUse` on Bash                            | `commit-guard`       | A commit on the declared trunk                                                                                    |
| `meow-git`        | `PreToolUse` on Bash                            | `push-guard`         | A push of a commit whose message or signature fails                                                               |
| `meow-git`        | `PreToolUse` on Bash                            | `irreversible-guard` | A push in an attended session, until a person answers for that push                                               |
| `meow-github`     | `PreToolUse` on Bash                            | `governance-guard`   | A `gh` command that changes governance, until a person answers                                                    |
| `meow-github`     | `PreToolUse` on Bash                            | `irreversible-guard` | A merge, a release or an issue or pull request write in an attended session, until a person answers for that call |
| `meow-loop`       | `UserPromptSubmit`                              | `prompt`             | Nothing: it starts or cancels a run from the prompt typed                                                         |
| `meow-loop`       | `Stop`                                          | `stop`               | The end of a turn, while the run has work left                                                                    |
| `meow-loop`       | `PreToolUse` on Bash, Edit and Write            | `guard`              | A write into a run's own state, or a status the run can't give                                                    |
| `meow-prose-gate` | `PreToolUse` on Bash                            | `check`              | A publish whose text breaks a rule the gate holds                                                                 |
| `meow-checks`     | `PostToolUse` and `PostToolUseFailure`          | `revision`           | Nothing: it advances the revision counter                                                                         |
| `meow-unattended` | `PreToolUse` on AskUserQuestion                 | `guard`              | A question to a person while a run holds the session                                                              |

## Behaviour

### How a hook answers

A hook answers in one of three ways: it denies with a reason, it asks the
person through the platform, or it says nothing (REQ-2714). It denies by
exiting 2 with its reason on standard error, or by printing a
`permissionDecision` of `deny` with the reason, so the platform hands the
reason to the model. It asks by printing a `permissionDecision` of `ask`,
because a hook has no terminal of its own and the platform owns the prompt
(REQ-2722). Three hooks ask: `meow-github`'s `governance-guard`, and the
`irreversible-guard` of `meow-git` and of `meow-github`, which ask only in a
session a person attends, one that isn't in `dontAsk` and that no `meow-loop`
run holds.

A hook never answers `allow`, because that skips the permission flow the
repository owns for whatever the hook matched (REQ-2720). It never returns an
`updatedInput`, because a rewritten call runs something nobody asked for; it
denies with the reason, and the model redoes the call deliberately
(REQ-2718). Silence, a crash, an exit status other than 0 and 2, and a
timeout all read as abstention: the call goes through the repository's own
permission flow, never as approved by the hook (REQ-2714).

### How much a hook does

A blocking hook runs its unit's launcher with one subcommand, reads its input,
looks only at local files and exits, so its work is small and fixed, and
anything slower runs in the gate (REQ-2716). No hook reaches the network
(REQ-2727).

`meow-prose-gate check` is the one exception to both rules: after its exact
rules pass, it asks a model twice through `claude -p`, each call bounded at 45
seconds, as the writing standard's specification states. The exception covers that judge call alone.
`meow-author check` names it by unit, event and subcommand, so no other hook
inherits it, and excuses it only where the gate's hook declares a `timeout` of
at most 120 seconds, because that timeout is the bound the exception rests on.

No hook writes its input to a file or a log (REQ-2724). `meow-checks revision`
writes a count to the unit's run state and nothing it read, and `meow-loop`'s
hooks write the run's own state, which records the session's identifier and the
terms the person typed and no part of a tool's input.

### How a hook is declared

A unit declares each hook in its `hooks/hooks.json`, and its README carries a
`## Hooks` section with one sentence per hook naming the subcommand in code
font and saying what the hook stops (REQ-2726). The hooks stay few: the table
under Boundary lists every one, and a unit that adds a hook adds its row here
in the same change.

A hook that asks a judge carries `if` matchers naming the commands that publish
text, such as `Bash(git commit *)` or `Bash(gh pr create *)`, and the global
option forms a publishing command can hide behind, `git -C`, `git -c`, `gh -R`
and `gh --repo`, so its judge never fires on a command that publishes none
(REQ-2798).

### How a rule is layered

A rule that has to hold is held three times: a hook stops the call, a check in
the gate finds a tree or a history that breaks it, and an instruction says why
(REQ-2710). Each hook that stops a call names, in its README sentence, the gate
check that holds the same rule and the skill that explains it, or says in plain
words that no gate check holds it yet. `mise run layers` is the gate check for
`commit-guard`, `push-guard` and the prose gate's `check`, and
`mise run test-tools` for `governance-guard`.

### A pending gate

A pending gate reaches the model through the output of `meow-flow`'s
`SessionStart` hook, `paw status --waiting`, which the platform adds to the
context before the first reply, and never through a file the model has to
read (REQ-2730).

### The revision counter

`meow-checks revision` runs on `PostToolUse` and on `PostToolUseFailure` for
Bash, Edit, Write and NotebookEdit, and advances the revision counter the
stages' specification states each time, because a tool use that failed can
still have changed the tree (REQ-2728).

### A hook whose program is missing

Where a blocking hook's launcher finds no binary for the machine, it denies
with exit 2, and its reason names the unit, the machine's system and
processor, and the command that installs the shared binary,
`claude plugin install meow-core@meowpaw` (REQ-1426). On a Claude Code older
than the unit's `requires.toml` names, a blocking guard subcommand likewise
stops with exit 2 after printing both versions, while non-hook commands exit 3
(REQ-1738). It never reports the
check as unrun and lets the call through, because a guard that lets a call
through for a missing binary lets through the call it exists to stop. A
launcher with no binary can't tell which call its program would have let
through, so it denies every call its hook matches.

The launcher finds the shared binary through the `meow-root` pointer that
`meow-core`'s `write-root` hook records. Where that `meow-core` install's
`bin/` holds no `<cpu>-<system>/` directory for any machine, the install came
from a marketplace added with source `github`, which ships no binary, and
naming the install command would tell the person to run what already ran. The
reason then names that cause and the marketplace that carries the binaries,
with the command `claude plugin marketplace add https://meow.retran.me/meowpaw/marketplace.json`
(REQ-5200). Where that `bin/` holds a directory for any machine, or no
`meow-core` install is found, the reason names the install command.

A hook that blocks nothing keeps the session going with no binary:

- `meow-flow`'s `paw status --waiting` prints that the record wasn't checked,
  with the reason and the install command, and exits 0, so the session starts.
- `meow-flow`'s `route-prompt` prints nothing and exits 0, so a missing binary
  never erases what the person typed, while `route-guard` denies every call it
  matches with exit 2.
- `meow-checks revision` prints that the revision wasn't counted, with the
  reason, and exits 0, because a `PostToolUse` hook can't stop a call that
  already ran.
- `meow-loop`'s `prompt` and `stop` print nothing and exit 0, so the session
  goes on with no run started and none ended, because a prompt hook that
  denies erases what the person typed.

Two cases aren't a hook's program going missing, and keep their own rules:
`meow-scm` missing from a push, which the git pack's specification states
under REQ-0079, and the prose gate's judge failing to run, which the writing
standard's specification states under REQ-3748.

### The check

`meow-author check` reads every `hooks/hooks.json` under `plugins/`, and each
script a declaration runs through `${CLAUDE_PLUGIN_ROOT}`, and fails, naming
the file and the event, on:

- a `hooks/hooks.json` that doesn't parse or has no `hooks` table;
- a hook of a type other than `command` or `prompt`, because the check can't
  read where it reaches;
- a hook that answers `allow` or `approve` as its decision, or returns an
  `updatedInput`;
- a hook on an event that can stop a call or the turn whose command is anything
  other than the unit's launcher in `bin/` with one subcommand and its flags;
  only `SessionStart`, `SessionEnd`, `PostToolUse` and `PostToolUseFailure` are
  free of this rule, so a new event is held to it;
- a hook that names a network command, such as `curl`, `wget`, `ssh`, `scp`,
  `rsync`, `nc`, a `gh` subcommand, `git fetch`, `git pull`, `git push` or
  `claude -p`, other than the prose gate's judge inside its bound;
- a hook with no sentence under its unit's `## Hooks` naming its subcommand in
  code font.

The check reads declarations and scripts, and a hook's program is a compiled
binary, so a test in the crate runs each hook subcommand on a fixture input and
fails one whose output carries `allow` or `updatedInput`, that changes the work
tree, or that writes its input into the run state. The same test fails
`governance-guard` where it doesn't answer `ask`.

### Not built yet

These are required and not built. Each waits on the condition it names, and
the record reads it as open until this section stops listing it.

- A design MUST NOT be safe only because a hook blocks something. (REQ-2712) It waits until a check in the gate finds what `meow-flow`'s `route-guard`, `meow-loop`'s `guard`, `meow-loop`'s `stop` and `meow-unattended`'s `guard` stop: a tool call made before the turn's route report, a run's own state edited by hand, a run whose turn ended with work left, and a question a run put to a person. Until then those four hooks hold their rules alone.

## Failure paths

| Condition                                              | What happens                                                                                                                              |
| ------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------- |
| A hook crashes, times out or exits other than 0 and 2  | The call goes through the repository's permission flow; nothing is approved                                                               |
| A blocking hook's binary is missing                    | Every call it matches is denied, exit 2, naming the unit and the install command                                                          |
| The binary is missing from an install with no binaries | The denial names the `github` source as the cause and the marketplace that carries the binaries                                           |
| `meow-flow`'s binary is missing                        | `status --waiting` says the record wasn't checked and exits 0; `route-prompt` exits 0; `route-guard` denies every call it matches, exit 2 |
| `meow-checks`' binary is missing                       | The counter doesn't advance, and the hook says so; nothing is blocked                                                                     |
| `meow-loop`'s binary is missing                        | `guard` denies every call it matches; `prompt` and `stop` say nothing and start or end no run                                             |
| The platform is older than the unit's `requires.toml`  | The launcher prints the version it needs and exits 3, which the platform reads as abstention                                              |
| A hook answers `allow` or rewrites its input           | `meow-author check` fails in the gate, naming the file and the hook                                                                       |
| A hook names a network command                         | `meow-author check` fails, unless it is the prose gate's judge inside its bound                                                           |
| The prose gate's hook has no timeout, or one over 120  | `meow-author check` fails the judge call, because the exception rests on that bound                                                       |
| A hook has no sentence in its README                   | `meow-author check` fails, naming the unit and the hook                                                                                   |
| A hook builds a network call at run time               | The check can't see it, and review holds it                                                                                               |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

States the rules every hook the harness ships keeps.

### What it depends on

unanswered

### What depends on it

unanswered

### Where its data lives

unanswered

### What crosses a trust boundary

Host platforms pass untrusted hook JSON (prompts, tool names, tool inputs, session IDs and transcript paths) on stdin to local hook launchers; no hook reaches the network except `meow-prose-gate check` invoking the bounded `claude -p` judge, and no hook persists prompt text, transcript text or tool input to disk.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

With each unit that ships a hook, in its `hooks/` directory.
