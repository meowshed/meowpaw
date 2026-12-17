---
id: SPC-1300
artifact: spec
status: live
revised: 2026-12-17
states:
  [
    REQ-4100,
    REQ-4104,
    REQ-4106,
    REQ-4108,
    REQ-4112,
    REQ-4114,
    REQ-3526,
    REQ-4126,
    REQ-4130,
    REQ-4132,
    REQ-4138,
    REQ-4612,
    REQ-4614,
    REQ-4616,
    REQ-4618,
    REQ-4630,
  ]
---

# The Pi packages

## Scope

This covers how the harness ships for Pi: one npm package per unit, what each
package carries, how each Claude Code component maps to its Pi analogue, how a
package finds the paw executable, and how the packages are published.

It leaves the native tool, its build and the Claude Code release to SPC-1080,
and what each unit does to that unit's specification. A Pi package that uses
dynamic tool registration, virtual models or structured output, an evaluation
runner on Pi, and per-user configuration on Pi have no specification, because
no requirement asks for them.

## Boundary

| Surface                               | What it is                                                                     |
| ------------------------------------- | ------------------------------------------------------------------------------ |
| `packages/<unit>/`                    | The unit's Pi package, published to npm as `@meowshed/<unit>`                  |
| `packages/<unit>/package.json`        | The manifest: name, version, the `pi` key and the host packages as peers       |
| `tools/sync_packages.py`              | Synchronises derived Pi package assets from `plugins/` and checks for drift    |
| `packages/<unit>/extensions/`         | The extension Pi loads: handlers, commands and tools, or only the launcher     |
| `packages/<unit>/bin/`                | The unit's launcher, a committed shell script                                  |
| `packages/<unit>/skills/`             | The unit's skills, adapted from `plugins/<unit>/skills/`                       |
| `packages/<unit>/prompts/`, `lib/`    | The prompts and modules the extension loads, bundled in the package (REQ-4130) |
| `packages/meow-core/install-meow.mjs` | The core installer, which downloads the paw executable                         |
| `packages/meow-core/bin/<target>/paw` | The paw executable, placed by the release or the installer, never committed    |
| `.github/workflows/pi-release.yml`    | The Pi release: publishes the packages to npm and archives each on GitHub      |
| `plugins/<unit>/`                     | The unit's Claude Code plugin, which the package adapts                        |

## Behaviour

### One package per unit

Every unit the marketplace lists ships as a Pi package named `@meowshed/<unit>`,
carrying that unit's skills, launcher, extension and supporting files and
declaring them under the `pi` key of its `package.json` (REQ-4100). A
repository installs only the packages it needs, as it installs only the
plugins it needs on Claude Code.

A unit's behaviour, skills, public contract and user-facing documentation
change on both platforms in the same pull request, and the plugin manifest and
the package manifest carry the same version (REQ-4614). An adapter that only
one host needs stays on that host: a hook stays in the plugin, and the event
handler that replaces it stays in the package. `plugins/` holds the skills,
agents and output style, and `packages/` adds the extensions and the package
plumbing.

A package has this layout, where a directory is present only when the unit
has something to put in it:

```text
packages/<unit>/
├── package.json      name, version, the pi key, peerDependencies
├── extensions/       the extension Pi loads
├── bin/              the unit's launcher
├── skills/           the unit's skills
├── prompts/, lib/    what the extension reads at load
└── README.md         the package's page
```

`package.json` declares:

```json
{
  "name": "@meowshed/<unit>",
  "keywords": ["pi-package", "meowpaw"],
  "pi": {
    "extensions": ["extensions/<file>.ts"],
    "skills": ["skills"]
  },
  "peerDependencies": {
    "@earendil-works/pi-coding-agent": "*",
    "@earendil-works/pi-ai": "*",
    "@earendil-works/pi-agent-core": "*",
    "@earendil-works/pi-tui": "*",
    "typebox": "*"
  }
}
```

No host package appears in `dependencies`, and the `"*"` range accepts
whatever Pi supplies at runtime (REQ-4114). A package with no skills, such as
`meow-core`, leaves out the `skills` key, and `meow-code`, which runs no
program, carries no extension.

### The paw executable

