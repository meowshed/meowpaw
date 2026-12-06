---
artifact: requirements
topic: diagrams
revised: 2026-12-01
---

# Diagrams in documents

## REQ-2290

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1195

A diagram MUST be written as text in the document that carries it, never embedded as an image.

A text definition is reviewed like code, and an image drifts from its source without anyone seeing it.

## REQ-2292

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1195

The default diagram notation MUST render where the corpus is read, with no build step, no plugin and no generated file.

## REQ-2294

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1195

A diagram notation that needs a build step MUST NOT be used in the record.

Outside the record, a document that uses one states its cost, which the
Markdown pack's README tells the author and no command checks.

Amended by ADR-4990: keeps the refusal in the record as its one obligation and moves the cost statement, which no command checks, into its reason.

## REQ-2296

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1195

The diagram notation MUST be declared per repository.

The abstraction levels fix what a diagram draws, but nothing fixes how it is drawn.

## REQ-2300

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1195

Everything a diagram asserts MUST be stated in prose beside it.

A reader who gets the source and not the picture still has to receive the fact.

## REQ-2302

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1195

A diagram MUST NOT carry an obligation or a reason.

An obligation belongs in a requirement and a reason in a decision, where the record can find and freeze it.

## REQ-2304

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1195

A diagram MUST be checked with the document that carries it, and a diagram that fails to parse fails that check.
