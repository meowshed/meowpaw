---
artifact: requirements
topic: documentation
revised: 2026-12-01
---

# Documentation for the people using a project

## REQ-0287

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090
- replaces: [REQ-2836]

Documentation MUST be checked as well as written: every example runs as written, every link resolves and its reference agrees with the interface it describes.

A reader who follows an example that fails blames their own environment and stops trusting the rest.

## REQ-0289

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

A documentation check MUST run in one of the five verification stages and not as a mechanism of its own, so documentation fails the same way code does.

Amended by ADR-4990: says "verification stages", the term SPC-1040 uses, for "verbs".

## REQ-1950

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The kind of a document MUST be named before it is written, from a fixed set covering the tutorial, the how-to guide, the reference and the explanation.

## REQ-1952

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A document MUST NOT serve two kinds at once.

A reference that editorialises and a tutorial that explains architecture each fail both audiences they try to serve.

## REQ-1954

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A how-to guide MUST NOT carry its own justification.

The reason belongs in a linked explanation or in a decision record, and the reader of a how-to guide wants the steps.

## REQ-1956

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Reference material for a public interface MUST be generated from the documentation comments on that interface, not written by hand.

## REQ-1958

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Documentation MUST be organised around what a reader is trying to do, not around the shape of the source tree.

## REQ-1960

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A repository's introductory document MUST first state what the project is and then give a quick start that works, with no promotional material.

## REQ-1962

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The harness MUST apply the documentation style a repository declares once, and no default style of its own.

## REQ-2834

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A review of a quick start MUST follow it on a clean machine, and where that is impossible, report that the quick start was read and not run.

The most likely defect is a prerequisite nobody stated, and only following the instructions finds it.

## REQ-2838

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

A document MUST state the version of the thing it describes.

Without the version, the document becomes wrong without any sentence in it being false.

## REQ-3130

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

A document written for the people using a project MUST NOT carry a record identifier, a record artifact kind or a record's status.

None of the three means anything to the person reading the page, and a draft status invites them to wait for an approval that concerns somebody else.

## REQ-3132

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1110

Documentation MUST NOT describe material that does not exist yet.

A specification is read by somebody who knows the work is unfinished, but a how-to guide is read by somebody trying to do the thing, and it gives them no clue that the thing is imaginary.

## REQ-3134

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

Where part of a project is planned and unbuilt, the documentation index MUST say so, and not leave the reader to infer it from a missing page.

## REQ-3136

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

Every unit the harness ships MUST have a documentation page of its own, stating what the unit does, what it adds to a session and how to invoke it.

## REQ-3138

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

A unit's documentation page MUST ship inside that unit.

Installing the unit then brings its documentation, and changing the unit changes a file beside it.

## REQ-3140

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

A project's documentation MUST cover an introduction, a tutorial, the reader's tasks, reference, explanation and troubleshooting, and record each kind it does not carry as absent, with the reason.

## REQ-3144

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

The repository MUST carry a route file for agents in the published format for one, listing the documentation as links under a summary, with the links an agent can skip marked optional.

## REQ-3146

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

The route file for agents MUST link to material held elsewhere in the repository and not restate it.

A second copy gives the agent two versions to disagree about.

## REQ-3148

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

A document written for the people using a project MUST NOT cite the record as its own explanation.

The record answers what must be true and why it was decided, and a reader holding a task needs neither.

## REQ-3150

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1110

A document MAY repeat what another document states, where sending the reader away would cost them the page they are on.

## REQ-3152

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

A change that outdates a document MUST, in the same change, update that document or, where it can't, delete it or mark it stale.

Documentation that is wrong costs a reader more than documentation that is missing, because nothing in it says it can't be trusted.

## REQ-3154

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

The documentation index MUST state, for each document it lists, what that document answers and which reader it was written for.
