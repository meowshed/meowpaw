---
artifact: requirements
topic: editing
revised: 2026-12-01
---

# Editing

## REQ-2010

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130
- replaces: [REQ-2012]

The harness MUST use a semantic edit for a symbol, a structural edit for a mechanical rewrite, one structural edit where one expresses the change in place of several textual ones, and a textual edit only for a literal.

## REQ-2014

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST batch reads and edits that don't depend on each other.

## REQ-2016

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST read the diagnostics for a file after editing it and before claiming anything about it.

## REQ-2018

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1130

Evidence MUST come from the verification stages, never from a language server's diagnostics.

Diagnostics say a file parses, not that the work is done.
