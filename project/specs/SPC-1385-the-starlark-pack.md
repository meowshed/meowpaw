---
id: SPC-1385
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-0078,
    REQ-2348,
    REQ-2416,
    REQ-2420,
    REQ-2422,
    REQ-2442,
    REQ-2446,
    REQ-2450,
  ]
---

# The Starlark pack

## Scope

This covers `meow-starlark`, the language pack for Starlark in a Bazel or Buck
workspace: `status`, `bind` and `check`. SPC-1190 states what every language
pack keeps, and this document states only what is Starlark's. It leaves
`buildozer`, a pinned Bazel version, and any Buck2 build or test unbound,
because Buck2 writes `buck-out` into the tree and documents no flag that moves
it.

## Boundary

| Surface                                                      | What it is                                                 |
| ------------------------------------------------------------ | ---------------------------------------------------------- |
| `plugins/meow-starlark/bin/meow-starlark`                    | The program: `status`, `bind` and `check`                  |
| `MODULE.bazel`, `REPO.bazel`, `WORKSPACE`, `WORKSPACE.bazel` | The markers of a Bazel workspace                           |
| `.buckconfig`                                                | The marker of a Buck project                               |
| `.buildifier.json`                                           | buildifier's configuration, read in the marker's directory |

The pack reads no table of its own in the profile. Its skill and README say it
is current as of buildifier's README and source and Bazel's documentation as
read on 2026-10-13, none observed running.

## Behaviour

### Detection

A directory activates the pack where git tracks a Bazel marker or a
`.buckconfig` in it (REQ-2348, REQ-0078).

### The build system

The pack decides which build system evaluates the directory's Starlark before
it binds a stage (REQ-2446). A Bazel marker makes it Bazel, and a
`.buckconfig` makes it Buck. A directory with both leaves every stage
unresolved with the reason `Bazel and Buck are all detected, so which one
evaluates the language isn't known`, because a file that formats cleanly may
call a function its build system doesn't have.

### What `status` reports

For each directory holding a marker, in this order:

1. The scope line and `marker: <file>` for each marker.
2. `build system: <Bazel or Buck>, from <file>`, or `unresolved: Bazel and
Buck are all detected, ...`, which makes `status` exit 3.
3. `build tool: <file>: buildifier` where git tracks a `.buildifier.json` in
   the directory.

After every directory, it prints the generated-file lines once, as "Generated
files" below states. `status` and `bind` run without a profile.

### What `bind` prints

| Stage    | Printed as                                                                   | When                                            |
| -------- | ---------------------------------------------------------------------------- | ----------------------------------------------- |
| `format` | `buildifier --mode=check -r .`                                               | A `.buildifier.json` in the directory           |
| `lint`   | `buildifier --mode=check --lint=warn -r .`                                   | A `.buildifier.json` whose `lint` key is `warn` |
| `check`  | `# check: unresolved, Starlark has no static types`                          | Always                                          |
| `test`   | `bazel test --symlink_prefix=/ --build_event_json_file=<out>/bep.json //...` | A Bazel workspace                               |
| `build`  | `bazel build --symlink_prefix=/ //...`                                       | A Bazel workspace                               |
| `test`   | `# test: unbound, Buck2 writes buck-out at the project's root ...`           | A Buck project                                  |
| `build`  | `# build: unbound, Buck2 writes buck-out at the project's root ...`          | A Buck project                                  |
| any      | `# <stage>: unbound, looked for ...`                                         | No row above applies                            |

The pack binds buildifier only where the repository committed its
configuration, and binds neither `buildozer` nor any tool the repository
didn't configure (REQ-2420). `lint` turns on buildifier's warnings only where
`.buildifier.json` sets `lint` to `warn`, because the repository then asked
for them (REQ-2422).

Every buildifier command passes `--mode=check`, because buildifier's default
mode rewrites the files it checks, and none passes `--format`, because
buildifier then exits 0 whatever it found. The evidence of `format` and `lint`
is captured output, and a note under each says that exit 4 means a file needs
reformatting or a lint warning was found (REQ-2416).

