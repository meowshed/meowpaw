---
artifact: requirements
topic: dashboards
revised: 2026-12-05
---

# Dashboards

The terminal views a person keeps open while developing with the method: what
waits on them, where each record stands, and what each agent is doing.

## REQ-5600

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view of the method MUST take the chain, the requirements, the verification
and the record's health from `paw` and git alone.

A second derivation is a second answer, and the two disagree the first time
either changes.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5602

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view that runs `paw` MUST show which binary and version it ran.

A stale launcher reads an empty record and still exits 0, so the binary is the
only clue that a clean view is wrong.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5604

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view MUST NOT show a record that `paw` read as empty as a record with nothing
to do.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5606

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

When an artifact waits for a person's approval, the attention view MUST list
it, with the command that approves it.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5608

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

When any session on the machine waits on a permission prompt or has gone idle,
the attention view MUST list that session and what it waits for.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5610

- class: functional
- status: approved
- revised: 2026-12-05
- verification: judgement
- verifier: person
- elaborates: SPC-1400

A view MUST order its screen by urgency: what waits on a person first, then
what fails or is unresolved, then the next step, then the rest.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5612

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view MUST NOT show an unresolved verification stage as passed.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5614

- class: non-functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view MUST show every state as a word or a symbol as well as a colour.

A reader who can't tell the colours apart, or a terminal without colour, still
has to tell passed from failed.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5616

- class: non-functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

When `NO_COLOR` is set to a non-empty value, a view MUST print no colour.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5618

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view MUST ask for a fresh confirmation before an action that is hard to
reverse or visible outside the repository.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5620

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view MUST be able to start in a read-only mode in which no action that
changes state is offered.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5622

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

When a view's source is missing, the view MUST say so and name the command that
would produce the state.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5624

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view MUST show the age of every value it shows, and mark a value older than
its refresh as stale.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5626

- class: non-functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

When its terminal is resized, a view MUST redraw at the new size, once for a
batch of resizes.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5628

- class: non-functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

When its terminal is smaller than the view needs, the view MUST show one line
saying so, never a clipped screen.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5630

- class: non-functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view MUST leave the terminal as it found it when it exits, when it panics and
when it receives SIGTERM, SIGINT or SIGHUP.

A pane left in raw mode on the alternate screen has to be reset by hand, and no
framework restores it on a signal.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5632

- class: non-functional
- status: approved
- revised: 2026-12-05
- verification: static
- elaborates: SPC-1400

A view MUST NOT need a language runtime beyond what the harness's units carry.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5634

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

Each view MUST run with no other view running.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5636

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

The worktree view MUST list every worktree git lists, with what each installed
worktree manager adds about it.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5638

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

The worktree view MUST say that a worktree created without git metadata can't
be listed.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5640

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view that ties a process to an agent MUST show a process it can't tie to any
agent as unowned.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5642

- class: non-functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A hook that feeds a view MUST NOT block the session it runs in.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5644

- class: non-functional
- status: approved
- revised: 2026-12-05
- verification: static
- elaborates: SPC-1400

A hook that feeds a view MUST record identifiers and states only, never a
tool's input.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5646

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view of pull requests MUST read the code host only when a person asks it to
refresh.

Each read spends the code host's request budget, which a timer would exhaust.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5648

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view of pull requests MUST show a check's pending state as unavailable until
the harness can report pending.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5650

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

An agent's card MUST show what the agent does, why and what comes next only
from the agent's own report, with that report's age.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5652

- class: functional
- status: approved
- revised: 2026-12-05
- verification: static
- elaborates: SPC-1400

A view that the harness ships MUST NOT name a repository's domain, language or
tools.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5654

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

The requirements view MUST group requirements by their topic.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5656

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view MUST show Pi's worktrees and subagents as unknown until a source
describes them.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5658

- class: functional
- status: approved
- revised: 2026-12-05
- verification: judgement
- verifier: person
- elaborates: SPC-1400

A view MUST offer `?` for its keys, `j`, `k`, `h` and `l` as well as the arrow
keys to move, and `/` to filter.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5660

- class: functional
- status: approved
- revised: 2026-12-05
- verification: static
- imposed: the owner's instruction of 2026-12-05: "not a single dashboard" and
  "just dashboards which i put in rex myself"

Each dashboard MUST be a separate terminal program that a person places in a
pane of their choice.

## REQ-5662

- class: functional
- status: approved
- revised: 2026-12-05
- verification: static
- imposed: the owner's instruction of 2026-12-05: "do not support directly tmux
  or rex"

The harness MUST NOT integrate with a terminal multiplexer to place or link its
views.

## REQ-5664

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- imposed: the owner's instruction of 2026-12-05: "it should support multiple
  running agents with their subagents"

The agent views MUST show every Claude Code and Pi session running on the
machine at once, each with its subagents.

## REQ-5666

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- imposed: the owner's instruction of 2026-12-05: "need to support not only wt,
  but also claude/pi own subtrees"

The worktree view MUST show worktrees made by worktrunk and by Claude Code's
and Pi's own worktree support.

## REQ-5668

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

A view MUST run an action that only reads without asking for confirmation.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.

## REQ-5670

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1400

The harness MUST let a repository supply a view of its own domain, which runs
beside the harness's views.

Amended by ADR-4990: it elaborated RES-0372, which the reset deleted after moving its findings into SPC-1400.
