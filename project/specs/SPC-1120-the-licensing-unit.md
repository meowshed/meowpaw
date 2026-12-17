---
id: SPC-1120
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-1008,
    REQ-1016,
    REQ-1020,
    REQ-1022,
    REQ-3058,
    REQ-3060,
    REQ-3062,
    REQ-3064,
    REQ-3066,
    REQ-3238,
    REQ-3236,
    REQ-3068,
    REQ-3070,
  ]
---

# The licensing unit

## Scope

This covers `meow-licence`, the unit that applies the licence header a
repository declares and checks that every file the repository tracks is covered
by a licensing declaration. It states where a repository declares its
licensing, what the skill does, what the program checks, and how each failure
reads.

It leaves the attribution ban to SPC-1050, which `meow-scm` implements, and
states only that a copyright line passes it. It leaves build provenance to the
release.

## Boundary

| Surface                                       | What it is                                                       |
| --------------------------------------------- | ---------------------------------------------------------------- |
| `REUSE.toml` at the repository's root         | A bulk declaration: annotations naming paths and their licensing |
| `.meowpaw/profile.toml`, `[licence]`          | The header's lines the skill writes                              |
| `LICENSES/<identifier>.txt`                   | A licence's text, where the repository keeps that directory      |
| `plugins/meow-licence/skills/header/SKILL.md` | The skill that adds the declared header to a new file            |
| `plugins/meow-licence/bin/meow-licence`       | The program: `check`                                             |
| `plugins/meow-licence/README.md`              | The unit's page                                                  |

## Behaviour

### Where a repository declares its licensing

A repository declares its licensing in any of three ways, and can combine them
(REQ-1016). The first is `REUSE.toml` at its root: each `[[annotations]]` table
names `path`, a glob or a list of globs relative to the root, with
`SPDX-FileCopyrightText` and `SPDX-License-Identifier`. The second is a
`[licence]` table in `.meowpaw/profile.toml`, listing the lines of the header
the skill writes:

```toml
[licence]
header = [
  "SPDX-FileCopyrightText: 2026 A Person <a@example.org>",
  "SPDX-License-Identifier: Apache-2.0",
]
```

The third is headers the files already carry. A header is an
`SPDX-FileCopyrightText` line and an `SPDX-License-Identifier` line within a
file's first 20 lines (read with a 64 KiB cap so large tracked files are never
loaded into memory), in whatever comment form the file's format permits. A file
that can't carry a comment is covered by an annotation, or by a file beside it
named `<file>.license` that carries the header. `REUSE.toml` annotations honour
`precedence` (`closest`, `aggregate`, `toml`, `override`), combining file
headers and annotations under `aggregate` and ignoring overridden file headers
when collecting identifiers in use. A licence text is the licence itself and
needs no declaration. A licence text is any file in `LICENSES/`, and any file named
`LICENSE`, `LICENCE` or `COPYING`, in any case and optionally followed by `-`
and a suffix, with no extension or one of `txt`, `md`, `rst` or `html`.
`REUSE.toml` and a `.license` file are declarations themselves, and need none
either. Prose can be declared in bulk,
and the declaration states its cost beside it: a document lifted out of the
repository carries no licensing (REQ-3060).

### The skill

`meow-licence:header` loads before Claude Code creates a file in a repository
that declares licensing. It adds the declared header to the new file in the
comment form the file's format permits, a document included (REQ-1008,
REQ-1020). For a file that can't carry a comment, it writes the header to a
`<file>.license` beside it. It writes the lines `[licence]` declares, and
where the profile declares none, it copies the header the repository's own
files carry (REQ-3066, REQ-3238, REQ-3236). It skips a file an annotation already covers. It never rewrites,
reflows or moves a header a file already carries (REQ-3068). Where the
repository declares nothing, it writes nothing, says so, and never chooses a
licence (REQ-3066, REQ-3238, REQ-3236). After creating files, it runs `meow-licence check` and
reports what the check printed.

### The check

`meow-licence check` reads the regular files git tracks under the repository's
root (excluding gitlink submodule entries of mode `160000`) and prints one line
per finding, then a count. A finding is one of:

- a file that no annotation covers and that carries no header, directly or
  in a `.license` file beside it (REQ-3058);
- a header or an annotation carrying the copyright without the licence
  identifier, or the identifier without the copyright (including when
  aggregated annotations and file headers still miss one of the two, REQ-1022);
- a text in `LICENSES/` whose identifier no declaration uses, or an identifier
  in use whose text `LICENSES/` lacks, where the repository keeps that
  directory (REQ-3062).

It exits 0 when it finds nothing and 1 on a finding. It exits 3 when the
repository declares no licensing, reported as undeclared, or when it can't
read what it needs, reported as unchecked, and never reports either as
covered. It reports licensing alone, and never states who wrote a file or where an artifact was
built, because those are claims a licence declaration can't make (REQ-3064).

A copyright line passes `meow-scm`'s attribution ban, because that ban
reaches only lines crediting a tool (REQ-3070).

## Failure paths

| Failure                              | What the reader sees                                                    | Exit |
| ------------------------------------ | ----------------------------------------------------------------------- | ---- |
| A file nothing covers                | `<file>: no licensing declaration covers it`                            | 1    |
| A header missing its identifier      | `<file>: the header names a copyright and no licence identifier`        | 1    |
| A header missing its copyright       | `<file>: the header names a licence and no copyright`                   | 1    |
| An annotation missing its copyright  | `REUSE.toml: an annotation names a licence and no copyright`            | 1    |
| An annotation missing its identifier | `REUSE.toml: an annotation names a copyright and no licence identifier` | 1    |
| An unused licence text               | `LICENSES/<id>.txt: no declaration uses <id>`                           | 1    |
| A licence in use with no text        | `LICENSES/: <id> is in use and has no text`                             | 1    |
| Nothing declared                     | `licensing is undeclared: no REUSE.toml, no [licence], and no header`   | 3    |
| No git, or not a repository          | `unchecked: the tracked files can't be listed`                          | 3    |
| `REUSE.toml` can't be read           | `unchecked: REUSE.toml can't be read (<reason>)`                        | 3    |
| No binary for the machine            | `unchecked: no paw executable was found for this machine, <system>...`  | 3    |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Applies the licence header a repository declares and checks that every tracked file is covered by a licensing declaration.

### What it depends on

`meow-licence` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-licence` in its `requires.toml`.

### Where its data lives

`REUSE.toml` at the repository's root and the `[licence]` table of `.meowpaw/profile.toml`.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-licence` installs as a plugin from the marketplace, `plugins/meow-licence/`, and ships as the Pi package `packages/meow-licence/`.
