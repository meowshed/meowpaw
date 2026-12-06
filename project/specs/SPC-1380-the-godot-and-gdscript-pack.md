---
id: SPC-1380
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-0078,
    REQ-2346,
    REQ-2416,
    REQ-2420,
    REQ-2428,
    REQ-2442,
    REQ-2446,
    REQ-2448,
    REQ-2450,
  ]
---

# The Godot and GDScript pack

## Scope

This covers `meow-godot`, the language pack for Godot projects and their
GDScript: `status`, `bind`, `check` and `toolchain`. SPC-1190 states what
every language pack keeps, and this document states only what is Godot's. The
pack binds GUT alone for tests, and leaves GdUnit4, `gdradon` and a
GDExtension's native build unbound.

## Boundary

| Surface                                      | What it is                                                 |
| -------------------------------------------- | ---------------------------------------------------------- |
| `plugins/meow-godot/bin/meow-godot`          | The program: `status`, `bind`, `check` and `toolchain`     |
| Each tracked `project.godot`                 | The marker, and where the engine version is read           |
| `gdformatrc`, `gdlintrc` and `.gdlintrc`     | gdtoolkit's configuration, read in the project's directory |
| `.gutconfig.json`, `addons/gut/gut_cmdln.gd` | GUT's configuration and the script that runs it            |
| `export_presets.cfg`                         | The export presets `build` reads, on Godot 4.1 or later    |

The pack reads no table of its own in the profile. Its skill and README say it
is current as of Godot 4.7 and gdtoolkit 4.x as read in September 2026, and
GUT's and Godot's command lines as read on 2026-10-13, none observed running.

## Behaviour

### Detection

A directory activates the pack where git tracks a `project.godot` in it
(REQ-2346, REQ-0078).

### The engine version

The pack reads the engine version from the first entry of `config/features` in
the `[application]` section of `project.godot`, and from no other section
(REQ-2424), such as `4.3` in
`config/features=PackedStringArray("4.3", "Forward Plus")`, before it binds
any stage (REQ-2446). An entry naming the major version alone, such as `4`,
names that major version, and the pack then treats the minor as 0, so a
behaviour a later minor brought, such as the `*.uid` files of 4.4, is never
assumed. `config_version` names the project file's format and is never read as
the engine's version. A project file that names no version
leaves every stage of its directory unresolved with the reason `Godot engine
version not detected: <file> names none in config/features`, because a Godot
3 command line run against a Godot 4 project, or the reverse, fails for a
reason that looks like the project's.

### What `status` reports

For each directory holding a `project.godot`, in this order:

1. The scope line and `marker: <file>`.
2. `engine: Godot <version>, from <file>`, or `unresolved: Godot engine
version not detected: <file> names none in config/features`, which makes
   `status` exit 3.
3. `tool: <file>: <tool>` for each of `gdformatrc` (gdformat), `gdlintrc` or
   `.gdlintrc` (gdlint), `.gutconfig.json` (GUT) and `export_presets.cfg` (the
   export presets) git tracks in the directory.
4. The generated-file lines, as "Generated files" below states.

`status` and `bind` run without a profile.

### What `toolchain` reports

`toolchain` compares the engine version each project file names with the
installed engine's, and is the one command of the pack that starts the engine
(REQ-2428). It runs `godot --version` in each project's directory, reads the
numbers before the first word, `4.3` in `4.3.stable.official.77dcf97d8`, and
compares them cut to as many numbers as the project names, so `4` is met by
any 4.x. It prints `toolchain: godot <version>, pinned in <file> and
installed` or `unresolved: godot <version> pinned, <installed> installed`, or
`tool absent: godot` where no `godot` is on `PATH`, and a project naming no
version prints its `unresolved: Godot engine version not detected` line. It
exits 3 where a version isn't met or named.

### What `bind` prints

| Stage    | Printed as                                                                              | When                                                                                     |
| -------- | --------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `format` | `gdformat --check .`                                                                    | A `gdformatrc` in the directory                                                          |
| `lint`   | `gdlint .`                                                                              | A `gdlintrc` or `.gdlintrc` in the directory                                             |
| `check`  | `# check: unbound, godot --check-only parses the one script --script names, ...`        | Always                                                                                   |
| `test`   | the import, then `godot --headless --path <dir> -s addons/gut/gut_cmdln.gd -gexit ...`  | A `.gutconfig.json` and a tracked `addons/gut/gut_cmdln.gd` in the directory, on Godot 4 |
| `build`  | the import, then `godot --headless --path <dir> --export-release <preset> <out>/<file>` | A preset with an `export_path` in `export_presets.cfg`, on Godot 4.1 or later            |
| any      | `# <stage>: unbound, looked for <files>`                                                | No row above applies                                                                     |

