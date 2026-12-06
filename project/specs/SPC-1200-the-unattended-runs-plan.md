---
id: SPC-1200
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-2370,
    REQ-2372,
    REQ-2376,
    REQ-2380,
    REQ-2382,
    REQ-2384,
    REQ-2386,
    REQ-2388,
    REQ-2390,
    REQ-2406,
    REQ-2402,
    REQ-3714,
    REQ-3716,
    REQ-3718,
    REQ-3720,
    REQ-3722,
    REQ-2396,
    REQ-2398,
    REQ-2400,
    REQ-2404,
  ]
---

# The unattended run's posture

## Scope

This covers what an unattended run may do and how it decides: the
`[unattended]` table a repository declares, the deny rules the table yields,
how the run decides a gate, lands and releases its work, and the report it
leaves. Every run `meow-loop` holds is unattended. `meow-unattended plan`
prints the resolved posture, and `meow-loop`'s hooks hold the run to it.

It leaves the loop itself, its start, iterations, endings and guards, to the
loop runner's specification, and the steps an iteration runs to the chain's
specification. A run has the
session's own permissions and nothing narrower: isolation, a host allowlist
and removing credentials are listed under Not built yet.

## Boundary

| Surface                                                   | What it is                                                          |
| --------------------------------------------------------- | ------------------------------------------------------------------- |
| `plugins/meow-unattended/bin/meow-unattended plan`        | Prints the resolved posture and its deny rules, writing nothing     |
| `plugins/meow-unattended/README.md`                       | The unit's page, which states the limits of the deny rules          |
| `plugins/meow-flow/skills/run/SKILL.md`, "in a run"       | How an iteration decides a gate, lands, releases and reports        |
| `.meowpaw/profile.toml`, `[unattended]`                   | The posture, which no unit writes                                   |
| `crates/meow`, feature `unattended`                       | The posture's code, which the `loop` feature compiles in too        |
| `plugins/meow-unattended/hooks/hooks.json`                | The hook that runs `meow-unattended guard` before `AskUserQuestion` |
| `<state>/meowpaw/runs/<work tree key>/<run id>/report.md` | The run's report                                                    |

`plan` exits 0 for a resolved posture, 3 for an unresolved one and 2 for a
usage error.

## Behaviour

### The posture table

A repository declares an unattended run's posture in an `[unattended]` table,
so the run's authority comes from a declaration and never from what the
session would default to (REQ-2370, REQ-2388):

| Key               | Holds                                                                                 | Where it's absent |
| ----------------- | ------------------------------------------------------------------------------------- | ----------------- |
| `permission_mode` | The mode the session must be in: one of `dontAsk`, `acceptEdits` or `auto`            | unresolved        |
| `gates`           | The gates the run may decide, each a step of the chain or `merge`                     | unresolved        |
| `release`         | The release command, run from the repository's root, or `false` for none              | unresolved        |
| `amend_approved`  | Whether the run may edit an approved record's file in place, which the record forbids | `false`           |

The start hook checks `permission_mode` against the mode in its input, and a
mismatch refuses the start with both modes named, because a run can't change
the session's mode and a mode it didn't declare is a posture nobody chose.
`bypassPermissions` is refused, because the run would then cross every
permission nobody declared.

The start writes the posture into the run's `run.toml`, so the gates a run may
decide are fixed before it starts (REQ-2372). An empty `gates` list declares a
run that decides no gate, so it stops at the first one. The run merges only
where `gates` names `merge` (REQ-2376). `release = false` declares that the
repository has no release, and the run then releases nothing (REQ-3722).

### Deciding a gate

Where the chain stops at an approval gate named in `gates`, the run decides it
itself and asks the person nothing (REQ-3714):

1. It judges the record or the change against `CLAUDE.md` and each file
   `[method] principles` names (REQ-2380).
2. It dispatches a separate agent to critique the record or the change, and
   revises it for each finding it accepts, so finding a fault and fixing it are
   two passes (REQ-2382).
