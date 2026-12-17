---
id: RES-0376
artifact: research
status: approved
revised: 2026-12-17
---

# Supporting Google Antigravity CLI as a native plugin distribution

## Summary

Google Antigravity CLI (`agy`) provides a native plugin, skill, rule and lifecycle hook platform that maps directly onto `meowpaw`'s existing single-binary (`paw`) architecture without requiring a JavaScript extension runtime like Pi:

1. **Native plugin layout:** an Antigravity plugin carries `plugin.json` at its root, optional `rules/AGENTS.md` (always-on rule up to 24 KB), `skills/<name>/SKILL.md` (YAML front matter with `name` and `description`), and `hooks.json` strictly at the plugin root (native plugins with `plugin.json` do not run extension staging for `hooks/hooks.json`). Multiple plugins can be registered from one directory via `plugins.json` (`{"entries": [{"path": "..."}]}`).
2. **Lifecycle hooks and camelCase protojson contract:** Antigravity supports `SessionStart`, `PreInvocation`, `PostInvocation`, `PreToolUse`, `PostToolUse` and `Stop`. Every hook runs with working directory set to the plugin directory, receives `PLUGIN_ROOT` and `PLUGIN_DATA` in its environment, reads a camelCase JSON payload on stdin (`conversationId`, `workspacePaths`, `transcriptPath`, `lastUserInput`, `hookEventName`, `cwd`, `toolCall.name`, `toolCall.args`, `initialNumSteps`, `continuationActive`), and prints a JSON object on stdout.
3. **Fail-open error rule and `force_ask`:** execution failures (including non-zero exits and invalid JSON) fail open in user and workspace `hooks.json`. Blocking guards (`PreToolUse`) must therefore exit 0 with `{"decision": "deny", "reason": "..."}` on stdout. Irreversible-action guards can return `{"decision": "force_ask", "reason": "..."}`, which always prompts the user and ignores cached "Always Allow" grants.
4. **Transcript schema for `paw route-guard`:** Antigravity CLI records turns as JSONL lines with `"type": "USER_INPUT"` (human prompt in string `"content"`) and `"type": "PLANNER_RESPONSE"` (visible assistant reply in string `"content"`, separate from `"thinking"` and `"tool_calls"`).

## Method

Inspected Antigravity CLI's primary documentation (`agy-customizations` `SKILL.md`, `docs/plugins.md`, `docs/hooks.md`, `docs/skills.md`, `docs/rules.md`, `docs/json_configs.md`, and `antigravity_guide` `references/cli.md`), an active Antigravity CLI `transcript.jsonl` log, all eight `plugins/*/hooks/hooks.json` manifests, `crates/meow/src/{hook,attended,git,prose,runloop,unattended,verbs}.rs`, `crates/meow/src/github/guard.rs`, `crates/meow/src/record/{route,query}.rs`, `tools/generate_launchers.py`, `tools/sync_packages.py` and `tools/check_*.py` on 2026-12-17.

## Findings

### 1. Native plugin layout and installation

- Native Antigravity plugins live in a directory containing `plugin.json` (`name`, `version`, `description`, `author`, `homepage`, `repository`, `license`, `keywords`).
- A plugin may include:
  - `rules/AGENTS.md`: always-on instruction file loaded with the plugin (per-file limit 24 KB, aggregate budget 20,000 tokens). This delivers `meow-core`'s reply shape natively without needing an output-style selector.
  - `skills/<skill>/SKILL.md`: progressive-disclosure skills matching `plugins/<unit>/skills/`. Front matter carries `name` and `description`; Claude-only `user-invocable: false` and `${CLAUDE_SKILL_DIR}` variables are transformed out.
  - `hooks.json` at the plugin root: top-level JSON object keyed by hook name (`{"<unit>": { ... }}`), with flat handler arrays for `SessionStart`, `PreInvocation` and `Stop`, and `{"matcher": "<regex>", "hooks": [...]}` groups for `PreToolUse` and `PostToolUse`.
  - `bin/<launcher>`: relative commands (`./bin/<launcher> ...`) work directly because Antigravity sets a hook's working directory to the directory holding `hooks.json`.
