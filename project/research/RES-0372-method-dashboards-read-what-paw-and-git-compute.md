---
id: RES-0372
artifact: research
status: approved
revised: 2026-12-05
---

# A set of method dashboards can render what `paw` and git already compute, and only the agent views need facts no source holds

## Summary

The dashboards worth building for meowpaw's method render state that `paw`
and git already compute: what waits on a person, where each record stands in
the chain, verification per worktree, the requirements and the health of the
record. Those views need no hook, no daemon and no new store. The agent views
are different: no hook carries a process id, a subagent's shell carries the
same session markers as its parent, and macOS hides another process's
environment. The owner's own dashboard shows the two answers that work today:
each agent reports what it does, why and what comes next through a command,
and a process belongs to the agent whose worktree holds its working
directory, which `lsof` reports on macOS. The one cross-session fact that serves the method
directly is a session waiting on a person, which the `Notification` hook
reports with its kind. Git lists Claude Code's own worktrees and worktrunk's,
but not a worktree a `WorktreeCreate` hook makes without git metadata, and
Pi's worktree behaviour is unknown. ratatui fits the crate's constraints,
restores the terminal on exit and on a panic, and writes only changed cells,
but no framework restores it on a signal. This record covers the views, their
sources, the framework and the UX, and leaves every choice to the design step.

## The question

How should meowpaw show live dashboards while a person develops with its own
method, across several Claude Code and Pi sessions running at once, each with
its own subagents?

The owner fixed five constraints during the research, and I take them as
given:

1. The dashboards are separate plain terminal programs, one per pane, which
   the owner places in rex panes by hand. The harness integrates with neither
   tmux nor rex: it ships no layout preset, no multiplexer pack and no push
   channel from a multiplexer.
2. The views serve the method. A general agent view, such as sessions,
   subagents, processes or cost, is kept only where it answers a question the
   method asks.
3. Each view runs alone, with no other view present.
4. Each view redraws correctly when its pane is resized, split, zoomed,
   detached, reattached or moved, and restores the terminal when it is killed.
5. The worktree side covers every worktree manager, worktrunk and Claude
   Code's and Pi's own, not only one of them.

The owner's starting idea was that hooks write state and `paw` redraws a view
when the state changes. I challenged five assumptions before comparing any
option:

1. That hooks must write state. It doesn't survive for the method views,
   because `paw` derives their state from the tree on every run (F9). It
   survives only for agent facts no file holds (F2, F3).
2. That `paw` should draw every view. It survives for the method views, whose
   derivation sits in `paw`. An agent view could be a program of its own.
3. That the platform lacks a view of its own. Claude Code has `/tasks`, a
   subagent panel and experimental agent teams (F15), so a cross-session list
   is the only agent view missing. No method view exists anywhere.
4. That a multiplexer integration is needed. The owner's first constraint
   removes it.
5. That one dashboard with several regions beats several programs. The
   owner's first constraint removes it.

## Method

I ran these commands on 2026-12-05 on macOS (Darwin 27), at tree `c1bb2d34`,
and read their output:

- `paw status` with the cached meow-flow 0.55.0 binary, and with the
  repository's own launcher `plugins/meow-flow/bin/paw`, and `paw show` for
  one requirement with each.
- `ps -o pid,ppid,comm` up the ancestry of a shell an agent started, and
  `ps eww` on another session's process.
- `env`, filtered to variable names, in a shell the main session started and
  in a shell a subagent started.
- A listing of `~/.claude/projects/<project>/<session>/subagents/` and the
  keys of one `agent-<id>.meta.json`.
- `wt list --format=json` (wt 0.83.0) and `git worktree list --porcelain`.
- `rex __internal skill` and `rex --help` (rex 1.0.1).
- `lsof -a -d cwd -Fpn -p <pid>` on another session's process.
- `pgrep -fl dashboard`, which found the owner's running dashboard, and a
  read of its `README.md`, `dash/dash.jsx` and `dash/state.mjs` under
  `~/workspace/tmp/vlie-dashboard/`.
- A count of the distinct requirement identifiers under each specification's
  `Not built yet` heading.

