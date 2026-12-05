---
id: BUG-1780
artifact: bug
status: done
pr: 1166
severity: minor
violates: REQ-0522
enters: implement
found: 2026-12-05
revised: 2026-12-05
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# The first research record after the reset has no index it can have

The layout names the research kind's index `research/RES-0001-synthesis.md`, a
research record ADR-4950's reset deleted, so a record that writes research
again can never satisfy `paw check index`.

## Reproduction

At `c1bb2d34`, with meow-flow 0.55.0, on macOS:

1. In a work tree of this repository, write any draft research record, such
   as `project/research/RES-0372-<slug>.md`.
2. Run `paw check`.

## What the system does

`paw check` exits 1 with:

```text
project/research/RES-0001-synthesis.md: the index of each research doesn't exist
index: 1 finding
```

Writing that file as an index fails three more checks, because a file named
`RES-0001` must be a research record with that identifier, and a deleted
identifier is never allocated again (SPC-1100).

## What it should do, and why

The research kind's index is `research/README.md`, an index artifact as
every other kind's is, so the first research record after a reset can be
indexed and `paw check` passes. REQ-0522 requires every artifact tree to have
an index.

## Triage

It enters at implement, because REQ-0522 already covers it and the fix is
one path in the layout. ADR-4960 kept the old path on purpose, because the
research kind was empty, and didn't foresee new research. It is minor:
nothing is lost, and only a repository that writes research after a reset
meets it, but there it blocks every pull request's check.

## Closed by

`test_a_research_record_is_indexed_by_its_readme` in
`plugins/meow-flow/tests/test_record.py`, passing.

## Plan

1. The research kind's index is `research/README.md` in all three copies of
   the layout, `plugins/meow-flow/lib/layout.toml`,
   `packages/meow-flow/lib/layout.toml` and `plugins/meow-loop/lib/layout.toml`,
   the crate's test fixtures follow, and this repository gets the
   generated `project/research/README.md`.
