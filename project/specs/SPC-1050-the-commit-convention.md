---
id: SPC-1050
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-1290,
    REQ-1294,
    REQ-1295,
    REQ-1302,
    REQ-3198,
    REQ-1304,
    REQ-3220,
    REQ-3218,
    REQ-1308,
    REQ-1310,
    REQ-1314,
    REQ-1318,
    REQ-2816,
    REQ-2952,
    REQ-2206,
    REQ-2208,
    REQ-2212,
  ]
---

# The commit convention

## Scope

This covers the commit message: the convention a repository declares for it,
`meow-scm`, the unit that checks a message against that convention and against
the attribution ban, and the skill that holds what no check can decide.

It leaves the commands that make a commit, signing, branches and working trees
to `meow-git`, the git pack, and how the skill is written to SPC-1030.

## Boundary

| Surface                              | What it is                                                         |
| ------------------------------------ | ------------------------------------------------------------------ |
| `.meowpaw/profile.toml`, `[commits]` | The repository's convention: types, subject limit and trailers     |
| `plugins/meow-scm/bin/meow-scm`      | The program: `convention` and `check-message`                      |
| `plugins/meow-scm/skills/commit/`    | The skill that writes a message and runs the check before using it |
| `plugins/meow-scm/README.md`         | The unit's documentation page                                      |

## Behaviour

### The convention

A repository declares its convention under `[commits]` (REQ-1290):

```toml
[commits]
subject_limit = 72
trailers = ["Signed-off-by"]
may_name = ["Ada Lovelace <ada@example.org>"]

[commits.types]
feat = "minor"
fix = "patch"
docs = "none"
```

`types` names each type a subject may carry and what it means for a release,
one of `major`, `minor`, `patch` or `none` (REQ-1318). `subject_limit` is the
subject's length in characters, 72 where it isn't declared (REQ-1302, REQ-3198).
`trailers` names each trailer every message carries (REQ-1308). `may_name`
lists each person, as `Name <address>`, who agreed to be named in a trailer, so
a trailer naming them passes (REQ-2208). The four keys belong to the
profile's table of keys SPC-1080 states, and a key no unit reads is named as
an unknown key.

### What `convention` reports

`meow-scm convention` prints the declared types with their release meaning,
the limit, the trailers and the people `may_name` lists. Where the profile has
no `[commits]` table, or no profile exists, it says the convention is
undeclared and exits 3.

### What `check-message` checks

`meow-scm check-message` reads a message from a file named on the command line,
or from standard input where none is named. It reports every violation, each
naming the rule and the line:

| Check          | Fails when                                                                                                           |
| -------------- | -------------------------------------------------------------------------------------------------------------------- |
| subject form   | The first line isn't `type(scope)!: description`, where the scope and the `!` are optional                           |
| declared type  | The type isn't one `[commits.types]` declares, read from the profile and from no list built into the unit (REQ-2952) |
| subject length | The first line is longer than the limit                                                                              |
| subject ending | The first line ends in a full stop                                                                                   |
| blank line     | A body follows the subject without an empty line between them                                                        |
| trailer        | A trailer the convention declares is missing                                                                         |
| attribution    | Any line credits a tool, an agent or a vendor (REQ-1294, REQ-1295)                                                   |
| sign-off route | The first `Signed-off-by` doesn't name the commit's author (REQ-2206)                                                |
| named person   | A trailer naming a person `may_name` doesn't list, other than the exempt trailers below (REQ-2208)                   |
| breaking mark  | The subject carries `!`, or its type means `major`, and no `BREAKING CHANGE:` trailer says what breaks (REQ-2212)    |

The attribution check matches a co-author trailer naming a model or its
vendor, a "Generated with" footer and a vendor's no-reply address. It holds
whatever the profile says and can't be turned off. It matches the attribution
pattern and never a bare name, so a path such as `plugins/meow-core/` or the
name of the product a harness targets doesn't trip it.

The sign-off chain records the route a change took and approves nothing: its
first entry names the commit's author, as git reports it, and each later entry
names someone the change passed through, so the check compares the first entry
alone with the author (REQ-2206). A trailer names a person when its value has
the form `Name <address>`, such as `Co-authored-by`, `Reviewed-by` or
`Acked-by`. Three trailers record where something came from and are exempt:
`Signed-off-by` naming the author, `Cherry-picked-from` and `Fixes` (REQ-2208).
The check can't know whether a person agreed, so `may_name` is the
repository's own statement that they did.

Where no convention is declared, only the attribution check runs, and the
report says the convention is undeclared: a message is never reported as
meeting a convention nobody stated. `check-message` exits 0 when nothing
failed and a convention was declared, 1 on any violation, and 3 when nothing
failed but the convention is undeclared (REQ-1314).

### The skill

`meow-scm:commit` carries the obligation to load before a commit message, a
squash message or a pull request title is written, in the form SPC-1030
states. It holds the two rules a program can't decide, as judgements: the
subject is in the imperative and names the change, never the process that
produced it (REQ-2816), and a body is written only where the reason isn't
evident from the change, says why, and is never a transcript (REQ-1304, REQ-3220, REQ-3218). It
runs `check-message` on the message before the message is used, carries
the attribution ban as a rule on its first screen, and names the three exempt
trailers beside the rule that a trailer naming a person needs that person's
agreement.

### The program

The program is the `scm` subcommand of the shared `paw` binary `meow-core`
ships (SPC-1080), invoked through `meow-scm`'s launcher. Where `meow-core`
carries no binary for the machine, the launcher answers as the specification of
the native tool states for a missing executable, so `check-message` reports the
message as unchecked and `convention` reports the convention as unknown.

## Failure paths

| Condition                                      | What happens                                                                    |
| ---------------------------------------------- | ------------------------------------------------------------------------------- |
| No profile, or no `[commits]` table            | The attribution check runs alone; the convention is reported undeclared, exit 3 |
| The profile doesn't parse                      | Nothing is checked against a convention; the parser's error is shown, exit 3    |
| `types` isn't a table, or a meaning is unknown | The declaration is reported as malformed, and the type check doesn't run        |
| The message is empty                           | Reported as an empty message, exit 1                                            |
| git reports no author identity                 | The sign-off route is reported as not compared, and nothing else changes        |
| `may_name` isn't a list of strings             | The declaration is reported as malformed, and every named trailer fails         |
| No binary for the machine's target             | The message is reported as unchecked, as the native tool's launcher does        |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Checks a commit message against the repository's declared convention and against the attribution ban.

### What it depends on

`meow-scm` lists `meow-core` in its `requires.toml`.

### What depends on it

`meow-git` lists `meow-scm` in its `requires.toml`.

### Where its data lives

The convention is the `[commits]` table of `.meowpaw/profile.toml`.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-scm` installs as a plugin from the marketplace, `plugins/meow-scm/`, and ships as the Pi package `packages/meow-scm/`.