A research agent working for me read most of the web pages, and I checked
the ones the findings quote. These primary sources were read on 2026-12-05: Claude Code's pages on hooks (in
full), worktrees, the status line, subagents and agent teams; Pi's extension
documentation; the tmux man page (in part); docs.rs pages for ratatui 0.30.2,
crossterm 0.29.0 and notify 9.0.0, and ratatui's panic-hook recipe; Bubble
Tea's and Textual's own pages; zellij's layout page; no-color.org; lazygit's
keybindings page; k9s's command reference; and gh-dash's repository page. In
the repository I read `CLAUDE.md`, the specifications SPC-1040, SPC-1080,
SPC-1090, SPC-1100, SPC-1200, SPC-1201, SPC-1240 and SPC-1300, the requirement
files `adoption.md`, `universality.md`, `safety.md` and `unattended-runs.md`,
`plugins/meow-flow/lib/layout.toml` and `crates/meow/Cargo.toml`.

I couldn't obtain these, so no finding rests on them: Pi's worktree behaviour
and its session file format; the schema of a Claude Code transcript; tmux's
behaviour on a real terminal, because tmux isn't installed on this machine;
a run showing what a killed ratatui program leaves behind; the GitHub
check-run API; btop's, htop's and Nerd Fonts' documentation; and guidance on
screen readers in a terminal.

## Findings

### The method's own state

F1. `paw status` with the cached meow-flow 0.55.0 binary exited 0 and
reported 1065 requirements in force: 1000 closed, 1 reopened by a defect, 64
not built yet and none postponed. It also reported one suspect citation, from
the open defect BUG-1360. The repository's launcher `plugins/meow-flow/bin/paw`
also exited 0, reported "none in force", and said a requirement that exists
"resolves to nothing". A stale launcher therefore reads an empty record and
still exits 0, so a view that trusts the exit status shows an empty record as
a clean one.

F2. The `Not built yet` sections name 64 distinct requirements between them:
16 in SPC-1090, 13 in SPC-1130, 11 each in SPC-1060 and SPC-1080, 5 in
SPC-1140, 4 in SPC-1200, 2 in SPC-1030 and 1 each in SPC-1190 and SPC-1240,
which matches `paw status` (F1). SPC-1240 names its one inside a prose
paragraph, not a list item, so a count of list items alone finds 63. A view
must take the count from `paw`, never from its own reading of the sections.

F3. `paw status --waiting` prints only what waits for approval, one line per
artifact naming its kind and the gate, prints nothing when nothing waits, and
runs from the `SessionStart` hook (SPC-1090). An approval is a stored status
moving from `draft` to `approved`, and where a person asks for a decision's
whole cycle, the merge of its pull request is the approval (SPC-1090).

F4. The route skill reports a request's route in the reply, and SPC-1090 calls
the reply "the only place the route is recorded". No program holds a route.

F5. The unattended run appends each gate it decides, and each approval, merge
and release, to the run's `report.md` as it goes. `meow-loop` keeps `run.toml`
with the session id, bounds, start and ending, `log.jsonl` with one line per
iteration, and `progress/progress.md`, under the run's directory in the state
directory (SPC-1200, SPC-1201).

F6. `meow-checks status` reports each of the five stages as resolved or
unresolved, and `evidence` prints each stage's latest result as `current` or
`stale` and exits 3 for a stage with no record or one unresolved. A stage
run writes its process id and start time, and a start with no end reads as
`running` while that process lives and `interrupted` afterwards (SPC-1040).
This is the only process liveness the harness records today.

F7. SPC-1080 lists, under `Not built yet`, the obligation to report a code
host's status as passing, failing or pending without collapsing pending into
either of the others. Its request layer spends the code host's request budget
and stops at a ceiling, and the requirements forbid polling items one by one
where a service bills by query cost.

F8. The record changes only when a file under the record root changes or git
moves, because every state `paw` reports is derived from those files on each
run (SPC-1100).

F9. `paw status`, `paw ready`, `paw check`, `paw show` and `paw index` derive
the chain, the gates, each requirement's state and the record's health from
the tree, and keep no store of their own (SPC-1090, SPC-1100). A view that
reads them needs no hook.

### Sessions, subagents and processes

