---
id: REQ-5404
artifact: requirement
topic: record-storage
class: functional
status: approved
revised: 2026-12-01
elaborates: RES-0370
verification: behavioural
---

# REQ-5404

When an approved requirement changes in a file holding several, the frozen check MUST name the changed requirement alone, by its identifier.

A check that compares the whole file would freeze every neighbour with it, or report a draft's edit as a change to an approved one.
