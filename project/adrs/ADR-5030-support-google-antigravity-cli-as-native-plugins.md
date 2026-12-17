---
id: ADR-5030
artifact: adr
status: done
pr: 1208
revised: 2026-12-17
addresses: [REQ-5800, REQ-5802, REQ-5804, REQ-5806, REQ-5808, REQ-5810]
supersedes: []
issue: 1207
projected: 5b96f3ab4afd
tracked: ff37bc1c35da
---

# 5030. Support Google Antigravity CLI as native plugins

## Decision

Add first-class support for Google Antigravity CLI (`agy`) across both the native binary (`crates/meow`) and a deterministic native plugin distribution under `agy/`:

1. **Dual-host hook envelope in `crates/meow/src/hook.rs` (`REQ-5802`, `REQ-5804`, `REQ-5806`):**
   - Detect Antigravity camelCase hook payloads (`hookEventName`, `toolCall`, or `conversationId`) inside `hook.rs` and expose host-aware readers (`tool_command`, `tool_name`, `tool_file_path`, `tool_arg`, `session_id`, `transcript_path`, `prompt`, `stop_active`, `initial_num_steps`, `cwd`) and emitters (`ask_for`, `force_ask_for`, `deny_for`, `system_message_for`, `user_prompt_context_for`, `stop_block_for`, `empty_ok_for`).
   - Update all hook subcommands (`git`, `github/guard`, `attended`, `prose`, `runloop`, `unattended`, `verbs::revision`, `record/route`, and `paw status --waiting --agy-hook`) to resolve the workspace from stdin `cwd`, emit valid Antigravity JSON on stdout (`deny`, `ask`, `force_ask`, `continue`, `injectSteps`, `{}`), and exit 0 on Antigravity blocking decisions so blocks never fail open.
   - Extend `record/route.rs` to parse Antigravity `USER_INPUT` and `PLANNER_RESPONSE` transcript JSONL entries and record `initialNumSteps` in route state so repeated `PreInvocation` calls within one turn preserve an already-written route report.
2. **Native Antigravity plugin distribution under `agy/<unit>/` (`REQ-5800`, `REQ-5808`, `REQ-5810`):**
   - Extend `tools/generate_launchers.py` with an `agy` host target that generates `agy/<unit>/bin/<launcher>` resolving `paw` via `MEOWPAW_BINARY`, sibling `../../meow-core/bin/<target>/paw`, installed `meow-core` `PLUGIN_DATA` / `$HOME/.gemini/config/plugins/data/meow-core*/meow-root`, or unit-local `bin/<target>/paw`, without running `claude --version`.
   - Add `tools/sync_agy.py` (`--write` and `--check`, wired into `mise.toml` `test-tools`) to deterministically generate and drift-check all 25 `agy/<unit>/` native plugins (`plugin.json`, root `hooks.json` for the 8 hook-bearing units, `agy/meow-core/rules/AGENTS.md`, `agy/meow-core/hooks/write-root`, adapted `skills/`, mirrored `templates/`, `fragments/`, `lib/layout.toml`) and `agy/plugins.json`, flagging and pruning stale orphans and symlinks.
   - Update `crates/meow/build-units`, `.gitignore`, `REUSE.toml`, `mise.toml`, `tools/check_standalone.py`, `tools/check_language.py`, `tools/check_terms.py` and `tools/check_index.py` so `agy/` is built, formatted, linted, licensed and checked by `mise run all`.
3. **Documentation:** add `docs/antigravity.md` and update `docs/README.md`, `README.md` and `llms.txt` with Antigravity CLI installation and usage instructions.

## Why

`RES-0376` established that Google Antigravity CLI supports native plugins with root `plugin.json`, `rules/AGENTS.md`, `skills/*/SKILL.md` and root `hooks.json` using camelCase JSON stdin/stdout. Supporting Antigravity directly inside the audited Rust `hook.rs` boundary avoids duplicating guard logic in another language, preserves `plugins/` as Claude-neutral (`ADR-2500`), and guarantees zero drift across all 25 units through `tools/sync_agy.py --check`.

## Alternatives