F10. Claude Code's hooks carry `session_id`, `transcript_path` and `cwd` on
every event, and `agent_id` and `agent_type` inside a subagent.
`SubagentStart` carries `agent_id` and `agent_type`. `SubagentStop` adds
`agent_transcript_path`, `last_assistant_message` and `background_tasks`.
`Stop` carries `background_tasks`, each with `id`, `type` (shell, monitor,
subagent and others), `status`, `description` and, for a shell, `command`.
`Notification` carries `notification_type`, whose values include
`permission_prompt` and `idle_prompt`. `PreToolUse` for Bash carries the
command and `run_in_background`. `WorktreeCreate` carries `name`,
`WorktreeRemove` carries `worktree_path`, and `CwdChanged` carries the old and
new directory. Source: code.claude.com/docs/en/hooks, read in full.

F11. No hook carries a process id or a shell id, and no hook marks a
background shell starting or ending. Hooks block the session unless declared
`"async": true`, the default timeout of a command hook is 600 seconds, and
`SessionEnd`'s is 1.5 seconds. Source: the same page.

F12. Every shell a Claude Code session starts inherits
`CLAUDE_CODE_SESSION_ID` and `CLAUDE_PID`, the process id of `claude`, and
`REX_BLOCK` under rex. A subagent's shell carried the same session id and the
same `CLAUDE_PID` as its parent's shell, and no variable naming the agent. On
this machine the ancestry of a command ran: the rex server, `login`, `fish`,
`claude`, `zsh`, then the command, with subagents running inside the one
`claude` process. So neither the environment nor the process tree tells two
subagents of one session apart.

F13. On macOS, `ps eww` showed no environment for another process, even one
the same user owns. Reading a process's session marker from outside it
therefore works on Linux, through `/proc/<pid>/environ`, and doesn't work on
macOS. `lsof -a -d cwd -Fpn -p <pid>` did report another process's working
directory on macOS, and exited 0.

F14. Each subagent's transcript sits at
`<session>/subagents/agent-<id>.jsonl`, beside `agent-<id>.meta.json`, whose
keys are `agentType`, `description`, `launchedWithDefaults`,
`requestNonInteractive`, `requestShape`, `spawnDepth` and `toolUseId`.
`spawnDepth` gives the nesting. Transcripts are deleted after
`cleanupPeriodDays`, 30 by default (code.claude.com/docs/en/sub-agents). The
schema of a transcript's lines isn't documented in the pages I read.

F15. Claude Code's own views are `/tasks`, which lists background subagents,
and a subagent panel that shows nested subagents as a tree, both inside one
session. Agent teams, experimental and off by default, open one pane per
teammate in tmux or iTerm2, for one lead's team. The status line receives one
session's JSON. I found no view across sessions (code.claude.com pages on
subagents, agent teams and the status line).

F16. Pi's extension events include `session_start`, `session_shutdown`,
`agent_start`, `agent_end`, `tool_call` and `tool_result`, and none for a
subagent. Its landing page says it "skips features like sub-agents". Source:
Pi's `extensions.md` and its `pi-mono` page.

### Worktrees

F17. `claude --worktree <name>` creates a worktree at
`.claude/worktrees/<name>/` on a branch `worktree-<name>`, and Claude Code
removes and locks these with git's own commands, so git lists them. A
subagent can run in its own worktree. A `WorktreeCreate` hook replaces git
entirely and can create a worktree "without git metadata", which git doesn't
list. Source: code.claude.com/docs/en/worktrees.

F18. `git worktree list --porcelain` printed each worktree with its `HEAD` and
branch. `wt list --format=json` (wt 0.83.0, schema 2) adds, for each item, the
upstream's `ahead` and `behind`, the worktree's `changes`, `modified_at` and
whether it is the main or current one, and the repository's code host.

F19. Pi's documentation directory holds no page about worktrees, and I read
none of its other pages' content (F16), so Pi's worktree behaviour is
unknown.

### The terminal

F20. `ratatui::init()` enables raw mode and the alternate screen and installs
a panic hook "that restores the terminal before panicking", and `ratatui::run`
"restores terminal state on exit and on panic". Source: docs.rs, ratatui
0.30.2, `fn.init` and `Terminal`.

