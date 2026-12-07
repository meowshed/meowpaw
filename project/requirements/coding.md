---
artifact: requirements
topic: coding
revised: 2026-12-06
---

# Coding

## REQ-1010

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1130

Every publicly reachable declaration MUST carry documentation.

## REQ-1015

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

Where a language runs the examples in its documentation, the harness MUST prefer an executable example.

An executable example is the only form of comment a check can fail.

## REQ-1890

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

Debugging MUST begin by reproducing the defect as small as it can be made, in a reproduction that is kept.

## REQ-1892

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST record what the system actually does before it offers a cause.

A cause offered before an observation is a guess with a narrative.

## REQ-1894

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST hold one falsifiable hypothesis at a time and test it by trying to refute it.

With two hypotheses at once neither is tested, and whichever is abandoned first is abandoned for the wrong reason.

## REQ-1896

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

Where the hypotheses are exhausted, the harness MUST bisect in place of guessing further.

## REQ-1898

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1130

The evidence that closes a defect MUST be the reproduction failing before the change and passing after it.

A reproduction never seen to fail is a check that proves the defect was never there.

## REQ-1900

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST fix the cause of a defect, or say so where it has treated only the symptom.

## REQ-1902

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

A defect that reveals a requirement to be wrong MUST be routed through amendment, never patched in the code.

## REQ-2010

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130
- replaces: [REQ-2012]

The harness MUST use a semantic edit for a symbol, a structural edit for a mechanical rewrite, one structural edit where one expresses the change in place of several textual ones, and a textual edit only for a literal.

## REQ-2014

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST batch reads and edits that don't depend on each other.

## REQ-2016

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST read the diagnostics for a file after editing it and before claiming anything about it.

## REQ-2018

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1130

Evidence MUST come from the verification stages, never from a language server's diagnostics.

Diagnostics say a file parses, not that the work is done.

## REQ-2070

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130
- replaces: [REQ-3612]

A check whose assertion is weak or tautological, so that it would still pass against a wrong implementation, MUST be reported as a defect in the check, including by the code review of each change.

The code review is the one reader that sees the test beside the code.

## REQ-2072

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130
- replaces: [REQ-3682]

Where the language and the pack support it, a pull request MUST add the tests for each plan step a program can check in a commit of their own, where they fail, before the commit that implements that step.

A check never seen to fail might pass for a reason that has nothing to do with the work.

## REQ-2074

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

Where the ecosystem provides mutation testing, the harness MUST be able to run it as an occasional check on whether the checks would catch a change.

## REQ-2076

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1130

An obligation MUST be checked statically where it can be, behaviourally only where it can't, and by evaluation only where neither can.

Each step down costs determinism.

## REQ-2078

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

A check that wouldn't fail if its requirement were violated MUST be rewritten, never supplemented with another.

A second check leaves the first passing for the wrong reason, and the pair then reports twice what neither establishes.
