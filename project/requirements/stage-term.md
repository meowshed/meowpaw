---
artifact: requirements
topic: stage-term
revised: 2026-12-01
---

# The term stage

## REQ-4200

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1040

Living and shipped text MUST call `format`, `lint`, `check`, `test` and `build` stages, with each page that introduces the word defining them as independent.

A reader from a continuous integration tool would otherwise take them for a sequence in which a failure stops the next. A frozen record keeps the word it was written with.

## REQ-4202

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

A repository's profile MUST declare the five stages under a `[stages]` table.

## REQ-4204

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

A profile that declares the five stages under a `[verbs]` table MUST still resolve them, with a report naming `[stages]` as the table to use, until the second release after the one that adds `[stages]`.

A repository's profile is a file the harness doesn't own, so a release that stopped reading `[verbs]` would report every stage unresolved on a repository that changed nothing.