F21. Neither ratatui's pages nor its panic-hook recipe mention SIGTERM, SIGINT
or SIGHUP. By my inference, not a documented fact, an unhandled SIGTERM ends
the process without unwinding, so neither the panic hook nor a destructor
restores the terminal, and the pane stays in raw mode on the alternate
screen. I didn't confirm this with a run.

F22. `Terminal::draw` "diffs the current buffer against the previous buffer
and writes the changes", and draws a fullscreen viewport at the new size
automatically. ratatui says to "treat that event as a signal to render again
rather than as a complete source of truth for layout". crossterm 0.29.0
delivers a resize as `Event::Resize(columns, rows)`, and "resize events can
occur in batches". Source: docs.rs for ratatui 0.30.2 and crossterm 0.29.0.

F23. tmux resizes a window when another client attaches or the active window
changes under `aggressive-resize`, sizes it by the `largest`, `smallest` or
`latest` client under `window-size`, and zooms one pane over the window with
`resize-pane -Z`. Source: the tmux man page at man7.org. These are conditions
a view must survive, whichever multiplexer the owner uses.

F24. `crates/meow` builds the single binary `paw`, whose dependencies are
`toml`, `serde_json`, and `regex`, `sha2` and `yaml-rust2` behind features,
with a release profile tuned for size. It has no terminal and no file-watch
dependency. Source: `crates/meow/Cargo.toml`.

F25. ratatui has "no C dependencies". Bubble Tea is a Go framework and
Textual a Python one, so either would need a second language runtime beside
the crate. `adoption.md` forbids requiring anything a person installs or
operates separately, though a unit may carry a program or a daemon of its
own. Sources: ratatui.rs, Bubble Tea's repository and pkg.go.dev page (v2.2.0,
published 2026-11-26), textual.textualize.io, and `adoption.md`.

F26. notify 9.0.0 is a "cross-platform file system notification library",
using FSEvents on macOS and inotify on Linux, with a polling watcher as the
fallback. Source: docs.rs.

### Interface conventions

F27. NO_COLOR asks software that adds colour by default to drop it when the
variable is "present and not an empty string", and doesn't cover bold,
underline or italic. Source: no-color.org, last updated 2026-11-25.

F28. lazygit opens its keybindings with `?`, moves with `j`, `k`, `h` and `l`
as well as the arrow keys, drills in with Enter and returns with Escape. k9s
uses `?` for help, `/` to filter and `:` for commands, and its `--readonly`
flag starts with every command that changes state disabled. gh-dash lets a
person override its vim-style keys. Sources: lazygit's keybindings page,
k9scli.io's command reference and gh-dash's repository page.

F29. `safety.md` requires confirmation before an action that is hard to
reverse or visible outside the repository. `CLAUDE.md` says an unresolved
verification stage is reported as unresolved and never as passed, and that
silence is never approval.

F30. A zellij layout pauses each command in a layout loaded from a remote
address until the person confirms it. Source: zellij.dev's layout page. A
program that starts commands on a person's behalf carries the same hazard.

### The owner's own dashboard

F31. The owner runs an ad hoc dashboard for another repository, `vlie`, in
three rex panes: `agents`, `running` and `corpus`. It is one Ink program,
`dash.jsx`, started once per view with the view's name, and it reads its
sources again every 2 seconds. Source: `~/workspace/tmp/vlie-dashboard/`,
its `README.md` and `dash/dash.jsx`, and a screenshot the owner sent.

F32. The `agents` view shows one card for the main agent and one for each
subagent, each with its task, how long it has run, how long since its last
update, three lines headed `does`, `why` and `next`, and its branch, commits
ahead and uncommitted files. The agents write those three lines themselves:
the main agent runs `state.mjs agent <doing> [why] [next]`, which updates
`state.json`, and a subagent runs `state.mjs sub <name> <status> ...`, which
writes `subagents/<name>.json`. No hook is involved. Source: `dash/state.mjs`
and the screenshot.

F33. The `running` view lists processes from `ps -axo pid,etime,pcpu,rss,command`,
filtered by a pattern of the commands that matter, and names each one's
owner by matching its working directory, read with `lsof -a -d cwd`, or its
command line against each agent's worktree, the longest worktree path
winning. A process in no agent's worktree is the main agent's. Source:
`dash/dash.jsx`, lines 164 to 194. This works only while each agent has a
worktree of its own.

