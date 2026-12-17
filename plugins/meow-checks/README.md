---
reader: someone choosing or running meow-checks
answers: what meow-checks does, what it adds to a session and how to run it
kind: reference
describes: [meow-checks@0.15.2]
description: "Runs a repository's five verification stages, format, lint, check, test and build, from the commands it declares in .meowpaw/profile.toml, and reports a stage with no command as unresolved, never as passed."
---

# meow-checks

`meow-checks` runs your repository's checks the way the repository declared
them, and reports a check nobody declared as unresolved, never as passed. It
covers five stages, `format`, `lint`, `check`, `test` and `build`, and it
installs on its own, with no other part of the `meowpaw` harness.

## Install it

Add the marketplace and install the unit:

```bash
claude plugin marketplace add https://meow.retran.me/meowpaw/marketplace.json
claude plugin install meow-checks@meowpaw
```

Installing this unit also enables `meow-core`, which ships the shared `paw` binary its launcher runs, and the platform keeps `meow-core` enabled while this unit is on, so you can't disable `meow-core` alone.

Its launcher stops on a Claude Code older than the version its `requires.toml` names, printing both versions, because the unit's behaviour was never seen on an older one.

## Declare your stages

Put one command per stage in `.meowpaw/profile.toml` at the repository's root.
Each command runs through the shell from that root:

```toml
[stages]
format = "./scripts/format --check"
lint = "./scripts/lint"
test = "./scripts/run-tests"
```

Declare only the stages your repository has. A stage you leave out is reported
as unresolved, which is the honest answer: nothing ran, so nothing passed.

### Declare the parts of a repository

If your repository is built from parts that are checked differently, such as
a crate and a site, name each part and its directory under `[parts]` in the
root profile:

```toml
[parts]
site = "site"
engine = "crates/engine"
```

Give a part its own stages in `.meowpaw/profile.toml` inside its directory.
The program reads that file over the root's: a key the part declares replaces
the root's for that part, and a stage the part leaves out is unresolved there,
because the root's command was written for the root and never for the part.
A part with no profile of its own takes the root's. A part's profile can't
move the record or declare parts, so `[record]` or `[parts]` in it is named as
`unknown key: record (in site/.meowpaw/profile.toml)` and the root's stands.
A repository that declares no `[parts]` is one part, its root.

`status`, `run` and `evidence` take `--part <name>`. With no `--part`, they
work on the part whose directory holds your current directory, and on the
root where none does. A part's stages run from the part's directory:

```fish
meow-checks run test --part site
```

Every report names what it covered on a line of its own, `scope: site site`
for a part, its name and its directory, or `scope: repository`. `evidence`
for a part reads only that part's runs, because a pass at the root says
nothing about the part. Each ledger record keeps its scope and the directory
the run started in. A `--part` that names no declared part exits 2, names the
parts the profile declares and runs nothing.

## What Claude Code does with them

<!-- host-specific: claude -->

When Claude Code formats, lints, type-checks, tests or builds, the
`meow-checks:verify` skill has it run the program in place of a command it
would otherwise choose. It first shows what each stage resolves to:

```text
format     resolved    ./scripts/format --check   (from .meowpaw/profile.toml)
check      unresolved  undeclared: the profile doesn't name it; declare it under [stages] in .meowpaw/profile.toml
```

Then it runs the stages the work needs and reports each as passed, failed or
unresolved. A failed stage comes with its exact command, its exit status and its
whole output, led by its last lines, where a failing tool puts its error. The
program exits 0 only when every stage it ran passed, 1 when one failed, 4 when
one was interrupted by a signal and none failed, and 3 when one was
unresolved. Each run is recorded as started before the stage runs, so a run
cut short reads as `interrupted`, or as `running` while another session's
run is still going, and nothing retries it on its own.

