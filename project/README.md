---
id: index
artifact: index
status: live
revised: 2026-12-01
---

# The project

What the project is obliged to do, how its parts behave, and what is still
broken. Code lives elsewhere, documentation lives in `docs/`, and the
constitution is `CLAUDE.md` at the repository root, because the platform loads
it only from there.

ADR-4990 reset the record on 2026-12-06 to the vision, the specifications, the
requirements and the open defects, and git history holds everything it deleted.
[`reset.md`](reset.md) gives every artifact the record held before the reset
its outcome, and `paw show <id>` says where git history holds a deleted one.

| Kind          | Where                            | Identifier | Lifetime |
| ------------- | -------------------------------- | ---------- | -------- |
| Vision        | [`vision.md`](vision.md)         | named      | living   |
| Specification | `specs/SPC-NNNN-<topic>.md`      | `SPC-NNNN` | living   |
| Requirement   | [`requirements/`](requirements/) | `REQ-NNNN` | record   |
| Decision      | [`adrs/`](adrs/)                 | `ADR-NNNN` | record   |
| Research      | `research/`                      | `RES-NNNN` | record   |
| Defect        | `bugs/`                          | `BUG-NNNN` | record   |

A specification states a part as it is and marks under Not built yet what it
requires and doesn't do yet. A requirement is a section of its topic's file
under `requirements/`, and the indexes of requirements, decisions and research
are generated from the tree.

## Defects

[BUG-1800](bugs/BUG-1800-meow-github-reads-decisions-and-defects-from-fixed-directories.md)
is fixed in #1175: `meow-github` finds decisions and defects where
`[record.<kind>]` puts them, no longer only in `adrs/` and `bugs/`.

[BUG-1790](bugs/BUG-1790-the-release-check-holds-every-unit-for-a-change-to-the-crate-s-tests.md)
is fixed in #1170: the release check reads the crate without its tests, so a
change to them holds no unit.

[BUG-1780](bugs/BUG-1780-the-first-research-after-the-reset-has-no-index-it-can-have.md)
is fixed in #1166: the research kind is indexed by `research/README.md`, so
the first research after the reset can be indexed.

[BUG-1360](bugs/BUG-1360-a-session-calls-a-tool-before-it-reports-the-route.md)
is open: a session calls a tool before it reports the route, and its cause is
unknown.

## Specifications

Listed in reading order: each specification after every one it cites. A
specification states the part as it is, and `paw show <SPC-id>` lists what it
rests on.

[SPC-1000](specs/SPC-1000-the-reply-shape.md) states the reply shape.
[SPC-1240](specs/SPC-1240-the-hooks-the-harness-ships.md) states the rules every
hook the harness ships keeps: how it answers, how much it does, what a hook does
when its program is missing, and the revision counter.

[SPC-1020](specs/SPC-1020-measuring-the-harness.md) states that the harness
measures no prompt, which ADR-2980 decided,
[SPC-1030](specs/SPC-1030-how-the-harness-writes-a-prompt.md) states how every
prompt the harness ships is written, what an agent declares and what it reports,
and [SPC-1010](specs/SPC-1010-the-writing-standard.md) states the writing
standard both follow.

[SPC-1410](specs/SPC-1410-declaring-the-record.md) states how a repository
declares each record kind, its source, its folders and its mirror, and what
`paw` refuses.

[SPC-1400](specs/SPC-1400-the-method-s-views.md) states the method's views:
the live, read-only `attention`, `chain` and `requirements` views `paw dash`
draws, their data, refresh, keys and terminal handling.

[SPC-1080](specs/SPC-1080-the-native-tool.md) states the native tool, its
launchers, its release, the marketplace address, the checks the crate passes,
the GitHub request layer, projecting a record onto its issue and retiring the
issues of archived tasks.

[SPC-1040](specs/SPC-1040-the-five-verbs.md) states the five verbs, resolved
from the repository's profile, which `meow-checks` implements.

[SPC-1050](specs/SPC-1050-the-commit-convention.md) states the commit convention
and its check, which `meow-scm` implements.

[SPC-1060](specs/SPC-1060-the-git-pack.md) states the `git` pack, which
`meow-git` implements.