F34. The `corpus` view shows figures only that repository has, its corpus
projects and its test runs, read from report files in the worktree. Source:
`dash/dash.jsx` and the screenshot. The harness's method and practice layers
may not name a language or a repository's domain (`CLAUDE.md`), so a view of
that kind can only come from the repository itself.

F35. Since ADR-4950, requirements sit grouped by topic, one file per topic
under `requirements/`, each requirement a section of its own, and `paw show`
resolves an identifier to its section (SPC-1100). The topic file is the
natural group for a requirements view.

## Comparisons

### The views worth building, ranked

I ranked each candidate by the method decision it helps a person make, then
by whether its source exists today, then by cost. The failure to guard
against is a view nobody looks at, so each entry names the case against it.

| Rank | View                                | Decision it serves                                                       | Source today                                                                                            | Cost                                       |
| ---- | ----------------------------------- | ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------- | ------------------------------------------ |
| 1    | Needs you now                       | Which gate or which session to attend to                                 | `paw status --waiting` (F3); `Notification` with `permission_prompt` or `idle_prompt` per session (F10) | Low for the gates; a hook for the sessions |
| 2    | The chain                           | Where each record stands and its next step                               | `paw status`, `paw ready` (F9)                                                                          | Low                                        |
| 3    | Verification                        | Whether a worktree can merge, and which stage fails                      | `meow-checks status` and `evidence` per worktree (F6)                                                   | Low per tree                               |
| 4    | Worktrees                           | Which worktree is dirty, behind or abandoned, and which session holds it | git, with `wt` where installed (F17, F18)                                                               | Low                                        |
| 5    | Requirements, grouped by topic file | What is not built yet, reopened or postponed                             | `paw status`, `paw show`, the `Not built yet` sections (F1, F2, F35)                                    | Low                                        |
| 6    | Record health                       | What `paw check` would refuse before the next step                       | `paw check` (F9)                                                                                        | Low                                        |
| 7    | Runs                                | Whether a `meow-loop` or unattended run is working, and what it decided  | `run.toml`, `log.jsonl`, `report.md` (F5)                                                               | Low                                        |
| 8    | Pull requests                       | Whether a record's pull request can merge                                | The code host, on demand only (F7)                                                                      | High                                       |
| 9    | Plan progress                       | Which plan step is done, and whether its tests came first                | The record's `## Plan` and the branch's commits                                                         | Moderate, and unverified                   |
| 10   | Releases                            | Which unit has unreleased changes                                        | Tags and manifests                                                                                      | Low                                        |

The case against each is short. Needs you now repeats what the session
already prints at start, and earns its place only by staying open while the
person works elsewhere. The chain, requirements and record health views each
refresh one command, so they compete with typing it. Verification already
runs before a merge. Runs are few, and releases rare. The pull request view
spends the request budget and can't show pending until the code host
obligation in F7 is built, so it can't be a live view. Plan progress depends
on a format for a step's done state that the record doesn't have.

I dropped three candidates. A view of the route has no data, because no
program holds a route (F4). A cost view reads transcripts whose schema I
couldn't read (F14). An activity timeline needs an index of the files each
agent edits, which nothing keeps, and git settles a conflicting edit at merge.

The agents and running views of the owner's dashboard (F31 to F33) sit
between ranks 1 and 4: they answer which agent is doing what and which
process belongs to it, which matters most when a person runs several sessions
at once. Its domain views (F34) are outside this ranking, because only the
repository knows its domain. A repository could declare such a view itself,
as a command whose output a view shows, the way the profile already declares
the five verification stages. The case against is a second extension point to
document and keep stable.

Verdict: deferred to the design step, which picks the first views.

### Where the method views get their state

Option A: run `paw` and git on each refresh. Its advocate says every state is
already derived (F9) and a second copy is a second answer. It costs one run of
`paw` a refresh, and it shows an empty record as clean wherever the launcher
is stale (F1).

Option B: `paw` writes a small state file after each run, and the views read
it. Its advocate says a view then reads one file. The case against is that it
copies a derivation that already runs in one command.

Option C: do nothing, and run `paw status` under `watch` in a pane. Its
advocate says it costs nothing and tests whether anyone wants the views. The
case against is that it redraws on a timer, blanks the pane on an error and
shows no colour or state.

