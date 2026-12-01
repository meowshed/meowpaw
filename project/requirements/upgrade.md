---
artifact: requirements
topic: upgrade
revised: 2026-12-01
---

# The upgrade command

## REQ-5300

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1090

The harness MUST offer an upgrade command beside init and onboard that moves a
repository's record to the form the harness requires.

A repository that adopted the harness early has no other supported way
forward.

## REQ-5302

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The upgrade MUST report what it would change and write nothing unless asked
to write.

It moves every record of a kind, so a person reads the list first.

## REQ-5304

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The upgrade MUST move every epic and task, unchanged, to an archive under the
record's root that `paw` reads and resolves by identifier.

Closed requirements and about 140 citing records depend on them.

## REQ-5306

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The upgrade MUST add each open task to the `## Plan` of the live decision or
defect that authorises it, directly or through its epic.

Open work is the one thing an archive must not hide.

## REQ-5308

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The upgrade MUST archive an open task with no live authority and report it by
identifier as needing a decision.

Placing such a task anywhere invents an authorisation.

## REQ-5310

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The upgrade MUST store `done` on each decision and defect that the old marks
derive as complete.

Once the marks are archived, nothing can compute that state again.

## REQ-5312

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The upgrade MUST remove the retired step from the gates a profile declares.

A profile that names a step that no longer exists declares a gate nothing
holds.

## REQ-5314

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

An upgrade run on a record already in the required form MUST change nothing
and say so.

A run that stopped halfway is then resumed by running it again.
