---
artifact: requirements
topic: memory
revised: 2026-12-01
---

# Memory and retrieval

## REQ-1600

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

The harness MUST search its own record before generating a solution.

A search after generating is a consistency check, and a search before it is what changes the answer.

## REQ-1601

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

Retrieval MUST use specific queries.

A broad query returns the corpus.

Amended by ADR-4990: splits out issuing independent queries in parallel into REQ-2664.

## REQ-2664

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

Retrieval MUST issue independent queries in parallel.

A serial sweep spends the turns a search was meant to save.

## REQ-1602

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

Retrieval MUST return identifiers and headings first, and whole documents only on request.

## REQ-1604

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

The harness MUST NOT keep a memory store separate from its artifacts.

The artifacts are the memory, which is what makes the memory reviewable.

## REQ-1606

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

A decision found by retrieval MUST be followed or amended, and never silently ignored.

## REQ-1608

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

A durable finding MUST be written back into an artifact, because otherwise it is lost with the conversation.

## REQ-2662

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A recorded insight MUST NOT be edited once written.

An insight is evidence of what was believed at the time, and an edited one is evidence of nothing.
