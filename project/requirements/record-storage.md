---
artifact: requirements
topic: record-storage
revised: 2026-12-01
---

# How requirements are stored

## REQ-5400

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

The record MUST hold the requirements of one area together in one file, each
requirement keeping its own identifier.

One file per requirement left 1,288 files and an index padded to the widest of
them, and the owner chose to group them. Imposed by the owner's instruction on
2026-12-01, separately from the research that studied it.

## REQ-5402

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

The record MUST resolve a requirement's identifier to its own statement alone,
in a file holding several requirements.

A citation names one obligation, so resolving it to a whole file would hand the
reader every neighbour too.

## REQ-5404

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

When an approved requirement changes in a file holding several, the frozen
check MUST name the changed requirement alone, by its identifier.

A check that compares the whole file would freeze every neighbour with it, or
report a draft's edit as a change to an approved one.

## REQ-5406

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The generated requirement index MUST grow with the statements it lists, and
never with the longest of them.

About 75% of each index measured on 2026-12-01 was padding to its widest cell.

## REQ-5408

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

The record MUST let one requirement replace several, naming each requirement
it replaces.

Nothing merges a requirement today, so the set only grows: Vlie added 784 in
November 2026.

## REQ-5410

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

Every listing of a decision's or a defect's state outside the record's own
file MUST be generated from the record's file.

The project index kept a second, hand-written copy that no check compared with
the record.