| Option                                             | Better at                       | Why it lost                                                                                                                                                        |
| -------------------------------------------------- | ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Shell wrapper translators around Claude Code hooks | Keeping `crates/meow` untouched | Re-implements JSON parsing/emission in POSIX shell, risks quoting bugs and fail-open crashes, and violates unit standalone rules.                                  |
| Node/TypeScript adapter mirroring Pi               | Sharing code with `packages/`   | Antigravity runs shell command hooks directly without a TypeScript extension host; adding a Node runtime layer adds startup latency and an unnecessary dependency. |
| Hand-maintained `agy/` files                       | Ad-hoc per-unit tweaks          | Repeats the manual drift problem `ADR-5020` just solved for Pi packages across 25 more units.                                                                      |

## What it costs

- One committed derived tree (`agy/<unit>/` + `agy/plugins.json`), kept automatically in sync by `tools/sync_agy.py --write` and verified on every gate run.
- Dual-host payload helpers in `crates/meow/src/hook.rs` and host-aware exits in hook callers.

## What would reverse it

- If Antigravity changes its `hooks.json` schema or protojson field names, updating `crates/meow/src/hook.rs` and `tools/sync_agy.py` updates all 25 plugins in one pass.
- If Antigravity later adds a single-bundle marketplace format, `agy/plugins.json` can be replaced or supplemented without changing the native Rust hook contract.

## Consequences

- Every unit in `meowpaw` installs and runs natively in Google Antigravity CLI from a checkout (`agy/plugins.json`) or via `agy plugin install`.
- All blocking, governance, irreversible-action, prose-gate, route-guard, check-revision and unattended-loop hooks enforce identical rules on Claude Code, Pi and Antigravity CLI through one Rust implementation.
- `mise run all` enforces formatting, shellcheck, licensing, standalone isolation, language neutrality, launcher parity and zero Antigravity drift across all 25 units.

## How I will know it was realised

1. `crates/meow/tests/agy_hooks.rs` verifies Antigravity camelCase stdin/stdout behaviour across `git`, `github`, `prose`, `unattended`, `loop`, `verbs::revision`, `record/route` (`USER_INPUT`/`PLANNER_RESPONSE` + `PreInvocation` `initialNumSteps`), and `paw status --waiting --agy-hook` (including process cwd != payload `cwd` and exit 0 on blocks).
2. `tools/test_agy_plugins.py` verifies `tools/sync_agy.py --check` passes on the repository, detects and repairs drift/orphans/symlinks, validates all 25 `agy/<unit>/plugin.json` manifests, root `hooks.json` schemas, `rules/AGENTS.md`, launchers and `agy/plugins.json`.
3. Every single-feature Cargo build passes (`cargo check --no-default-features --features <feature>`) and `mise run all` passes with 0 failures.

## What this does not settle

- Publishing a separate remote Antigravity plugin registry endpoint (covered by future release automation if needed).
- Antigravity IDE or Antigravity 2.0 desktop-specific UI integrations beyond the shared `hooks.json`, `rules/AGENTS.md`, `skills/` and `plugin.json` contract.

## Plan

1. Add failing tests (`crates/meow/tests/agy_hooks.rs` and `tools/test_agy_plugins.py`), observe them fail and commit them first.
2. Extend `crates/meow/src/hook.rs` and hook callers (`attended.rs`, `git.rs`, `github/guard.rs`, `prose.rs`, `runloop.rs`, `unattended.rs`, `verbs.rs`, `record/route.rs`, `record/query.rs`, `record/mod.rs`) with Antigravity camelCase support and verify `agy_hooks.rs` passes.
3. Add `agy` host generation to `tools/generate_launchers.py`, implement `tools/sync_agy.py` (`--write`/`--check`), generate `agy/<unit>/` and `agy/plugins.json`, and wire `build-units`, `.gitignore`, `REUSE.toml`, `mise.toml` and repo checkers.
4. Add `docs/antigravity.md` and update `docs/README.md`, `README.md` and `llms.txt`.
5. Run all single-feature builds, `mise run all`, two independent code reviews, open one PR, close `ADR-5030` and merge once CI is green.
