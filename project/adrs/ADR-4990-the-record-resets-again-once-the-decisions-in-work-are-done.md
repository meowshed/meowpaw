---
id: ADR-4990
artifact: adr
status: done
pr: 1176
revised: 2026-12-06
issue:
addresses: [REQ-5500, REQ-5504, REQ-5508, REQ-5510, REQ-5522, REQ-5532]
supersedes: []
concerns: [upgrade]
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# 4990. The record resets again once the decisions in work are done

## Decision

The record resets a second time, and the reset deletes every decision and every
research record it holds except this decision: ADR-4950, ADR-4960, ADR-4970,
ADR-4980, RES-0372 and RES-0373, with the defects that are done, BUG-1780 and
BUG-1790. What each of them decided, and each reason and reversal condition that
still constrains the system, moves first into the specification it constrains.
This decision is the authority the frozen check reads for each deletion, and the
mapping names them.

The reset starts only after ADR-4970 and ADR-4980 are done, because `paw reset`
keeps a decision in work and R6 of `/meow-flow:reset` forbids deleting one. A
new mapping replaces `project/reset.md`, with the trunk commit the reset reads as
its base, and git history keeps the mapping ADR-4950 wrote. The requirements stay
as they are, apart from each one that elaborates RES-0372 or RES-0373, which
then elaborates the specification that states what the research found.

Once this is accepted, nothing changes until the reset runs. After it, the
record holds the vision, the specifications, the requirements, BUG-1360 and any
other defect not done, this decision, the mapping and their indexes, as REQ-5500
requires. Anything a later decision adds starts the record of decisions again.

## Why

The owner asked on 2026-12-06 to delete the research and the decisions, with
everything useful moved into the specifications. REQ-5500 already states the
record a reset leaves, and REQ-5510 says a deletion of an approved record needs a
decision in the same change. ADR-4950 authorised the first reset only, against
the base `5bf787fa`, and is done, so a second reset needs a decision of its own.

`paw reset` with the old mapping set aside previews this outcome on
`152a71ca`: it keeps 1168 artifacts and drops ADR-4950, ADR-4960, BUG-1780,
BUG-1790, RES-0372 and RES-0373. ADR-4970 and ADR-4980 stay kept while they are
approved, so the reset waits for them.

## Alternatives

| Option                                             | Better at                                             | Why it lost                                                                                                                      |
| -------------------------------------------------- | ----------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| Do nothing                                         | No work, and every decision's argument stays readable | The owner asked for the reset, and the specifications already state what the done decisions decided                              |
| Reset now, keeping ADR-4970 and ADR-4980           | Starts at once                                        | It leaves two decisions and their research behind, so a third reset follows within weeks                                         |
| Reset now, moving ADR-4970 and ADR-4980 into specs | Deletes all six records today                         | Two approved plans would be lost before their work starts, and a decision in work names work that is still real (R6)             |
| Add rows to the existing mapping                   | Keeps both resets in one file                         | `paw reset` writes a mapping only where none exists, and `paw check` reads one base; two bases in one file need a program change |

## What it costs

The arguments behind the deleted decisions leave the tree, so a reader who wants
the alternatives ADR-4970 weighed reads git history with `paw show ADR-4970`. The
53 requirements in `dashboards.md` and `record-sources.md` that elaborate
RES-0372 or RES-0373 change their `elaborates` in one editorial commit, which a
person reads.

## What would reverse it

- ADR-4970 or ADR-4980 is withdrawn or stops short of done: the reset then waits,
  or runs without that decision under an amendment of this one.
- A deleted record's argument turns out to be needed for a decision, more than
  once in a quarter: git history is then too far away, and the record keeps its
  decisions.

## Consequences

`project/reset.md` names the new base and every artifact held there.
`CLAUDE.md` says the mapping covers the latest reset, not ADR-4950's. SPC-1400 and
SPC-1410 carry what RES-0372 and RES-0373 found, and list each requirement
ADR-4970 or ADR-4980 postponed under `### Not built yet`, with the condition it
waits on. `meow-github retire --base <the mapping's base>` closes the open issues
of the deleted decisions once the pull request merges.

## How I will know it was realised

1. `paw count` after the reset reports one decision, this one, no research, and
   the same number of requirements and specifications as before it.
2. `paw reset` reports nothing left to delete, and `paw check` and
   `paw check frozen --base <the mapping's base>` exit 0.
3. No requirement elaborates RES-0372 or RES-0373.
4. `meow-github retire --base <the mapping's base> --check` lists no open issue
   after the retirement runs.

## What this does not settle

- Consolidating the requirements: the reset keeps every requirement, and
  merging the 1129 is a separate decision.
- Whether later decisions are deleted on a schedule: each later reset needs its
  own decision, as REQ-5510 requires.
- Deleting this decision: REQ-5500 keeps the decision that authorised the reset.

## Plan

Every step lands in this decision's one pull request, on `spec/second-reset`,
rebuilt from `spec/reset-decisions-and-research` on the trunk after ADR-4970 and
ADR-4980 were done. BUG-1800 was done in #1175 after this decision was
written, so the mapping drops it with the other done defects, as REQ-5500
requires.

On 2026-12-06 the owner widened the pull request twice, after this decision
was approved. First, the reset consolidates the requirements after all: eight
agents reviewed the topic files, and the mapping records each merge and drop.
Second, a reset no longer needs a decision: REQ-5500 and REQ-5510 are amended,
the frozen check accepts `Amended by the reset` beside the mapping, and
`/meow-flow:reset` drops its first step's demand for a decision, with failing
tests first. Those two widenings are steps 5 and 6.

1. Mapping: replace `project/reset.md` with the one `paw reset --write` writes,
   give this decision `kept`, and keep both `paw count` outputs for the pull
   request (REQ-5504). It touches `project/reset.md` and `CLAUDE.md`.
2. Specifications: move into the specification it constrains each reason and
   reversal condition in a record the mapping drops that still constrains the
   system, list the requirements ADR-4970 and ADR-4980 postponed under
   `### Not built yet`, and point each requirement that elaborates RES-0372 or
   RES-0373 at the specification that took its findings (REQ-5508). It touches `project/specs/` and `project/requirements/`.
3. Deletion: run `paw reset --write` until it reports nothing left to delete,
   then `paw check`, `paw check frozen --base <the mapping's base>` and
   `paw count`, and run `paw done ADR-4990` (REQ-5500, REQ-5510, REQ-5522).
4. Issues: once the pull request merges, run
   `meow-github retire --base <the mapping's base>` and report each issue it
   closed (REQ-5532).
5. Consolidation: merge the requirements that state one obligation and drop
   those whose subject is gone, recording each in the mapping, and point every
   specification citation at the survivor. It touches `project/requirements/`,
   `project/specs/`, `project/reset.md` and the prompts and tests that cite a
   merged requirement.
6. A reset with no decision: amend REQ-5500 and REQ-5510, let the frozen check
   accept `Amended by the reset` where the change writes the mapping, and drop
   the decision from `/meow-flow:reset` on Claude Code and Pi. It touches
   `crates/meow/src/record.rs`, `plugins/meow-flow/tests/test_record.py`, the
   two copies of the skill, SPC-1070 and SPC-1090.
