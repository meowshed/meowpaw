---
id: SPC-1040
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-3634,
    REQ-3636,
    REQ-0130,
    REQ-0134,
    REQ-0135,
    REQ-0136,
    REQ-0140,
    REQ-0142,
    REQ-0144,
    REQ-0146,
    REQ-0148,
    REQ-0150,
    REQ-0154,
    REQ-0158,
    REQ-0452,
    REQ-0454,
    REQ-0456,
    REQ-0752,
    REQ-0754,
    REQ-0756,
    REQ-0758,
    REQ-2958,
    REQ-2960,
    REQ-3156,
    REQ-2962,
    REQ-3158,
    REQ-2964,
    REQ-2966,
    REQ-2967,
    REQ-2968,
    REQ-2969,
    REQ-2970,
    REQ-3224,
    REQ-3072,
    REQ-2946,
    REQ-3804,
    REQ-0078,
    REQ-3042,
    REQ-3043,
    REQ-3044,
    REQ-3080,
    REQ-3084,
    REQ-3086,
    REQ-3090,
    REQ-4200,
    REQ-4202,
    REQ-4204,
  ]
---

# The five stages

## Scope

This covers the five verification stages a repository declares and
`meow-checks`, the unit that resolves, reports and runs them: where a stage
resolves from, in the whole repository and in each part, what an unresolved
stage reports, what a run records, the revision counter beside that record,
and `doctor`, which answers whether the repository can be worked on here.

Binding a stage to a runner's tasks is the runner pack's, binding it from a
language's tools is the language pack's, and how the unit's skill is written
is SPC-1030's.

## Boundary

| Surface                                | What it is                                                                                  |
| -------------------------------------- | ------------------------------------------------------------------------------------------- |
| `.meowpaw/profile.toml`, `[stages]`    | The repository's declaration: one command per stage it declares                             |
| `plugins/meow-checks/bin/meow-checks`  | The program: `status`, `run`, `evidence`, `doctor`, `state`, `tree`, `local` and `revision` |
| `plugins/meow-checks/hooks/hooks.json` | The `PostToolUse` and `PostToolUseFailure` hooks running `revision`                         |
| `<state>/meowpaw/evidence/`            | The ledger of recorded results, outside the repository                                      |
| `plugins/meow-checks/skills/verify/`   | The skill that tells the model to use the program, never a guess                            |
| `plugins/meow-checks/README.md`        | The unit's documentation page                                                               |

## Behaviour

### The stages

The five are called stages (REQ-4200): `format` for formatting, `lint` for
static analysis, `check` for type checking, which in a compiled language is
the compiler checking the code without building it, `test` for tests and
`build` for the build. No unit adds a sixth, because a sixth stage would be a
command with no agreed meaning across repositories (REQ-0130). A stage is a
named obligation that a repository binds to a command, and a failure in one
stage stops no other.

The program knows no other stage name: `fmt` or `typecheck` under `[stages]`
is named as an unknown key, and on the command line it isn't a stage.

The unit is named for what it does for the reader (REQ-3634). A renamed unit
keeps its old name working for one release and says it is deprecated
(REQ-3636).

### Where a stage resolves from

A profile declares the stages under `[stages]` (REQ-4202), and a stage
resolves from the command the repository declares for it there, and from
nowhere else (REQ-0134):

```toml
[stages]
format = "mise run fmt-check"
lint = "mise run lint"
```

The value is one command, run by the shell from the repository's root, or a
table whose `command` is that command and whose optional `subset` runs the
stage over part of the work, with `{targets}` where the part goes:

```toml
[stages.test]
command = "./scripts/test"
subset = "./scripts/test {targets}"
```

The unit never guesses a command and never substitutes one it found another
way, because a guessed command produces a green report with nothing behind it
(REQ-0158).

A profile that declares the stages under `[verbs]` still resolves, and the
report names `[stages]` as the table to use (REQ-4204).

The profile is read from the repository's root only: the top of the version
control working tree the program runs in, or the current directory where there
is none. The program doesn't walk further up, because a repository has one
answer to what a stage means. A personal profile beside it,
`.meowpaw/profile.local.toml`, replaces a stage on one machine, and
`meow-checks local <stage> <command>` writes it. SPC-1080 states how both
files are read, the profile's three states and the table of keys.

### A stage in each part

In a repository whose profile declares `[parts]`, each part's stages come from
that part's profile, read over the root's as SPC-1080 states, so one
repository can bind `test` to a different command in each part (REQ-0078,
REQ-3042). `run` and `status` take `--part <name>`, and without it they work
on the part whose directory holds the current directory, or on the root where
none does. A run for a part runs that part's stages and covers its directory
only (REQ-3042). A repository that declares no `[parts]` is one part, its
root.

Every report names its scope on a line of its own, `scope: <part>
<directory>`, or `scope: repository` where no part applies (REQ-3043). Each
ledger record carries the directory the run started in beside its scope,
because that directory decides which files the run can reach, which
instructions load and which settings apply (REQ-3044).

### What `status` reports

