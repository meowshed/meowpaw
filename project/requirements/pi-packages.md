---
artifact: requirements
topic: pi-packages
revised: 2026-12-01
---

# The Pi packages

## REQ-4100

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1300

Every unit the marketplace lists MUST ship as a Pi package under the
`@meowshed` scope, carrying that unit's skills, launcher, extension and
supporting files and declaring its resources under the `pi` key of its
`package.json`.

Pi installs and loads packages, not plugins, and one package per unit keeps
the layers' dependency direction and lets a repository install only what it
needs, as the Claude Code marketplace does.

## REQ-4104

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1300

Each Claude Code hook a unit ships MUST map to a Pi event handler registered
with `pi.on()` that has the same effect, blocking, feedback or pass-through:
`SessionStart` to `session_start`, `PreToolUse` on any tool the model calls,
Bash included, to `tool_call`, `PreToolUse` on Bash also to `user_bash` for a
command the person types with `!`, and `PostToolUse` to `tool_result`.

Amended by ADR-4990: maps `PreToolUse` on the model's Bash to `tool_call`, because Pi's `user_bash` fires only for a command the person types.

## REQ-4106

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1300

Where a Claude Code hook runs a native binary, the Pi event handler MUST run
the same binary with the same arguments and read its result as the hook
does: exit 0 passes through, exit 2 is feedback to the model, and any other
non-zero exit with output blocks.

The native binaries are tested, and a second implementation in the
extension would duplicate that logic and drift from it.

## REQ-4108

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1300
- replaces: [REQ-4134]

The `@meowshed/meow-core` extension, and no other package's extension, MUST
add the reply shape to the system prompt guidelines from its
`before_agent_start` handler.

Pi has no output-style mechanism, and a shape every layer injected would
charge the same rules to the context once for each layer installed.

## REQ-4112

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1300

A Pi tool that makes a nested model call MUST pass the reply shape as that
call's system prompt, from a copy bundled in its own package.

A nested call runs its own system prompt and never sees the session's, so
without the shape a dispatched agent answers in whatever shape it likes.

Amended by ADR-4990: carries the reply shape as the nested call's system prompt, where the Pi packages pass it, in place of the call's messages.

## REQ-4114

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1300

Each Pi package MUST declare `@earendil-works/pi-coding-agent` and the other
host packages Pi supplies, `@earendil-works/pi-ai`,
`@earendil-works/pi-agent-core`, `@earendil-works/pi-tui` and `typebox`, in
`peerDependencies` with a `"*"` range and never in `dependencies`.

A copy installed under the package's own `node_modules` duplicates classes
and registries, and Pi reports it as a warning.

## REQ-4126

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1300

Where a Pi extension must run its handler for an event before another
extension's, its package MUST declare that order in its documentation, as the
order of the settings' `packages` list.

Pi runs handlers in extension load and registration order and offers no
other mechanism, and a blocking handler stops the later ones, so the prose
gate has to run before the commit guard: a message that fails the prose gate
must not reach the convention check.

Amended by ADR-4990: names the settings' `packages` list, because a `package.json` orders only its own extensions and Pi offers no key that orders another package.

## REQ-4130

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1300

A Pi package MUST carry inside its own directory every prompt, fragment,
template and supporting file its extension or skills load at runtime, and
resolve no path outside the package root.

A package that reads a checkout's `plugins/` directory runs on empty strings
wherever it is installed. Where a file the package owns is missing, its
extension reports the file and keeps the behaviour it can hold.

## REQ-4132

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1300

A skill in a Pi package MUST name its unit's binary by its plain command
name and a supporting file by its path relative to the skill's own
directory, never through `${CLAUDE_SKILL_DIR}`.

Pi never sets that variable, so the shell answers not found. The package's
extension puts its `bin/` directory on the session's PATH at load, and
Claude Code puts a plugin's `bin/` on PATH too, so one phrasing serves both
platforms.

## REQ-4138

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1300

The repository's source control MUST ignore the platform binaries an install
script downloads into a package's `bin/` directory, so no commit carries a
binary fetched at install time.

