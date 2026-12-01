---
id: ADR-4960
artifact: adr
status: done
pr: 1160
revised: 2026-12-01
addresses:
  [
    REQ-5412,
    REQ-5414,
    REQ-5416,
    REQ-5534,
    REQ-5536,
    REQ-5538,
    REQ-5540,
    REQ-5542,
  ]
supersedes: []
issue: 1161
projected: 64335dc640e4
tracked: 4dbbc4cdd709
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# 4960. `paw` upgrades requirements to the grouped form and runs a reset in any repository

## Decision

`paw upgrade` moves every requirement held one to a file into its topic's
grouped file, keeping its identifier, its fields and its text, and a second run
changes nothing. The ground rule applies to a draft requirement only, and a kind
with no artifact needs no index, so a repository on the old form passes the
checks it passed before it upgrades.

`paw reset` runs the mechanical part of a reset. With no mapping, it prints the
mapping it would write, one outcome for every artifact the record holds, and
with `--write` it writes `reset.md` naming the commit it read as its base. A
requirement, a specification, a decision in work and an open defect start as
kept, and everything else starts as dropped with its reason. Once the mapping
exists, `paw reset --write` deletes each artifact the mapping doesn't keep, a
section of a grouped file included, and nothing else, and a second run changes
nothing.

`/meow-flow:reset`, a skill a person invokes, runs the whole reset: it writes
the mapping with `paw reset --write`, has an agent consolidate each topic's
requirements and record each merge and drop in the mapping, marks what isn't
built in the specifications, moves the reasons that still constrain into them,
and runs `paw reset --write` again to delete.

Once this is accepted, another repository runs the reset this repository ran
in ADR-4950, and a repository on the old form keeps passing its checks until it
upgrades.

## Why

RES-0371 concluded that a reset another repository runs is a harness operation
with a preview, a write and a second run that changes nothing, as `paw upgrade`
has, and that it runs on a second repository whose record is read. ADR-4950 left
that open. Running the branch's `paw check` on Vlie, read-only, reported 2,114
new findings from the ground rule and a research index it no longer found,
because ADR-4950 applied a new obligation to approved records, which M15 of the
method forbids.

## Alternatives

| Option                                      | Better at        | Why it lost                                                                                                            |
| ------------------------------------------- | ---------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Do nothing                                  | No new command   | Vlie can't run the reset, and its checks fail on the release                                                           |
| A skill alone, with no command              | Less code        | The deletion and the mapping would be prose a model follows, and a mechanical step belongs in a program (ADR-1240)     |
| A command alone, with no skill              | Fully mechanical | Consolidating requirements is editorial, and no program can judge a merge                                              |
| Convert the requirements inside `paw reset` | One command      | Upgrading the form and resetting the record are separate choices, and a repository may want the form without the reset |

## What it costs

`paw` grows a command and the method a skill, in both the Claude and Pi trees.
The ground rule stops protecting approved requirements, so a repository's
approved requirement with no ground stays without one until it is amended.

## What would reverse it

- A reset run with `/meow-flow:reset` loses an obligation that its mapping marks
  kept: the deletion follows something other than the mapping.

## Consequences

`paw upgrade` reports the requirements it would group, beside what it already
reports. The layout's research index goes back to `research/RES-0001-synthesis.md`,
which this repository no longer needs because its research kind is empty.

## How I will know it was realised

1. On a copy of Vlie, `paw upgrade --write` leaves no requirement file named
   `REQ-NNNN-<slug>.md`, `paw count` reports the same number of requirements
   before and after, and a second run reports nothing to upgrade.
2. On a copy of Vlie, `paw check` reports no ground finding and no missing
   research index.
3. On a copy of Vlie, `paw reset` prints one outcome for every artifact `paw
count` lists, and after `paw reset --write` twice `paw check` exits as it did
   before the reset, with the mapping complete.

## What this does not settle

- Running the reset on Vlie itself: that is Vlie's decision.
- How an agent merges requirements: the skill states the rules, and the person
  approving the pull request judges the merges.

## Plan

Every step lands in #1160, on `spec/record-reset-research`, as the owner asked.
Each step lands its failing tests first.

1. Records: this decision and REQ-5412 to REQ-5416 and REQ-5534 to REQ-5542,
   stated in SPC-1070 and SPC-1090.
2. `paw`: the ground rule as a draft rule, no index for an empty kind, the
   research index back at its old path, `paw upgrade` grouping requirements, and
   `paw reset`, in `crates/meow/src/record.rs`, `crates/meow/src/record/upgrade.rs`
   and `plugins/meow-flow/lib/layout.toml` with its copies (REQ-5412, REQ-5414,
   REQ-5416, REQ-5534, REQ-5536, REQ-5538, REQ-5540).
3. `/meow-flow:reset` in `plugins/meow-flow/skills/reset/` and
   `packages/meow-flow/skills/reset/`, with the unit pages (REQ-5542).
4. A copy of Vlie: run `paw upgrade --write` and `paw reset` there and record
   the counts in the pull request.
