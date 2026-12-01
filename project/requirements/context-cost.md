---
artifact: requirements
topic: context-cost
revised: 2026-12-01
---

# What the harness loads into context

## REQ-1050

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The harness MUST NOT place material in permanently loaded context beyond what is needed to decide whether a capability is relevant.

## REQ-1052

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Material needed only once a capability has been chosen MUST load at that point and not before.

## REQ-1054

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Material needed only in an unusual case MUST load only in that case, and never be carried by material that is always loaded.

## REQ-1060

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The always-loaded description of a unit MUST fit the platform's cap of 1536 characters.

## REQ-1062

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A unit's always-loaded description MUST state when to load the unit, not summarise what it contains, because the model routes on it.

## REQ-1064

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The obligations of a unit MUST appear within the first 5,000 tokens of its body, because that is the part the platform restores after compaction.

## REQ-1066

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Where material can be truncated, its obligations MUST precede its explanations, so that what survives truncation is what has to be obeyed.

## REQ-1068

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A capability MUST be expressed as one unit of loadable material, not several overlapping ones, so invoking it loads one body and not four.

## REQ-1070

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Each unit MUST belong to exactly one discipline, so material spanning two disciplines is split into two units.

A unit spanning two disciplines is loaded whole for either.

## REQ-1076

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A rule MUST carry its reason beside it only where the rule is counter-intuitive or the model's default behaviour is the wrong one, and leave every other reason to material loaded on demand.

## REQ-2696

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Instruction that applies only to certain files MUST be carried by a path-scoped rule, not by always-loaded material.

A path-scoped rule is the only mechanism between always loaded and invoked.

## REQ-2698

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The harness MUST NOT count splitting always-loaded material into imported files as a saving.

Imports are expanded at launch, so splitting organises the files and changes nothing about what is paid for.

## REQ-2700

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1030

The harness MUST NOT load a unit because it might be relevant.

A nearly relevant unit is a distractor with a measured cost, so the goal is the shortest relevant context, not the most complete one.

## REQ-2702

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

An obligation MUST NOT be placed in a file that is read at the model's discretion.

## REQ-2704

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Mutually exclusive branches of an instruction MUST be placed in separate files, or both load whenever either is needed.

## REQ-2748

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The harness MUST NOT state or read a size budget for a unit of loadable material.

## REQ-2750

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1020, SPC-1030

A change that moves explanation out of always-loaded material MUST be reviewed against the behaviour the material produces, not asserted safe.
