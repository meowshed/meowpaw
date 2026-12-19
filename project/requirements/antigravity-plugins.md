---
artifact: requirements
topic: antigravity-plugins
revised: 2026-12-17
---

# The Antigravity plugins

## REQ-5800

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-1420

Every unit the marketplace lists MUST ship as a native Google Antigravity CLI plugin under `agy/<unit>/` with a root `plugin.json` manifest, adapted skills, supporting files, launcher, root `hooks.json` where the unit ships hooks, and a matching entry in `agy/plugins.json`.

Antigravity loads native plugins from directories containing a root `plugin.json` and registers collections of plugins through `plugins.json`, so shipping one native plugin per unit preserves independent installation while keeping `plugins/` neutral for Claude Code.

## REQ-5802

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-1420

`crates/meow/src/hook.rs` and every hook subcommand (`meow-git`, `meow-github`, `meow-prose-gate`, `meow-loop`, `meow-unattended`, `meow-checks revision`, `paw route-prompt`, `paw route-guard`, and `paw status --waiting --agy-hook`) MUST accept Antigravity camelCase hook JSON payloads on standard input, resolve the workspace from the payload's `cwd` rather than the hook process directory, and emit valid Antigravity JSON on standard output with exit status 0 so blocking decisions never fail open.

Antigravity runs plugin hooks in the plugin directory, sends camelCase protojson payloads, and treats non-zero hook exits in user and workspace configurations as fail-open errors; handling both hosts inside the shared native binary keeps guard semantics identical across hosts without duplicating logic.

## REQ-5804

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-1420

On Antigravity hook payloads, every guard subcommand MUST map its decision to the native Antigravity protocol: `force_ask` for attended irreversible actions (`meow-git irreversible-guard` and `meow-github irreversible-guard`), `ask` for governance changes (`meow-github governance-guard`), `deny` with exit status 0 for hard blocks (`meow-git commit-guard`, `meow-git push-guard`, `meow-prose-gate check`, `meow-loop guard`, `meow-unattended guard`, `paw route-guard`), and `continue` to continue an active run in `meow-loop stop`.

Using `force_ask` ensures cached "Always Allow" approvals never bypass per-action human confirmation for irreversible operations, while exiting 0 with `deny` guarantees Antigravity enforces hard blocks.

## REQ-5806

- class: functional
- status: withdrawn
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-1420

Withdrawn by ADR-5100, which removes the route guard; REQ-0384 replaces it.

`paw route-guard` and `paw route-prompt` MUST enforce the five-field route report on Antigravity CLI sessions by reading Antigravity `USER_INPUT` and `PLANNER_RESPONSE` transcript JSONL entries (ignoring `thinking` and `tool_calls`), exempting `/meow-flow:*` and `/meow-loop:*` commands and active unattended loop runs, and tracking `initialNumSteps` across `PreInvocation` calls so mid-turn model invocations do not discard an already-written route report.

Antigravity fires `PreInvocation` before every model call within a turn and stores conversation turns as `USER_INPUT` and `PLANNER_RESPONSE` records, so supporting that schema preserves full route enforcement parity with Claude Code and Pi.

## REQ-5808

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-1420

`agy/meow-core/` MUST ship the reply shape as an always-on Antigravity rule at `rules/AGENTS.md` derived from `plugins/meow-core/output-styles/meow.md` alongside a `SessionStart` `write-root` hook recording `PLUGIN_ROOT` into `PLUGIN_DATA/meow-root`, with every Antigravity unit launcher resolving the shared `paw` binary from `MEOWPAW_BINARY`, sibling `../../meow-core/bin/<target>/paw`, the `meow-core` data directory (`PLUGIN_DATA` sibling or `$HOME/.gemini/config/plugins/data/meow-core*/meow-root`), or unit-local `bin/<target>/paw` without invoking `claude --version`.

Native Antigravity plugins load `rules/AGENTS.md` automatically at session start and pass `PLUGIN_ROOT` and `PLUGIN_DATA` to hook commands, allowing every unit to find the shared binary without depending on Claude Code.

## REQ-5810

- class: maintainability
- status: approved
- revised: 2026-12-17
- verification: static
- elaborates: SPC-1420

`tools/sync_agy.py` and `tools/generate_launchers.py` MUST deterministically generate and check every file under `agy/` (`plugin.json`, `hooks.json`, `rules/AGENTS.md`, `hooks/write-root`, `skills/`, `templates/`, `fragments/`, `lib/layout.toml`, `bin/<launcher>`, and `agy/plugins.json`), failing `mise run test-tools` whenever any derived file drifts, is missing, or leaves a stale orphan.

Automating Antigravity plugin generation and drift checking from `plugins/` prevents manual copying errors across 25 units and keeps Claude Code, Pi and Antigravity in lockstep on every change.
