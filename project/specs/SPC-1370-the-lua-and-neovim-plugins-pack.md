---
id: SPC-1370
artifact: spec
status: live
revised: 2026-12-06
states: [REQ-0078, REQ-2342, REQ-2344, REQ-2420, REQ-2446, REQ-2450]
---

# The Lua and Neovim plugins pack

## Scope

This covers `meow-lua`, the language pack for Lua and for Neovim plugins
written in it: what `status`, `bind` and `check` do. SPC-1190 states what
every language pack keeps, and this document states only what is Lua's. One
pack serves both, because Neovim is the host that evaluates a plugin's Lua.
Coverage, documentation generation and the typed dialect Teal are left
unbound.

## Boundary

| Surface                                                                | What it is                                           |
| ---------------------------------------------------------------------- | ---------------------------------------------------- |
| `plugins/meow-lua/bin/meow-lua`                                        | The program: `status`, `bind` and `check`            |
| Each tracked `*.rockspec` and `.luarc.json`                            | The markers; `.luarc.json` also names the runtime    |
| Tracked files under `lua/` and `plugin/`                               | The marker of a Neovim plugin                        |
| `stylua.toml`, `.stylua.toml`, `selene.toml`, `.luacheckrc`, `.busted` | What shows which tool the repository configured      |
| `.meowpaw/profile.toml`, `[lua] runtime`                               | The Lua runtime, where `.luarc.json` doesn't name it |

The README and the skill say the pack is current as of luacheck 1.2.0,
Neovim 0.12 and LuaLS's settings, read from their documentation and not
observed running.

## Behaviour

### Detection

A directory activates the pack where git tracks a `*.rockspec` or a
`.luarc.json` in it (REQ-2342), or tracks files under both its `lua/` and its
`plugin/` subdirectories, which lays out a Neovim plugin (REQ-2344). Each
directory's report names its markers, the layout as `<dir>/lua/, <dir>/plugin/`
(REQ-0078).

### The host

The pack decides which host evaluates a directory's Lua before it binds a
stage (REQ-2446):

1. A Neovim plugin's layout makes the host Neovim.
2. Otherwise `runtime.version` in the directory's own `.luarc.json`, in the
   dotted or the nested form, names the runtime.
3. Otherwise `[lua] runtime` in the profile names it.

A runtime other than `Lua 5.1` to `Lua 5.4` or `LuaJIT` is accepted, and
`status` adds `runtime <name> is not one LuaLS names`. For a directory none
of these names, `status` prints `unresolved: Lua runtime not detected: set
runtime.version in .luarc.json or declare [lua] runtime` and exits 3, and
`bind` prints each of that directory's stages unresolved with that reason and
exits 3, because LuaLS applies `Lua 5.4` to a file that names none, in
silence.

### What `status` reports

For each directory, after its scope and marker lines:

1. `host: <host>, from <source>`, and the runtime note above where it applies.
2. `formatter: stylua, configured in <file>`, or `formatter: none configured`.
3. `linter: <selene, luacheck, or both>`, or `linter: none configured`.
4. `unresolved: <reason>` where no host is known.

`status` and `bind` need no profile: with none, they go on as if it declared
no stage and no runtime. Where the profile doesn't parse, they print `unresolved: the profile
doesn't parse: <message>` and exit 3, as `check` does, and `bind` prints no
table.

### What `bind` prints

| Stage    | Printed as                           | When                                                                   |
| -------- | ------------------------------------ | ---------------------------------------------------------------------- |
| `format` | `stylua --check .`                   | A `stylua.toml` or `.stylua.toml` in the directory or above it         |
| `lint`   | `selene .`                           | A `selene.toml` in the directory                                       |
| `lint`   | `luacheck .`                         | A `.luacheckrc` in the directory or above it                           |
| `lint`   | `selene . && luacheck .`             | Both, with a comment saying they check different sets                  |
| `check`  | `# check: unbound, ...`              | Always: `lua-language-server --check` writes its findings to a log     |
| `test`   | `busted`                             | A `.busted` in a directory whose host is a Lua runtime                 |
| `test`   | `# test: unbound, ...`               | A Neovim plugin: its tests run inside `nvim --headless`                |
| `build`  | `luarocks make <rockspec>`           | One rockspec in the directory                                          |
| `build`  | `# build: unbound, ...`              | Two or more rockspecs in the directory, naming each                    |
| `build`  | `# build: unresolved, ...`           | No rockspec, because Lua and a Neovim plugin have no build without one |
| any      | `# <stage>: unbound, looked for ...` | No row above applies                                                   |

The pack binds the linter the repository configured, and never the other one
in its place, because selene and luacheck check different sets and
substituting one drops checks in silence (REQ-2420). `check` stays unbound
because a stage reading the language server's exit status hasn't read its
report, and the comment names `llscheck` as a command a repository can
declare that reads it.

Where several directories activate, each stage joins each directory's command
with `&&`, each in a subshell that changes to its directory, and each
directory that leaves the stage unbound or unresolved is a comment of one form,
`# <stage>: unbound, in <dir>, <reason>`, with `unresolved` for an unresolved
one. A
directory whose host isn't known leaves the other directories' stages bound,
and `bind` exits 3.

### What `check` finds

`check` reads Neovim plugins alone:

| Finding                      | When                                                                                                          |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `<dir>: no .luarc.json, ...` | A Neovim plugin commits no `.luarc.json`, so the language server checks a Lua with no editor runtime declared |
| `<dir>: no doc/, ...`        | A Neovim plugin tracks nothing under `doc/`, so `:help` has nothing for its users                             |

A directory with no known host prints `unresolved: in <dir>, <reason>`, and
exits 3 where nothing else is a finding.

### Generated files

`.luarc.json`, `stylua.toml`, `selene.toml`, `.luacheckrc`, `.busted`, the
rockspec and a Neovim plugin's generated help under `doc/` are project state
to commit. `log/`, which `lua-language-server --check` writes into the
directory it runs from unless `--logpath` names another, is cache to ignore
(REQ-2450). The README states both.

### What the skill carries

The skill forbids substituting selene for luacheck or luacheck for selene,
rewriting `.luacheckrc`, reporting a type check of a file with no annotations
as clean, and leaving a `log` directory in the working tree after a type
check.

`reviewing.md` carries what a reviewer of Lua checks that no command reports:
the runtime the change runs on, a global made by a missing `local`, `pcall`
and the error object, the cost of an `__index` chain, `nil` holes in a
sequence, and a file with no annotations. For a Neovim plugin it adds startup
cost, `setup()` merging options, autocommand groups, handle validity and the
fast event context, `vim.system`, namespaces, loading under `vim.pack`, and a
health check.

## Failure paths

SPC-1190 lists the failures every pack shares.

| State                                | Reported as                                                                                         | Exit                                 |
| ------------------------------------ | --------------------------------------------------------------------------------------------------- | ------------------------------------ |
| No host is known for a directory     | `unresolved: Lua runtime not detected: set runtime.version in .luarc.json or declare [lua] runtime` | 3, or 1 from a `check` with findings |
| Two or more rockspecs in a directory | `# build: unbound, <a> and <b> each qualify, and the pack never picks one`                          | 0                                    |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Detects Lua and Neovim plugins written in it, decides which host evaluates each, binds its stages and checks a plugin's configuration.

### What it depends on

`meow-lua` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-lua` in its `requires.toml`.

### Where its data lives

It holds none of its own: it reads the files git tracks and the profile, and writes no file.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-lua` installs as a plugin from the marketplace, `plugins/meow-lua/`, and ships as the Pi package `packages/meow-lua/`.
