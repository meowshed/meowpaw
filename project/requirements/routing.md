---
artifact: requirements
topic: routing
revised: 2026-12-01
---

# Routing a change and reading the profile

## REQ-0330

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST classify a change before work on it starts.

## REQ-0332

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST report the class it chose for a change and the reason it chose it.

## REQ-0334

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The classification MUST include at least a class requiring no artifacts, a class requiring a reduced set and a class requiring the full method.

## REQ-0336

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A person MUST be able to override the classification in one instruction, in either direction.

## REQ-0338

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where the evidence is ambiguous, the classification MUST favour the more expensive route.

## REQ-0340

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where the harness classified a change on ambiguous evidence, it MUST say so.

## REQ-0342

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST classify a change on the request and the repository together, not on keywords in the request.

## REQ-0344

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The classification MUST be able to conclude that a request is several separate changes.

## REQ-0346

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The classification MUST NOT write an artifact.

## REQ-0348

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Defect work MUST have a path distinct from work on new behaviour, beginning with reproduction.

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

## REQ-2940

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

The harness MUST NOT look for a profile above the repository root.

A repository has one answer to what a stage means, unlike a style declaration, which describes files and can reasonably be inherited.

Amended by ADR-4990: calls a verb a stage, the term REQ-4200 requires.

## REQ-2942

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST ignore a profile key it does not know and report that key.

An older harness then keeps working against a newer profile, and the user learns why their setting had no effect.

## REQ-2944

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The shared profile and the personal profile MUST be separate files, the shared one committed and the personal one excluded from version control by the harness when it creates it.

## REQ-2946

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST report a machine-specific tool path in a personal profile as a symptom and not accept it.

The tool should be found through the project's toolchain declaration.

## REQ-2948

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1040

The harness MUST tell an absent profile, an unparseable profile and a profile with unknown keys apart, and leave every stage unresolved, without falling back to detection, when the profile can't be parsed.

Falling back without a word ignores what the repository tried to say.

Amended by ADR-4990: calls a verb a stage, the term REQ-4200 requires.

## REQ-2950

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The profile MUST NOT carry what the ecosystem already declares, what the platform owns, prose, or anything detection can answer.

## REQ-2952

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1050

A check over a vocabulary the repository declares MUST validate against that declaration, not against a list built into the tool.

## REQ-3080

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST answer whether the repository can be worked on as a question separate from where the work stands.

Two questions are two commands, and answering both in one leaves neither answer findable.

## REQ-3084

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST name a finding that depends on the machine it runs on as machine-dependent.

Naming it keeps "this machine can't build this" from being read as "this repository is broken".

## REQ-3086

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The diagnostic command MUST repair nothing and write nothing, a cache included.

A diagnostic that repairs can't be run to find out what is wrong, and one that reads a cache reports what was true earlier.

## REQ-3090

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST report which packs matched which markers, so a wrong detection is visible before it shows up as a wrong command.

## REQ-3174

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

A defect MUST carry a record of its own, unless a gate caught it and the same change closed it.

A defect the gate caught leaves its evidence in the check that failed and the commit that fixed it, and a record would add a file carrying no reasoning. Every other defect is found by a person, routed somewhere, or reveals something missing, and that reasoning outlives the change where the diff does not.

## REQ-3800

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The profile's format MUST permit comments.

A comment keeps the reason for a repository-specific declaration beside the value it governs, so an exception doesn't outlive the condition that required it.
