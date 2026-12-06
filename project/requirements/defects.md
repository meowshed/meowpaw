---
artifact: requirements
topic: defects
revised: 2026-12-06
---

# Defects

## REQ-0348

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

Defect work MUST have a path distinct from work on new behaviour.

Amended by ADR-4990: splits out beginning defect work with reproduction into REQ-3232.

## REQ-3232

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

The path for defect work MUST begin with reproduction.

## REQ-0350

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A defect MUST be recorded as evidence that a requirement is not met, never as new work needing a decision.

The decision was already made, and the system disagrees with it.

## REQ-0352

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A defect record MUST authorise work exactly as a decision record does.

## REQ-0358

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Triage of a defect MUST first answer whether a requirement in force covers the behaviour.

## REQ-0360

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Whether a requirement in force covers a defect's behaviour MUST decide which step of the chain the defect enters at.

## REQ-0362

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

Research, a requirement or a decision that a defect prompts MUST cite the defect as what prompted it.

## REQ-0364

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A defect MUST carry a reproduction before it is triaged.

Without one it is a report, and nobody can answer the triage question about behaviour nobody has observed twice.

## REQ-0368

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The check that closes a defect MUST stay afterwards as a regression check.

## REQ-0370

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A defect closed as not a defect MUST record the reasoning, so the same report isn't triaged from scratch when it arrives again.

## REQ-0372

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A defect MUST record its severity.

Severity is a property of the observation, unlike a priority, which belongs to planning and changes.

## REQ-0374

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST be able to report the proportion of work authorised by defects and not by decisions.

## REQ-3174

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

A defect MUST carry a record of its own, unless a gate caught it and the same change closed it.

A defect the gate caught leaves its evidence in the check that failed and the commit that fixed it, and a record would add a file carrying no reasoning. Every other defect is found by a person, routed somewhere, or reveals something missing, and that reasoning outlives the change where the diff does not.
