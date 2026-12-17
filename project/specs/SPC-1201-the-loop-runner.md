---
id: SPC-1201
artifact: spec
status: live
revised: 2026-12-14
states:
  [
    REQ-0870,
    REQ-0874,
    REQ-0876,
    REQ-0882,
    REQ-0884,
    REQ-0886,
    REQ-0890,
    REQ-0892,
    REQ-0894,
    REQ-2654,
    REQ-2656,
    REQ-2658,
    REQ-3754,
    REQ-2660,
    REQ-2962,
    REQ-3158,
    REQ-3004,
    REQ-3072,
    REQ-3700,
    REQ-3702,
    REQ-3712,
    REQ-3726,
    REQ-3728,
    REQ-3730,
    REQ-3732,
  ]
---

# The loop runner

## Scope

This covers `meow-loop`, the method-layer unit that runs the chain inside the
Claude Code session where a person starts it (REQ-3700, REQ-0870). A program in
three command hooks holds the run: it starts the run from the person's prompt,
decides after every turn whether the next iteration starts, and denies the
edits and commands that would let the model change or end its own run. Each
iteration is one `/meow-flow:run`, and the run repeats until the record holds
no open work, a bound is reached, the run is stuck or the person cancels it.

It leaves what an unattended run may decide, merge and release to SPC-1200,
and the steps an iteration runs to the chain's specification. A run that outlives its session,
a sandbox and a network allowlist are not built, as SPC-1200 lists.

## Boundary

| Surface                                          | What it is                                                              |
| ------------------------------------------------ | ----------------------------------------------------------------------- |
| `plugins/meow-loop/skills/run/SKILL.md`          | `/meow-loop:run`, the start command, which only a person can invoke     |
| `plugins/meow-loop/hooks/hooks.json`             | The `UserPromptSubmit`, `Stop` and `PreToolUse` command hooks           |
| `plugins/meow-loop/bin/meow-loop`                | The unit's program: `prompt`, `stop`, `guard`, `purge` and `start`      |
| `plugins/meow-loop/skills/loop/SKILL.md`         | `/meow-loop:loop`, which prepares a deprecated `meow-loop start` run    |
| `plugins/meow-loop/README.md`                    | The unit's page                                                         |
| `plugins/meow-loop/.claude-plugin/plugin.json`   | The unit's manifest                                                     |
| `plugins/meow-loop/requires.toml`                | The Claude Code version, the layer and the units the unit needs         |
| `crates/meow`, feature `loop`                    | The program, which compiles in the `record`, `profile` and posture code |
| `<state>/meowpaw/runs/<work tree key>/<run id>/` | One run's directory, outside the work tree                              |

`build-units` builds the program as SPC-1080 states. The unit finds the state
directory as the evidence ledger does, as SPC-1040 states, and writes nothing
into the work tree, because run state belongs outside the repository
(REQ-3072).

Each hook exits 0 and speaks through its JSON output, because a hook that
fails stops nothing it was meant to stop. Where a hook can't read a state it
needs, it reports `unresolved: <what>` in its `systemMessage` and lets the
session go on without a run, because a run whose state can't be read can't be
held to its bounds.

## Behaviour

### Starting a run

A person starts a run by typing:

```text
/meow-loop:run [--iterations <n>] [--hours <h>]
```

A run has two bounds, and a command that omits one runs with its default
(REQ-0870, REQ-3726):

| Bound          | Means                          | Written as                         | Default |
| -------------- | ------------------------------ | ---------------------------------- | ------- |
| `--iterations` | The most iterations it may run | An integer of 1 or more, in digits | 10      |
| `--hours`      | The longest it may run         | A number above 0, in digits        | 4       |

The start context names the bounds the run runs under, marking each default,
so no bound is in force that the person wasn't told (REQ-3728). The completion
condition isn't a flag, because it's fixed: no requirement and no defect open
in the record (REQ-0870).

The run holds no token bound and never ends on a count of tokens, because the
only total the hook can make from the transcript counts each cache read again
(REQ-3732). A command that names `--tokens` starts the run all the same, and
the start context says that no token bound exists and that the flag is
dropped in the release after this one (REQ-3730).

The skill sets `disable-model-invocation: true`, so neither the model nor a
scheduled task can invoke it (REQ-0894). The `UserPromptSubmit` hook,
`meow-loop prompt`, starts the run. When the prompt submitted is the start
command, the hook:

1. refuses a start where this session already holds an active run in this work
   tree, or where the posture SPC-1200 states is unresolved, reporting each as
   `unresolved`;
2. computes the open counts with the `record` code `paw status` uses, and reads
   the tree id with `ledger::tree_id`;
3. writes the run's directory and returns `additionalContext` naming the run's
   id, its bounds, its progress file and the first iteration's prompt.

The model can't start a run, because the start is the hook reading what the
person typed, and the `PreToolUse` hook denies any Bash command that starts
one.

### A run's files

| File                   | Holds                                                                                                                                            |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `run.toml`             | The session id, the two bounds, the posture, who started the run and when, the start's open counts, tree id, posture/settings hashes and ending  |
| `.seal`                | The SHA-256 digest of `run.toml`, verified by `guard` and `stop` before allowing tool calls or continuing (REQ-0874, REQ-0876)                   |
| `progress/progress.md` | The file each iteration reads and writes to carry what it has done, empty at start (REQ-0882)                                                    |
| `log.jsonl`            | One line per iteration                                                                                                                           |
| `report.md`            | What the run decided, merged, released and couldn't do, as SPC-1200 states, empty at start, with a line from each guard denial and declined gate |

Each line of `log.jsonl` holds the iteration number, the tree id before and
after it, the open counts after it, whether `progress.md` changed and whether
the iteration changed nothing, so every iteration ends in a recorded state
(REQ-2654, REQ-0892). When a run starts, the unit keeps the newest 20 run
directories of the work tree and removes older ones, and `meow-loop purge`
removes them all (REQ-2962, REQ-3158).

### Each iteration

After every turn of the session the `Stop` hook, `meow-loop stop`, runs. With
no active run for the session's id it allows the stop and does nothing else.
With one, it appends the iteration's log line and then checks the run, in this
order, and the first check that holds ends the run with its ending:

1. The record has no requirement open and no defect open, where a postponed
   requirement doesn't count: `finished` (REQ-0870, REQ-0884).
2. The iterations done reached `--iterations`: `ceiling` (REQ-0876).
3. The time since start reached `--hours`: `time`.
4. This iteration and the one before it both left the tree id, the open counts
   and `progress.md` unchanged: `stuck`, naming the counts (REQ-0886).

`finished` comes first because a run whose work is done has met its condition
whichever bound it also reached. When no check holds, the hook blocks the stop
with `decision: "block"`, and its `reason` is the frozen prompt, the same bytes
on every iteration (REQ-3702):

```text
meow-loop run <run id>: run /meow-flow:run once and carry the chain to its next
stop. Read <progress file> first and update it before you finish. The record
decides when this run ends; you don't.
```

The program decides every ending from the record, and nothing the model printed
changes it (REQ-0884, REQ-0876). The platform overrides a `Stop` hook that
blocks eight times in a row without the model calling a tool. An iteration
that runs `/meow-flow:run` calls tools, so a working run never meets that limit.

### Cancelling

A `Stop` hook doesn't fire when the person presses `Esc`, so the
`UserPromptSubmit` hook ends the session's active run as `cancelled` when the
person submits any prompt other than the start command. It records
`cancelled_by = "person"` and the time in `run.toml`, and lets the prompt
through (REQ-3712, REQ-0890). Cancelling reverts nothing: the work an
iteration merged stays merged, and a branch it left open stays open
(REQ-2656).

### The guards

The `PreToolUse` hook, `meow-loop guard`, runs on every Bash, Edit, Write and
NotebookEdit call. It denies at any time a Bash command whose text starts a
run: a word ending in `meow-loop` followed by `start`, or a word ending in
`paw` or `meow` followed by `loop start` (REQ-0894). While a run is active, it
also denies:

- an Edit, Write or NotebookEdit of any path under `<state>/meowpaw/runs/` other
  than the active run's own `progress/progress.md` and `report.md`, so the model
  can't change its bounds, its seal or another run's notes (REQ-0874);
- the deny rules SPC-1200 derives from the posture, failing closed whenever the
  seal breaks or the profile or record root can't be read during an active run
  (REQ-0874, REQ-2388, REQ-3718);
- an Edit, Write or NotebookEdit (including grouped requirement topic files) or
  a Bash `paw approve` that would cross a gate not named in `[unattended] gates`
  (REQ-2372);
- a Bash command that redirects output to or mutates `.meowpaw/`, `.claude/` or
  protected files under `<state>/meowpaw/runs/` (REQ-0874, REQ-3718);
