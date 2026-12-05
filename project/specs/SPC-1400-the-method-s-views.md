---
id: SPC-1400
artifact: spec
status: live
revised: 2026-12-05
states:
  [
    REQ-5600,
    REQ-5602,
    REQ-5604,
    REQ-5606,
    REQ-5610,
    REQ-5614,
    REQ-5616,
    REQ-5622,
    REQ-5624,
    REQ-5626,
    REQ-5628,
    REQ-5630,
    REQ-5632,
    REQ-5634,
    REQ-5652,
    REQ-5654,
    REQ-5658,
    REQ-5660,
    REQ-5662,
    REQ-5668,
  ]
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# The method's views

## Scope

`paw dash <view>` draws one live, read-only view of the method in the
terminal it runs in. The views are `attention`, `chain` and `requirements`.
This document states what each view shows, where its data comes from, when it
redraws, how a person moves in it and what it does to the terminal. Views of
sessions, agents, processes, worktrees, verification, pull requests and runs
are outside it.

## Boundary

A view reads the record through the same derivation `paw status`, `paw
ready`, `paw show` and `paw index` use, in the same process, and keeps no
copy of its own. It writes nothing: no file, no record and no state. It runs
no other program. It needs the crate's `dash` feature, which brings ratatui,
crossterm and notify, and no runtime besides the binary. It names no
terminal multiplexer, and a person places each view in a pane of their own
choosing. A view runs alone, and no view needs another to be running.

## Behaviour

### What each view shows

`attention` lists every artifact waiting for a person's approval, first on
the screen, each with its kind, its identifier, its title and the `paw
approve <id>` that approves it. Below it, in this order, it lists what fails
or is unresolved, then each record's next step.

`chain` lists each open decision and defect with the step it stands at, its
next step and what `paw ready` says about that step, the waiting ones first.

`requirements` lists the requirement topics, one line per topic file, with
how many of its requirements are closed, not built yet, postponed and
reopened by a defect. The counts across the topics add up to the `in force`
figure `paw status` prints. Enter on a topic lists its requirements, each with
its state, and Enter on a requirement shows what `paw show` prints for it.

Every view shows each state as a word and a symbol beside its colour, sets no
background colour, and prints no colour at all where `NO_COLOR` is set to a
non-empty value. Its footer names the binary it ran, with its path and
version, and the age of what it shows. A value older than one refresh is
marked `stale` with its age. Where the record it read holds no artifact, the
view says so in words and names the binary, and never shows an empty list as
a record with nothing to do. Where a source is missing, such as a record root
that doesn't exist, the view says which and names the command that would
produce it.

### When a view redraws

A view reads the record again when a file under the record root changes, or
when git's `HEAD` or a ref changes, and polls every 2 seconds where the
platform gives no file events. It redraws once for a batch of terminal
resizes, at the new size. Below its minimum size it shows one line saying the
terminal is too small and how large it needs to be, and the full view again
once the terminal is large enough.

### Keys

`?` lists the keys. `j` and `k` or the up and down arrows move the selection,
`h` and `l` or the left and right arrows move between a list and its detail,
Enter opens the selection, Escape returns, `/` filters the list by text, and
`q` quits. No key runs an action that changes anything.

### The terminal

A view takes the alternate screen and raw mode when it starts, and gives both
back when it exits, when it panics, and when it receives SIGTERM, SIGINT or
SIGHUP, so the pane is left as the view found it.

### Upgrade

A repository gets the views with the release that carries the `dash` feature,
and nothing in its record changes. A record a binary can't read shows as an
empty record in words, naming the binary, so a stale build shows itself.

### Not built yet

These are required and not built. Each waits on the condition it names, and
the record reads it as open until this section stops listing it.

- A view of the method MUST take the chain, the requirements, the verification and the record's health from `paw` and git alone. (REQ-5600) It waits until ADR-4980's plan builds it.
- A view that runs `paw` MUST show which binary and version it ran. (REQ-5602) It waits until ADR-4980's plan builds it.
- A view MUST NOT show a record that `paw` read as empty as a record with nothing to do. (REQ-5604) It waits until ADR-4980's plan builds it.
- When an artifact waits for a person's approval, the attention view MUST list it, with the command that approves it. (REQ-5606) It waits until ADR-4980's plan builds it.
- A view MUST order its screen by urgency: what waits on a person first, then what fails or is unresolved, then the next step, then the rest. (REQ-5610) It waits until ADR-4980's plan builds it.
- A view MUST show every state as a word or a symbol as well as a colour. (REQ-5614) It waits until ADR-4980's plan builds it.
- When `NO_COLOR` is set to a non-empty value, a view MUST print no colour. (REQ-5616) It waits until ADR-4980's plan builds it.
- When a view's source is missing, the view MUST say so and name the command that would produce the state. (REQ-5622) It waits until ADR-4980's plan builds it.
- A view MUST show the age of every value it shows, and mark a value older than its refresh as stale. (REQ-5624) It waits until ADR-4980's plan builds it.
- When its terminal is resized, a view MUST redraw at the new size, once for a batch of resizes. (REQ-5626) It waits until ADR-4980's plan builds it.
- When its terminal is smaller than the view needs, the view MUST show one line saying so, never a clipped screen. (REQ-5628) It waits until ADR-4980's plan builds it.
- A view MUST leave the terminal as it found it when it exits, when it panics and when it receives SIGTERM, SIGINT or SIGHUP. (REQ-5630) It waits until ADR-4980's plan builds it.
- A view MUST NOT need a language runtime beyond what the harness's units carry. (REQ-5632) It waits until ADR-4980's plan builds it.
- Each view MUST run with no other view running. (REQ-5634) It waits until ADR-4980's plan builds it.
- A view that the harness ships MUST NOT name a repository's domain, language or tools. (REQ-5652) It waits until ADR-4980's plan builds it.
- The requirements view MUST group requirements by their topic. (REQ-5654) It waits until ADR-4980's plan builds it.
- A view MUST offer `?` for its keys, `j`, `k`, `h` and `l` as well as the arrow keys to move, and `/` to filter. (REQ-5658) It waits until ADR-4980's plan builds it.
- Each dashboard MUST be a separate terminal program that a person places in a pane of their choice. (REQ-5660) It waits until ADR-4980's plan builds it.
- The harness MUST NOT integrate with a terminal multiplexer to place or link its views. (REQ-5662) It waits until ADR-4980's plan builds it.
- A view MUST run an action that only reads without asking for confirmation. (REQ-5668) It waits until ADR-4980's plan builds it.

## Failure paths

| Condition                              | What happens                                                                              |
| -------------------------------------- | ----------------------------------------------------------------------------------------- |
| The record root doesn't exist          | The view says the record root is missing and names `paw` and the profile key that sets it |
| The record holds no artifact           | The view says the record it read is empty and names the binary it ran                     |
| The terminal is below the minimum size | One line saying so and the size needed                                                    |
| SIGTERM, SIGINT or SIGHUP              | The terminal is restored and the view exits                                               |
| A panic                                | The terminal is restored before the panic is reported                                     |
| No file events on the platform         | The view polls every 2 seconds                                                            |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Shows a person, live, what waits on them, where each record stands and the
state of the requirements, while they work.

### What it depends on

The record's derivation in `paw`, and ratatui, crossterm and notify behind
the crate's `dash` feature.

### What depends on it

Nothing.

### Where its data lives

It reads the record root and git's refs, and writes nothing.

### What crosses a trust boundary

Nothing: a view reads local files and reaches no network.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

It ships in the `paw` binary the core unit carries, as the `dash`
subcommand, on Claude Code and on Pi.
