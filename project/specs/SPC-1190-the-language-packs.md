---
id: SPC-1190
artifact: spec
status: live
revised: 2026-12-18
states:
  [
    REQ-0078,
    REQ-0082,
    REQ-0083,
    REQ-0085,
    REQ-0133,
    REQ-2332,
    REQ-2334,
    REQ-2336,
    REQ-2338,
    REQ-2340,
    REQ-2342,
    REQ-2344,
    REQ-2346,
    REQ-2348,
    REQ-2350,
    REQ-2352,
    REQ-2410,
    REQ-2412,
    REQ-2414,
    REQ-2416,
    REQ-2418,
    REQ-2420,
    REQ-2422,
    REQ-2424,
    REQ-2426,
    REQ-2428,
    REQ-2430,
    REQ-2432,
    REQ-2434,
    REQ-2436,
    REQ-2438,
    REQ-2440,
    REQ-2442,
    REQ-2446,
    REQ-2448,
    REQ-2450,
    REQ-2456,
    REQ-2458,
    REQ-2516,
  ]
---

# The language packs

## Scope

This covers what every language pack keeps, whatever its language: how it
detects the language, what its commands print and run, how it exits, and what
its skill and page carry. Each pack's own document states only what is
particular to it: its markers, any command beyond `status`, `bind` and
`check`, the commands `bind` prints, the findings `check` reports and where it
departs from a default stated here.

The runner packs, SPC-1140 and SPC-1150, keep the same boundary for a task
runner and aren't covered here. Running a bound stage is SPC-1040's, and the
profile's format, the `profile:` lines and the native tool every pack's
program runs on are SPC-1080's.

## Boundary

A language pack is a unit holding a program and a skill that tells the model
to use it:

| Surface                                     | What it is                                                        |
| ------------------------------------------- | ----------------------------------------------------------------- |
| `plugins/<pack>/bin/<pack>`                 | The program: at least `status`, `bind` and `check`                |
| `plugins/<pack>/skills/<name>/SKILL.md`     | The skill, which names the program and forbids guessing a command |
| `plugins/<pack>/skills/<name>/reviewing.md` | What a reviewer of the language needs beyond the commands         |
| `plugins/<pack>/README.md`                  | The unit's page, with its toolchain versions and generated files  |
| `.meowpaw/profile.toml`, `[stages]`         | What `check` reads; the pack never writes it                      |
| `.meowpaw/profile.toml`, `[<language>]`     | The pack's own settings, where its document names any             |

The program is a launcher for the shared native tool, which runs the pack's
feature of `crates/meow`. `status`, `bind` and `check` write no file, in the
repository or outside it, and run one program, git, to list the tracked files
and ask whether a path is ignored. A command that runs the language's tools on
purpose, such as Rust's `toolchain` or Markdown's `links`, is named in the
pack's document, and keeps any output its tool writes under the pack's
directory in the harness's state directory, outside the working tree.

Every command prints a line naming the pack and the command, such as
`meow-rust check`, and the profile's state as SPC-1080 states. Its exit status
means:

| Status | Means                                                                   |
| ------ | ----------------------------------------------------------------------- |
| 0      | The command reported what it was asked, and found nothing               |
| 1      | The command found at least one finding                                  |
| 2      | The command line was wrong                                              |
| 3      | Nothing was a finding, and something was unresolved, absent or unusable |

## Behaviour

### Detection

A pack identifies the toolchain it serves by a marker file git tracks, such as
a manifest or a lockfile, and starts none of the language's tools to decide
(REQ-0133). It activates for each directory that holds a marker, and not once
for the repository, so in a repository holding two languages each pack reports
for the directories its marker is in, and each report opens a directory with
its `scope:` line (REQ-0078). In a work tree the pack doesn't detect, every
command prints `unresolved: not a <language> repository`, with the language
named as the table below names it, and exits 3.

### The packs