`meow-checks status` reports all five stages and runs none of them (REQ-0150).
For a resolved stage it gives the command, the file it came from, the shared
profile or the personal one, and its `subset` form or that it has none. For an
unresolved stage it gives the kind, one of six, and a run over part of the
work adds a seventh (REQ-0154, REQ-0142, REQ-2946):

| Kind                  | Means                                                                                              |
| --------------------- | -------------------------------------------------------------------------------------------------- |
| undeclared            | The profile exists and doesn't name the stage                                                      |
| no profile            | The repository has no `.meowpaw/profile.toml`                                                      |
| profile unparseable   | The profile exists and can't be read; the parser's message is shown                                |
| malformed declaration | The profile names the stage with a value that isn't one command, or a `subset` without `{targets}` |
| machine path          | The personal profile's command starts with `~` or a path outside the repository                    |
| no interpreter        | The program can't run on this machine, because no binary exists for its target                     |
| no subset form        | A run over part of the work names a stage that declares no `subset`                                |

The report names each unknown key as the specification of the native tool
states, a key under `[stages]` that isn't one of the five among them. An unparseable profile resolves no
stage, and nothing falls back to detection (REQ-3804). `status --json` gives
the same report as one JSON object, for a program to read.

### What `run` reports

`meow-checks run <stage>...` runs each named stage in the order given and
reports each one (REQ-0144):

- a stage that ran: the exact command, its exit status, how long it took, and
  its whole output, standard output and standard error in the order they
  arrived;
- a stage that failed: the same, led by the last lines of its output, where a
  failing tool almost always puts its error (REQ-0135);
- an unresolved stage: its kind, and the words "not run".

An unresolved stage is never reported as passed (REQ-0136). The program ends
with a summary line naming each stage as passed, failed, interrupted or
unresolved. `run` with no stage named is an error, because a run of every
declared stage would pass while the undeclared ones went unmentioned.

`run <stage>... -- <target>...` runs each named stage through its `subset`,
with every `{targets}` replaced by the targets, each quoted for the shell and
separated by spaces (REQ-0140). A stage with no `subset` is unresolved of the
kind `no subset form` and doesn't run, and the program never runs the whole
command in its place (REQ-0142). A `--` naming no target is a usage error.

`run` exits 0 only when every named stage ran and passed, 1 when any failed,
otherwise 4 when any was interrupted, otherwise 3 when any was unresolved, and
2 on a usage error.

### What `run` records

`run` records each stage it runs, an unresolved one included, in a ledger
outside the repository: the stage, the command, the outcome, the exit status,
the time and the tree id, with the whole output in a file named for the
record. Under its summary it prints one line per stage, `recorded: <stage>
<record> at tree <tree id>` (REQ-0146). The ledger is
`<state>/meowpaw/evidence/<key>.jsonl`, where `<state>` is `$XDG_STATE_HOME`
where it is set, and otherwise `%LOCALAPPDATA%` on Windows and
`~/.local/state` elsewhere, and `<key>` is a hash of the work tree's absolute
path. `meow-checks` only appends to it.

The tree id is git's hash of the working state as a tree object, untracked
files included and ignored ones left out, built through a temporary index so
the repository's own index is untouched. It equals the tree of a commit that
adds every file it counted, and `meow-checks tree <commit>` prints a commit's
tree id, for comparing a cited result with a commit. The program takes the
tree id before and after each stage, and a record whose two ids differ is
marked as changed during the run. Outside a git work tree the tree id is
`none`. Where a submodule has uncommitted changes the tree id is also `none`,
so a result then is bound to nothing, and `evidence` names the submodule.

A stage's run is recorded as started, with its process id, start time and
host, and ended in a second line. A start with no end reads as `running` while
that process lives and `interrupted` otherwise, and a stage ended by a signal
is `interrupted` (REQ-2968, REQ-2969).

### What `evidence` reports

`meow-checks evidence [stage...]` reports, for each named stage, or for every
stage with a record when none is named, the result behind the claim and
whether it holds for the tree as it is (REQ-0456). It prints the latest
record's outcome, its identifier, and `current` or `stale` with the tree it
ran on and the tree now, and the latest record decides. Every record carries
the tree id it was collected at, and any change to the tree makes it stale
(REQ-0452, REQ-0454).

`evidence` exits 0 when every named stage's latest record passed on the
current tree; 1 when one failed, is stale or changed during its run; otherwise
4 when one was interrupted or is still running; and otherwise 3 when one has
no record, was unresolved or is bound to no tree (REQ-0148). `evidence --all`
adds every work tree whose records name the same repository (REQ-2970, REQ-3224).

A record from a subset run carries its targets, and `evidence` never counts it
as current for the whole stage: it reads the latest record run without
targets, prints the latest subset record beside it as `subset only`, and reads
a record carrying no targets field as a whole run.

The repository keeps no run output (REQ-3614). A record
or a pull request cites a result as `evidence` prints it: the stage, the
outcome, the record and the tree id. `evidence --keep` and `evidence --kept`
exit 2 and write nothing.