Verdict: deferred. Option A leads, and option C is the cheapest test of
demand.

### Where the agent views get their state

Option A: read the platform's files, the transcripts and their meta files
(F14), with git for the worktrees. Its advocate says no hook is needed for
sessions, subagents, their nesting or their worktrees. The case against is
that the transcript schema is undocumented, and nothing in the files ties a
process to an agent.

Option B: small asynchronous hooks append one line per event to a file per
session, keyed by session id and agent id: `SubagentStart` and
`SubagentStop`, `Notification` for waits, `Stop` and `SubagentStop` for the
`background_tasks` each agent holds (F10). Its advocate says this is the only
source that ties a background shell's command and status to the agent that
started it, and the only source of a wait across sessions. The case against
is that every hook must stay small and record identifiers only (SPC-1240), a
crashed session leaves its file behind, and the hook still learns no process
id (F11).

Option C: match operating-system processes to sessions through the
environment and the process tree (F12, F13). Its advocate says it finds every
process, including one no hook saw. The case against is that it works only on
Linux, can't separate subagents of one session, and loses a process whose
parent has exited.

Option D: each agent reports what it does, why and what comes next through a
command the unit ships, as the owner's dashboard does (F32), and a process
belongs to the agent whose worktree holds its working directory (F33). Its
advocate says this is the only source of the does, why and next lines, which
are what the owner reads first, and that the working directory works on
macOS. The case against is that a report depends on the agent remembering to
make it, so it goes stale without a sign, and that two agents sharing one
worktree can't be told apart.

Verdict: deferred. Option A covers sessions, subagents and worktrees. Option
B is the only source for the attention view across sessions and for tying
background shells to agents. Option C serves only Linux. Option D is the one
the owner has used, and its staleness has to show as an age on each card.

### Worktrees across managers

Option A: git is the common source, and each manager enriches what git lists.
`wt` adds status (F18), and Claude Code's worktrees are git worktrees (F17).
The case against is that git misses a worktree a `WorktreeCreate` hook makes
without git metadata (F17).

Option B: read each manager's own listing. Its advocate says each listing is
complete for its manager. The case against is one reader to maintain per
manager, and Pi's behaviour is unknown (F19).

Option C: a `WorktreeCreate` and `WorktreeRemove` hook records each worktree
it sees. Its advocate says it catches what git can't list. The case against is
that it sees only worktrees Claude Code creates.

Verdict: option A, with the gap named in the view, is the only option that
needs nothing new. Pi is deferred until its worktree behaviour is read.

### How a view learns of a change

Option A: a file watch with notify (F26). Its advocate says a change under the
record root or in `.git` redraws at once. The case against is a new dependency
of the crate (F24) and different event behaviour per platform.

Option B: poll on an interval. Its advocate says it needs no dependency. The
case against is a delay of up to one interval, and a read on every tick.

Option C: refresh on a key only. Its advocate says it reads nothing in the
background. The case against is that a needs-you-now view that waits for a
key can't tell the person anything.

Verdict: left to discretion, per view. The record views change rarely (F8),
and the attention view has to update on its own.

### The terminal framework

Option A: ratatui, with crossterm. Its advocate says it adds no runtime (F25),
restores the terminal on exit and on a panic (F20), writes only changed cells
and redraws at the new size (F22). The case against is that it would be the
crate's first terminal dependency (F24), and that the program must still
handle signals itself (F21).

Option B: plain escape sequences, written by hand. Its advocate says it adds
no dependency. The case against is that the program then owns the alternate
screen, the size, the diff, the signals and the panic path, each to be
written and tested.

Option C: Bubble Tea or Textual. Their advocates would cite Bubble Tea's
model-update-view structure and Textual's styling. Both need a second runtime,
which `adoption.md` forbids requiring (F25), so neither is a candidate.

Verdict: deferred to the design step, which decides whether the crate takes
its first terminal dependency. A signal handler is needed with either option A
or option B.

## User interface

Each point names its source or is marked as my opinion.

U1. Order the screen by urgency: what waits on the person, then what fails or
is unresolved, then the next step, then the rest. This is my opinion, and it
follows the method's rule that a gate is a stop (F3).

