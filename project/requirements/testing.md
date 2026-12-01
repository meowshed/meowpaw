---
artifact: requirements
topic: testing
revised: 2026-12-01
---

# Testing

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
