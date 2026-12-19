---
id: ADR-5080
artifact: adr
status: done
pr: 1221
revised: 2026-12-18
addresses: [REQ-4912, REQ-5516]
supersedes: []
issue: 1220
projected: c32445cab8bb
tracked: bf03dd87676f
---

# 5080. The record skeletons leave meow-prose, and meow-flow's templates carry what they held

## Decision

The seven files under `plugins/meow-prose/skills/writing/types/record/` are
removed. Step 3 of `meow-prose:writing` sends a writer of a project record to
the template `paw template <kind>` prints, where `meow-flow` is installed, and
names no file of its own for a record.

`meow-flow`'s spec template now asks a specification to mark each behaviour
that isn't built yet under `### Not built yet` (REQ-5516). Before this
decision, only the removed skeleton said so. Every other fact in the skeletons
is already in `meow-flow`:

- the section order is in the templates, which have the same headings;
- citing by bare identifier is method M3;
- living and frozen records are in the templates' front matter and the
  constitution's `living_and_record`;
- one obligation, no negated requirement and no reused identifier are rules
  that `paw check` enforces.

Once this is accepted, a record has one description of its shape, in the unit
that owns the record. `meow-prose` keeps only the general document types.

## Why

RES-0378 found that the skeletons copy `meow-flow`'s templates and have
drifted from them. The `vision` skeleton lists four sections, and the template
has three more. REQ-4912 forbids a rule copied from another unit. The owner
decided on 2026-09-22 that the record kinds belong in the method's unit.

## Alternatives

| Option                                          | Better at                                  | Why it lost                                            |
| ----------------------------------------------- | ------------------------------------------ | ------------------------------------------------------ |
| Do nothing                                      | No change to a skill that loads every turn | Keeps a copy that already disagrees with the templates |
| Move the skeletons into a `meow-flow` skill     | Keeps a short summary of each kind         | A second description beside the template drifts again  |
| Remove them and send the writer to the template | One description of each kind               | Chosen                                                 |

## What it costs

A writer of a record in a repository without `meow-flow` gets no skeleton. A
project record exists only where `meow-flow` keeps one, so that writer has no
record to write.

## What would reverse it

- A repository that writes records without `meow-flow` installed.

## Consequences

`meow-prose:writing` loses a step clause and seven files, about 1,200 words,
in `plugins/`, `packages/` and `agy/`. SPC-1010 no longer says the standard
carries record skeletons, if it says so now.

## How I will know it was realised

1. `plugins/meow-prose/skills/writing/types/record/` doesn't exist in any of
   the three trees.
2. `paw template spec` prints the `### Not built yet` clause.
3. `MISE_DISABLE_TOOLS=duckdb mise run all` exits 0.

## What this does not settle

- The steps that restate their rules in `meow-flow` and `meow-code`, which a
  decision of their own covers.

## Plan

1. Add a test to `tools/test_units_and_docs.py` that fails while
   `types/record/` exists in any tree, or while `meow-flow`'s spec template
   lacks `Not built yet`. Commit it failing (REQ-4912, REQ-5516).
2. Remove the seven files, rewrite step 3 of the writing skill, add the clause
   to the spec template, regenerate `packages/` and `agy/`, and close ADR-5080
   with `paw done` (REQ-4912, REQ-5516).
