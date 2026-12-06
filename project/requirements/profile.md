---
artifact: requirements
topic: profile
revised: 2026-12-06
---

# The profile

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
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

The shared profile and the personal profile MUST be separate files, the shared one committed.

Amended by ADR-4990: splits out excluding the personal profile from version control into REQ-3802.

## REQ-3802

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

The harness MUST exclude the personal profile from version control when it creates the personal profile.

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

The harness MUST tell an absent profile, an unparseable profile and a profile with unknown keys apart.

Falling back without a word ignores what the repository tried to say.

Amended by ADR-4990: calls a verb a stage, the term REQ-4200 requires, and splits out leaving every stage unresolved when the profile can't be parsed into REQ-3804.

## REQ-3804

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1040

When the profile can't be parsed, the harness MUST leave every stage unresolved, without falling back to detection.

Falling back without a word ignores what the repository tried to say.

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

## REQ-3800

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The profile's format MUST permit comments.

A comment keeps the reason for a repository-specific declaration beside the value it governs, so an exception doesn't outlive the condition that required it.
