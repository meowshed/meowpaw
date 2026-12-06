---
id: ADR-4980
artifact: adr
status: done
pr: 1174
revised: 2026-12-05
addresses:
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
postpones:
  [
    REQ-5608,
    REQ-5612,
    REQ-5618,
    REQ-5620,
    REQ-5636,
    REQ-5638,
    REQ-5640,
    REQ-5642,
    REQ-5644,
    REQ-5646,
    REQ-5648,
    REQ-5650,
    REQ-5656,
    REQ-5664,
    REQ-5666,
    REQ-5670,
  ]
supersedes: []
concerns: [upgrade]
issue: 1173
projected: c732ce0dee3f
tracked: 9b0a10e3ed5b
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# 4980. The method's views are read-only `paw` subcommands drawn with ratatui, starting with attention, the chain and requirements

## Decision

`paw dash <view>` runs one live view of the method in the terminal it is
started in, and a person places each view in a pane of their own choosing.
The first three views are:

- `attention`: every artifact waiting for a person's approval, each with the
  command that approves it, first in the screen.
- `chain`: each open decision and defect, the step it stands at and its next
  step, with what `paw ready` says about that step.
- `requirements`: the requirements grouped by topic file, with how many are
  closed, not built yet, postponed and reopened in each topic, and each one's
  state on selection.

Each view takes its data from the same derivation `paw status`, `paw ready`,
`paw show` and `paw index` use, in the same process, so it keeps no second
copy. It refreshes when a file under the record root or git's `HEAD` or refs
change, and polls every 2 seconds where the platform gives no file events. It
shows the binary's path and version in its footer, and says so in words when
the record it read is empty.

The views are drawn with ratatui and crossterm, behind a `dash` feature of the
crate. Each state shows as a word and a symbol beside its colour, and no
colour at all when `NO_COLOR` is set. The views set no background colour. `?`
lists the keys, `j`, `k`, `h` and `l` and the arrows move, Enter opens the
selected artifact's text, Escape returns and `/` filters. A view redraws once
per batch of resizes, shows one line saying the pane is too small below its
minimum size, and restores the terminal on exit, on a panic and on SIGTERM,
SIGINT and SIGHUP.

The first views only read. They run no action, so none asks for
confirmation.

Once this is accepted, a person can keep the attention, chain and
requirements views open in three panes and see the method's state change as
the record changes. What doesn't work yet: no view shows sessions,
subagents, processes, worktrees, verification, pull requests or runs, and no
view can approve, merge or run anything. Each of those is a later decision.

## Why

RES-0372 found that the views worth building first are the ones `paw`
already computes, because they need no hook, no daemon and no new store, and
that attention, the chain and requirements are three of the top five by the
decision each one serves (its comparison of the views). Putting them in
`paw` follows from that: the derivation lives there, and SPC-1080 already
ships one binary whose subcommands are the units' programs.

ratatui is the only candidate RES-0372 found that needs no second language
runtime (F25), and it restores the terminal on exit and on a panic and
writes only the cells that change (F20, F22). It handles no signal (F21), so
the view does. Refreshing on file events follows from the record changing
only when its files or git do (F8). The owner's own dashboard polls every 2
seconds (F31), which is the fallback.

Starting read-only keeps the first increment to one reviewable change, and
the views that need hooks, the code host or agents' own reports each carry a
question RES-0372 leaves open, such as how a process is tied to an agent.

## Alternatives

| Option                                             | Better at                                             | Why it lost                                                                                                                           |
| -------------------------------------------------- | ----------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Do nothing: `paw status` under a watcher in a pane | Costs nothing, and tests whether anyone keeps it open | It redraws on a timer, blanks on an error, has no colour, symbol, filter or keys, and can't group requirements by topic               |
| A new unit, `meow-dash`, with its own binary       | Keeps the terminal dependency out of the core binary  | The derivation it reads lives in `paw`, so a second binary either links it in or shells out to `paw` and parses text meant for people |
| Plain escape sequences written by hand             | Adds no dependency to the crate                       | The view would own the alternate screen, the diff, the resize and the panic path, each to write and test, which ratatui already does  |
| Every view in RES-0372's ranking at once           | The owner's whole set arrives in one release          | Several pull requests' worth, and the agent views wait on questions RES-0372 left open                                                |

