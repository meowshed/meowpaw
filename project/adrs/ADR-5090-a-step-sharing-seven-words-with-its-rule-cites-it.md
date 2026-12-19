---
id: ADR-5090
artifact: adr
status: done
pr: 1223
revised: 2026-12-18
addresses: [REQ-4910, REQ-4912]
supersedes: []
issue: 1222
projected: 5b937b96bc7b
tracked: 4ac308a441d9
---

# 5090. A step that shares seven words with a rule of its file cites the rule

## Decision

`tools/check_prompt_copies.py` gets a second threshold, `STEP_RUN = 7`. It
reports a step that shares a run of seven words with a rule in its own file.
`RUN = 10` still applies to a rule copied between units.

The fifteen steps the shorter run finds now cite their rule by identifier and
no longer restate it. They are in:

- `meow-author:write`
- `meow-code:change`
- `meow-flow`'s implement, requirements, review and spec steps
- `meow-flow:onboard` and `meow-flow:route`
- `meow-licence:header`

Review W17 is removed, because method M19 says the same and the method skill
is always loaded before the review step.

Once this is accepted, a skill's steps no longer restate its rules in about
seven words or more. A copy between units must still share ten words before
the check reports it.

## Why

RES-0378 found that steps repeat their rules across `meow-flow` and
`meow-code`. ADR-5060's ten-word run finds only part of that. At seven words,
the 15 step findings on `1f57b10f` are all restatements, read side by side.
One of the two cross-unit findings at seven words isn't a copy:
`meow-checks:verify` and `meow-prose:writing` share "its exit status and its
output", but the two rules say different things.

## Alternatives

| Option                          | Better at                                    | Why it lost                                     |
| ------------------------------- | -------------------------------------------- | ----------------------------------------------- |
| Keep ten words for both         | No change to the check                       | Leaves 15 restating steps passing               |
| Seven words for both            | One threshold                                | Reports a shared phrase between units as a copy |
| Seven within a file, ten across | Finds every restating step and no false copy | Chosen                                          |

## What it costs

The check has two numbers to keep, and each needs its own reason. A step may
still restate a rule in six words or fewer.

## What would reverse it

- A step finding at seven words that, read side by side, isn't a restatement.
  That finding is a defect in the check.

## Consequences

Nine skill files change in `plugins/`, `packages/` and `agy/`. SPC-1030 states
both thresholds.

The research step's R2 to R8 and R13 stay a copy of the researcher agent's R1
to R8. The agent can't load the step file. On Pi, the step dispatches a tool
with no agent file to cite.

## How I will know it was realised

1. At `1f57b10f`, the check with `STEP_RUN = 7` reports 15 step findings and
   exits 1. At the head, it reports 0 findings and exits 0.
2. `python3 -m unittest tools.test_check_prompt_copies` passes.
3. `MISE_DISABLE_TOOLS=duckdb mise run all` exits 0.

## What this does not settle

- The research step's copy of the researcher's rules.
- Rule E2 of `meow-code:change` (read a file before you edit it) and rule E5
  (batch independent tool calls). Claude Code already enforces both, but they
  are unverified on Pi and Antigravity.

## Plan

1. Add a test to `tools/test_check_prompt_copies.py` that fails until a step
   sharing seven words with its rule is reported, and commit it failing
   (REQ-4910).
2. Add `STEP_RUN`, make each restating step cite its rule, remove W17,
   regenerate `packages/` and `agy/`, update SPC-1030, and close ADR-5090 with
   `paw done` (REQ-4910, REQ-4912).
