---
id: SPC-1100
artifact: spec
status: live
revised: 2026-12-01
states:
  [
    REQ-0139,
    REQ-0141,
    REQ-0143,
    REQ-0161,
    REQ-0237,
    REQ-0362,
    REQ-0510,
    REQ-0516,
    REQ-0518,
    REQ-0519,
    REQ-0522,
    REQ-0523,
    REQ-0527,
    REQ-0548,
    REQ-0550,
    REQ-0575,
    REQ-0582,
    REQ-3678,
    REQ-0584,
    REQ-0591,
    REQ-0638,
    REQ-0640,
    REQ-0642,
    REQ-0644,
    REQ-0646,
    REQ-0648,
    REQ-0650,
    REQ-0652,
    REQ-0654,
    REQ-0690,
    REQ-0694,
    REQ-0696,
    REQ-0704,
    REQ-0710,
    REQ-0716,
    REQ-1600,
    REQ-1601,
    REQ-1602,
    REQ-1604,
    REQ-1606,
    REQ-1608,
    REQ-2870,
    REQ-2871,
    REQ-2872,
    REQ-2873,
    REQ-2590,
    REQ-2592,
    REQ-2594,
    REQ-2595,
    REQ-2596,
    REQ-2597,
    REQ-5402,
    REQ-5408,
    REQ-5512,
    REQ-5514,
    REQ-5520,
    REQ-5530,
  ]
---

# The record's relations

## Scope

This covers how artifacts name one another: the identifiers, the relation
fields, and resolving an identifier to its artifact and to what cites it. It
leaves checking that a relation resolves to SPC-1070's relations check.

ADR-1150, ADR-1180 and ADR-1470 decide it, and
`meow-flow` implements it, verified under issue 259.

## Boundary

| Surface                          | What it is                                          |
| -------------------------------- | --------------------------------------------------- |
| `relations` in `lib/layout.toml` | The fixed vocabulary of relation fields             |
| `paw show <id>`                  | The artifact an identifier names, and what cites it |

## Behaviour

### Identifiers

Every artifact carries an identifier of its own, `<PREFIX>-NNNN` for a numbered
kind, allocated once and never reused, and the prefix names the kind, so a
citation says what it cites without resolving it (REQ-0638, REQ-0640).

### Relations

An artifact names what it came from in its front matter, as bare identifiers in
one of the fields `relations` lists: `elaborates`, `addresses`, `postpones`,
`supersedes`, `realises`, `epic`, `bug`, `closes`, `states`, `violates`,
`prompted-by` and `folded-into` (REQ-0644, REQ-0646). `realises`, `epic`, `bug`,
`closes` and `folded-into` appear only on archived records, and `paw` reads them
so a citation resolves (REQ-3684). A research record, a requirement or a
decision a defect prompted names it in `prompted-by` (REQ-0362) (ADR-1440).
Only that upward direction is written, and a decision names the requirements it
addresses, never the reverse (REQ-0237, REQ-0648). Every identifier in a
relation resolves to an artifact that exists (REQ-0654).

### Resolving an identifier

`paw show <id>` resolves an identifier alone, with no path, and prints
(REQ-0642, REQ-0652):

```text
REQ-3666 requirement, approved: project/requirements/REQ-3666-six-steps-in-order.md
The method MUST proceed through six named steps ...

Names
  elaborates: RES-0001

Cited by
  addresses: ADR-3090
  states: SPC-1090
  body: project/README.md
```

`Names` lists the artifact's own relation fields. `Cited by` is derived each
run from every other artifact's relation fields, grouped by field, with a
mention in a body listed under `body` (REQ-0650). A withdrawn or superseded
artifact resolves and prints its status, so an identifier resolves forever
(REQ-0658).

### Indexes