`meow-core` alone carries the paw executable. Its extension computes the
machine's target, exports the absolute path `bin/<target>/paw` as
`MEOWPAW_BINARY` and puts that directory on the session's `PATH`. Every other
package's launcher runs `bin/<target>/paw` beside itself where one exists,
and otherwise the path `MEOWPAW_BINARY` names, and never falls back to `paw`
on `PATH`, because `meow-flow`'s own launcher is named `paw` and would resolve
itself (REQ-4612). `meow-flow`'s launcher also exports `MEOW_LAYOUT`, the path
of its package's `lib/layout.toml`. Where neither path holds an executable, a
launcher reports each check as unresolved and exits 3, and `meow-flow`'s
launcher answers `paw status --waiting` with nothing, so a session start shows
no failure nobody asked about.

`meow-core`'s npm tarball carries the executable for each of the six targets
SPC-1080 names, placed in `bin/<target>/` by the release before it packs, so
an npm install copies the whole package and makes no request at install or
load time. Its `postinstall` runs `install-meow.mjs`, which exits 0 at once
where the executable is already in place. For a git-source install, where the
clone obeys `.gitignore` and the platform directories are absent, the script
downloads the `meow-full` release archive, extracts the binary for the machine
it runs on into `bin/<target>/paw`, keeping the name `paw` the specification of
the native tool gives it on every target, signs it
ad hoc with `codesign` on macOS and removes the archive. It exits 0 on any
failure, so a failed download breaks no install and the launchers report each
check as unresolved. The repository ignores `packages/*/bin/*-*-*/`, so no
executable is ever committed (REQ-4138).

A local path is the development install: Pi loads the package in place from a
checkout, runs no lifecycle script and tracks that checkout. The person
installing `meow-core` that way runs `node install-meow.mjs` by hand, because
the checkout ignores the platform directories the script fills.

### Bundled files

Every prompt, fragment, template and supporting file an extension or skill
loads sits inside the package that loads it, and no path leaves a package
root (REQ-4130). `meow-git`'s extension finds the `meow-scm` launcher through
the installed `@meowshed/meow-scm` package, resolving its `package.json` the
way Node resolves a package, and sets `MEOW_SCM` to that package's
`bin/meow-scm`, because the git binary runs the commit convention's check
through it. Where that package isn't installed, it sets nothing. Where a
file is missing, the extension reports it and keeps the behaviour it can hold. `meow-flow` carries the record templates
at `templates/` and the layout at `lib/layout.toml`, the paths it uses in the
Claude Code plugin, so `paw template <kind>` reads them the same way on both
hosts. `meow-prose-gate` carries the judge's fragments at `fragments/`, where
the binary resolves them from its unit root.

### Skills

Each `plugins/<unit>/skills/<skill>/SKILL.md` is carried in the package as
`skills/<skill>/SKILL.md`, adapted in one phrasing: the package's copy names
a binary by its plain command and a supporting file by its path relative to
the skill's own directory, where the plugin's copy writes
`${CLAUDE_SKILL_DIR}/../../bin/<command>`, because Pi never sets
`${CLAUDE_SKILL_DIR}` (REQ-4132). Each extension puts its package's `bin/` on
the session's `PATH` at load, so the plain command resolves the launcher.

A skill's name is unique across the units and names the tool or the
capability it teaches, never a kind of record the method already claims. Pi
loads every unit's skills into one namespace, where two units claiming one
name keep the first and drop the rest, and a name the record tree already
uses misnames the skill against it.

Pi discloses each skill progressively, as Claude Code does: the description
sits in the system prompt, and the full instructions load on invocation.

### Hooks

Each Claude Code hook a unit ships maps to an event handler registered with
`pi.on()` (REQ-4104):

| Claude Code hook                    | Pi event              | Handler returns                                         |
| ----------------------------------- | --------------------- | ------------------------------------------------------- |
| `SessionStart`                      | `session_start`       | nothing; a notification where there is something to say |
| `UserPromptSubmit`                  | `input`               | `{ action: "continue" }`                                |
| `Stop`                              | `agent_before_settle` | one continued request, or nothing                       |
| `PreToolUse` on the model's Bash    | `tool_call`           | `{ block: true, reason }` or nothing                    |
| `PreToolUse` on Edit or Write       | `tool_call`           | `{ block: true, reason }` or nothing                    |
| `PreToolUse` on Bash, typed `!`     | `user_bash`           | a result with exit 126 and the reason, or nothing       |
| `PostToolUse`, `PostToolUseFailure` | `tool_result`         | nothing, and the result unchanged                       |