### The ledger as run state

The ledger is run state, kept outside the repository (REQ-3072). Its format is
private to `paw`, and nothing else reads it (REQ-2964). Each record
names the repository's identity, the hash of its first commit (REQ-0752). A
missing ledger or an unparseable line reads as absent (REQ-0754).
`meow-checks state` prints where the ledger is, its record count, the oldest
and the newest record, the lock's path and the revision counter (REQ-0756).

Every write takes a lock in `$XDG_RUNTIME_DIR`, or in the user's temporary
directory where that is unset, and a lock older than a minute is replaced
(REQ-0758, REQ-2958, REQ-2967). `MEOWPAW_STATE_DIR` moves the state directory,
and `MEOWPAW_STATE=off` writes nothing outside the repository (REQ-2960, REQ-3156). The
first `run` that finds a record older than 30 days drops those records and
their output files, skipping the prune while the lock is held, and
`state --purge` drops all of them (REQ-2962, REQ-3158). A rewrite goes through a
temporary file renamed into place, and a reader skips a line cut short
(REQ-2966).

### The revision counter

The run state holds a revision counter per work tree beside the ledger.
`meow-checks revision`, run by the unit's hooks on Bash, Edit, Write and
NotebookEdit, adds one to it; SPC-1240 states when the hooks run and the rules
they keep. Each record carries the counter's value when its result is
recorded, and `evidence` prints it beside the current value. The tree id alone
decides whether a record is current, because an edit made outside the session
advances no counter.

### Whether the repository can be worked on

`meow-checks doctor` answers one question: whether this repository can be
worked on here. `paw status` answers where the work stands, and neither
command answers the other (REQ-3080). `doctor` reports the profile's state,
each stage's resolution in each part, and each installed pack's detection,
naming the pack, the marker file it matched and the directory it is in, so a
wrong detection shows before a wrong command runs (REQ-3090). It runs no
stage.

A finding that depends on this machine, such as a tool not on `PATH`, a
binary missing for the machine's target or a platform older than a unit
needs, is marked `machine`, so "this machine can't run this" isn't read as
"this repository is broken" (REQ-3084). `doctor` repairs nothing and writes
nothing, in the repository or outside it, a cache and the ledger included
(REQ-3086). It exits 0 where nothing is a finding, 1 where a finding concerns
the repository, and 3 where every finding is marked `machine`.

### The skill

`meow-checks:verify` carries the obligation to use the program whenever the
model would format, lint, type-check, test or build, in the description form
SPC-1030 states. It runs `status` before the first `run` in a session, so the
commands the profile names are on screen before anything executes. It runs
`format` before the other stages, because a formatter that rewrites files
leaves every earlier result stale. It reports each stage with the kind of
result the program gave, and never rounds an unresolved stage into a pass. It
cites a result as `evidence` prints it, and calls the work done only when
`evidence` on the stages the change needs exits 0 or a person accepts what it
reported (REQ-0146, REQ-0148).

### The program

The program is the `verbs` subcommand of `paw`, the native tool SPC-1080
states, so it needs nothing else installed on the machine. The unit's launcher
runs the binary for the machine's target, and where there is none, every stage
reports the kind `no interpreter` and nothing reports passed.

## Failure paths

| Condition                                     | What happens                                                                      |
| --------------------------------------------- | --------------------------------------------------------------------------------- |
| No profile                                    | Every stage is unresolved, of kind "no profile"; `run` runs nothing and exits 3   |
| The profile doesn't parse                     | Every stage is unresolved, of kind "profile unparseable", with the parser's error |
| A stage's value isn't one command             | That stage is unresolved, reported as a malformed declaration                     |
| The declared command exits non-zero           | The stage failed: its command, status and whole output, led by its last lines     |
| The declared command isn't found by the shell | The stage failed, with the shell's own message, because the repository named it   |
| No binary for the machine's target            | Every stage is unresolved, of kind "no interpreter"                               |
| `run` with no stage, or an unknown stage      | An error naming the five stages, nothing runs, exit 2                             |
| `--part` names no declared part               | An error naming the parts the profile declares, nothing runs, exit 2              |
| A part's profile leaves out a stage           | That stage is unresolved in that part, of kind "undeclared"                       |
| `doctor` finds a tool missing on this machine | The finding is marked `machine`, and the repository isn't reported broken         |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Resolves, reports and runs the five verification stages a repository declares.

### What it depends on

`meow-checks` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-checks` in its `requires.toml`.

### Where its data lives

The ledger of recorded results is `<state>/meowpaw/evidence/<key>.jsonl`, outside the repository.

### What crosses a trust boundary

Repository-declared shell commands under `[stages]` in `.meowpaw/profile.toml` (or `.meowpaw/profile.local.toml`) execute as subprocesses with the caller's environment and working tree; command outputs and tree hashes are recorded only in the local ledger under the run state directory outside the repository.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-checks` installs as a plugin from the marketplace, `plugins/meow-checks/`, and ships as the Pi package `packages/meow-checks/`.
