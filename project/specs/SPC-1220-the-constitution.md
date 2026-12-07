---
id: SPC-1220
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-2732,
    REQ-2734,
    REQ-2736,
    REQ-2738,
    REQ-2740,
    REQ-2744,
    REQ-2746,
    REQ-5524,
  ]
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# The constitution

## Scope

This covers a repository's constitution, `CLAUDE.md` at its root: what it
carries, the length `paw check` reports, how `/meow-flow:init` writes one and
how the design step keeps its rules from pulling against each other.

It leaves the rules a unit ships to SPC-1030, the other living documents to
SPC-1070 and SPC-1230, and the rest of `/meow-flow:init` to SPC-1090.

## Boundary

| Surface                                           | What it is                                                     |
| ------------------------------------------------- | -------------------------------------------------------------- |
| `CLAUDE.md`                                       | The repository's constitution, at its root                     |
| `plugins/meow-flow/templates/constitution.md`     | The template `/meow-flow:init` writes a constitution from      |
| `paw check`                                       | Reports a constitution over its target length, failing nothing |
| `plugins/meow-flow/skills/method/steps/design.md` | Rule D25: whether a decision's rule pulls against one in force |

## Behaviour

### What it carries

A constitution carries only what is always relevant, can't be checked and
can't be derived: no procedure, no material specific to a language, no
explanation of the method and nothing the repository already shows, because
each of those loads on demand or is visible in the tree (REQ-2744). Each rule
names a command, a path or a value (REQ-2736). A rule that must hold every
time names the check that holds it, so the constitution is never its only
carrier (REQ-2732).

This repository's `CLAUDE.md` states when an approved record may be deleted
and what records the deletion (REQ-5524). The frozen check, which the
specification of checking the record states, holds that rule.

### Its length

`paw check` counts the constitution's lines and, over 200, prints
`CLAUDE.md: over its target of 200 lines at <n>; cut it` after the checks'
findings (REQ-2734). The line is advice: it counts towards no check's findings
and leaves the exit status as the checks set it, because 200 lines is a target
and a hard limit would cut rules to fit a number.

### What `/meow-flow:init` writes

The harness's own instructions, its skills, step files and output style, and a
repository's constitution are separate documents. `/meow-flow:init` writes a
repository's `CLAUDE.md` from the constitution template and what the
repository holds, and copies no step, rule or template of the method into it
(REQ-2740). The template carries a role, a short project line, the principles
and the gate, and each principle in it states the rule, its reason and the
check that holds it where one exists.

### Rules that pull against each other

For each decision that adds a rule to the constitution, the design step asks
whether the rule pulls against one already there. The decision writes two that
do as one rule with its exception stated (REQ-2738).

### Not built yet

These are required and not built. Each waits on the condition it names, and
the record reads it as open until this section stops listing it.

- A rule MUST be removed from the constitution when the failure it prevents stops recurring. (REQ-2746) It waits until: a decision addresses it, because no step or check proposes a rule for removal.

## Failure paths

| Condition                                    | What happens                                                          |
| -------------------------------------------- | --------------------------------------------------------------------- |
| `CLAUDE.md` over 200 lines                   | `paw check` prints the advice line and keeps its exit status          |
| No `CLAUDE.md` at the root                   | `paw check` says nothing about the constitution                       |
| `CLAUDE.md` can't be read                    | `paw check` prints that it couldn't count the constitution, exit kept |
| A decision's rule pulls against one in force | The design step merges the two into one rule with its exception       |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

States what a repository's constitution, `CLAUDE.md`, carries and leaves out.

### What it depends on

The constitution template `meow-flow` ships, and `paw check` for its length.

### What depends on it

Every step of the method, which reads `CLAUDE.md` before it produces anything, as SPC-1090 states.

### Where its data lives

In `CLAUDE.md` at the repository's root.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`CLAUDE.md` sits at a repository's root, the only place the platform loads it from.