The shell wrappers and the install script are the committed source, and a
binary fetched per machine into a committed directory is committed the first
time someone adds every change after an install.

## REQ-4142

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The continuous integration MUST build all six targets of the native tool on
Linux runners, the musl targets natively, the Windows targets through
cargo-xwin and the darwin targets through osxcross, signing every darwin
binary ad hoc before it is packed.

macOS kills an unsigned darwin binary on sight, so the build signs with
`ldid`, the installer signs again, and no person handles a signature on any
install path.

## REQ-4146

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A tag named `<unit>-v<version>` pushed from the trunk MUST release that unit
to both registries, the Claude release packing the marketplace archive and
the Pi release publishing the npm package, each skipping what its registry
already holds.

The meow-full tag names the crate, not a unit, and runs neither release.

## REQ-4148

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

A unit's version MUST name the same content on every agent platform that
ships the unit.

One number per unit across platforms makes a version a fact about the unit,
not about a registry.

Amended by ADR-4990: splits out cutting the unit's tag into REQ-4626, and never
moving a version on the npm registry into REQ-4628.

## REQ-4626

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

A unit's tag MUST be cut from the marketplace release's tree, at most once per
release.

## REQ-4628

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

A unit's release MUST NOT move a version already on the npm registry.

## REQ-4610

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The build MUST emit the shared native executable as `paw` for every
supported target, with every release archive and installer keeping that
name, including the platform extension on Windows.

The Claude Code and Pi launchers invoke the same artifact, and a released
unit whose launcher looks for `paw` in an archive named otherwise can't run
its program.

## REQ-4612

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Every unit's launcher MUST resolve the all-features `paw` executable through
the core distribution, never through its own wrapper.

Claude Code launchers use the core unit's data marker. The Pi core
extension exports its absolute executable path as `MEOWPAW_BINARY`, Pi
launchers invoke that path directly, and the `meow-flow` launcher also passes
its package layout through `MEOW_LAYOUT`.

## REQ-4614

- class: non-functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1080
- replaces: [REQ-5740]

A change to a unit's shared behaviour, skills, public contract or
user-facing documentation MUST update its Claude Code plugin and its Pi
package in the same pull request, with both manifests at the same
version.

One unit tag releases both distributions, so a side that misses the change
gives that platform's users a different unit under the same release. Adapters
specific to one host stay on that host.

Amended by ADR-4990: merges REQ-5740, which stated the same obligation.

## REQ-4616

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1300

The `meow-loop` Pi extension MUST run a run through the native subcommands
the Claude Code hooks run: its `meow-loop:run` command starts the run, every
other submitted input goes to the runner's `prompt` subcommand and so ends
the run `cancelled`, and at the settle boundary the runner's `stop`
subcommand decides whether the run continues, with the frozen prompt it
names carried into the session when it does.

The bounds stay outside the model, because the runner decides every ending
from the record.

## REQ-4618

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1300

The prose reviewer MUST map to a registered Pi tool, `meow-prose-review`,
whose nested model call inlines the writing standard read at load from the
package's own `skills/writing/` and runs on the model `MEOW_NESTED_MODEL`
names, or else on glm 5.3 flash.

A nested call reads no file and holds no skill, so the standard it reviews
against has to travel in its messages.

## REQ-4622

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A package's page MUST mirror its unit's page, held by the same check that
holds a unit's description to its copies.

## REQ-4624

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A unit's launcher, and a Pi extension that only puts that launcher on the
path, MUST be generated from one template by a program of this repository,
never written by hand for each unit.

A Pi extension that carries a host's hooks or commands stays hand-written,
because no template expresses what it adapts.

## REQ-4630

- class: non-functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: RES-0375

A deterministic tool MUST synchronise every derived Pi package copy (`skills/`,
`templates/`, `fragments/`, `lib/layout.toml`, `prompts/reply-shape.md`,
`lib/models.mjs`, and `package.json` `version` and `description`) from
`plugins/` and check for drift in the gate without touching hand-written Pi
adapters.

Manual copying across twenty-five packages drifts whenever a shared skill,
template or version changes, whereas a deterministic sync tool keeps derived
files exact while leaving Pi-specific extensions and documentation intact.
