---
id: SPC-1390
artifact: spec
status: live
revised: 2026-12-18
states: [REQ-0078, REQ-2350, REQ-2416, REQ-2420, REQ-2442, REQ-2446, REQ-2450]
---

# The Scheme pack

## Scope

This covers `meow-scheme`, the language pack for Scheme projects: `status`,
`bind` and `check`. SPC-1190 states what every language pack keeps, and this
document states only what is Scheme's. It binds stages for Racket alone, and
leaves coverage, documentation generation and every other implementation's
commands unbound, because CHICKEN's and Guile's tests are a library that runs
nothing, so no command exists to bind from what the repository committed.

## Boundary

| Surface                               | What it is                                                    |
| ------------------------------------- | ------------------------------------------------------------- |
| `plugins/meow-scheme/bin/meow-scheme` | The program: `status`, `bind` and `check`                     |
| `info.rkt`                            | The marker of a Racket collection, and its test configuration |
| A `*.egg` file                        | The marker of a CHICKEN egg                                   |
| `guix.scm`                            | The marker of a Guix package, and so of Guile                 |

The pack reads no table of its own in the profile. Its skill and README say it
is current as of Racket's documentation for `raco test`, `raco make` and `raco
fmt` as read on 2026-10-13 and CHICKEN 5's extensions chapter, none observed
running.

## Behaviour

### Detection

A directory activates the pack where git tracks an `info.rkt`, a `*.egg` file
or a `guix.scm` in it (REQ-2350, REQ-0078). A `*.scm` file alone activates
nothing, because it names Scheme and no implementation.

### The implementation

The pack decides which implementation the directory's Scheme runs on before it
binds a stage (REQ-2446): `info.rkt` marks Racket, a `*.egg` file CHICKEN and
`guix.scm` Guile. A directory with markers of two leaves every stage
unresolved with the reason `Racket and CHICKEN are all detected, so which one
evaluates the language isn't known`, naming the two it found, because a
command from the wrong implementation frequently succeeds and does something
else.

### What `status` reports

For each directory holding a marker, in this order:

1. The scope line and `marker: <file>` for each marker.
2. `implementation: <name>, from <file>`, or the `unresolved:` line naming the
   implementations found, which makes `status` exit 3.
3. For Racket, `test discovery: <info.rkt> declares test-omit-paths and
test-include-paths`, naming the keys a `(define …)` form declares, read as
   Racket so a key in a comment or a string declares nothing (REQ-2424), or `test discovery:
<info.rkt> declares none, so raco test runs every file under the
directory`, then the generated-file lines, as "Generated files" below
   states.

`status` and `bind` run without a profile.

### What `bind` prints

| Stage    | Printed as                                                                                    | When             |
| -------- | --------------------------------------------------------------------------------------------- | ---------------- |
| `format` | `# format: unbound, raco fmt has no check mode: ...`                                          | Racket           |
| `lint`   | `# lint: unbound, looked for a linter the repository committed, and Racket's tools name none` | Racket           |
| `check`  | `# check: unbound, raco make writes compiled/ beside each source`                             | Racket           |
| `test`   | `raco test --table .`                                                                         | Racket           |
| `build`  | `# build: unbound, raco make writes compiled/ beside each source`                             | Racket           |
| any      | `# <stage>: unbound, no command is bound for <name>`                                          | CHICKEN or Guile |

The pack binds Racket's tests because the repository's `info.rkt` is the tool
configuration it committed: `raco test` finds the tests there and nowhere else
(REQ-2420). It passes no `--make` and binds no `raco make`, because only those
write bytecode into the tree (REQ-2442). It binds no `raco fmt`, because `raco
fmt` prints the formatted program or rewrites the file and reports no
difference. `test` runs in the directory holding `info.rkt`, because `raco
test` searches a directory and `info.rkt` names its paths relative to it.

Racket has no machine-readable test report, so the evidence of `test` is
captured output with the table `--table` prints, and a note under the stage
says that exit 0 means every test passed, 2 a timeout and 1 another failure
(REQ-2416).

Where markers sit in several directories, each stage joins the bound commands
with `&&`, each run in its own directory, and a directory whose stage is
unbound or unresolved is a comment ending `(in <dir>)`, with the root written
`.`. The notes of every directory that bound the stage follow the joined
command, each note once however many directories carry it.

### What `check` finds

| Finding                                                                  | When                                                                     |
| ------------------------------------------------------------------------ | ------------------------------------------------------------------------ |
| `<stage> runs raco make or --make, which writes compiled/ into the tree` | A stage's command runs `raco make`, `raco test --make` or `raco test -y` |
| `<dir>: compiled/ isn't ignored`                                         | A Racket directory, and no ignore rule git reads covers `compiled/`      |
| `<dir>: compiled/ is tracked: <file>`                                    | Git tracks a file under a Racket directory's `compiled/`                 |

With no finding, `check` prints `no findings; rule groups enabled: stages that
write bytecode, the compiled/ directory` (REQ-2442, REQ-2450).

### Generated files

`status` prints, for each Racket directory, `commit: <info.rkt>, which is
project state` and `ignore: compiled/, which is bytecode written beside each
source` (REQ-2450).

### What the skill carries

The skill forbids running a command from one implementation against another's
project, reporting a zero exit status from an unidentified implementation as a
pass, running `raco make` or `raco test --make` in a stage, expecting `raco
fmt` to check, and claiming coverage outside Racket. It has the model identify
the implementation from a manifest, never from a `.scm` extension.

`reviewing.md` carries what a reviewer of Scheme checks that no command
reports. It names R7RS and the implementation's manual as the standard
(REQ-2456), and keeps what `syntax-rules` can't express, the SRFIs a file
assumes, and whether the file is a library, a module or a script.

## Failure paths

SPC-1190 lists the failures every pack shares.

| State                                            | Reported as                                            | Exit |
| ------------------------------------------------ | ------------------------------------------------------ | ---- |
| A directory holds markers of two implementations | `unresolved: Racket and CHICKEN are all detected, ...` | 3    |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Detects Scheme projects and their implementation, binds Racket's stages and checks the commands that would write bytecode into the tree.

### What it depends on

`meow-scheme` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-scheme` in its `requires.toml`.

### Where its data lives

It holds none of its own: it reads the files git tracks and the profile, and SPC-1190 states that `status`, `bind` and `check` write no file.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document and in SPC-1190.

### How it is deployed

`meow-scheme` installs as a plugin from the marketplace, `plugins/meow-scheme/`, and ships as the Pi package `packages/meow-scheme/`.
