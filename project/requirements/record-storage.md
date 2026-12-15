---
artifact: requirements
topic: record-storage
revised: 2026-12-01
---

# How requirements are stored

## REQ-4602

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A command that writes a record MUST change only the lines it owns, leaving a
result that passes `paw check` without the command's help.

A hand edit stays valid, so the record can be read and written with an editor
and without the tool.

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
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

The record MUST let one requirement replace several, naming each requirement
it replaces.

Without a merge the set only grows: Vlie added 784 in November 2026, before
the record could merge one.

Amended by ADR-4990: states its reason without "today", because the record now merges requirements through `replaces`.

## REQ-5412

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

`paw upgrade` MUST move every requirement held one to a file into its topic's grouped file, keeping its identifier, its fields and its text.

A repository such as Vlie holds 2,748 requirements one to a file, and no person moves that many by hand.

## REQ-5414

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1070

The rule that a requirement names what it rests on MUST apply only to a draft requirement, so a requirement approved before the rule keeps the rules it was approved under.

An approved record can't be changed to meet a rule written after it, and applying the rule to every approved requirement reported 2,114 findings in Vlie.

Amended by ADR-4990: names the rule it limits, because REQ-5526, which called it the ground rule, merged into REQ-2876.

## REQ-5418

- class: functional
- status: approved
- revised: 2026-12-14
- verification: behavioural
- elaborates: SPC-1070
- imposed: owner instruction on 2026-12-14

`paw index` MUST compute and print the index of any non-archived kind directly from the tree on demand, without writing any file.

`paw index`, `paw status`, `paw show` and `paw dash` already read the record tree directly, so computing the index on demand gives the same view with no second copy in version control.

## REQ-5420

- class: functional
- status: approved
- revised: 2026-12-14
- verification: behavioural
- elaborates: SPC-1070
- imposed: owner instruction on 2026-12-14

The record MUST NOT require or write committed `README.md` index files.

Committed `README.md` index files conflict across every pair of parallel pull requests that add or update records.