## What it costs

The crate takes its first terminal dependencies, ratatui and crossterm, and
the core binary grows by their size, because the core unit ships one build
with every unit's feature. A file-watch dependency, notify, comes with them.
Every view's terminal behaviour needs tests that kill the program and resize
its terminal, which the crate's tests don't do today. The Pi package gets the
same subcommand, since it runs the same binary.

The strongest objection is that the views the owner reaches for first, the
agents and the processes in their own dashboard, are not in this increment.
I accept it because those views need facts no source holds yet, and a first
increment that builds the drawing, the refresh and the terminal handling on
data that exists makes every later view a smaller change.

Written as a premortem: three months on, nobody keeps the views open, because
`attention` shows what `paw status --waiting` already prints at session
start. If that happens, the views are kept for the agent views that follow,
and `attention` gains the sessions waiting on a person (REQ-5608), which no
other place shows.

## What would reverse it

- The postponed requirements wait until this decision is done and a later
  decision adds the view that needs them.
- If ratatui and its dependencies grow the release binary past the size
  SPC-1080 holds the release to, the views move to a binary of their own.
- If a test shows a view leaves the terminal in raw mode after a signal on a
  platform the harness ships to, the signal handling is redesigned before any
  further view is added.

## Consequences

The crate gains a `dash` feature with ratatui, crossterm and notify, and
`paw dash` with three views. SPC-1080 states the subcommand and its feature,
and a new specification states the views: their data, refresh, keys,
symbols, sizes and terminal handling. The meow-flow unit's page documents the
views and says how to open one in a pane, naming no multiplexer. The Pi
package documents the same subcommand.

## How I will know it was realised

1. `paw dash attention` on a record with one draft lists that draft first,
   with `paw approve <id>`, and lists nothing else above it.
2. `paw dash requirements` on this repository shows each topic file with
   counts that add up to the `in force` figure `paw status` prints.
3. With `NO_COLOR=1`, a captured screen of each view contains no colour
   escape sequence, and every state still reads as a word.
4. A test that sends SIGTERM, SIGINT and SIGHUP to a running view finds the
   terminal out of raw mode and off the alternate screen each time.
5. A test that resizes the terminal below the minimum finds the one-line
   message, and back above it finds the full view again.
6. On a record whose launcher reads no requirements, the view says the record
   it read is empty and names the binary it ran.

## What this does not settle

- The agent, process, worktree, verification, pull request and run views,
  and the hooks or reports they need.
- Any action from a view, and the confirmation and read-only mode actions
  need.
- How a repository supplies a view of its own domain.
- Whether the views later move into a unit of their own.

## Plan

1. `paw dash` runs a view behind the crate's `dash` feature, reads the record
   through the existing derivation, shows the binary and version, says when
   the record is empty, and refreshes on file and git changes with a 2-second
   poll as the fallback, closing REQ-5600, REQ-5602, REQ-5604, REQ-5622,
   REQ-5624, REQ-5632, REQ-5652, REQ-5660 and REQ-5662. It touches
   `crates/meow/Cargo.toml` and a new module for the views.
2. The terminal handling: one redraw per batch of resizes, the one-line
   message below the minimum size, and the terminal restored on exit, panic,
   SIGTERM, SIGINT and SIGHUP, each proven by a test that drives a real
   terminal, closing REQ-5626, REQ-5628 and REQ-5630. It touches the views
   module and the crate's tests.
3. The `attention`, `chain` and `requirements` views, with the urgency order,
   a word and a symbol for each state, `NO_COLOR`, no background colour, the
   keys and the topic grouping, each view running alone and only reading,
   closing REQ-5606, REQ-5610, REQ-5614, REQ-5616, REQ-5634, REQ-5654,
   REQ-5658 and REQ-5668. It touches the views module and its tests.
4. SPC-1080 and a new specification state the views, and the meow-flow unit's
   page and the Pi package's page document them, on both platforms in the
   same change. It touches `project/specs/`, `plugins/meow-flow/README.md` and
   `packages/meow-flow/README.md`.
