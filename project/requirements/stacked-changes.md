---
artifact: requirements
topic: stacked-changes
revised: 2026-12-01
---

# Stacked changes

## REQ-1810

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

A decision or defect whose dependency has not merged MUST open its pull request against the
dependency's branch rather than against the trunk.

Amended by ADR-4990: says a decision or a defect, the unit of work SPC-1090 states, for the retired task and epic.

## REQ-1812

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

A decision or defect with no unmerged dependency MUST open its pull request against the trunk,
so that parallel work stays parallel and a stack is never deeper than the
dependencies require.

Amended by ADR-4990: says a decision or a defect, the unit of work SPC-1090 states, for the retired task and epic.

## REQ-1814

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

The order of a stack MUST be the dependency order the records declare, because a
second ordering is a second structure that will disagree with the first.

Amended by ADR-4990: says a decision or a defect, the unit of work SPC-1090 states, for the retired task and epic.

## REQ-1816

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST report which layer of a stack is next to merge and why each
layer above it cannot merge yet.

## REQ-1818

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

After any change to a pull request's base, the harness MUST read the base back
from the code host rather than assume the change took effect.

Amended by ADR-4990: reads the base back from the code host, which holds the pull request, in place of the tracker, which holds issues.

## REQ-1820

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090
- replaces: [REQ-1822]

After any change to a pull request's base, the harness MUST report each required
check as not run until it has run against the new base, and never cite a pass
against a previous base as evidence for the current one.

Amended by ADR-4990: merges REQ-1822, which stated the same obligation from the side of the old pass.

## REQ-1824

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1060

Where an operation over a stack stops part way, the harness MUST report which
branches were updated and which weren't.

Amended by ADR-4990: splits out not repeating the operation into REQ-1846.

## REQ-1846

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1060

Where an operation over a stack stops part way, the harness MUST NOT repeat the
operation to cover the gap.

## REQ-1826

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

A conflict raised while restacking MUST stop the operation and be reported,
without discarding either side to resolve it.

## REQ-1828

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1060

The harness MUST NOT force-push a branch that carries a pull request except with
a lease against the revision it last saw.

## REQ-1830

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

Where a layer of a stack is closed or ejected from a merge queue, the harness
MUST report every decision or defect above it as blocked, naming the layer that blocked them.

Amended by ADR-4990: says a decision or a defect, the unit of work SPC-1090 states, for the retired task and epic.

## REQ-1832

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

The identity of a decision's or defect's pull request MUST survive the rewriting, splitting or
reordering of the change behind it, so that its reviews and discussion are not
lost.

Amended by ADR-4990: says a decision or a defect, the unit of work SPC-1090 states, for the retired task and epic.

## REQ-1834

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090
- replaces: [REQ-1835]

The harness MUST key the mapping to a pull request by the version control
system's stable change identifier where there is one, and by the record's own
identifier where there is not, and never by a commit.

A rebase on either side replaces every commit it touches.

Amended by ADR-4990: says a decision or a defect, the unit of work SPC-1090 states, for the retired task and epic.

## REQ-1836

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where a stack would cross repositories, the harness MUST report that it cannot
be built rather than producing a chain that cannot merge.

## REQ-1838

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST be able to build and maintain a stack by ordinary commands with
no stack tooling installed, producing the same bases and the same links that
tooling would.

## REQ-1840

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

The harness MUST NOT stack decisions or defects that are independent of one
another, and it says when it declined to, because stacking independent work adds
ceremony rather than review capacity.

Amended by ADR-4990: says a decision or a defect, the unit of work SPC-1090 states, for the retired task and epic, and keeps one MUST.

## REQ-1842

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A review of one layer MUST be against that layer's own diff against its base,
and MUST NOT be widened to the whole stack.

## REQ-1844

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

A stacked decision's or defect's pull request MUST merge into the branch it targets rather than into the trunk
directly, and reaches the trunk when every layer below it has merged.

The squashed commit is per record either way.

Amended by ADR-4990: says a decision or a defect, the unit of work SPC-1090 states, for the retired task and epic.