U2. In a small pane, keep the waiting items and the failing states, and drop
history, then labels, then counts. Below a minimum size, print one line
saying the pane is too small, and never a clipped screen. My opinion, for the
conditions in F22 and F23.

U3. Show each state as a word and a symbol beside its colour, honour
`NO_COLOR` (F27), and never show unresolved with the symbol for passed (F29).
I read no source on colour-blind palettes, so the palette is my opinion.

U4. Set no background colour and use the terminal's own foreground and
background, so the view reads on light and dark themes. My opinion.

U5. Print ASCII by default, and Unicode or Nerd Font symbols only as an
option with an ASCII fallback. My opinion. I read no Nerd Font documentation.

U6. Use `j`, `k`, `h` and `l` and the arrow keys to move, Enter to open,
Escape to return, `?` for the keys and `/` to filter, as lazygit and k9s do
(F28). The owner works in Neovim, so these keys match their habits.

U7. Run a read without confirmation: opening a record, `paw ready`, opening a
pull request's page. Ask afresh before anything `safety.md` covers (F29):
approving a record, merging, releasing or pushing. Offer a read-only start,
as k9s does (F28).

U8. Give each field a fixed width, so a changing value never moves the
layout. ratatui writes only the cells that change (F22).

U9. Report missing state as missing and name the command that would produce
it, never as an empty list. Mark a value older than its refresh as stale,
using the word `evidence` already prints (F6). A view that ran `paw` names
the binary and version it ran, because a stale launcher reads an empty record
and exits 0 (F1).

U10. Show ages relative to now, such as "3 min ago". My opinion.

U11. Make every state readable as text and every animation optional, so a
screen reader and reduced motion are served. I read no source on screen
readers in a terminal, so this is unverified.

## Conclusions

1. A method view must take its state from `paw` and git, and must keep no
   second derivation of the chain, the requirements, the verification or the
   record's health (F8, F9).
2. A view that runs `paw` must show which binary and version it ran, and must
   not show an empty record as a clean one, because a stale launcher reads
   none and still exits 0 (F1).
3. The attention view must show, across sessions, every artifact waiting for
   approval and every session waiting on a permission prompt or idle, each
   with what would clear it (F3, F10).
4. A view must order its screen by urgency, waiting first, then failing or
   unresolved, then the next step (U1).
5. A view must never show an unresolved verification stage as passed, and
   must show each state as a word and a symbol beside its colour, honouring
   `NO_COLOR` (F6, F27, F29).
6. A view must ask afresh before an action that is hard to reverse or visible
   outside the repository, must not ask before a read, and must offer a
   read-only start (F28, F29).
7. A view must report missing state as missing, name the command that would
   produce it, and mark stale values with their age (F6, U9).
8. A view must redraw at the new size on every resize, draw once for a batch
   of resizes, and show a single line, not a clipped screen, below its
   minimum size (F22, F23).
9. A view must restore the terminal on a normal exit, on a panic and on
   SIGTERM, SIGINT and SIGHUP, and this must be shown by a test that kills the
   program, because no framework handles the signals (F20, F21).
10. A view must not need a second language runtime, and each view must run
    with no other view present (F25).
11. A worktree view must list what git lists, enriched by each manager present,
    and must say that a worktree created without git metadata can't be listed
    (F17, F18).
12. A view that ties a process to an agent must take the tie from the agent's
    own worktree, through the process's working directory, or from a hook's
    `background_tasks`, and must show a process it can't tie as unowned,
    because no process id, environment variable or process tree separates the
    agents of one session on every platform (F10 to F13, F33).
13. A hook that feeds a view must run asynchronously, record identifiers and
    states only, and leave nothing a crashed session can't clear (F10, F11).
14. A pull request view must refresh on demand in one wide read, never on a
    timer, and must show pending as unavailable until the code host can
    report pending (F7).
15. No view of the route, of cost or of edit activity can be built until a
    source holds its data (F4, F14).
16. Pi's worktrees and subagents must be shown as unknown until a source
    describes them (F16, F19).
17. An agent card must show what the agent does, why and what comes next only
    from the agent's own report, with the age of that report, because no
    other source holds those lines and a report the agent forgot looks
    current without its age (F32).