| Language                  | Pack              | Marker                                                                  | Requirement        |
| ------------------------- | ----------------- | ----------------------------------------------------------------------- | ------------------ |
| Markdown                  | `meow-markdown`   | a `.markdownlint*` file, or two or more `*.md` files                    | REQ-2352           |
| Rust                      | `meow-rust`       | `Cargo.toml`                                                            | REQ-2332           |
| TypeScript and JavaScript | `meow-typescript` | `package.json`                                                          | REQ-2338           |
| Python                    | `meow-python`     | `pyproject.toml`                                                        | REQ-2336           |
| Go                        | `meow-go`         | `go.mod`                                                                | REQ-2334           |
| C#                        | `meow-csharp`     | a `.sln` or `.csproj` file                                              | REQ-2340           |
| Lua and Neovim plugins    | `meow-lua`        | a rockspec or `.luarc.json`; a `lua/` tree beside a `plugin/` directory | REQ-2342, REQ-2344 |
| Godot and GDScript        | `meow-godot`      | `project.godot`                                                         | REQ-2346           |
| Starlark                  | `meow-starlark`   | a Bazel or Buck workspace file                                          | REQ-2348           |
| Scheme                    | `meow-scheme`     | `info.rkt`, a `*.egg` file or `guix.scm`                                | REQ-2350           |

Each pack resolves the five stages for its language, each bound from what the
repository commits or left unresolved with a reason, and has a document of its
own that cites this one. Lua and Neovim plugins
share one pack, because Neovim is the host that evaluates the plugin's Lua.
`docs/README.md` lists each pack with its state, as SPC-1110 states.

### The profile

`check` reads the profile, and prints `unresolved: no profile at
.meowpaw/profile.toml` where there is none, or `unresolved: the profile
doesn't parse: <message>` where it doesn't parse, and exits 3. A pack whose
`status` or `bind` needs the profile too says so in its document.

### `bind`

