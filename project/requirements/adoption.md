---
artifact: requirements
topic: adoption
revised: 2026-12-01
---

# Adopting the harness

## REQ-0010

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The harness MUST be installable into an existing repository without changing that repository's build, its dependencies or its directory layout beyond adding files the harness owns.

A harness that changes the build makes the repository depend on it, so it can be neither removed nor tried.

## REQ-0012

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A repository MUST be able to adopt any subset of the harness's disciplines.

## REQ-0014

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The smallest adoptable subset of the harness MUST work as a harness on its own, not as a fragment that makes sense only with more installed.

## REQ-0016

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST work in a repository whose language it knows nothing of, losing only the checks that need that knowledge.

## REQ-0018

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Every artifact the harness writes MUST be plain text that someone without the harness installed can read and edit, in no format only the harness can parse.

The record outlives the tool that wrote it, and an artifact only one program can read is lost the moment that program isn't installed.

## REQ-0022

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A repository MUST be able to override any harness convention.

## REQ-0024

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

An override MUST be a file in the repository, never an edit to an installed harness file, because an edited installation is lost at the next upgrade.

## REQ-0026

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Where a repository already has a convention of its own, whether a template, a command, a configuration or a standard, the harness MUST use it and supply its own only where none exists.

## REQ-0028

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Installing the harness MUST NOT oblige a repository to keep the record.

## REQ-0030

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A repository that keeps no record MUST still receive routing, the verification verbs, the gates, the evidence rules and the source-control conventions.

## REQ-0032

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080
- replaces: [REQ-0034]

Adoption MUST be complete at each of three levels, each usable without the one above it: the kernel alone, the method with the record kept by hand and the method with the tool that reads the record.

A level that works only as a step toward the next isn't a level.

Amended by ADR-4990: merges REQ-0034, which restated what a complete level means.

## REQ-0034

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Each adoption level MUST be usable without the one above it.

A level that works only as a step toward the next isn't a level.

## REQ-0036

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Where the harness can't do something because a unit, a tool or an artifact is absent, it MUST report the capability as unavailable.

## REQ-0038

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A report of an unavailable capability or an unresolved verb MUST name what would make it available.

## REQ-0040

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST NOT substitute a weaker capability for an unavailable one.

A weaker substitute reports a pass for a check that didn't happen, which is worse than a capability that is missing and visible.

## REQ-3178

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1080

The harness MUST NOT require anything a person installs or operates separately from the units it ships, though a unit may carry a program, a server or a daemon of its own.

A second installation costs a repository, because somebody has to perform it, operate it and recover it by hand, while a program that arrives with a unit, runs from inside it and stops with it costs nothing beyond the install the repository chose. A tool already on the machine stays its owner's: the harness uses it when it is there, reports it absent when it isn't, and never installs it or makes the method depend on it.

## REQ-3180

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A unit MUST keep whatever it needs to run its own capabilities inside the unit or in the per-unit directory the platform provides, never in the repository it works on.

A repository that installed one plugin agreed to that install and nothing else, not to carry the plugin's configuration, task definitions or state in its own tree.
