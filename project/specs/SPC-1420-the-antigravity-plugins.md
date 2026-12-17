---
id: SPC-1420
artifact: spec
status: live
revised: 2026-12-17
states: [REQ-5800, REQ-5802, REQ-5804, REQ-5806, REQ-5808, REQ-5810]
---

# The Antigravity plugins

## Scope

This covers how the harness ships for Google Antigravity CLI (`agy`): one native plugin per unit under `agy/<unit>/`, the plugin collection manifest `agy/plugins.json`, the dual-host hook envelope in `crates/meow/src/hook.rs`, how each Claude Code hook maps to its Antigravity lifecycle event and tool matcher, how a plugin finds the shared `paw` binary, and how `tools/sync_agy.py` and `tools/generate_launchers.py` keep the distribution free of drift.

It leaves the native binary's build and platform targets to SPC-1080, the Pi packages to SPC-1300, and what each unit does to that unit's own specification.

## Boundary

| Surface                                                  | What it is                                                                                                                      |
| -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `agy/<unit>/`                                            | One native Antigravity plugin per unit in `plugins/` (`REQ-5800`)                                                               |
| `agy/<unit>/plugin.json`                                 | Root plugin manifest (`name`, `version`, `description`, `author`, `homepage`, `repository`, `license`, `keywords`)              |
| `agy/<unit>/hooks.json`                                  | Root lifecycle hook configuration for hook-bearing units (`SessionStart`, `PreInvocation`, `PreToolUse`, `PostToolUse`, `Stop`) |
| `agy/<unit>/bin/<launcher>`                              | Generated shell launcher resolving `paw` via `MEOWPAW_BINARY`, sibling `meow-core`, `PLUGIN_DATA` or local binary (`REQ-5808`)  |
| `agy/<unit>/skills/`                                     | Unit skills adapted from `plugins/<unit>/skills/`                                                                               |
| `agy/<unit>/templates/`, `fragments/`, `lib/layout.toml` | Mirrored supporting files bundled inside each unit                                                                              |
| `agy/meow-core/rules/AGENTS.md`                          | Always-on reply-shape rule derived from `plugins/meow-core/output-styles/meow.md` (`REQ-5808`)                                  |
| `agy/meow-core/hooks/write-root`                         | `SessionStart` hook recording `PLUGIN_ROOT` into `PLUGIN_DATA/meow-root` (`REQ-5808`)                                           |
| `agy/plugins.json`                                       | Plugin collection registry listing all shipped `agy/<unit>/` directories (`REQ-5800`)                                           |
| `crates/meow/src/hook.rs`                                | Dual-host hook JSON reader and emitter supporting Claude Code and Antigravity camelCase payloads (`REQ-5802`)                   |
| `tools/sync_agy.py`                                      | Deterministic generator and drift checker (`--write`, `--check`) for `agy/` (`REQ-5810`)                                        |
| `tools/generate_launchers.py`                            | Launcher generator producing `plugins/`, `packages/` and `agy/` launchers (`REQ-5810`)                                          |

## Behaviour

### One native plugin per unit

Every unit under `plugins/<unit>/` ships a corresponding native Antigravity plugin under `agy/<unit>/` (`REQ-5800`). Its root `plugin.json` mirrors the unit's `version`, `author`, `homepage`, `repository`, `license` and `keywords` from `plugins/<unit>/.claude-plugin/plugin.json`, with `description` adapted so `Claude Code` becomes `Antigravity`.

`agy/plugins.json` lists every shipped `agy/<unit>` directory under `"entries"` so a user can point Antigravity directly at a local checkout or copy selected entries into `.agents/plugins.json` or `~/.gemini/config/plugins.json`.

### Reply shape and shared binary resolution

`agy/meow-core/` carries `rules/AGENTS.md` derived from `plugins/meow-core/output-styles/meow.md`, stripping the Claude-specific `${CLAUDE_PLUGIN_ROOT}` phrase so Antigravity loads the reply shape automatically as an always-on rule under the 24 KB per-file rule budget (`REQ-5808`).

At `SessionStart`, `agy/meow-core/hooks/write-root` atomically writes `$PLUGIN_ROOT` to `$PLUGIN_DATA/meow-root` when both environment variables are set, prints `{}`, and exits 0 (`REQ-5808`).

Every generated launcher `agy/<unit>/bin/<launcher>` resolves the shared `paw` executable in order (`REQ-5808`):

1. `MEOWPAW_BINARY` if set and executable;
2. sibling `../../meow-core/bin/<target>/paw` (populated in checkouts by `crates/meow/build-units`);
3. the `meow-core` data directory (`${PLUGIN_DATA%/*}/meow-core*/meow-root` or `$HOME/.gemini/config/plugins/data/meow-core*/meow-root`), reading `<root>/bin/<target>/paw`;
4. unit-local `bin/<target>/paw`.

Antigravity launchers never invoke `claude --version`.

### Dual-host hook envelope and event mapping

