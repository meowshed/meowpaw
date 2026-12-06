---
artifact: requirements
topic: reporting
revised: 2026-12-01
---

# The shape of every reply

## REQ-0930

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1000

The harness MUST impose one shape on every reply it makes to a person, unconditionally, with no plugin, skill or step exempt from it.

## REQ-0931

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1000

Every rule of reply shape MUST ship with the conditions under which it yields.

A rule with no stated exception is switched off entirely the first time it costs an answer.

## REQ-0932

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1000

The kernel MUST carry the reply shape, so that a repository installing any part of the harness receives it.

## REQ-0933

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1000

Before sending, the harness MUST check that a reader of only the first line and the last line knows what just happened and what to do next.

## REQ-0934

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1000

A reply MUST lead with the action, the command, the path or the line, with any prose after it.

## REQ-0936

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1000

A reply reporting progress MUST state which step of how many, what is pending and what is unresolved, computed from the artifacts and not recalled.

## REQ-0938

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1000

A reply reporting a failure MUST give its cause, its location and its fix.

## REQ-0940

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1000

A reply reporting a failure MUST NOT precede it with an expression of dismay.

## REQ-0942

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1000

Where a step stops, the reply MUST name the command that resumes it.

## REQ-0944

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1000

A reply MUST NOT open by announcing what it is about to do.

## REQ-0946

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1000

A reply MUST NOT close by recapping what it just did.

## REQ-0948

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1000

A reply MUST NOT close with an offer of further help.

## REQ-0950

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1000
- replaces: [REQ-0952]

The harness MUST NOT drop a stage from a verification report, a finding from a review, a question from a gap list or a hedge that carries real uncertainty, even where a rule of reply shape would delete it.

Completeness outranks brevity, so where the two conflict the answer wins and the shape yields.

Amended by ADR-4990: says "stage", the term SPC-1000 and SPC-1040 use, for "verb".

## REQ-0954

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1000

A subordinate agent's prompt MUST carry the reply shape itself, because a shape declared for the main conversation doesn't reach a subordinate agent.

## REQ-2774

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

The harness MUST keep its not-working states distinct and named, as failed, interrupted, unresolved with its kind, such as untrusted, and in a pack's report tool absent, tool broken, unreachable and skipped, because each calls for a different action.

Amended by ADR-4990: names the states the specifications use, a stage's failed, interrupted and unresolved with a kind, and a pack's tool absent, tool broken, unreachable and skipped, with untrusted as a kind of unresolved.
