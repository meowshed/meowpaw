---
id: ADR-5060
artifact: adr
status: done
pr: 1215
revised: 2026-12-18
addresses: [REQ-4910, REQ-4912]
supersedes: []
issue: 1214
projected: 54b472936585
tracked: c0b8fde5108d
---

# 5060. A check holds each skill rule to one copy

## Decision

`tools/check_prompt_copies.py`, which the `test` stage runs, reads every
`SKILL.md` and every supporting file under `plugins/*/skills/`. It fails in
two cases, naming both files and the shared words:

- A numbered step shares a run of ten or more words with a rule in the same
  file (REQ-4910).
- A rule shares a run of ten or more words with a rule in another unit's skill
  (REQ-4912).

Words are compared in lower case with punctuation removed, so a rewrap or a
changed comma doesn't hide a copy. A copy between two packs is exempt, because
SPC-1190 requires every pack's skill to carry the same rules against guessing
a command, writing the profile unasked and trusting stale versions. The packs
are the nine language packs and meow-markdown, meow-mise and meow-gotask.

Each finding the check reports at `2d03f4bf` is fixed in the same pull request.
A step cites the rule's identifier in place of its words. A rule copied between
units stays with the unit that owns it, and the other unit names that owner.
`packages/` and `agy/` are regenerated from `plugins/`.

Once this is accepted, a step that restates its rule or a rule copied into
another unit fails the gate when it is written. What still doesn't work: a
copy that is reworded beyond ten shared words passes, and copies in agents,
output styles and hook prompts aren't read.

## Why

RES-0378 found that the steps restating rules, and the copies between units,
are the part of its estimated saving that rests on evidence. It also found that
two such copies, the record skeletons, have already diverged. A one-time
cleanup with no check comes back the next time someone writes a step, and
design rule D2 asks for a program where a rule must hold every time. A
prototype of the check at `2d03f4bf` reported 12 steps that restate a rule and
14 groups of rules copied between units, 9 of them between packs.

## Alternatives

| Option                   | Better at                                                      | Why it lost                                                                        |
| ------------------------ | -------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| Do nothing               | Costs no change and keeps every skill as the evals measured it | Keeps copies that have already diverged, against REQ-4910 and REQ-4912             |
| Fix the copies, no check | Smallest diff                                                  | The next step written beside its rule brings the copy back, and nothing reports it |
| A check and the fixes    | Holds both requirements every time the gate runs               | Chosen                                                                             |
| A semantic check         | Catches a reworded copy                                        | Needs a model call or embeddings in the gate, and model calls stay out of CI       |

## What it costs

An author writing a step now refers to the rule by identifier, so a reader of
the step looks the rule up. Ten words is a threshold I chose, not one I
measured. Lower, and common phrases such as "the profile at
`.meowpaw/profile.toml`" fail. Higher, and a copied sentence passes.

## What would reverse it

- The check fails a change on a phrase that isn't a rule, such as a file path
  or a command, more than once in a month. The threshold or the tokenising is
  then wrong, and a false positive is a defect in the check.

## Consequences

`mise.toml`'s `test` task runs the new check. SPC-1030 names it in its
boundary and failure paths. The skills with findings change in `plugins/`,
`packages/` and `agy/`.

## How I will know it was realised

1. `python3 tools/check_prompt_copies.py` exits 1 at `2d03f4bf` and exits 0 at
   this pull request's head.
2. `python3 -m unittest tools.test_check_prompt_copies` passes, including a
   case that fails a step copying its rule and a case that exempts two packs.
3. `MISE_DISABLE_TOOLS=duckdb mise run all` exits 0.

## What this does not settle

- The cuts RES-0378 rests on judgement, in the writing standard and the
  document types, which wait on an eval for each skill they shorten.
- The record skeletons under `meow-prose/skills/writing/types/record/`, whose
  move to meow-flow is planned on its own.
- The three defects RES-0378 records: the packs' descriptions against their
  profile rule, the repository's own prohibitions in `meow-flow` run R2, and
  meow-rust's M9.

## Plan

1. Add `tools/test_check_prompt_copies.py` with cases for a step copying its
   rule, a rule copied between two units, a copy between two packs, and a
   rewrapped copy. Commit it failing (REQ-4910, REQ-4912).
2. Write `tools/check_prompt_copies.py` and run it from `mise.toml`'s `test`
   task (REQ-4910, REQ-4912).
3. Fix every finding it reports in `plugins/*/skills/`, and regenerate
   `packages/` and `agy/` with `tools/sync_packages.py --write` and
   `tools/sync_agy.py --write` (REQ-4910, REQ-4912).
4. Name the check in SPC-1030's boundary and failure paths.
5. Run `mise run all`, open the pull request, and close ADR-5060 with
   `paw done`.
