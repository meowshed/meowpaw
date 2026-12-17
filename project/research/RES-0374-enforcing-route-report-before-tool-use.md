---
id: RES-0374
artifact: research
status: approved
revised: 2026-12-17
prompted-by: BUG-1360
---

# Enforcing the route report before tool use requires a mechanical hook

## Summary

A mechanical guard reading the current turn's assistant text blocks is the only
reliable mechanism that prevents a session from invoking `Write`, `Edit`,
`NotebookEdit` or `Bash` before reporting the route to the user. Two rounds of
skill rewording failed to hold frontier models to emitting the route report
before their first tool call, whereas a native `PreToolUse` / `tool_call` guard
backed by bounded transcript inspection on Claude Code and in-memory branch
inspection on Pi enforces the rule deterministically without hiding the route
inside a tool call or writing prompt contents to disk.

This record covers how the harness can enforce route reporting before tool
execution across Claude Code and Pi. It does not redesign the route sizes,
shapes or override words.

## The question

Can wording alone hold a session to emitting the five-field route report as
visible assistant text before calling `Write`, `Edit`, `NotebookEdit` or
`Bash`, or does the harness require a mechanical hook?

The assumption behind deferring a hook in `ADR-2100` and `ADR-2930` was that
transcript lag in Claude Code makes a `PreToolUse` hook unable to tell whether
the model already wrote the route. That assumption conflates lagging on a
single message with silent bypass: when a model emits assistant text and a tool
call in the same turn and the transcript has not yet flushed, refusing that
first tool call makes the model retry on the next turn once the flushed
assistant text is visible, whereas having no hook lets sessions skip the route
report completely.

## Method

- Read `project/bugs/BUG-1360-a-session-calls-a-tool-before-it-reports-the-route.md`
  (2026-12-17) for the measured failure rates on Sonnet 5 and Opus 5.5 across
  the two wording attempts.
- Read `plugins/meow-flow/skills/route/SKILL.md`,
  `plugins/meow-flow/hooks/hooks.json`, `packages/meow-flow/extensions/flow.ts`
  and `crates/meow/src/runloop.rs` (2026-12-17) to inspect current hook wiring,
  state storage and session lifecycle on both hosts.
- Inspected `project/specs/SPC-1090-the-chain.md`,
  `project/specs/SPC-1240-the-hooks-the-harness-ships.md` and
  `project/specs/SPC-1300-the-pi-packages.md` (2026-12-17) for hook contract
  constraints (abstention on missing context, bounded work, no prompt text
  persisted to disk, and Claude Code / Pi parity).

## Findings

### Wording alone does not hold models to emitting text before tool calls

`BUG-1360` measured two wording changes in `meow-flow:route` (an explicit step
forbidding tool calls before the report and a failing example of a hidden
route). Even after both revisions, Opus 5.5 passed only 27 of 36 runs and fell
below threshold on five route cases, jumping straight to `Bash` or `Edit` with
no assistant text block carrying the route, while Sonnet 5 called read-only
`Bash` commands before reporting the route in 6 of 36 runs.

### An explicit route-recording tool hides the route from the person

Requiring the model to call a `paw record-route` tool before other tools would
establish state without reading a transcript, but tool arguments and tool
outputs collapse in both Claude Code and Pi interfaces. The person overrides
from visible assistant text, so moving the route into a tool payload defeats
the visibility the route report exists to provide.

### A transcript-backed guard on Claude Code and branch-backed guard on Pi holds the boundary

Claude Code supplies `session_id` and `transcript_path` on `UserPromptSubmit`
and `PreToolUse` hook inputs. Recording only the transcript byte offset and an
exemption flag (for `/meow-flow:*` and `/meow-loop:*` commands) in a small
per-session state file under the run state directory keeps prompt text off disk
and bounds `PreToolUse` inspection to bytes written during the current turn
(capped at 512 KiB). Reading only `assistant` `text` blocks — ignoring
`thinking`, `tool_use` and `tool_result` — verifies that visible assistant text
contains all five route fields (`size:`, `shape:`, `reason:`, `ambiguous:` and
`override words:`).

Pi's `tool_call` extension hook receives `ctx.sessionManager.getBranch()`,
providing the current turn's assistant `text` blocks directly in memory with no
transcript lag. Passing those texts to the same native `paw route-guard`
subcommand keeps validation logic single-sourced across both hosts.

### Options compared

| Option                                     | Strengths                                                                                                                          | Weaknesses                                                                                                                                                                         |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Do nothing (instruction wording alone)     | Zero runtime overhead; no hook maintenance                                                                                         | Fails repeatedly under Sonnet 5 and Opus 5.5 (`BUG-1360`); no mechanical barrier stops a silent skip.                                                                              |
| Explicit `paw report-route` recording tool | No transcript parsing; immune to JSONL flush lag                                                                                   | Hides the route inside a collapsed tool call instead of assistant text, and adds an extra tool round-trip on every change request.                                                 |
| `paw route-prompt` + `paw route-guard`     | Enforces visible assistant text; single Rust parser for Claude Code and Pi; bounded reads; abstains cleanly when context is absent | If Claude Code flushes a combined text+tool turn after `PreToolUse`, one extra retry occurs before the flushed text passes; no offline git-tree check can observe live turn order. |

## Conclusions

1. Before executing `Write`, `Edit`, `NotebookEdit` or `Bash`, the harness must
   refuse the call unless visible assistant text in the current turn already
   reports all five route fields (`size`, `shape`, `reason`, `ambiguous` and
   `override words`).
2. When the host provides no conversation context (neither a transcript path
   nor assistant text blocks) or the guard cannot run, the harness must abstain
   rather than falsely approving or locking out the session, and the guard must
   keep user prompts, transcripts and tool inputs out of files written to disk.
3. Explicit method or loop slash commands and active unattended loop runs must
   be exempt from the route guard, and both Claude Code and Pi must enforce the
   same guard through the shared native tool.

## Sources

- `project/bugs/BUG-1360-a-session-calls-a-tool-before-it-reports-the-route.md` (read 2026-12-17) — measured route-skipping failure rates across Sonnet 5 and Opus 5.5.
- `plugins/meow-flow/skills/route/SKILL.md` (read 2026-12-17) — five-field route report format and allowed pre-route read tools (`Read`, `Grep`, `Glob`).
- `plugins/meow-flow/hooks/hooks.json` and `packages/meow-flow/extensions/flow.ts` (read 2026-12-17) — existing `meow-flow` hook and Pi extension integration points.
- `project/specs/SPC-1240-the-hooks-the-harness-ships.md` and `project/specs/SPC-1300-the-pi-packages.md` (read 2026-12-17) — hook abstention, state privacy, bounded execution and host parity constraints.