`paw index <kind>` prints a kind's index generated from the tree: a
table with one row per artifact, ordered by identifier, each row naming the
artifact, what it concluded, taken from its own summary or statement, and its
stored status only (REQ-0522, REQ-2870, REQ-2872, REQ-2873). Once a kind holds
more than 36 artifacts, a view grouped by topic follows, where the kind has a
`topic` field (REQ-2871). With `--write`, it replaces the block between
`<!-- meow-flow index -->` and `<!-- /meow-flow index -->` in the kind's
index file, and leaves the rest of the file as its author wrote it. From
`meow-flow` 0.32.0 an index carrying `<!-- meow-method index -->`, the markers
from before the unit's rename, isn't read, and `--write` names the markers it
needs (ADR-1390). `check index` reports a generated block that differs from what `index` prints, so a
change adding or removing an artifact without its index fails in that change
(REQ-0523, REQ-0575).

### Allocating identifiers

`paw new <kind> [--topic <topic>]` prints the next identifier to
allocate (REQ-0550). A requirement gets the next free number above its topic's
highest, stepping by two as the topic's neighbours do, and a requirement in a
new topic starts a block a hundred above the highest in use. Every other kind
gets the next block of ten above its highest, and research the next number. No
identifier any file carries is printed again, withdrawn ones included, because
an identifier becomes permanent at its first reference (REQ-0548). Nor is one
that a file name under the record's root carried on any branch git holds,
because an identifier is allocated once: a deleted file's number is spent, and
a number another branch took collides at its merge (REQ-0638). Outside git, the
working tree alone decides.

### Searching

`paw find <word>...` searches identifiers, titles, statements and
summaries across the record and prints one line per matching artifact,
`ID kind status: title`, ranked by the number of words matched, at most
twenty, and never a document's body, which `show` prints on request (REQ-1601,
REQ-1602). Each line ends with the artifact's file and the heading of the
section the first match sits in, or `front matter` where the match is in its
title or statement (REQ-2594).

Its first line states its mode: `exhaustive: read <n> artifacts`, because it
reads every artifact under the record root, or `ranked` where an index
ordered the hits (REQ-2590). Its last line counts the artifacts that matched,
`artifacts matched: <n>`, the ones past the twentieth included, and never the
lines that matched, so three matches in one requirement count as one
(REQ-2595). Where nothing matches, it prints its mode line and
`paw find: nothing in the record carries <words>`.

The `method` skill asserts that the record has no X only from an exhaustive
search, and from a ranked one only that the search found X (REQ-2592). It
reads an artifact with `show` before it quotes a hit (REQ-2594). Where a unit
reads through an index, the index is a cache: the unit refreshes it before it
relies on a miss, resolves each hit to its file before citing it (REQ-2596),
and reports a result as local to this machine (REQ-2597). Every unit
reads the files themselves today, so these rules wait for the first index. The
record grows, and it is answered by search and never by deleting what it holds
(REQ-0636). The `method` skill searches before it writes, follows or amends a
decision it finds, and writes a durable finding back into an artifact; the
harness keeps no memory store apart from the record (REQ-1600, REQ-1604,
REQ-1606, REQ-1608).

### Where the record contradicts itself

`paw check` reports a done defect with an empty Closed by, and a draft or
approved decision that addresses work and carries no plan, and `paw done`
refuses to store `done` on either (REQ-0704). `check relations` reports an identifier that
resolves to no artifact in a relation, or in a draft's prose outside code
spans and fences, and
`status` counts the requirements nothing checks, which covers both directions
(REQ-0710).

### Deep coverage, suspect citations and unconnected artifacts

`check coverage` walks each approved or living artifact up its relations to
the research it rests on, and reports each provider on the way that is still a
draft, naming the chain (REQ-0139). Where the artifact is itself a draft or
living, it also reports a withdrawn, superseded or rejected provider
(ADR-1470). Three relations name what a record moved away on or moved
against, and the walk follows none of them: `supersedes` and `postpones`,
because the record doesn't rest on what they name, and a defect's
`violates`, because the violation is the accusation that prompted what it
moved against, and not a dependency of the specification that reaches the
defect through its descendants (ADR-2960).

