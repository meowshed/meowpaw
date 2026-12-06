---
artifact: requirements
topic: keeping-artifacts-current
revised: 2026-12-01
---

# Keeping the artifacts current

## REQ-0690

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

A stored status MUST be updated in the same change that moves the work it describes.

Work completed in one commit and marked in another leaves a window in which the record is wrong.

## REQ-0694

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

When work shows that a requirement or a decision is wrong, the correction MUST be written back into that artifact.

Fixing only the code leaves the record stating something the work has already disproved.

## REQ-0696

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

A correction to an approved artifact MUST go through the amendment path, which gives the replacement a new identifier and leaves the change reviewable on its own.

## REQ-0704

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

Checking the record MUST report each artifact whose recorded state contradicts the tree.

Amended by ADR-4990: drops the example of a requirement whose status disagrees with its coverage, because a requirement now stores only a decided status and the program derives the rest (SPC-1100, "A requirement's state").

## REQ-0710

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

Checking the record MUST report a requirement with no check.

Amended by ADR-4990: splits out reporting a check that cites a missing requirement into REQ-3230.

## REQ-3230

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

Checking the record MUST report a check citing a requirement that doesn't exist.

## REQ-0716

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

The requirements set MUST stay extensible after approval, each new requirement entering with a new identifier.

An approved set can then grow without any of its approved statements being reopened.

## REQ-3008

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A change to the record's shape MUST run as expand, migrate and contract.

An unfinished migration is worse than none, because every check, reader and generator then has to know both forms for ever.

## REQ-3009

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The release that removes an old form of the record MUST be named when the new form is introduced.

Without a date, the contract step is the one nobody schedules.

## REQ-3010

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A retired field name or vocabulary value MUST NOT be reused.

Reuse doesn't fail: it silently reinterprets artifacts already written.

## REQ-3011

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

The method MUST record its retired field names and vocabulary values.

A reservation nobody wrote down is one the next author allocates over.

## REQ-3012

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A new obligation on existing artifacts MUST be either migrated or explicitly grandfathered.

A check that passes because older artifacts aren't examined reports a conformance the corpus doesn't have.

## REQ-3014

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A bulk migration MUST edit structured data as structured data and links as links, never by text substitution.

This project has twice corrupted its own sources with a substitution that matched correctly and changed the wrong thing.

## REQ-3016

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1070

Where no parser is available, a migration MUST be made smaller, not cleverer.

## REQ-3018

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A migration MUST be split into separately reviewable parts.

A hundred-file change gets approved without being reviewed.

## REQ-3019

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A migration MUST keep its mechanical part separate from its editorial part.

A check can settle the mechanical part and not the editorial one, and mixed together neither is settled.

## REQ-3020

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A migration MUST report a count of the artifacts before and after, because a lost artifact is lost silently and every check still passes.
