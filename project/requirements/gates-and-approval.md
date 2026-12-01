---
artifact: requirements
topic: gates-and-approval
revised: 2026-12-01
---

# Gates and approval

## REQ-0390

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090
- replaces: [REQ-3656]

Where a step's output requires approval, the harness MUST stop after producing it without continuing on its own answer, or, where a person asked for the decision to land in one pull request, stop once at that pull request.

The merge of that pull request is the approval, so a stop at each gate before it would ask for the same approval several times.

## REQ-0392

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A pending approval MUST be recorded durably, naming the artifact, the step and the state of the work when it was raised.

## REQ-0394

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A session beginning with a pending approval MUST report it before doing anything else.

## REQ-0396

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

An approval MUST be recorded against a specific version of the artifact.

## REQ-0398

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A change to an approved artifact MUST invalidate its approval.

## REQ-0400

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST NOT treat silence, a change of subject or an unrelated instruction as approval.

## REQ-0402

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

An approval MUST survive the end of a session.

A method that works only inside one long conversation loses to the first compaction.
