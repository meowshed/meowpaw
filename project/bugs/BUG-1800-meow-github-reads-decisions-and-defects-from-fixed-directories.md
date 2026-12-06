---
id: BUG-1800
artifact: bug
status: done
pr: 1175
severity: major
violates: REQ-5730
enters: implement
found: 2026-12-06
revised: 2026-12-06
issue:
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# `meow-github` reads decisions and defects from fixed directories

`meow-github project`, `sync`, `upgrade` and `retire` look for decisions in
`adrs/` and defects in `bugs/` under the record's root, whatever
`[record.decision]` and `[record.defect]` declare. A repository that moves
either kind, as ADR-4970 lets it, loses the issue mirroring for that kind.

## Reproduction

On macOS on Apple silicon, at `a6007156` on `main`, with `paw` built by
`cargo build --release --all-features` from `crates/meow/Cargo.toml`:

1. Copy this repository's `.meowpaw/` and `project/` into a new directory
   with `git init`.
2. Rename `project/adrs` to `project/decisions`, and append to
   `.meowpaw/profile.toml`:

   ```toml
   [record.decision]
   dir = "decisions"
   ```

3. Run `paw record show ADR-4980` with `MEOW_LAYOUT` set to
   `plugins/meow-flow/lib/layout.toml`, as the `paw` launcher sets it.
4. Run `paw github sync ADR-4980 --check`, which is what the `meow-github`
   launcher runs.

## What the system does

Step 3 finds the decision where the profile declares it:

```text
profile: parsed
ADR-4980 decision, done: project/decisions/ADR-4980-the-method-views-are-paw-subcommands-drawn-with-ratatui-read-only-first.md
```

Step 4 accepts the same profile and still looks in `adrs/`:

```text
meow-github sync: profile: parsed
meow-github sync: ADR-4980 resolves to no record under …/project
```

The directories are constants in the source:
`crates/meow/src/github/project.rs:516-519`,
`crates/meow/src/github/sync.rs:56-60`,
`crates/meow/src/github/upgrade.rs:57-60` and `:71`, and
`crates/meow/src/github/retire.rs:19`. None of them reads the `dir` or the
`areas` a kind declares.

## What it should do, and why

Each of the four commands should find a decision or a defect wherever `paw`
finds it: in the kind's declared `dir` and in each of its `areas`. REQ-5730
requires every step, check and skill to read the record's kinds through `paw`,
never by its own reading. ADR-4970 says that a repository may move a kind's
files and that mirroring stays one issue per decision or defect.

## Triage

It enters at implement, because REQ-5730 and ADR-4970 already state the
behaviour, and only the four commands depart from it. It's major, because the
failure is silent in two of the commands. `retire` finds no deleted record in
a moved directory, so it leaves their issues open. `upgrade` finds no live
record owning an issue, so it can close an issue that a defect still owns. No
release carries ADR-4970 yet, so no repository has moved a kind.

## Closed by

A test for each of the four commands, run against a record whose decisions
and defects sit in declared directories and an area folder, in
`crates/meow/src/github/`.

## Plan

1. `project`, `sync`, `upgrade` and `retire` take each kind's directory and
   areas from the declaration `paw` resolves, and keep `adrs/` and `bugs/`
   where no layout is reachable, as a repository with `meow-github` and no
   `meow-flow` has today. It touches `crates/meow/src/github/project.rs`,
   `sync.rs`, `upgrade.rs`, `retire.rs` and the `meow-github` launcher on
   Claude Code and Pi where the layout has to reach the binary.
2. SPC-1080 and the `meow-github` unit pages on both platforms say the
   commands follow `[record.<kind>]`. It touches
   `project/specs/SPC-1080-the-native-tool.md`,
   `plugins/meow-github/README.md` and `packages/meow-github/README.md`.
