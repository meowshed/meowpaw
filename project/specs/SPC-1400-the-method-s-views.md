---
id: SPC-1400
artifact: spec
status: live
revised: 2026-12-17
states:
  [
    REQ-5600,
    REQ-5602,
    REQ-5604,
    REQ-5606,
    REQ-5608,
    REQ-5610,
    REQ-5612,
    REQ-5614,
    REQ-5616,
    REQ-5618,
    REQ-5620,
    REQ-5622,
    REQ-5624,
    REQ-5626,
    REQ-5628,
    REQ-5630,
    REQ-5632,
    REQ-5634,
    REQ-5636,
    REQ-5638,
    REQ-5640,
    REQ-5642,
    REQ-5644,
    REQ-5646,
    REQ-5648,
    REQ-5650,
    REQ-5652,
    REQ-5654,
    REQ-5656,
    REQ-5658,
    REQ-5660,
    REQ-5662,
    REQ-5664,
    REQ-5666,
    REQ-5668,
    REQ-5670,
    REQ-4312,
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
aren't built, and `Not built yet` under "Behaviour" lists what each waits on.

## Boundary

A view reads the record through the same derivation `paw status`, `paw
ready`, `paw show` and `paw index` use, in the same process, and keeps no
copy of its own, because a second derivation is a second answer that
disagrees with the first the next time either changes. It takes the chain, the
requirements, the checks and the record's health from that derivation and git
alone (REQ-5600). It writes nothing: no file, no record and no state. It runs
no other program. It needs the crate's `dash` feature, which brings ratatui,
with the crossterm it carries, notify and, on Unix, signal-hook, and no runtime
besides the binary (REQ-5632). It names no terminal multiplexer, and a person
places each view in a pane of their own choosing (REQ-5660, REQ-5662). A view
runs alone, and no view needs another to be running (REQ-5634). No view names
a repository's domain, language or tools: each shows the record's kinds,
identifiers, titles and states (REQ-5652).

The views are a subcommand of `paw` because the derivation they read lives
there: a binary of their own would either link that derivation in or parse
text `paw` prints for people. The core unit ships one build carrying every
unit's feature, so the views' dependencies add their size to every install of
`paw`, and the Pi package carries the same subcommand because it runs the same
binary. The release profile is tuned for size, and no specification sets a
size limit; if one is set and these dependencies break it, the views move to a
binary of their own. Whether the views move into a unit of their own is open.

## Behaviour

### What each view shows

`attention` lists every artifact waiting for a person's approval, first on
the screen, each with its kind, its identifier, its title and the `paw approve
<id>` that approves it (REQ-5606). Below it, in this order, it lists each check
that fails or is unavailable, then each open decision's and defect's next
step (REQ-5610). Waiting comes first because a gate is a stop, and nothing
behind it moves until a person acts.

`chain` lists each decision and defect still open with the step it stands at,
its next step and what `paw ready implement` says about it: the drafts waiting
for approval first, then those not ready, then those ready. A decision that
only postpones work isn't listed.

`requirements` lists the requirement topics, one line per topic file, with how
many of its requirements are in force, closed, not built yet, postponed,
reopened by a defect and otherwise open (REQ-5654). It groups by topic file
because each file holds one topic's requirements, a section each, and `paw
show` resolves an identifier to its section. The counts across the topics add
up to the `in force` figure `paw status` prints. The view takes each state from
the derivation and never counts the `Not built yet` sections itself, because a
specification can name an unbuilt requirement inside a paragraph, where a
count of list items misses it. Enter on a topic lists its requirements, each
with its state, per-topic linked-test counts for closed non-judgement
requirements (REQ-4312), and Enter on a requirement shows what `paw show`
prints for it (including its `Tests` section).

Every view shows each state as a word and an ASCII symbol beside its colour
(REQ-5614), sets no background colour, and prints no colour at all where
`NO_COLOR` is set to a non-empty value (REQ-5616). Without a background colour
the view takes the terminal's own, so it reads on light and dark themes. Its
footer names the binary it ran, with its path and version (REQ-5602), and how
long ago it read the record. A value read before a change it hasn't read yet,
or older than one poll, is marked `stale` with its age (REQ-5624).

Where the record it read holds no artifact, the view says so in words and
names the binary, and never shows an empty list as a record with nothing to do
(REQ-5604), because the binary in the footer is the one sign that an empty
view comes from a stale build. Where a source is missing, such as a record
root that doesn't exist, the view says which and names the command that would
produce it (REQ-5622). A record in the retired form or a refused declaration
shows the finding `paw` prints for it, in place of the view.

### When a view redraws

A view reads the record again when a file under the record root changes, or
when git's `HEAD` or a ref changes, and polls every 2 seconds where the
platform gives no file events. Every state `paw` reports is derived from
those files and refs on each read, so nothing else changes what a view shows,
and a timer would only read the same record again. notify watches through
FSEvents on macOS and inotify on Linux. The view reads on a thread of its own,
so a slow read never holds up a key or a redraw.

A view redraws once for a batch of terminal resizes, at the new size, because
crossterm can deliver resizes in batches and ratatui draws a full-screen view
at whatever size the terminal has (REQ-5626). A multiplexer resizes a pane when
another client attaches, when the window follows another client's size and
when a pane is zoomed, and a view treats each as a resize. Below 60 columns by
8 rows it shows one line saying the terminal is too small and how large it
needs to be, never a clipped screen, and the full view again once the terminal
is large enough (REQ-5628).

### Keys

`?` lists the keys. `j` and `k` or the up and down arrows move the selection,
`l`, the right arrow or Enter opens it, `h`, the left arrow or Escape goes
back, `/` filters the list by text, with Enter keeping the filter and Escape
clearing it, and `q` or Ctrl-C quits (REQ-5658). These are the keys lazygit
and k9s use, and the motions of Neovim, which the owner works in.

No key runs an action that changes anything, and opening a selection, which
only reads, asks for no confirmation (REQ-5668). A view offers no action
because confirmation before an action and a read-only start aren't built, and
`Not built yet` lists both.

### The terminal

A view takes the alternate screen and raw mode when it starts, and gives both
back when it exits, when it panics, and when it receives SIGTERM, SIGINT or
SIGHUP, so the pane is left as the view found it (REQ-5630). ratatui restores
the terminal on exit and on a panic and handles no signal, so the view handles
SIGTERM, SIGINT and SIGHUP itself, on Unix, the only platform that sends them.
Without that handler an unhandled SIGTERM ends the process without unwinding,
and the pane stays in raw mode on the alternate screen. If a test finds a view
leaving the terminal in raw mode after a signal on a platform the harness ships
to, the signal handling is redesigned before another view is added.

### Upgrade

A repository gets the views with the release that carries the `dash` feature,
and nothing in its record changes. A record a binary can't read shows as an
empty record in words, naming the binary, so a stale build shows itself.

### Why

The views draw only what `paw` and git already compute, because those views
need no hook, no daemon and no new store. Ranked by the decision each serves
a person, as of 2026-12-05, the five most useful views were attention, the
chain, verification, worktrees and requirements, so three of the five need
nothing new. `paw status` under a watcher in a pane would cost nothing, but
it redraws on a timer, blanks the pane on an error, has no colour, symbol,
filter or keys, and can't group requirements by topic.

The views use ratatui and crossterm because they need no second language
runtime (REQ-5632): Bubble Tea is a Go framework and Textual a Python one, so
either would need a runtime beside the binary. Escape sequences written by
hand would add no dependency, but the view would then own the alternate
screen, the diff, the resize and the panic path, each to write and test.
ratatui owns them and writes only the cells that change.

A stale launcher reads an empty record and still exits 0: on 2026-12-05 the
repository's own launcher reported none in force where the cached meow-flow
0.55.0 binary reported 1065, which is why an empty view names its binary. The
2-second poll is the interval the owner's own dashboard for another repository
used.

If people stop keeping `attention` open because it repeats what `paw status
--waiting` prints at session start, the view gains the sessions waiting on a
person, which no other place shows (REQ-5608).

### Not built yet

These are required and not built. Each waits on the condition it names, and
the record reads it as open until this section stops listing it.

- REQ-5608: no view lists a session waiting on a permission prompt or gone
  idle. It waits until a decision adds those sessions to the attention view.
- REQ-5612: no view shows a verification stage, so none can show an
  unresolved one as passed. It waits until a decision adds the verification
  view.
- REQ-5618: no view runs an action, so none asks for confirmation before one.
  It waits until a decision adds an action to a view.
- REQ-5620: no view has a read-only mode, because every view only reads. It
  waits until a decision adds an action to a view.
- REQ-5636: no view lists worktrees. It waits until a decision adds the
  worktree view.
- REQ-5638: no view says a worktree made without git metadata can't be
  listed. It waits until a decision adds the worktree view.
- REQ-5640: no view ties a process to an agent. It waits until a decision
  adds the process view.
- REQ-5642: no hook feeds a view, so none can block a session. It waits until
  a decision adds a view that a hook feeds.
- REQ-5644: no hook feeds a view, so none records a tool's input. It waits
  until a decision adds a view that a hook feeds.
- REQ-5646: no view shows pull requests. It waits until a decision adds the
  pull request view.
- REQ-5648: no view shows a check's pending state. It waits until a decision
  adds the pull request view.
- REQ-5650: no view shows an agent's card. It waits until a decision adds the
  agent view.
- REQ-5656: no view shows Pi's worktrees or subagents. It waits until a
  decision adds the agent view or the worktree view.
- REQ-5664: no view shows the sessions running on the machine or their
  subagents. It waits until a decision adds the agent view.
- REQ-5666: no view shows worktrees made by worktrunk, Claude Code or Pi. It
  waits until a decision adds the worktree view.
- REQ-5670: a repository can't supply a view of its own domain. It waits
  until a decision says how a repository declares one.

These views wait because each needs a fact no source held on 2026-12-05. No
Claude Code hook carries a process id or a shell id, and none marks a
background shell starting or ending, though `Stop` and `SubagentStop` carry
each agent's `background_tasks`. A subagent's shell carries the same
`CLAUDE_CODE_SESSION_ID` and `CLAUDE_PID` as its parent's, so neither the
environment nor the process tree tells two subagents of one session apart. On
macOS, `ps eww` shows no environment for another process, while `lsof -a -d
cwd` reports its working directory, so a process can be tied to the agent
whose worktree holds that directory. The `Notification` hook reports a
session waiting on a person with `permission_prompt` or `idle_prompt`, and a
hook blocks its session unless it is declared asynchronous. What an agent
does, why and what comes next exist only in the agent's own report. Git lists
Claude Code's and worktrunk's worktrees, but not one a `WorktreeCreate` hook
makes without git metadata. Pi documents no worktree behaviour and has no
subagent event. A pull request view spends the code host's request budget on
each read, and the native tool can't yet report a code host's pending state. No
view of the route, of cost or of edit activity can be built until a source
holds its data: no program holds a route, the schema of a transcript isn't
documented, and nothing indexes the files each agent edits.

## Failure paths

| Condition                                                                  | What happens                                                                              |
| -------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| An unknown view named, or none                                             | Usage naming the views, exit 2                                                            |
| Standard output isn't a terminal                                           | It says the view draws in a terminal, exit 2                                              |
| The record root doesn't exist                                              | The view says the record root is missing and names `paw` and the profile key that sets it |
| The record holds no artifact                                               | The view says the record it read is empty and names the binary it ran                     |
| The record is in the retired form, or the profile's declaration is refused | The view shows the finding `paw` prints for it                                            |
| The terminal is below 60 columns or 8 rows                                 | One line saying so and the size needed                                                    |
| SIGTERM, SIGINT or SIGHUP                                                  | The terminal is restored and the view exits                                               |
| A panic                                                                    | The terminal is restored before the panic is reported                                     |
| No file events on the platform                                             | The view polls every 2 seconds                                                            |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Shows a person, live, what waits on them, where each record stands and the
state of the requirements, while they work.

### What it depends on

The record's derivation in `paw`, and ratatui, notify and signal-hook behind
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