`crates/meow/src/hook.rs` detects an Antigravity payload when the JSON object carries `hookEventName`, `toolCall` or `conversationId` (`REQ-5802`). It extracts:

- shell command from `/toolCall/args/CommandLine` (Antigravity `run_command`) or `/tool_input/command` (Claude Code);
- tool name from `/toolCall/name` or `/tool_name`;
- file path from `/toolCall/args/Path` or `/toolCall/args/TargetFile` (Antigravity) or `/tool_input/{file_path,notebook_path,path}` (Claude Code);
- session identifier from `/conversationId` or `/session_id`;
- transcript path from `/transcriptPath` or `/transcript_path`;
- prompt text from `/lastUserInput` or `/prompt`;
- continuation flag from `/continuationActive` or `/stop_hook_active`;
- workspace directory from `/cwd`, falling back to `current_dir()`.

Because Antigravity executes plugin hooks with process working directory set to the plugin directory, every hook subcommand resolves repository paths from payload `cwd` (`REQ-5802`). Because execution failures and non-zero exit statuses fail open in Antigravity user and workspace `hooks.json`, every Antigravity hook response exits 0 and writes valid JSON to standard output (`REQ-5802`, `REQ-5804`):

- **Hard block (`PreToolUse`)**: `{"decision": "deny", "reason": "..."}` (`meow-git commit-guard`, `meow-git push-guard`, `meow-prose-gate check`, `meow-loop guard`, `meow-unattended guard`, `paw route-guard`).
- **Governance confirmation (`PreToolUse`)**: `{"decision": "ask", "reason": "..."}` (`meow-github governance-guard`).
- **Irreversible-action confirmation (`PreToolUse`)**: `{"decision": "force_ask", "reason": "..."}` (`meow-git irreversible-guard`, `meow-github irreversible-guard`), bypassing cached "Always Allow" approvals.
- **Session or prompt context (`SessionStart` / `PreInvocation`)**: `{"injectSteps": [{"systemMessage": {"systemMessage": "..."}}]}` (`paw status --waiting --agy-hook`, `meow-loop prompt`, `meow-prose-gate` judge warning).
- **Loop continuation (`Stop`)**: `{"decision": "continue", "reason": "..."}` (`meow-loop stop`).
- **Silent allow or pass-through**: `{}`.

The eight hook-bearing units ship root `agy/<unit>/hooks.json` files mapping each Claude Code event and tool matcher:

| Unit              | Antigravity event | Matcher                                                                                               | Command                                                           |
| ----------------- | ----------------- | ----------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| `meow-core`       | `SessionStart`    | —                                                                                                     | `./hooks/write-root`                                              |
| `meow-checks`     | `PostToolUse`     | `run_command\|write_file\|write_to_file\|edit_file\|replace_file_content\|multi_replace_file_content` | `./bin/meow-checks revision`                                      |
| `meow-flow`       | `SessionStart`    | —                                                                                                     | `./bin/paw status --waiting --agy-hook`                           |
| `meow-flow`       | `PreInvocation`   | —                                                                                                     | `./bin/paw route-prompt`                                          |
| `meow-flow`       | `PreToolUse`      | `run_command\|write_file\|write_to_file\|edit_file\|replace_file_content\|multi_replace_file_content` | `./bin/paw route-guard`                                           |
| `meow-git`        | `PreToolUse`      | `run_command`                                                                                         | `./bin/meow-git commit-guard`, `push-guard`, `irreversible-guard` |
| `meow-github`     | `PreToolUse`      | `run_command`                                                                                         | `./bin/meow-github governance-guard`, `irreversible-guard`        |
| `meow-loop`       | `PreInvocation`   | —                                                                                                     | `./bin/meow-loop prompt`                                          |
| `meow-loop`       | `Stop`            | —                                                                                                     | `./bin/meow-loop stop`                                            |
| `meow-loop`       | `PreToolUse`      | `run_command\|write_file\|write_to_file\|edit_file\|replace_file_content\|multi_replace_file_content` | `./bin/meow-loop guard`                                           |
| `meow-prose-gate` | `PreToolUse`      | `run_command`                                                                                         | `./bin/meow-prose-gate check`                                     |
| `meow-unattended` | `PreToolUse`      | `ask_question`                                                                                        | `./bin/meow-unattended guard`                                     |

### Route guard on Antigravity transcripts

`paw route-guard` parses Antigravity CLI `transcript.jsonl` records (`type: "USER_INPUT"` for human prompts, stripping any `<USER_REQUEST>` wrapper before checking `/meow-flow:*` and `/meow-loop:*` exemptions; `type: "PLANNER_RESPONSE"` string `content` for visible assistant text, ignoring `thinking` and `tool_calls`) alongside Claude Code transcripts (`REQ-5806`). `paw route-prompt` stores `initialNumSteps` in the per-session route state file when present on `PreInvocation` so subsequent model invocations in the same user turn do not reset `offset` or `reported` (`REQ-5806`).

### Deterministic synchronisation and drift checking