[SPC-1070](specs/SPC-1070-checking-the-record.md) states how the record is
checked, the archived kinds and the upgrade, which `meow-flow` implements.

[SPC-1200](specs/SPC-1200-the-unattended-runs-plan.md) states the unattended
run's posture: the table a repository declares, the deny rules it yields, how
a run decides a gate, lands and releases its work, and its report.

[SPC-1201](specs/SPC-1201-the-loop-runner.md) states the loop runner: a run
inside the session a person starts it in, the three hooks that start it,
repeat it and guard it, the files it keeps and its six endings.

[SPC-1090](specs/SPC-1090-the-chain.md) states the method's chain: the steps,
the plan, the gate each step checks, the state of the record, the command that
drives it, and the route that comes before the first step. `meow-flow`
implements it.

[SPC-1100](specs/SPC-1100-the-records-relations.md) states the record's
relations, resolving an identifier to its artifact and to what cites it, where
the record contradicts itself, and each requirement's derived state.

[SPC-1110](specs/SPC-1110-the-documentation.md) states the documentation the
harness writes for its users: each unit's page, the introduction, the route
file for agents, the catalogue fields and the check that holds them.

[SPC-1120](specs/SPC-1120-the-licensing-unit.md) states the licensing unit:
where a repository declares its licensing, the skill that applies a header and
the check that every file is covered.

[SPC-1130](specs/SPC-1130-the-coding-unit.md) states the coding unit: how
the harness changes code and how it writes a check.

[SPC-1140](specs/SPC-1140-the-mise-pack.md) states the mise pack: what it
reports mise resolving in a work tree, how it binds a verb to a task, and what
its check finds in a profile.

[SPC-1150](specs/SPC-1150-the-go-task-pack.md) states the go-task pack: where
it differs from the mise pack in detecting, listing and reading a task, and
how it reports remote includes and secret variables.

[SPC-1190](specs/SPC-1190-the-language-packs.md) states what every language
pack keeps: detection from tracked files, what it runs and writes, its exit
statuses and its skill. [SPC-1195](specs/SPC-1195-the-markdown-pack.md) states
the Markdown pack within it, which `meow-markdown` implements.
[SPC-1360](specs/SPC-1360-the-c-sharp-pack.md) states the C# pack, which
`meow-csharp` implements.
[SPC-1370](specs/SPC-1370-the-lua-and-neovim-plugins-pack.md) states the Lua
and Neovim plugins pack, which `meow-lua` implements.

[SPC-1310](specs/SPC-1310-the-rust-pack.md) states the Rust pack within
SPC-1190: its detection, its bindings, its findings and its toolchain check.

[SPC-1340](specs/SPC-1340-the-go-pack.md) states the Go pack within
SPC-1190: its detection, its bindings, its findings and its toolchain check.
[SPC-1320](specs/SPC-1320-the-typescript-and-javascript-pack.md) states the
TypeScript and JavaScript pack: how it reads each package's manager, what it
binds for the five stages and what its check finds.
[SPC-1330](specs/SPC-1330-the-python-pack.md) states the Python pack the same
way for a project's environment.

[SPC-1380](specs/SPC-1380-the-godot-and-gdscript-pack.md) states the Godot
and GDScript pack, which `meow-godot` implements.

[SPC-1385](specs/SPC-1385-the-starlark-pack.md) states the Starlark pack,
which `meow-starlark` implements.

[SPC-1390](specs/SPC-1390-the-scheme-pack.md) states the Scheme pack, which
`meow-scheme` implements.

[SPC-1210](specs/SPC-1210-the-repository-s-files-on-the-code-host.md) states
what this repository keeps under `.github/`: the community files and the rules
every workflow holds.

[SPC-1230](specs/SPC-1230-the-vision.md) states the vision's sections, what
`paw check` reports in it and what the design step asks of it, and
[SPC-1220](specs/SPC-1220-the-constitution.md) states what a constitution
carries and the length `paw check` reports.

[SPC-1300](specs/SPC-1300-the-pi-packages.md) states the Pi packages: how
each meowpaw layer ships as a Pi package, what each extension registers,
how the skills name their binaries, what the installer downloads and what
fails open, which ADR-2780 decides and ADR-2790 adds to at install time.
