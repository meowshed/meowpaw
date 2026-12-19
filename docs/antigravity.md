---
reader: someone installing and using meowpaw in Google Antigravity CLI
answers: how to install the native Antigravity plugins, how hooks and rules map onto Antigravity, and how each unit finds the shared binary
kind: reference
describes:
  [
    meow-core@0.14.0,
    meow-git@0.7.4,
    meow-github@0.19.2,
    meow-flow@0.57.0,
    meow-loop@0.19.1,
    meow-unattended@0.7.4,
    meow-prose-gate@0.8.4,
    meow-prose@0.10.0,
    meow-scm@0.10.0,
    meow-checks@0.15.4,
  ]
---

# Using meowpaw with Google Antigravity CLI

Every unit in `meowpaw` ships as a native Google Antigravity CLI (`agy`) plugin
under `agy/<unit>/`, carrying a root `plugin.json` manifest, adapted skills,
supporting files, a launcher and a root `hooks.json` where the unit ships hooks.
`agy/plugins.json` registers all twenty-five shipped plugins together.

## Build the shared binary from a checkout

Build the shared `paw` executable once for your machine. The build script places
the binary into both `plugins/meow-core/bin/<target>/paw` and
`agy/meow-core/bin/<target>/paw`:

```bash
crates/meow/build-units
```

## Register plugins in Antigravity CLI

To load plugins from a local checkout across all workspaces, register the units
you want in `~/.gemini/config/plugins.json` (or `.agents/plugins.json` for a
single workspace):

```json
{
  "entries": [
    { "path": "/absolute/path/to/meowpaw/agy/meow-core" },
    { "path": "/absolute/path/to/meowpaw/agy/meow-checks" },
    { "path": "/absolute/path/to/meowpaw/agy/meow-flow" },
    { "path": "/absolute/path/to/meowpaw/agy/meow-git" },
    { "path": "/absolute/path/to/meowpaw/agy/meow-github" },
    { "path": "/absolute/path/to/meowpaw/agy/meow-prose" },
    { "path": "/absolute/path/to/meowpaw/agy/meow-prose-gate" },
    { "path": "/absolute/path/to/meowpaw/agy/meow-scm" }
  ]
}
```

Or copy every entry from `agy/plugins.json` and replace `./` with the absolute
path to your `meowpaw/agy/` directory. You can also install an individual plugin
directory directly with `agy plugin install /absolute/path/to/meowpaw/agy/<unit>`.

## How meowpaw maps onto Antigravity

- **Reply shape (`meow-core`):** `agy/meow-core/rules/AGENTS.md` ships the reply
  shape as an always-on plugin rule loaded automatically at session start.
- **Shared binary resolution:** at `SessionStart`, `agy/meow-core/hooks/write-root`
  records `PLUGIN_ROOT` into `PLUGIN_DATA/meow-root`. Every unit launcher under
  `agy/<unit>/bin/` checks `MEOWPAW_BINARY`, sibling `../../meow-core/bin/<target>/paw`,
  the installed `meow-core` data directory (`PLUGIN_DATA` sibling or
  `~/.gemini/config/plugins/data/meow-core*/meow-root`), and unit-local
  `bin/<target>/paw`.
- **Lifecycle hooks:** all eight hook-bearing units ship root `hooks.json` files
  using Antigravity's camelCase stdin/stdout JSON contract and lowercase tool
  matchers:

| Unit              | Antigravity event                     | Matcher                                                                                               | Effect                                                                                               |
| ----------------- | ------------------------------------- | ----------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `meow-core`       | `SessionStart`                        | —                                                                                                     | Records `PLUGIN_ROOT` in `PLUGIN_DATA/meow-root`                                                     |
| `meow-checks`     | `PostToolUse`                         | `run_command\|write_file\|write_to_file\|edit_file\|replace_file_content\|multi_replace_file_content` | Advances the workspace check revision counter                                                        |
| `meow-flow`       | `SessionStart`                        | —                                                                                                     | Injects pending draft approval notices via `injectSteps`                                             |
| `meow-flow`       | `PreInvocation`                       | —                                                                                                     | Tracks turn boundaries for route enforcement                                                         |
| `meow-flow`       | `PreToolUse`                          | `run_command\|write_file\|write_to_file\|edit_file\|replace_file_content\|multi_replace_file_content` | Enforces the five-field route report before tool use                                                 |
| `meow-git`        | `PreToolUse`                          | `run_command`                                                                                         | Blocks trunk commits and invalid pushes (`deny`), and requires confirmation for pushes (`force_ask`) |
| `meow-github`     | `PreToolUse`                          | `run_command`                                                                                         | Requests confirmation for governance (`ask`) and irreversible (`force_ask`) calls                    |
| `meow-loop`       | `PreInvocation`, `PreToolUse`, `Stop` | Mutating tools (`PreToolUse`)                                                                         | Manages unattended method runs and loop continuation (`continue`)                                    |
| `meow-prose-gate` | `PreToolUse`                          | `run_command`                                                                                         | Blocks publishing commands carrying prose defects (`deny`)                                           |
| `meow-unattended` | `PreToolUse`                          | `ask_question`                                                                                        | Denies interactive questions while an unattended run is active                                       |

All blocking hooks emit `{"decision": "deny", "reason": "..."}` on standard
output and exit `0` so Antigravity never treats a block as a fail-open hook
error. Every hook resolves the repository from the payload's `cwd` field rather
than the plugin directory.

## Keeping derived files in sync

Every file under `agy/` is generated from `plugins/` and `tools/launchers.toml`:

```bash
python3 tools/sync_agy.py --write
python3 tools/generate_launchers.py
```

Run `python3 tools/sync_agy.py --check` and `python3 tools/generate_launchers.py --check`
to verify zero drift.