A citation is suspect when its target's `revised` date is later than the
citing record's own. A decision or a defect as a target is suspect only when it
is withdrawn or superseded, because both change after approval by design.
`check relations` reports a suspect citation in a draft or a living artifact,
and in an approved one `show` marks it in its `Names` list with the target's
date (REQ-0141).

`status` reports what only a new record can fix, and fails on none of it: the
approved artifacts over a rejected provider, the number of suspect citations
in approved records, and each approved or living artifact that cites nothing
and that nothing cites (REQ-0143). It also counts the requirements in force by
their `verification` field, with judgement split by `verifier` and those
naming none counted, and states the share resting on evaluation or judgement
(REQ-0161).

### A requirement's state

A requirement stores only a decided status, from the one vocabulary
`lib/layout.toml` declares, and the program derives the observed one (REQ-0582,
REQ-0584, REQ-0591). A decision or a defect additionally stores `done`, which
`paw done` sets in the pull request that completes it (REQ-3678). `show` prints
each decision and archived task that closes a requirement, done or open, and
the state derived as SPC-1090 states. A requirement is closed when a done
decision addresses it or a done archived task closes it and no approved decision
still in work addresses it, reopened while an open defect names it in
`violates`, and has no state after closed (REQ-3680, REQ-3602, REQ-3610).
`status` says the
record is local to this machine where its root is under no version control
(REQ-0510, REQ-0527).

The record divides by kind, each artifact names its unit of work in its own
front matter, and the harness fixes each kind's meaning in `lib/layout.toml`
(REQ-0516, REQ-0518, REQ-0519). A status moves in the change that moves the
work, a correction to an approved artifact goes through the amendment path
`check frozen` holds, and a new requirement enters an approved set with a new
identifier (REQ-0690, REQ-0694, REQ-0696, REQ-0716) (ADR-1210).

### Postponing a requirement

A decision may carry `postpones:`, beside or in place of `addresses:`, and
carries at least one of the two. A requirement an approved decision postpones
and no later decision closes is derived as postponed: `show` names the decision
and `status` counts it, and a decision that only postpones needs no plan and no
specification. `status` lists every postponement and its condition on each
run, which is where a deferral is looked at again (REQ-3622) (ADR-2300).

### Grouped requirements and deleted identifiers

An identifier resolves to its own requirement's section in a grouped file, and
`paw show` prints that section alone with the file and the identifier as its
path (REQ-5402). One requirement names the requirements it replaces in
`replaces` (REQ-5408). A requirement in force needs no decision: no check
reports one that no decision addresses (REQ-5512). Where no decision names it,
its state comes from the specifications: closed where one states it, not built
yet where one lists it under `Not built yet` (REQ-5514).

A deleted artifact's identifier is never allocated again, because `paw new`
counts every identifier git has seen under the record's root on any branch
(REQ-5520). `paw show` resolves it to a line saying it was deleted, with the
path and the commit git history holds it at (REQ-5530).

## Failure paths

| Condition                                                        | What happens                                   |
| ---------------------------------------------------------------- | ---------------------------------------------- |
| An identifier with no artifact                                   | `show` says it resolves to nothing and exits 1 |
| No identifier given                                              | Usage, exit 2                                  |
| `index` for a kind with no index file, or a file with no markers | Prints the table; `--write` refuses, exit 1    |
| `new` for a kind it doesn't know                                 | Usage naming the kinds, exit 2                 |
| `find` with no word                                              | Usage, exit 2                                  |
| The record's root doesn't exist                                  | `show` says so and exits 1, as `check` does    |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

States how artifacts name one another and how an identifier resolves to its artifact and to what cites it.

### What it depends on

`meow-flow` lists `meow-core`, `meow-prose` in its `requires.toml`.

### What depends on it

`meow-loop` list `meow-flow` in their `requires.toml`.

### Where its data lives

`relations` in `lib/layout.toml`, and the front matter of the record.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-flow` installs as a plugin from the marketplace, `plugins/meow-flow/`, and ships as the Pi package `packages/meow-flow/`.
