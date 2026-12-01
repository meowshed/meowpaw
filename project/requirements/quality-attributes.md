---
artifact: requirements
topic: quality-attributes
revised: 2026-12-01
---

# Qualities every unit holds

## REQ-1720

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Every step MUST be idempotent: invoked a second time with no change in between, it produces the same artifact state and says that nothing moved.

## REQ-1722

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080
- replaces: [REQ-1724]

An interrupted step MUST leave the repository in a state a person can read and resume from, with no artifact half-written.

## REQ-1726

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A failure in an optional unit MUST degrade that unit's capability alone, leaving every step able to complete.

## REQ-1728

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A command declared read-only MUST write nothing, status fields included, so that it is safe to run at any point in the chain.

## REQ-1730

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST be able to state where the work stands from the artifacts alone, without a session, a cache or a conversation.

## REQ-1732

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST be able to name the artifact or the command it ran that each claim it makes about the project traces to.

## REQ-1734

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST distinguish, in every report, what it verified from what it assumed.

## REQ-1736

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The harness MUST declare the minimum version of the agent platform each unit requires.

## REQ-1738

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

On a platform older than a unit declares, the harness MUST fail with a diagnostic, never behaving unpredictably.

## REQ-1740

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The harness MUST NOT depend on an undocumented behaviour of the platform.

## REQ-1742

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Where the harness depends on a documented platform behaviour, it MUST record where that behaviour is documented.

## REQ-1744

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

An artifact written by one version of the harness MUST stay readable by every later version.

## REQ-1746

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A change to an artifact format MUST come with a migration.

## REQ-1748

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A repository MUST reach a working state with the kernel installed and nothing else configured.

## REQ-1750

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A person MUST be able to learn what a unit does from its description alone, without loading its body.

## REQ-1752

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The artifacts MUST render correctly on a code host and in an editor with no plugin installed, using no embedded markup the format doesn't define, no directives and no custom syntax.

## REQ-1754

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Every check the harness ships MUST run locally by the same command that runs it in continuous integration.

A contributor can then reproduce a failure without pushing.

## REQ-1756

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A check MUST match the defect itself, never a word that can also appear innocently.

A check that reports a false positive gets disabled, and then it catches nothing.

## REQ-1758

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: evaluation
- elaborates: SPC-1080

The harness's own checks MUST be assessed for whether each would fail if the requirement it names were violated.

## REQ-1762

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Every external tool the harness expects MUST be installable through the project's declared toolchain manager, never assumed present on the machine.

## REQ-1764

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST be able to say which subordinate agent produced which artifact and under what brief.

## REQ-1766

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Any spend the harness can incur without a person present MUST be bounded before it starts.

## REQ-2776

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A budget MUST cover the paths where a person is waiting.

A machine that waits costs nothing.

## REQ-2778

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A budget MUST NOT be set at perfection.

Perfection is unachievable and usually stricter than anyone notices, so a budget set there is abandoned, never met.

## REQ-2780

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A budget MUST be expressed with slack, not as an absolute, so that approaching it is an input to a decision as well as a pass or a failure.

## REQ-2782

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A design MUST distinguish a budget it chose from a limit imposed on it.

The two behave differently when exceeded: a chosen budget is renegotiated and an imposed limit isn't.

## REQ-2800

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A `paw` invocation on a tree the tool has already read MUST complete within a second, reading only what changed since the last call.