`tools/sync_agy.py --write` generates every derived file under `agy/` (excluding launchers written by `tools/generate_launchers.py`), removes stale orphans and replaces symlinks without writing outside the repository root (`REQ-5810`). `tools/sync_agy.py --check` exits 1 naming every drifted, missing or orphaned file and runs inside `mise run test-tools`.

## Failure paths

- **Missing `paw` executable:** an Antigravity unit launcher prints the unresolved reason naming `meow-core` and exits 3 for CLI commands; for hook invocations that do not find a binary, `meow-flow` `status --waiting --agy-hook` prints `{}` and exits 0 so a session start never breaks.
- **Non-JSON or truncated hook stdin:** `hook::read_event()` reads at most 8 MiB and returns `Value::Null` on invalid UTF-8 or JSON so no hook panics or blocks indefinitely; `PreToolUse` guards abstain silently or emit `{}` when no matching tool call is present.
- **Unreadable or missing Antigravity transcript:** `paw route-guard` abstains cleanly (`{}` on stdout, exit 0) when `transcriptPath` is absent or unreadable, matching Claude Code's missing-context rule.
- **Hook process `cwd` differs from workspace `cwd`:** every hook subcommand reads `cwd` from the stdin payload and falls back to `current_dir()` only when absent, preventing checks from touching the plugin directory.
- **Drifted or orphaned `agy/` files or symlinks:** `tools/sync_agy.py --check` exits 1 naming every drifted, missing or orphaned path; `--write` unlinks symlinks without traversing outside the repository root, writes canonical files, and prunes empty subdirectories inside `agy/<unit>/`.

## Questions

### What the part is for

Ships every `meowpaw` unit as a native Google Antigravity CLI plugin with root `plugin.json`, adapted skills, always-on reply-shape rule, launchers and root `hooks.json` backed by the shared `paw` native binary.

### What it depends on

`plugins/<unit>/` as the source of skills, templates, fragments and manifests; `crates/meow` (`paw`) for hook execution and guards; `tools/sync_agy.py` and `tools/generate_launchers.py` for deterministic generation; and Google Antigravity CLI's plugin and lifecycle hook runtime.

### What depends on it

Google Antigravity CLI users loading `meowpaw` plugins via `agy/plugins.json`, `~/.gemini/config/plugins.json`, `.agents/plugins.json` or `agy plugin install`, plus `mise run test-tools` verifying zero drift.

### Where its data lives

Derived plugin files live under `agy/<unit>/` and `agy/plugins.json`; the installed `meow-core` root pointer lives in `$PLUGIN_DATA/meow-root`; per-session route and run state live under the shared run-state directory resolved by `crates/meow/src/state.rs`.

### What crosses a trust boundary

Hook stdin JSON payloads from Antigravity (bounded to 8 MiB by `hook::read_event()`), Antigravity transcript JSONL files read by `paw route-guard` (bounded to 512 KiB), and symlink checks inside `tools/sync_agy.py` preventing writes or deletions outside the repository root.

### How it fails

Missing `paw` binaries cause blocking Antigravity hooks to emit `{"decision":"deny","reason":"..."}` with exit 0 so blocks never fail open, while non-blocking hooks (`SessionStart`, `PreInvocation`, `PostToolUse`, `Stop`) emit `{}` with exit 0; unreadable transcripts or invalid hook stdin abstain cleanly; drifted or orphaned files fail `tools/sync_agy.py --check`.

### How it is deployed

From a local checkout after running `crates/meow/build-units`, registered via `agy/plugins.json`, `~/.gemini/config/plugins.json`, `.agents/plugins.json`, or `agy plugin install <path>`.

## Constraints

- `plugins/` carries no Antigravity-specific files (`ADR-2500`).
- Every file under `agy/` is covered by `REUSE.toml`, formatted by `shfmt` / `prettier`, linted by `shellcheck` / `markdownlint-cli2`, and verified by `check_standalone.py`, `check_language.py` and `check_terms.py`.
- `agy/*/bin/*-*-*/` is ignored by `.gitignore` so compiled binaries are never committed.

## Verification

- `crates/meow/tests/agy_hooks.rs`: behavioural tests for Antigravity hook stdin/stdout contracts, workspace `cwd` resolution, exit-0 blocks, `force_ask`, `route-guard` on `USER_INPUT`/`PLANNER_RESPONSE` transcripts and `PreInvocation` `initialNumSteps`, `meow-checks revision`, `meow-loop` and `paw status --waiting --agy-hook`.
- `tools/test_agy_plugins.py`: mechanical and behavioural tests for `tools/sync_agy.py`, `agy/plugins.json`, all 25 `agy/<unit>/` plugin manifests, root `hooks.json` schemas, `rules/AGENTS.md`, `hooks/write-root` and launchers.
- `mise run all`: runs `test-crate`, `test-tools` (`generate_launchers.py --check`, `sync_agy.py --check`), `shell-fmt`, `shell-lint`, `standalone`, `licence`, `lint`, `fmt-check` and `layers`.