- A workspace or user registers plugins via `plugins.json` (`{"entries": [{"path": "..."}]}` in `.agents/plugins.json` or `~/.gemini/config/plugins.json`) or `agy plugin install`.

### 2. Hook event and tool name mapping

| Claude Code hook                                              | Antigravity event | Tool matcher mapping                                                                   | Native handler behaviour on Antigravity                                                                                                                                                                                |
| ------------------------------------------------------------- | ----------------- | -------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `SessionStart` (`write-root`)                                 | `SessionStart`    | N/A (flat)                                                                             | Writes `PLUGIN_ROOT` to `PLUGIN_DATA/meow-root`, prints `{}` and exits 0                                                                                                                                               |
| `SessionStart` (`paw status --waiting`)                       | `SessionStart`    | N/A (flat)                                                                             | Reads `cwd` from stdin, prints `{"injectSteps": [{"systemMessage": {"systemMessage": "..."}}]}` when waiting items exist or `{}` otherwise, exits 0                                                                    |
| `UserPromptSubmit` (`paw route-prompt`, `meow-loop prompt`)   | `PreInvocation`   | N/A (flat)                                                                             | Reads `conversationId`, `lastUserInput`, `transcriptPath`, `initialNumSteps`, `cwd`; tracks `initialNumSteps` so mid-turn model invocations do not reset route state; injects context via `injectSteps` or prints `{}` |
| `PreToolUse` (`Bash`)                                         | `PreToolUse`      | `run_command`                                                                          | Reads `toolCall.args.CommandLine` and `cwd`; emits `{"decision": "deny"\|"ask"\|"force_ask", "reason": "..."}` or `{}` and exits 0                                                                                     |
| `PreToolUse` (`Bash\|Edit\|Write\|NotebookEdit`)              | `PreToolUse`      | `run_command\|write_file\|edit_file\|replace_file_content\|multi_replace_file_content` | Reads `toolCall.name`, `toolCall.args.{CommandLine,Path,TargetFile}`, `conversationId`, `transcriptPath`, `cwd`; emits `deny` or `{}` and exits 0                                                                      |
| `PreToolUse` (`AskUserQuestion`)                              | `PreToolUse`      | `ask_question`                                                                         | Denies with `{"decision": "deny", "reason": "..."}` during an active unattended loop run, or `{}` otherwise                                                                                                            |
| `PostToolUse` / `PostToolUseFailure` (`meow-checks revision`) | `PostToolUse`     | `run_command\|write_file\|edit_file\|replace_file_content\|multi_replace_file_content` | Antigravity `PostToolUse` fires on both success and failure (`error` field present on failure); resolves repository root from stdin `cwd` (not hook process cwd), advances ledger revision, prints `{}` and exits 0    |
| `Stop` (`meow-loop stop`)                                     | `Stop`            | N/A (flat)                                                                             | Reads `conversationId`, `cwd`, `continuationActive`; emits `{"decision": "continue", "reason": "..."}` to continue loop or `{}` / `injectSteps` otherwise                                                              |

### 3. Critical host differences discovered

- **Hook working directory vs workspace directory:** Antigravity sets hook process `cwd` to `<plugin_dir>`, passing the workspace path in stdin `"cwd"`. Every hook subcommand that touches repository state (`meow-checks revision`, `paw status --waiting --agy-hook`, `meow-git`, `meow-loop`, `paw route-guard`) must resolve the workspace from stdin `"cwd"`, not process `current_dir()`.
- **Non-zero exits fail open:** `meow-git commit-guard`, `meow-git push-guard` and `meow-prose-gate check` currently block Claude Code by printing to stderr and exiting 2. On Antigravity payloads they must emit `{"decision": "deny", "reason": "..."}` on stdout and exit 0 so blocks cannot fail open.
- **Per-invocation `PreInvocation`:** Antigravity fires `PreInvocation` before every model call in a turn, not only on new user input. Persisting `initialNumSteps` in route state prevents mid-turn invocations from discarding an already-written route report, and skipping `meow-loop prompt` when a run is already active for the session prevents spurious double-start refusals.
- **Shared binary discovery:** Antigravity plugins resolve `paw` via `MEOWPAW_BINARY`, sibling `../../meow-core/bin/<target>/paw` (populated by `crates/meow/build-units` in checkouts), installed `meow-core` data directory (`${PLUGIN_DATA%/*}/meow-core*/meow-root` or `$HOME/.gemini/config/plugins/data/meow-core*/meow-root`), or unit-local `bin/<target>/paw`, without running `claude --version`.