Each run is recorded, so a claim that a check passed can name its record
instead of pasting output. `run` appends every stage it runs to a ledger in your
state directory, `$XDG_STATE_HOME/meowpaw/evidence/`, or
`~/.local/state/meowpaw/evidence/` where that variable is unset and
`%LOCALAPPDATA%\meowpaw\evidence\` on Windows, never in the repository. Each
record keeps the command, the outcome, the whole output and the git tree id of
your working state before and after the stage, and `run` ends with one
`recorded: <stage> <record> at tree <tree id>` line per stage.

`meow-checks evidence [stage...]` tells you whether those results still hold:

```text
test: passed, record 3f9a1c0b2d4e, current at tree 6960e730d656
lint: passed, record 8b21e4f07a9c, stale: ran on tree 1c4d2e9f0a3b, and the tree is now 6960e730d656
```

It exits 0 when every stage's latest record passed on the tree as it is now, 1
when one failed, went stale or changed the tree during its run, and 3 when one
has no record, was unresolved or ran outside a git work tree, where no tree id
exists. The skill runs `format` first, cites records in this form, and calls
the work done only when `evidence` exits 0 or you accept what it reported.

The repository keeps no run output. Where a record or a pull request cites a
result, it cites the line `evidence` printed: the stage, the outcome, the record
and the tree id. `meow-checks tree <commit>` prints a commit's tree id, for
comparing a cited result with the commit that carries the work.
`evidence --keep` and `evidence --kept`, which kept and listed such files,
exit 2 and say so, for one release. Where a submodule has uncommitted changes,
no result is bound to a tree, and `evidence` names the submodule.

The ledger itself is your machine's run state, kept outside the repository.
`meow-checks state` prints where it is, how many records it holds, the oldest
and newest and the lock, and `state --purge` empties
it. A run drops records older than 30 days. `MEOWPAW_STATE_DIR` moves the state
directory, and `MEOWPAW_STATE=off` writes nothing outside the repository, in
which case nothing is recorded. `evidence --all` adds
the other work trees of the same repository, each by its path.

Beside the ledger the unit keeps a revision counter for each work tree, which
`meow-checks state` prints as `revision:`. A hook adds one to it after every
Bash, Edit, Write and NotebookEdit tool use, and after one that failed, because
a tool use that failed can still have changed the tree. A record stores the
counter at its run, and `evidence` prints it beside the current one, as
`revision 5, now 7`. The counter says how much happened since the run, and the
tree id alone decides whether a result is current. The counter holds a number
and nothing the hook read, and with `MEOWPAW_STATE=off` it writes nothing.

To run a stage over part of the work, such as one test, declare the form it
takes, with `{targets}` where the part goes:

```toml
[stages.test]
command = "./scripts/test"
subset = "./scripts/test {targets}"
```

Then `meow-checks run test -- tests/login` runs the subset form, with each
target quoted for the shell. A stage with no `subset` reports `no subset form`
and runs nothing, because running the whole work under the part's name would
tell you something narrower passed than did. `evidence` never counts a subset
run as the whole stage's result, and prints it beside that result as
`subset only`.

An unresolved stage is one of seven kinds: undeclared, no profile, a profile
that doesn't parse, a declaration that isn't one command, a machine path, no
interpreter to run the program, and, for a run over part of the work, no subset
form.

### A personal profile

`.meowpaw/profile.local.toml` replaces a stage on your machine and nobody
else's. `meow-checks local <stage> <command>` writes it and adds
`/.meowpaw/profile.local.toml` to `.git/info/exclude`, once, so it never
appears in `git status`:

```fish
meow-checks local test "mise run test"
```

`status` names the file each resolved stage came from, the shared profile or
the personal one. A personal profile holds stages and nothing else: any other
key is named as `unknown key: <path> (in .meowpaw/profile.local.toml)` and
ignored. A personal command that starts with `~` or `$HOME`, or with a path
that resolves outside the repository, quoted or written with `..` or not, is
unresolved of the kind `machine path` and doesn't run, because the tool should
be found through the project's toolchain declaration. The same command in the
shared profile resolves. A path hidden behind a leading `env` or a `NAME=value`
word isn't recognised.

`local` refuses a machine path, and writes nothing, exiting 1, outside a git
working tree, where the personal file is a symbolic link, and where git already
tracks it, because an exclusion hides a tracked file from no one. It rewrites
the whole file, so a comment you added by hand is lost.

`status` and `run` open with the profile's state: `profile: absent`,
`profile: unparseable` or `profile: parsed`. An unparseable profile adds
`profile error: line <n>: <message>`, the parser's message and the line it
gives, and leaves every stage unresolved. A parsed one adds
`unknown key: <path>` for each key no unit of the harness reads, such as
`unknown key: stages.tset` for a mistyped `test`, so you learn why a setting
had no effect. The key is ignored and the exit status stays what it would be
without it.

## Find out whether you can work here

`meow-checks doctor` answers one question: can this repository be worked on on
this machine. Where the work stands is `paw status`'s question, and neither
command answers the other's.

```fish
meow-checks doctor
```

It prints the profile's state, then each stage's resolution for the
repository and for each part, then one line for each pack installed beside
this unit, naming the marker file it matched and its directory:

```text
pack: meow-markdown matched .markdownlint-cli2.yaml in .
pack: meow-mise matched mise.toml in .
```

A pack you haven't installed can't report its marker, so it isn't named. Each
finding follows on a `finding:` line, marked `machine` where it depends on
this machine, such as a stage whose program isn't on your `PATH`, and
`repository` where the repository has to change, such as an unresolved stage.
`doctor` exits 0 with no finding, 1 where a finding concerns the repository,
and 3 where every finding is marked `machine`. It runs no stage, repairs
nothing and writes nothing, the ledger included.

## What it costs you

The
program is a native binary shipped inside the unit, so it needs nothing
installed on the machine. On a machine the unit carries no binary for, every
stage is reported unresolved, as "no interpreter".

## Hooks

<!-- host-specific: claude -->

`meow-checks revision` stops nothing: it adds one to the revision counter after
a tool use, and a binary missing for the machine makes the hook say so and let
the session go on.

## Read a subcommand's help

`meow-checks --help` lists the subcommands, and `meow-checks <subcommand> --help` names
what it determines, what you read to reach the same answer without the tool,
and the first word of each kind of line it prints. A test holds each
subcommand's output to those words.

## What it needs

<!-- host-specific: claude -->

Claude Code 2.1.283 or later, the version this unit was tested on, declared
in `plugins/meow-checks/requires.toml`. It relies on these platform behaviours,
each documented by Claude Code:

- a skill loaded by its description: [documentation](https://code.claude.com/docs/en/skills.md)
- a plugin's `bin/` programs, run by path: [documentation](https://code.claude.com/docs/en/plugins-reference.md)
