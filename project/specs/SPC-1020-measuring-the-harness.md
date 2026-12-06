---
id: SPC-1020
artifact: spec
status: live
revised: 2026-12-06
states: [REQ-2750]
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# Measuring the harness

## Scope

This covers how the harness checks what its prompts produce: by review, and
by no measurement. It leaves what the prompts say to the specification of the
unit that ships each one, the review before publishing to `meow-prose`'s
specification, and the ban on model calls in a workflow to the specification of the
repository's files on the code host.

## Boundary

| Surface                      | What it is                                                       |
| ---------------------------- | ---------------------------------------------------------------- |
| The review before publishing | The one check on what a shipped prompt says, run by `meow-prose` |

The harness ships no runner, no case set, no threshold and no published rate
for a prompt.

## Behaviour

The harness measures no prompt. A change to a shipped prompt is reviewed
against the behaviour the material produced before the change, and never
asserted safe (REQ-2750). The review before publishing, which `meow-prose`
runs on every text, is the one check on the text, beside the static and
behavioural checks the other specifications state.

No workflow under `.github/workflows/` runs a model call or names a model
credential, and `tools/check_workflows.py` fails the gate on one, as the
specification of the repository's files on the code host states.

## Failure paths

| Condition                                                   | What happens                                                                         |
| ----------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| A change to a shipped prompt is asserted safe, not reviewed | Review compares it with the behaviour the material produced before (REQ-2750)        |
| A prompt's behaviour regresses and review passed it         | Nothing measures it; that failure is the condition for designing a measurement again |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

States that the harness measures no prompt and checks a prompt change by review.

### What it depends on

The review before publishing that `meow-prose` runs.

### What depends on it

unanswered

### Where its data lives

It holds none: the harness keeps no measurement.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

Nothing is deployed: the harness ships no measurement.
