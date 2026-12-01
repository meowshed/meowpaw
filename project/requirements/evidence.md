---
artifact: requirements
topic: evidence
revised: 2026-12-01
---

# Evidence for a claim

## REQ-0450

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A claim that work is done MUST cite evidence: the command that ran, its result and the identifier of what it closes.

Prose asserting success is no evidence.

## REQ-0452

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1040

Evidence MUST record the state of the tree at which it was collected.

## REQ-0454

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

Any modification of the tree MUST invalidate evidence collected before it.

## REQ-0456

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST be able to report, for any claim it has made in the current work, the evidence behind it.

## REQ-0458

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST report outcomes faithfully, including partial completion, skipped steps and checks it couldn't run.

## REQ-0460

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Coverage MUST NOT be cited as evidence that a requirement is met.

## REQ-0462

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A check MUST name by identifier the requirement it proves.

## REQ-0464

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

Every requirement MUST be covered by at least one check that would fail if the requirement were violated.

## REQ-0466

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A failure path MUST be checked as precisely as the success path it accompanies.