`bind` prints a `[stages]` table, under a comment telling the person to paste
it into `.meowpaw/profile.toml`. It
binds each stage from the configuration the repository commits, and never from
what is installed, and prints nothing for a stage the profile already
declares. A stage it doesn't bind is a comment naming the reason: `#
<stage>: unresolved, <reason>` for one the pack can't bind, and `# <stage>:
unbound, <what the pack looked for>` for one it found nothing to bind. A note
under a stage, such as what its evidence is, is a comment too. Where the
marker sits in several directories, the pack's document states what `bind`
prints.

### `check`

`check` reads each stage's command in the profile. For each tool whose meaning
depends on settings more than on its command line, it reads those settings from
where the tool reads them, and reports each one that is absent, ignored or
overridden in silence as a finding naming the file or the setting (REQ-2434).
A setting the pack's own table declares is read from that table. With no
finding, it prints `no findings` and names what it checked.

### A result from outside the repository

A result caused by a source outside the repository, such as a site that is
down, a refused connection or a throttled request, is printed as
`unreachable`, with the tool's own words, and is never a finding (REQ-2438). A
tool that rejected its own configuration or read no input is printed as `tool
broken`, and one not on `PATH` as `tool absent`. Output the pack can't parse is
`tool broken`, never a pass, and a result the pack can't classify is
`unresolved`. A command exits 1 where any result is a finding, and lists what
was unreachable apart from the findings; it exits 3 where nothing is a finding
and anything is unreachable, unresolved, absent or broken.

### What a pack runs

A pack runs what the repository configured, and nothing it chose:

- Where several tools serve one stage in the ecosystem, it binds the stage to
  the one the repository configured, and never picks between them (REQ-2420).
  Where the repository configures more than one, it binds the first its
  document lists and names the others under the stage.
- It turns on no lint group, strictness setting or analysis level the
  repository didn't ask for, and leaves a stage unresolved, naming the group,
  where the only command would (REQ-2422).
- Where the project declares an environment or a package manager, it runs
  each tool through it, and never through whatever the shell finds first
  (REQ-2426).
- Where the repository pins a toolchain version, it runs the stages under that
  version, and reports a difference between it and the installed one as
  `unresolved: <tool> <pinned> pinned, <installed> installed` (REQ-2428).
- Where a host evaluates the language or the language has several
  implementations, it detects which one applies before it binds, prints every
  stage unresolved until it has, naming what it didn't find or each one it
  found, and exits 3 (REQ-2446).
- Where a build step has a prerequisite another form of the step performs
  implicitly, it performs the prerequisite explicitly (REQ-2448).

### What a pack reports it didn't check

- Where the bound tool covers less than the ecosystem's default, the pack
  runs the rest as well, or names under the stage what nothing checks now
  (REQ-2410).
- Where the language runs the examples in its documentation as tests, `test`
  runs them, and a runner that leaves them out never binds: the stage is
  unresolved naming them (REQ-2412).
- Where the language ships a detector for the defect class its programs most
  often have, such as a race detector, `test` turns it on, and a repository
  that turns it off records that in the profile's table for the language
  (REQ-2414).
- A report of a clean stage names the rule groups or analyses enabled, and
  where the tool hides findings below a level by default, the level it ran at
  (REQ-2432).
- A supply-chain check states whether it covers transitive dependencies and
  whether it reports a dependency's presence or its reachability (REQ-2436).

### What a pack never changes

- No pack command and no stage `bind` prints applies a fix, so a fix its tool
  marks unsafe is never applied (REQ-2430), and a suggestion to use a newer
  language feature stays a finding the check reports (REQ-2440).
- A stage leaves no file in the working tree: where the tool writes output
  there by default, the pack points it at a directory outside the tree, one
  for each working tree (REQ-2442).
- No pack writes or amends a tool's configuration in the repository it works
  in, and each skill forbids the model to write one (REQ-0082).

### What a pack keeps

- Where the ecosystem has a machine-readable report format for a stage, the
  pack collects the result in it, and where none exists it says the evidence
  is captured output (REQ-2416).
- Where a stage's tool deletes files unless the run asks for them, the pack
  asks for them and names where it kept them (REQ-2418).
- A pack reads a tool's configuration as structured data, parsing its TOML,
  JSON, YAML, INI or XML as the tool does, and never searches its text, because
  a name in a comment or a value configures nothing. A configuration that is
  code, such as a JavaScript file, is reported unresolved, because only
  running it shows what it sets (REQ-2424).
- Its page has a section headed `Generated files` stating which of the
  ecosystem's generated files are project state to commit and which are cache
  to ignore, and a test in `crates/meow/src/pack.rs` fails a language pack
  whose page lacks it (REQ-2450).

### The skill and the versions

The skill tells the model to run the program and never to guess a command. A supporting file beside it, `reviewing.md`, carries what a reviewer of the
language needs that no command reports, and the skill loads that file when the
language is reviewed, not on every turn (REQ-0083). Its first rule names the
official guides of the language as the standard a reviewer holds code to, and
it restates none of their guidance (REQ-2456). A rule removed from it because a
model already knows the guidance is removed only after a review run on Sonnet 5
and Opus 5.5 still reports the defect it targeted (REQ-2458). It carries no
text copied from a third-party rule set, and cites the source of each rule it
paraphrases from one (REQ-2516). The skill names the tool
versions the pack was observed against, and the README states the versions of
the toolchain the pack is current as of, because a tool's defaults change under
the same command name (REQ-0085). The skill is knowledge the model loads, so
it is hidden from a person as the specification of how the harness writes a
prompt states for such a skill.

## Failure paths

| State                                   | Reported as                                                 | Exit |
| --------------------------------------- | ----------------------------------------------------------- | ---- |
| The language isn't detected             | `unresolved: not a <language> repository`                   | 3    |
| `check` finds no profile                | `unresolved: no profile at .meowpaw/profile.toml`           | 3    |
| The profile doesn't parse               | `unresolved: the profile doesn't parse: <message>`          | 3    |
| A tool the command runs isn't on `PATH` | `tool absent: <tool>`                                       | 3    |
| A tool exits on its own configuration   | `tool broken: <tool> ...`                                   | 3    |
| A tool prints output of another shape   | `tool broken: <tool> printed <first line>`                  | 3    |
| The language's host isn't known         | each stage `# <stage>: unresolved, <reason>`                | 3    |
| The pinned toolchain isn't installed    | `unresolved: <tool> <pinned> pinned, <installed> installed` | 3    |
| An unknown argument                     | the usage line                                              | 2    |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

States what every language pack keeps: how it detects the language, what it runs and prints, and how it exits.

### What it depends on

Each language pack lists `meow-core` in its `requires.toml`, and no other unit.

### What depends on it

No unit lists a language pack in its `requires.toml`.

### Where its data lives

It holds none of its own: `status`, `bind` and `check` write no file, and a command that runs a tool keeps that tool's output in the harness's state directory.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

Each language pack installs as its own plugin from the marketplace, `plugins/<pack>/`, and ships as its own Pi package, `packages/<pack>/`.