### Options compared

| Option                                                                                                                                                             | Better at                                                                | Why it loses or wins                                                                                                                                                                                                 |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Thin wrapper scripts around `plugins/`                                                                                                                             | Avoiding a third directory tree                                          | Breaks `ADR-2500` (`plugins/` stays Claude-neutral), forces duplicate JSON translation in fragile shell scripts, and breaks `check_standalone.py`.                                                                   |
| Separate Antigravity runtime binary or Node adapter                                                                                                                | Host isolation                                                           | Duplicates Rust guard logic across languages and adds an extra runtime dependency Antigravity does not need.                                                                                                         |
| Native dual-host hook envelope in `crates/meow/src/hook.rs` + generated `agy/<unit>/` distribution synced by `tools/sync_agy.py` and `tools/generate_launchers.py` | Zero duplicated guard logic, deterministic parity, native Antigravity UX | Keeps `plugins/` strictly Claude-neutral (`ADR-2500`), reuses 100% of audited Rust guard code through `hook.rs`, delivers reply shape as native `rules/AGENTS.md`, and enforces zero drift in `mise run test-tools`. |

Case against the leading option: adding a third distribution directory (`agy/<unit>/`) adds committed derived files to the repository. Generating every file deterministically through `tools/sync_agy.py` and `tools/generate_launchers.py` — both enforced by `mise run test-tools` — eliminates manual maintenance while keeping checkout installation immediate via `agy/plugins.json`.

## Conclusions

1. Extend `crates/meow/src/hook.rs` to auto-detect Antigravity camelCase hook payloads and emit native Antigravity JSON responses (`deny`, `ask`, `force_ask`, `injectSteps`, `continue`, `{}`), updating every hook subcommand (`git`, `github/guard`, `attended`, `prose`, `runloop`, `unattended`, `verbs::revision`, `record/route`, and `paw status --waiting --agy-hook`) to honour stdin `cwd` and exit 0 on Antigravity blocks.
2. Ship native Antigravity plugins for all 25 units under `agy/<unit>/` plus `agy/plugins.json`, generated and verified by `tools/sync_agy.py` (`--write` / `--check`) and `tools/generate_launchers.py` (`agy` host), wired into `mise.toml`, `crates/meow/build-units`, `REUSE.toml`, `.gitignore`, and the repository's standalone, language, terms and index checks.
3. Document Google Antigravity CLI installation and usage in `docs/antigravity.md`, `docs/README.md`, `README.md` and `llms.txt`.

## Sources

- Antigravity CLI built-in documentation: `agy-customizations/SKILL.md`, `docs/plugins.md`, `docs/hooks.md`, `docs/skills.md`, `docs/rules.md`, `docs/json_configs.md`, `antigravity_guide/references/cli.md` (inspected 2026-12-17)
- Active Antigravity CLI session log `transcript.jsonl` schema (inspected 2026-12-17)
- `plugins/*/hooks/hooks.json` (all 8 hook-bearing units, inspected 2026-12-17)
- `crates/meow/src/{hook,attended,git,prose,runloop,unattended,verbs}.rs`, `crates/meow/src/github/guard.rs`, `crates/meow/src/record/{route,query}.rs` (inspected 2026-12-17)
- `tools/{generate_launchers,sync_packages,check_standalone,check_language,check_terms,check_index,check_docs}.py`, `crates/meow/build-units`, `REUSE.toml`, `mise.toml` (inspected 2026-12-17)