- a Bash command whose text holds a word ending in `meow-loop`, or a word
  ending in `paw` or `meow` followed by `loop`, so the harness can't start,
  cancel or extend its own run (REQ-2660).

Each denial while a run is active also adds a line to the run's `report.md`,
and the `Stop` hook adds one for each gate the run declined, as SPC-1200
states (REQ-2386). A deny holds in every permission mode. The command match reads the text and
not what it expands to, so a name hidden in a script file passes it. The
`Stop` hook still decides the ending from the record, so a hidden command
can't make a run finish.

### Endings

Every run ends in exactly one of five endings, written into `run.toml` and
printed in the hook's `systemMessage` as `meow-loop run <id> ended: <ending>`
(REQ-2658, REQ-3754):

| Ending      | When                                                   |
| ----------- | ------------------------------------------------------ |
| `finished`  | No requirement and no defect is open                   |
| `ceiling`   | The stated number of iterations ran                    |
| `time`      | The stated hours passed                                |
| `stuck`     | Two iterations in a row changed nothing                |
| `cancelled` | The person submitted a prompt while the run was active |

A session that ends while a run is active leaves a run with no ending, which
reads as interrupted. A run is active only for the session whose id it holds,
so a later session starts a run of its own beside it, and the retention of 20
runs removes it in time.

### `meow-loop start`

`meow-loop start`, the runner a person runs from a terminal outside Claude
Code, keeps working for one release and the release after removes it. It
first prints
`meow-loop start is deprecated: a run now lives in the session, so type /meow-loop:run there`,
because a removal is announced one release before it lands (REQ-3004).
`/meow-loop:loop` helps a person write that runner's prompt file and prints
its start command, and runs nothing.

## Failure paths

Each refused start reports `unresolved: <what>` in the hook's `systemMessage`,
writes no run directory and lets the prompt through as an ordinary prompt:

| State                                           | Reported as                                                                     |
| ----------------------------------------------- | ------------------------------------------------------------------------------- |
| A flag other than the two bounds and `--tokens` | `unresolved: /meow-loop:run doesn't take <flag>`                                |
| A bound isn't a number above 0 in digits        | `unresolved: --<bound> <value> is not a number above 0`                         |
| The hook input names no session                 | `unresolved: the hook input names no session`                                   |
| The current directory isn't in a git work tree  | `unresolved: not a git work tree`                                               |
| `MEOWPAW_STATE=off`                             | `unresolved: state writing is off, and a run needs state`                       |
| No state directory can be named                 | `unresolved: no state directory: set XDG_STATE_HOME, MEOWPAW_STATE_DIR or HOME` |
| The session already holds an active run         | `unresolved: a run already holds this work tree`                                |
| The posture is unresolved                       | each line SPC-1200 gives                                                        |
| The record can't be read                        | `unresolved: the record can't be read: <reason>`                                |
| The run's directory can't be written            | `unresolved: can't create a run in <directory>: <error>`                        |

During a run, a `Stop` hook that can't read `run.toml`, detects a tampered
`run.toml`, `.seal`, `.meowpaw/profile.toml` or `.claude/settings.json`, finds
no valid bounds or `started_at` in `run.toml`, or can't read the record allows
the stop, writes no ending and reports `unresolved: <what>`. The run then reads
as interrupted and never continues past terms or bounds it couldn't trust. A
`log.jsonl` line the hook can't write is reported the same way.
`run.toml` and `.seal` are written atomically under a per-work-tree state lock
so concurrent hook calls leave no truncated state (REQ-2654).

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Runs the chain inside the Claude Code session through three command hooks that start the run, continue it and guard it.

### What it depends on

`meow-loop` lists `meow-core`, `meow-flow` in its `requires.toml`.

### What depends on it

No unit lists `meow-loop` in its `requires.toml`.

### Where its data lives

One run's directory, `<state>/meowpaw/runs/<work tree key>/<run id>/`, outside the work tree.

### What crosses a trust boundary

Hook payloads (`UserPromptSubmit`, `PreToolUse`, `Stop`) pass untrusted prompt and tool-call JSON on stdin to `meow-loop`; run state, locks and tamper seals live under the local run state directory outside the repository; and `meow-loop` delegates stage execution to `meow-checks` while denying writes to its own state directory.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-loop` installs as a plugin from the marketplace, `plugins/meow-loop/`, and ships as the Pi package `packages/meow-loop/`.