The handler runs the same launcher and subcommand the Claude Code hook runs,
with the hook's JSON on standard input, through `child_process.execFile`
(REQ-4106). Exit 0 passes the command through, and any other exit blocks it,
with the binary's standard error, or else its standard output, as the reason
the model reads. A guard that answers `ask` or `deny` prints the permission
decision as JSON, and the handler reads it: on `ask` it asks the person
through `ctx.ui.confirm`, and on `deny` it blocks. No handler re-implements a
guard's judgement, so an extension can't weaken what the tested binary holds.
`meow-prose-gate`'s handlers run `meow-prose-gate check`, `meow-flow`'s `input`
and `tool_call` handlers run `paw route-prompt` and `paw route-guard` (passing
the current turn's assistant text blocks from `ctx.sessionManager.getBranch()`),
`meow-git`'s run `commit-guard`, `push-guard` and `irreversible-guard`, and
`meow-github`'s run `governance-guard` on every bash call, as the Claude Code
hook does, and `irreversible-guard`. `meow-checks`' `tool_result` handler runs
`meow-checks revision` after each bash, edit or write call, whether it passed
or failed, because Pi runs `tool_result` for both and a failed call can still
have changed the tree.

### The reply shape

`meow-core`'s extension, and no other package's, adds the reply shape to the
system prompt guidelines, `event.systemPromptOptions.promptGuidelines`, on
every `before_agent_start` (REQ-4108). It reads the shape from its bundled
`prompts/reply-shape.md` when the extension loads, so the first request in
print mode, which fires no `session_start`, already carries it. This replaces
Claude Code's output style.

A tool that makes a nested model call passes its package's own bundled copy of
the reply shape as that call's system prompt, because a nested call runs its
own prompt and never sees the session's (REQ-4112).

### Agents

An agent definition maps to a registered tool whose nested model call stands
in for the subagent. The prose reviewer maps to `meow-prose-review`, which
`meow-prose` registers, and inlines the writing standard and its English
patterns, read at load from the package's own `skills/writing/` (REQ-4618).
The researcher maps to `meow-research`, which `meow-flow` registers, and
drafts a research record's body from the question and the material the step
passes, with the record template read at load from `templates/research.md`
(REQ-3526). The session then writes the artifact, checks it and stops at the
gate, as the specification of the chain states for the research step. A nested
call reads no file and holds no skill, so what it reviews or drafts against
travels in its messages.

Both run on the cheap tier: haiku on Claude Code, and on Pi the model the
`MEOW_NESTED_MODEL` environment variable names, or else glm 5.3 flash. Where
that model fails, the call tries the Claude models next, then the session's
model, then the rest, and skips each model that fails.

No router agent exists: the session routes each request under the
`meow-flow:route` skill.

### Commands

`meow-flow`'s extension registers a command for each of the six steps the
specification of the chain names, and for each driver. The six steps share the
method skill, because
the unit ships no skill per step:

| Command                   | Loads skill               |
| ------------------------- | ------------------------- |
| `/meow-flow:research`     | `skills/method/SKILL.md`  |
| `/meow-flow:requirements` | `skills/method/SKILL.md`  |
| `/meow-flow:design`       | `skills/method/SKILL.md`  |
| `/meow-flow:spec`         | `skills/method/SKILL.md`  |
| `/meow-flow:implement`    | `skills/method/SKILL.md`  |
| `/meow-flow:review`       | `skills/method/SKILL.md`  |
| `/meow-flow:run`          | `skills/run/SKILL.md`     |
| `/meow-flow:init`         | `skills/init/SKILL.md`    |
| `/meow-flow:onboard`      | `skills/onboard/SKILL.md` |
| `/meow-flow:upgrade`      | `skills/upgrade/SKILL.md` |
| `/meow-flow:reset`        | `skills/reset/SKILL.md`   |

Each handler sends the skill file's text and the command's arguments into the
session as a user message, because a notification reaches only the person
and never the model. `meow-flow`'s `session_start` handler runs
`paw status --waiting` and shows what it prints as a notification.

### The loop command

`meow-loop`'s extension registers `/meow-loop:run` (REQ-4616). The command
starts the run through the runner's `prompt` subcommand and sends the
`additionalContext` the subcommand returns into the session as a user
message. Every other submitted input reaches the same subcommand, so the
person's next prompt ends an active run `cancelled`, as the
`UserPromptSubmit` hook does on Claude Code. At the settle boundary the
extension runs the runner's `stop` subcommand and, when it answers `block`
with the frozen prompt, appends that prompt as one message and continues the
session once. An answer that reports an ending or an unresolved state
continues nothing, and a turn the person aborted continues nothing, so it
reads as an interrupted run. The runner decides every ending from the record,
so the bounds stay outside the model. The extension's `tool_call` and
`user_bash` handlers run the runner's `guard` subcommand on Bash, Edit and
Write.

### Synchronising derived package assets

`tools/sync_packages.py` derives every shared Pi package copy from `plugins/`
on `--write` and verifies zero drift on `--check` in the repository gate
(REQ-4630): `skills/` (applying the host skill transformation and skipping
skills replaced by `registerCommand`), `templates/`, `fragments/`,
`lib/layout.toml`, `prompts/reply-shape.md`, `lib/models.mjs`, and the
`version` and `description` fields of each `package.json`. Hand-written Pi
adapters (`extensions/*.ts`, `install-meow.mjs`, host-specific `README.md`
sections and Pi-specific `package.json` keys) are preserved untouched.

### Publishing

A unit's tag runs the Pi release for that unit alone, beside the Claude Code
release, as the specification of the native tool states. The
release takes the paw executables from the latest successful Rust Tool run on
the trunk and never builds, places them in `meow-core`'s `bin/<target>/`, and
publishes the unit's package to npm with provenance, skipping a version npm
already holds. Started by hand with `publish` set, it publishes every package
whose version npm doesn't hold yet. Each published package also gets a GitHub
release tagged `<unit>-pi-v<version>`, holding the package's files without the
platform directories and attested as SPC-1080 states; these archives are the
record of what shipped, and npm is the install source.

The release publishes through npm's trusted publishing, so no npm token is
stored in the repository. npm's exit status decides each publish, with no pipe
between it and the step.

### Handler order

Pi runs handlers in the order the settings' `packages` list loads the
packages, and a blocking handler stops the later ones. `@meowshed/meow-prose-gate`
runs before `@meowshed/meow-git`, so a message the prose gate blocks never
reaches the commit convention check, and both pages say to list them in that
order (REQ-4126).

## Failure paths

| Condition                                             | What happens                                                                                       |
| ----------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| No paw executable for a launcher                      | The launcher reports each check as unresolved and exits 3, and `paw status --waiting` says nothing |
| The installer's download fails                        | It warns and exits 0, and the launchers answer as for a missing executable                         |
| The platform is not macOS, Linux or Windows           | The installer warns, downloads nothing and exits 0                                                 |
| `codesign` is missing on macOS                        | The installer warns that the binary may not run                                                    |
| A bundled prompt is missing                           | The extension notifies the session and carries on with what it can hold                            |
| A nested call's files or model registry aren't loaded | The tool answers that the reviewer or researcher is unavailable, naming what is missing            |
| No model answers a nested call                        | The tool answers with the last model's failure, naming the model, and raises nothing               |
| A skill file a command loads is missing               | The command notifies the session, naming the file, and loads nothing                               |
| The governance guard asks and no person can answer    | The command is denied, because a governance change nobody approved is what the guard prevents      |
| No successful Rust Tool run on the trunk              | The Pi release fails, naming the workflow to run first                                             |
| A package names no trusted publisher on npm           | The other packages still publish, and the step fails naming the command that adds the publisher    |
| A package has never been published                    | The step fails naming it, because its first version is published by hand                           |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

States how the harness ships as Pi packages and how each Claude Code component maps to its Pi analogue.

### What it depends on

Every package with a launcher depends on `meow-core`, which carries the paw executable, and every package depends on the host packages Pi supplies as peers.

### What depends on it

unanswered

### Where its data lives

Under `packages/` in this repository; an installed package lives where Pi installs it.

### What crosses a trust boundary

Extension hooks receive untrusted user prompts, tool inputs and session transcripts and pass JSON on stdin to the local `paw` binary; nested model calls (`meow-research`, `meow-prose-review`) send gathered repository material to the configured model provider; and git-source installs fetch release binaries from GitHub Releases over HTTPS with SHA-256 verification.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

As npm packages, one for each unit, published from `packages/` by the Pi release.
