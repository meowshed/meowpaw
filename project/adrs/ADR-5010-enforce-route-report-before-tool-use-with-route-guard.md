---
id: ADR-5010
artifact: adr
status: done
pr: 1202
revised: 2026-12-17
prompted-by: BUG-1360
addresses: [REQ-0332, REQ-0366, REQ-0376, REQ-0378]
supersedes: []
---

# 5010. Enforce the route report before tool use with `paw route-guard`

## Decision

Add two native subcommands to `paw` (`record` feature) — `paw route-prompt` and
`paw route-guard` — and wire them as hooks in both `plugins/meow-flow`
(`UserPromptSubmit` and `PreToolUse` on `Bash|Edit|Write|NotebookEdit`) and
`packages/meow-flow/extensions/flow.ts` (`input` and `tool_call` on `bash`,
`edit`, `write`).

`paw route-prompt` records only the current turn's transcript byte offset, an
exemption flag for explicit `/meow-flow:*` and `/meow-loop:*` commands, and
`reported = false` in a per-session state file under the run state directory
(never inside the repository and never persisting prompt text, transcript text
or tool input).

`paw route-guard` inspects visible assistant `text` blocks written since the
turn began — from the `assistant_texts` array supplied by Pi's `tool_call`
extension or from bounded tail reading (capped at 512 KiB) of Claude Code's
`transcript_path`, ignoring `thinking`, `tool_use` and `tool_result` entries.
It abstains silently on active `meow-loop` runs, exempt command turns, already
reported turns, or missing conversation context. When visible assistant text
lacks any of the five route fields (`size:`, `shape:`, `reason:`, `ambiguous:`,
`override words:`), it denies the tool call with a `PreToolUse` decision
directing the model to emit the route report as assistant text and restrict
pre-route reads to `Read`, `Grep` or `Glob`.

## Why

`RES-0374` and `BUG-1360` showed that two rounds of rewording
`meow-flow:route` left Opus 5.5 and Sonnet 5 calling `Bash` and `Edit` before
writing the route report. A mechanical hook holding the exact tool boundary
closes that gap across both Claude Code and Pi while keeping the route visible
to the user as ordinary assistant text (`REQ-0332`, `REQ-0366`, `REQ-0376`,
`REQ-0378`).

## Alternatives

| Option                                     | Better at                                 | Why it lost                                                                                                         |
| ------------------------------------------ | ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Do nothing (instruction wording alone)     | Zero runtime overhead and no hook state   | Already failed two wording revisions in `BUG-1360`; models still call `Bash` and `Edit` with no visible route text. |
| Explicit `paw report-route` recording tool | Avoiding transcript parsing and flush lag | Hides the route inside a collapsed tool call instead of assistant text, defeating user override visibility.         |
| Always deny when transcript is unavailable | Catching misconfigured hook invocations   | Locks out non-interactive sessions where the host passes no transcript, violating hook abstention rules.            |

## What it costs

- One bounded native invocation (`paw route-prompt` on prompt submission; `paw
route-guard` on the first `Bash`, `Edit`, `Write` or `NotebookEdit` of a turn
  until `reported = true` is cached in run state).
- If Claude Code emits assistant text and a tool call in the same turn and
  flushes the transcript after `PreToolUse` runs, the first tool call is denied
  once and succeeds immediately on the retry once flushed.
- No offline git-tree check can observe live turn ordering, so `route-guard` is
  listed under `Not built yet` in `SPC-1240` alongside the other live-session
  guards.

## What would reverse it

- A platform API that natively exposes the current assistant message's text
  directly in Claude Code `PreToolUse` payloads (which would simplify the
  Claude Code input path while keeping the same `paw route-guard` validator),
  or a host capability that enforces pre-tool assistant output natively.

## Consequences

- `crates/meow/src/record/route.rs` implements `route-prompt` and `route-guard`
  and is wired into `crates/meow/src/record.rs`, `crates/meow/tests/writes.rs`,
  `crates/meow/tests/hook_rules.rs`, `crates/meow/tests/record_help.rs`, and
  `docs/interface.md`.
- `plugins/meow-flow/hooks/hooks.json`, `tools/launchers.toml` (regenerated
  `plugins/meow-flow/bin/paw` and `packages/meow-flow/bin/paw`), and
  `packages/meow-flow/extensions/flow.ts` enforce the guard across both hosts.
- `SPC-1090`, `SPC-1240`, `SPC-1300`, `plugins/meow-flow/skills/route/SKILL.md`,
  `packages/meow-flow/skills/route/SKILL.md`, `plugins/meow-flow/README.md`,
  and `packages/meow-flow/README.md` are updated to reflect `route-prompt` and
  `route-guard`.
- Because `ADR-2980` retired the model-run prompt evaluation harness,
  `BUG-1360` closes on deterministic crate, plugin hook, launcher and Pi
  extension tests rather than the retired `claude plugin eval` command.

## How I will know it was realised

1. `crates/meow/tests/route_guard.rs` verifies denial on missing or partial
   route reports, approval once all five fields appear in assistant `text`
   blocks (ignoring `thinking`, `tool_use` and `tool_result`), turn reset via
   `route-prompt`, exemption of `/meow-flow:*`, `/meow-loop:*` and active
   `meow-loop` runs, Pi `assistant_texts` validation, silent abstention on
   missing context, bounded 512 KiB reads, `MEOWPAW_STATE=off`, and zero
   prompt/transcript persistence.
2. `plugins/meow-flow/tests/test_hooks.py`, `tools/test_hook_layering.py`,
   `tools/test_pi_extensions.py`, `tools/test_generate_launchers.py`, and
   `crates/meow/tests/hook_rules.rs` verify Claude Code and Pi wiring and
   missing-binary behaviour.
3. `mise run all` passes with `paw check` reporting 0 findings.

## What this does not settle

- Changing the five-field route format, sizes, shapes or override words
  (`SPC-1090`).
- Adding an offline gate check for live turn ordering (not observable in git
  history).

## Plan

1. Write failing tests in `crates/meow/tests/route_guard.rs`,
   `crates/meow/tests/hook_rules.rs`, `plugins/meow-flow/tests/test_hooks.py`,
   `tools/test_hook_layering.py`, `tools/test_pi_extensions.py` and
   `tools/test_generate_launchers.py`; observe them fail and commit them first.
2. Implement `crates/meow/src/record/route.rs`, wire `route-prompt` and
   `route-guard` into `crates/meow/src/record.rs` and `crates/meow/tests/writes.rs`,
   and regenerate `docs/interface.md`.
3. Wire `plugins/meow-flow/hooks/hooks.json`, `tools/launchers.toml` (and
   regenerated `paw` launchers), `packages/meow-flow/extensions/flow.ts`,
   `SKILL.md` and `README.md` copies, and update `SPC-1090`, `SPC-1240` and
   `SPC-1300`.
4. Verify with `mise run all`, address independent review findings, and close
   `ADR-5010` and `BUG-1360`.