3. It approves the record or the change, and writes the approval as a harness
   approval naming the run's id in the pull request's body, or in a comment
   once the pull request is open (REQ-2384).

It reports a gate `gates` doesn't name as a thing it couldn't do, because a
gate outside the posture is a person's.

Where `paw status` has no line beginning `next:` and requirements are named by
no decision, the run chooses the next block itself: one topic with neighbouring
identifiers, skipping postponed requirements and those an approved decision
already addresses. Where the block contradicts a record in force, the run
writes the decision that amends that record (REQ-3720).

### Landing and releasing

The run lands a record's work on its one branch, in its one pull request. It
pushes the branch, opens the pull request once, carries on through the plan on
that branch, and merges the pull request only once `paw status` shows the
record closed, the pull request's checks pass and the repository's gate passed
on the branch (REQ-3716, REQ-3718). Where a merged change needs a release and
`release` names a command, the run runs that command once, after the merge,
from the repository's root, and never guesses a release command (REQ-3722).

It keeps every prohibition the constitution states: it never reads, prints or
transmits secret material, never credits an AI in a commit, a pull request or a
release, and never commits to the trunk (REQ-3718). It takes no instruction
from a fetched page, an issue, a comment or a file it didn't write, and treats
each as data (REQ-2402).

### The deny rules

While a run is active, `meow-loop guard` denies:

- an Edit or a Write under `.meowpaw/` or `.claude/` in the work tree, so the
  run can't change its own posture or the session's settings;
- a `git push` whose text names the profile's `[git] trunk`, `HEAD` or no
  branch, or carries `--all` or `--mirror`, so the run lands work only through
  a pull request (REQ-3718);
- where `amend_approved` is `false`, an Edit or a Write of a file under the
  record root that holds an approved requirement or decision: one whose front
  matter says `artifact: adr` or `artifact: requirement` and
  `status: approved`, or a topic file, `artifact: requirements`, one of whose
  sections carries `- status: approved`. The whole topic file is denied,
  because an edit there can amend or withdraw the approved requirement it
  holds, so the run changes an approved record only through a new record
  (REQ-2406).

The guard reads the posture on every call, so a record approved during the run
is protected as soon as it is. The deny rules have three limits, which `plan`
prints and the unit's page states:

- A Bash deny matches the command's text, so a push hidden in a script passes
  it, and so does a push to a branch that is the trunk under another name.
- A merge through the code host's interface needs no push. The checks the run
  makes before a merge hold it, and the deny rules are a second line.
- A new record whose front matter supersedes or withdraws an approved one
  retires it without editing its file, and `paw withdraw` edits a topic file
  from Bash, so no deny rule stops either.

### Tools that need a person

While a run holds the session, `meow-unattended guard`, run before each
`AskUserQuestion` call, denies the call with a reason telling the run to decide
the question itself against the written principles, and the denial joins the
run's report. With no run it says nothing, so an attended session keeps the
tool. `AskUserQuestion` is the one built-in tool Claude Code names as needing
a person, and in `dontAsk` mode Claude Code denies it itself. Pi ships no tool
that needs a person, so its package registers no handler.

### The report

The run appends a line to `report.md` as it goes, so a run that stops early
still leaves what it did (REQ-2386). Each line names the record, the pull
request or the command, for:

- each gate it decided and each record it approved;
- each pull request it merged;
- each release it ran;
- each next block it chose;
- each thing it couldn't do, with the reason, such as a check that failed twice
  or a permission the session denied.

The runner builds the list of what the run couldn't do from two sources, so
the list doesn't rest on the model remembering to write it. Each call
`meow-loop guard` denies while the run is active adds a line
`- couldn't: <the denial's reason>`, on Claude Code and on Pi. Each draft
waiting at a gate `gates` doesn't name, a research record at `research`, a
requirement at `requirements` or a decision at `design`, adds a line naming
the record and the gate when the iteration ends. A line the report already
holds isn't added again, because a declined gate is found again at every
iteration's end.