18. A view of a repository's own domain must come from that repository, and
    the harness must not name the domain, the language or the tools behind it
    (F34).
19. A requirements view must group requirements by their topic file and
    resolve each one through `paw show` (F35).

## Sources

- Run 2026-12-05 at `c1bb2d34`: `paw status` and `paw show` with the cached
  meow-flow 0.55.0 binary and with `plugins/meow-flow/bin/paw` (F1).
- Run 2026-12-05 at `c1bb2d34`: a count of distinct requirement identifiers
  under each `Not built yet` heading in `project/specs/` (F2).
- Run 2026-12-05 on Darwin 27: `ps`, `env`, `ps eww` and `lsof -a -d cwd`
  (F12, F13).
- Listed 2026-12-05: `~/.claude/projects/<project>/<session>/subagents/` and
  one `agent-<id>.meta.json` (F14).
- Run 2026-12-05: `wt list --format=json` (wt 0.83.0) and
  `git worktree list --porcelain` (F18).
- Run 2026-12-05: `rex __internal skill` and `rex --help` (rex 1.0.1), for
  the owner's placement of views in rex panes.
- Read 2026-12-05: `~/workspace/tmp/vlie-dashboard/README.md`,
  `dash/dash.jsx` and `dash/state.mjs`, and the owner's screenshot (F31 to
  F34).
- Read 2026-12-05: [Claude Code hooks](https://code.claude.com/docs/en/hooks)
  (F10, F11).
- Read 2026-12-05: [Claude Code worktrees](https://code.claude.com/docs/en/worktrees)
  (F17).
- Read 2026-12-05: [Claude Code subagents](https://code.claude.com/docs/en/sub-agents)
  (F14, F15).
- Read 2026-12-05: [Claude Code agent teams](https://code.claude.com/docs/en/agent-teams)
  and [the status line](https://code.claude.com/docs/en/statusline) (F15).
- Read 2026-12-05: [Pi extensions](https://raw.githubusercontent.com/earendil-works/pi/main/packages/coding-agent/docs/extensions.md)
  and [pi-mono coding-agent](https://github.com/badlogic/pi-mono/tree/main/packages/coding-agent)
  (F16, F19).
- Read in part 2026-12-05: [the tmux man page](https://man7.org/linux/man-pages/man1/tmux.1.html)
  (F23).
- Read 2026-12-05, ratatui 0.30.2: [`init`](https://docs.rs/ratatui/latest/ratatui/fn.init.html),
  [`Terminal`](https://docs.rs/ratatui/latest/ratatui/struct.Terminal.html)
  and [the panic-hook recipe](https://ratatui.rs/recipes/apps/panic-hooks/)
  (F20, F21, F22).
- Read 2026-12-05, crossterm 0.29.0: [events](https://docs.rs/crossterm/latest/crossterm/event/index.html)
  (F22).
- Read 2026-12-05, notify 9.0.0: [notify](https://docs.rs/notify/latest/notify/)
  (F26).
- Read 2026-12-05: [ratatui](https://ratatui.rs/),
  [Bubble Tea](https://pkg.go.dev/charm.land/bubbletea/v2) and
  [Textual](https://textual.textualize.io/) (F25).
- Read 2026-12-05: [zellij layouts](https://zellij.dev/documentation/layouts.html)
  (F30).
- Read 2026-12-05: [NO_COLOR](https://no-color.org/) (F27).
- Read 2026-12-05: [lazygit keybindings](https://github.com/jesseduffield/lazygit/blob/master/docs/keybindings/Keybindings_en.md),
  [k9s commands](https://k9scli.io/topics/commands/) and
  [gh-dash](https://github.com/dlvhdr/gh-dash) (F28).
- Read 2026-12-05 at `c1bb2d34`: `CLAUDE.md` and `project/specs/` SPC-1040,
  SPC-1080, SPC-1090, SPC-1100, SPC-1200, SPC-1201, SPC-1240 and SPC-1300
  (F3 to F9, F29, F35).
- Read 2026-12-05 at `c1bb2d34`: `project/requirements/adoption.md`,
  `safety.md` and `unattended-runs.md` (F25, F29).
- Read 2026-12-05 at `c1bb2d34`: `crates/meow/Cargo.toml` (F24).