Every Bazel command passes `--symlink_prefix=/`, because the convenience
symlinks are the only output Bazel writes into the workspace (REQ-2442).
`test` asks for the build event protocol as JSON in `<out>/bep.json`, the
ecosystem's machine-readable report, and a note under it says so and that a
workspace with no test target makes `bazel test` exit 4 (REQ-2416). `<out>` is
`${MEOWPAW_STATE_DIR:-${XDG_STATE_HOME:-$HOME/.local/state}/meowpaw}/packs/meow-starlark/$(git rev-parse --show-toplevel)/<dir>`, one for each work tree,
with the root written `root`, made with `mkdir -p` before the run.

Where markers sit in several directories, each stage joins the bound commands
with `&&`, each run in its own directory, and a directory whose stage is
unbound or unresolved is a comment ending `(in <dir>)`, with the root written
`.`. The notes of every directory that bound the stage follow the joined
command, each note once however many directories carry it.

### What `check` finds

| Finding                                                                         | When                                                                                                                                                                                                                     |
| ------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `<stage> runs buildifier with --format; its exit status is 0 whatever it finds` | A stage's command runs `buildifier` with `--format` or `-format`                                                                                                                                                         |
| `<stage> runs buildifier without --mode=check, which rewrites the files`        | A stage's command runs `buildifier` and names no `--mode=check`                                                                                                                                                          |
| `<stage> runs bazel without --symlink_prefix=/`                                 | A stage's command runs `bazel build` or `bazel test` without it                                                                                                                                                          |
| `<dir>: bazel-* symlinks aren't ignored: <links>`                               | A Bazel workspace, a stage running `bazel` without the prefix, and a link among `bazel-bin`, `bazel-out`, `bazel-testlogs` and `bazel-<the workspace directory's name>` that no ignore rule covers, each such link named |
| `<dir>: buck-out/ isn't ignored`                                                | A Buck project, and no ignore rule git reads covers `buck-out`                                                                                                                                                           |

With no finding, `check` prints `no findings; rule groups enabled:
buildifier's mode and exit status, Bazel's symlinks, Buck's output directory`
(REQ-2442, REQ-2416).

### Generated files

`status` prints `commit: the workspace markers and .buildifier.json, which are
project state` and `ignore: bazel-*, which are Bazel's convenience symlinks,
and buck-out/, which is Buck's output`, because the symlinks and `buck-out`
are the only output either system writes into the tree (REQ-2450).

### What the skill carries

The skill forbids asking buildifier for `--format=json` in a stage, running
buildifier without `--mode=check`, running Bazel without
`--symlink_prefix=/`, treating every `.star` file as Bazel's and claiming a
type check. It has the model change a `BUILD` file through `buildozer` and
verify the result, and only when the person asks.

`reviewing.md` carries what a reviewer of Starlark checks that no command
reports: a module-level value mutated after load, recursion, a read of a
clock, file system or environment, the build system that evaluates the file,
each `load()` against that build system, whether a macro should have been a
rule, and a Python-shaped file read as Starlark.

## Failure paths

SPC-1190 lists the failures every pack shares.

| State                                            | Reported as                                           | Exit |
| ------------------------------------------------ | ----------------------------------------------------- | ---- |
| A directory holds both a Bazel and a Buck marker | `unresolved: Bazel and Buck are all detected, so ...` | 3    |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Detects Starlark in a Bazel or Buck workspace, binds its stages and checks the commands that would write into the tree or pass whatever they find.

### What it depends on

`meow-starlark` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-starlark` in its `requires.toml`.

### Where its data lives

It holds none of its own: it reads the files git tracks and the profile, and SPC-1190 states that `status`, `bind` and `check` write no file.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document and in SPC-1190.

### How it is deployed

`meow-starlark` installs as a plugin from the marketplace, `plugins/meow-starlark/`, and ships as the Pi package `packages/meow-starlark/`.
