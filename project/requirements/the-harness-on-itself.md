---
artifact: requirements
topic: the-harness-on-itself
revised: 2026-12-01
---

# The harness applied to itself

## REQ-1660

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090
- replaces: [REQ-1668]

The harness MUST be developed by its own method in its own repository from the first artifact, its own work kept in the artifact layout it gives its users, produced by the same steps and held to the same obligations.

## REQ-1662

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1070
- replaces: [REQ-1664]

Every requirement MUST declare which of four checks verifies it: a static check, a behavioural fixture, a recorded judgement or a recorded evaluation.

A requirement none of the four can settle can't be said to be met or unmet, which makes it a preference with a modal verb in it.

Amended by ADR-4990: merges REQ-1664, which stated the same obligation as the declaration the front matter check reads.

## REQ-1664

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

Every requirement MUST declare whether a static check, a behavioural fixture, a recorded judgement or a recorded evaluation verifies it.

## REQ-1666

- class: functional
- status: approved
- revised: 2026-12-01
- verification: evaluation
- elaborates: SPC-1090

The six source harnesses MUST be able to migrate onto the harness without losing behaviour they rely on, demonstrated and not asserted.

## REQ-1670

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where the harness's own development needs a capability not yet built, the shortfall MUST be recorded as an open item, never worked around silently.

## REQ-1671

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

A determination the harness makes about its own repository MUST move into the harness as a helper once a unit exists to carry it.

The harness then verifies itself through its own mechanism, not through a parallel one that nothing else uses.

## REQ-1672

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The harness MUST ship the capability for authoring its own kind of material: skills, commands, agent definitions and the prompts inside them.

## REQ-1673

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The harness MUST verify its own repository by running its own steps and its own verbs, because a harness checked by a mechanism it doesn't ship hasn't been shown to work.

## REQ-1674

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1010

The harness MUST author its own skills, commands, agent definitions and prompts with the authoring capability it ships.

## REQ-1678

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1030

A repository MUST be able to author its own material with the harness's authoring capability, held to the same obligations, without that material becoming part of the harness.

## REQ-3074

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The trunk's gate MUST pass, so a verification run records its results against the tree it ran on and no stage report stays stale for a finding a record can fix.