gdformat and gdlint run in the project's directory, and the engine is given
`--path <dir>`. The pack binds gdtoolkit only where its configuration file is
committed, and GUT only where `.gutconfig.json` is, because neither ships with
the engine and the repository chooses each (REQ-2420). gdtoolkit's
documentation doesn't say where it searches for its files, so the pack looks
in the directory it binds for. A `.gutconfig.json` without a tracked
`addons/gut/gut_cmdln.gd` leaves `test` unbound naming the missing script,
because the run needs it.

`test` and `build` run `godot --headless --path <dir> --import` first, because
`--export-release` imports nothing and a headless test run loads scenes a clean
checkout never imported (REQ-2448). `test` asks GUT for JUnit XML with
`-gjunit_xml_file=<out>/junit.xml`, and a note under it says so (REQ-2416).
`build` exports the first preset with an `export_path` to `<out>/<file>`, where
`<file>` is the last component of that path, and a note names each other
preset. `<out>` is
`${MEOWPAW_STATE_DIR:-${XDG_STATE_HOME:-$HOME/.local/state}/meowpaw}/packs/meow-godot/$(git rev-parse --show-toplevel)/<dir>`, one for each work tree, with
the root written `root`, made with `mkdir -p` before the run, because the
engine needs the directory to exist and the tree has to stay as it was
(REQ-2442).

On an engine older than 4.1, `build` stays unbound naming the credentials an
older `export_presets.cfg` may hold, and the pack doesn't read that file. On an
engine older than 4, `test` and `build` are unresolved, because the pack binds
Godot 4's command line alone.

The engine writes its cache, `.godot/`, in the project's directory, and no
documented flag moves it, so the pack keeps it ignored through `check` in
place of moving it (REQ-2442).

Where markers sit in several directories, each stage joins the bound commands
with `&&`, each run in its own directory, and a directory whose stage is
unbound or unresolved is a comment ending `(in <dir>)`, with the root written
`.`. The notes of every directory that bound the stage follow the joined
command, each note once however many directories carry it.

### What `check` finds

| Finding                                                                           | When                                                               |
| --------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| `<dir>: .godot/ isn't ignored`                                                    | No ignore rule git reads covers the engine's cache                 |
| `<dir>: .godot/ is tracked: <file>`                                               | Git tracks a file under the cache                                  |
| `<dir>: *.import files are ignored`                                               | An ignore rule covers the import files, which are project state    |
| `<dir>: *.uid files are ignored`                                                  | On Godot 4.4 or later, an ignore rule covers the identifier files  |
| `<dir>: export_presets.cfg is tracked, and Godot <version> may store credentials` | The engine is older than 4.1 and git tracks its presets            |
| `<stage> exports with --export-release and imports nothing first`                 | A stage's command runs `--export-release` with no `--import` in it |

With no finding, `check` prints `no findings; rule groups enabled: the cache
and identifier files, an import before each export` (REQ-2450, REQ-2448).

### Generated files

`status` prints, for each directory, `commit: *.import and *.uid, which are
project state`, the `*.uid` part from Godot 4.4 on, and `ignore: .godot/,
which is the engine's cache` (REQ-2450). Ignoring the identifier files breaks
every collaborator's scene links while it works for the author.

### What the skill carries

The skill forbids reading or printing `export_presets.cfg` on an engine older
than 4.1, mixing gdtoolkit's 3.x and 4.x lines, reporting an untyped script as
clean, and leaving `.godot/` unignored or the `.uid` files ignored. It has the
model run the import before an export or a headless test run, and report a
missing engine or missing export templates as an environment failure.

`reviewing.md` carries what a reviewer of GDScript and scenes checks that no
command reports: static typing, node lifetime, who owns a signal connection,
scene ownership and instancing, what `@export` lets the inspector set, the
scene tree touched from another thread, resources as shared state, shaders,
`.tscn` changes read as a diff, and a GDExtension's second toolchain.

## Failure paths

SPC-1190 lists the failures every pack shares.

| State                                  | Reported as                                                               | Exit |
| -------------------------------------- | ------------------------------------------------------------------------- | ---- |
| A project file names no engine version | `unresolved: Godot engine version not detected: <file> names none in ...` | 3    |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Detects Godot projects and the GDScript in them, binds their stages and checks their generated files.

### What it depends on

`meow-godot` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-godot` in its `requires.toml`.

### Where its data lives

It holds none of its own: it reads the files git tracks and the profile, and SPC-1190 states that `status`, `bind` and `check` write no file. `toolchain` writes none either.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document and in SPC-1190.

### How it is deployed

`meow-godot` installs as a plugin from the marketplace, `plugins/meow-godot/`, and ships as the Pi package `packages/meow-godot/`.