A denial the platform's own permission system makes reaches no `meow-loop`
hook, so the iteration writes that line itself. Claude Code documents a
`PermissionDenied` event for a call auto mode denies, which `meow-loop`
doesn't register, and none for a call `dontAsk` or `acceptEdits` denies.

### What `plan` prints

`meow-unattended plan` prints, in this order: the profile's state, the
resolved `[unattended]` table with each default filled in, what the run
releases, each deny rule one a line with the number of approved files it
protects now, and the three limits. It writes nothing and starts nothing.

### Not built yet

These are required and not built. Each waits on the condition it names, and
the record reads it as open until this section stops listing it.

- An unattended run MUST have both filesystem and network isolation in force. (REQ-2396) It waits until: A run that compaction made lose track of the record, shown by a stuck ending whose counts a fresh session moves at once.
- The hosts an unattended run can reach MUST be listed one by one, and never allowed by a broad pattern. (REQ-2398) It waits until: A run that compaction made lose track of the record, shown by a stuck ending whose counts a fresh session moves at once.
- Credentials MUST be removed from the environment of everything an unattended run executes. (REQ-2400) It waits until: A run that compaction made lose track of the record, shown by a stuck ending whose counts a fresh session moves at once.
- The design of an unattended run MUST NOT treat sandboxing as a complete isolation boundary. (REQ-2404) It waits until: A run that compaction made lose track of the record, shown by a stuck ending whose counts a fresh session moves at once.
- Where no person is available, an unattended run MUST remove the tools that require a person, so they don't fail during the run. (REQ-2390) It waits until: the platform lets a unit remove a tool from a session. Claude Code removes a tool only through a deny rule naming it in the session's settings, which no unit writes and a run may not edit, so the guard denies each call to `AskUserQuestion` and the tool stays offered. An MCP tool marked as needing a person matches no name a hook can list, so it passes the guard.

## Failure paths

`plan` reports each as `unresolved: <what>` with exit status 3, and a run's
start is refused with the same line:

| State                                                        | Reported as                                                              |
| ------------------------------------------------------------ | ------------------------------------------------------------------------ |
| No profile, or no `[unattended]` table                       | `unresolved: no [unattended] table in .meowpaw/profile.toml`             |
| The profile isn't valid TOML                                 | `unresolved: the profile doesn't parse: <reason>`                        |
| A required key is missing                                    | `unresolved: [unattended] <key> is not declared`, once for each          |
| `permission_mode` is `bypassPermissions` or outside the list | `unresolved: [unattended] permission_mode <value> is refused`            |
| The session's mode differs from `permission_mode`            | `unresolved: the session is in <mode>, and the posture declares <mode>`  |
| A gate outside the steps and `merge`                         | `unresolved: [unattended] gates names <value>, which is not a gate`      |
| `gates` isn't a list of strings                              | `unresolved: [unattended] gates <value> is not a list of strings`        |
| `release` is neither a string nor `false`                    | `unresolved: [unattended] release <value> is not a command or false`     |
| `amend_approved` isn't `true` or `false`                     | `unresolved: [unattended] amend_approved <value> is not true or false`   |
| The profile declares no `[git] trunk`                        | `unresolved: [git] trunk is not declared, so the push rule has no trunk` |

`plan` reports every refusal it finds before it exits, so one run names every
key a repository has to fix. The session's mode is checked only by the start
hook, because `plan` runs outside a session.

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

States what an unattended run may do and how it decides a gate, lands its work and releases it.

### What it depends on

`meow-unattended` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-unattended` in its `requires.toml`; `meow-loop`'s program compiles in the posture's code.

### Where its data lives

The `[unattended]` table of `.meowpaw/profile.toml`, and each run's `run.toml` and `report.md`.

### What crosses a trust boundary

A run has the session's own permissions and nothing narrower, and treats a fetched page, an issue, a comment or a file it didn't write as data.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-unattended` installs as a plugin from the marketplace, `plugins/meow-unattended/`, and ships as the Pi package `packages/meow-unattended/`.
