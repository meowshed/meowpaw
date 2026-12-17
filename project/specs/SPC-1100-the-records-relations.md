---
id: SPC-1100
artifact: spec
status: live
revised: 2026-12-17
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
    REQ-0523,
    REQ-0527,
    REQ-0548,
    REQ-0550,
    REQ-0582,
    REQ-0584,
    REQ-0591,
    REQ-0638,
    REQ-0676,
    REQ-0640,
    REQ-0642,
    REQ-0644,
    REQ-0646,
    REQ-0650,
    REQ-0652,
    REQ-0678,
    REQ-0690,
    REQ-0694,
    REQ-0696,
    REQ-0704,
    REQ-0710,
    REQ-3230,
    REQ-0716,
    REQ-1600,
    REQ-1601,
    REQ-2664,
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
    REQ-2932,
    REQ-2595,
    REQ-2596,
    REQ-2934,
    REQ-2597,
    REQ-5402,
    REQ-5408,
    REQ-5512,
    REQ-5514,
    REQ-5530,
    REQ-4310,
  ]
---

# The record's relations

## Scope

This covers how artifacts name one another: the identifiers, the relation
fields, resolving an identifier to its artifact and to what cites it, and the
commands that read the record by identifier, `show`, `index`, `new` and
`find`. It leaves the checks that a relation resolves to SPC-1070, and the
steps a requirement's state follows to SPC-1090.

## Boundary

| Surface                          | What it is                                                          |
| -------------------------------- | ------------------------------------------------------------------- |
| `relations` in `lib/layout.toml` | The fixed vocabulary of relation fields                             |
| `paw show <id>`                  | The artifact an identifier names, its state, and what cites it      |
| `paw index [<kind>]`             | Computed on-demand index of one kind or every kind, from the tree   |
| `paw new <kind> [--topic <t>]`   | The next identifier to allocate                                     |
| `paw find <word>...`             | The artifacts whose identifier, title or conclusion carry the words |
| `paw status`                     | What the record's relations report and what only a new record fixes |

## Behaviour

### Identifiers

Every artifact carries an identifier of its own, `<PREFIX>-NNNN` for a numbered
kind, allocated once and never reused, even after the artifact is deleted
(REQ-0638, REQ-0676). The prefix names the kind, so a citation says what it cites without
resolving it (REQ-0640). A requirement's identifier is the heading of its
section in its topic's grouped file.

### Relations

An artifact names what it came from in its front matter, as bare identifiers in
one of the fields `relations` lists: `elaborates`, `addresses`, `postpones`,
`supersedes`, `realises`, `epic`, `bug`, `closes`, `states`, `violates`,
`prompted-by` and `folded-into` (REQ-0644, REQ-0646). `realises`, `epic`, `bug`,
`closes` and `folded-into` appear only on archived epics and tasks, and `paw`
reads them so a citation resolves. A research record, a requirement or a
decision a defect prompted names it in `prompted-by` (REQ-0362). One
requirement names the requirements it replaces in `replaces` (REQ-5408).

Only the upward direction is written: a decision names the requirements it
addresses, and a requirement never names its decision (REQ-0237). Every
identifier in a relation resolves to an artifact that exists, which the
relations check in the specification of checking the record reports, and a
relation that holds anything but bare identifiers is reported.

### Resolving an identifier

`paw show <id>` resolves an identifier alone, with no path, and prints the
artifact's kind, status and file, its title, its first paragraph, what it
names, a requirement's state and linked `Tests` (where `tests` is set,
REQ-4310), and what cites it (REQ-0642, REQ-0652, REQ-0678):

```text
REQ-0642 requirement, approved: project/requirements/permanence.md#REQ-0642
The harness MUST resolve a citation from the identifier alone, with no path, because a path changes when a repository is reorganised and a citation has to survive that.

Names
  elaborates: SPC-1100 (suspect: revised 2026-12-06, after this record)

State
  built, stated by SPC-1100

Cited by
  states: SPC-1100
```

`Names` lists the artifact's own relation fields. `Cited by` is derived each run
from every other artifact's relation fields, grouped by field, with a mention
in a body listed under `body` (REQ-0650). A withdrawn or superseded artifact
resolves and prints its status. A requirement in a grouped file resolves to its
own section, which `show` prints alone, with the file and the identifier as its
path (REQ-5402).

A deleted artifact's identifier resolves to a line saying it was deleted, with
the path and the commit git history holds it at, and exits 0 (REQ-5530). An
identifier of a kind the profile takes out of use or sources elsewhere prints
why, with the key that decides it, and exits 3, as SPC-1410 states.

### A requirement's state

A requirement stores only a decided status, from the one vocabulary
`lib/layout.toml` declares, and the program derives the observed one (REQ-0582,
REQ-0584, REQ-0591). A decision or a defect also stores `done`, which `paw done`
writes as the specification of checking the record states. `show` prints a
requirement's state, derived as SPC-1090 states, with each decision and
archived task that closes it, done or open.

A requirement in force needs no decision: no check reports one that no decision
addresses (REQ-5512). Where no decision names it, its state comes from the
specifications: built, which `status` counts as closed, where one states it
outside a `Not built yet` heading; open, not built yet, where one lists it
under that heading; and named by no decision where none does (REQ-5514).

A decision may carry `postpones:`, beside or in place of a requirement in
`addresses:`, and names at least one requirement in the two. A requirement an
approved decision postpones, and no later decision closes, is derived as
postponed: `show` names the decision, `status` lists it with the first entry of
the decision's What would reverse it, and a decision that only postpones needs
no plan and no specification.

### Allocating identifiers

`paw new <kind> [--topic <topic>]` prints the next identifier to allocate
(REQ-0550). A requirement needs `--topic`, and gets the next free number above
its topic's highest, stepping by two as the topic's neighbours do; a
requirement in a new topic starts at the next hundred above the highest in use.
Research and insights get the next number, and every other kind the next block
of ten above its highest.

No identifier any file in the record or the repository's other Markdown
carries is printed again, withdrawn ones and citations of missing ones
included, because an identifier becomes permanent at its first reference
(REQ-0548). Nor is one that git has seen under the record's root on any branch,
as a file's name or a grouped section's heading, because a deleted artifact's
number is spent and a number another branch took collides at its merge
(REQ-0638, REQ-0676). Outside git, the working tree alone decides.

### Indexes

`paw index [<kind>]` computes and prints an index directly from the tree on
demand and writes no file (REQ-5418, REQ-5420). Given a kind name (or its
artifact name or prefix), it opens with a count of that kind's artifacts by
status. For specifications it prints each specification after every
specification it cites in topological reading order (REQ-0525). For
requirements it lists each topic under its own heading, one line per
requirement with its statement, marking a status only where it isn't
`approved` (REQ-2871, REQ-5406). For every other non-archived prefixed kind
(research, decisions, defects, insights and user-declared kinds) it prints a
table with one row per artifact ordered by identifier, naming the artifact,
what it concluded from its own summary or statement, and its stored status only
(REQ-2870, REQ-2872, REQ-2873). A trailing line names each artifact an
amendment changed and the record that amended it. With no kind argument,
`paw index` prints every populated non-archived prefixed kind in order, or every
non-archived prefixed kind when the record holds none.

### Searching

`paw find <word>...` searches identifiers, titles, statements and conclusions
across the record and prints one line per matching artifact, ranked by the
number of words matched, at most twenty, and never a document's body, which
`show` prints on request (REQ-1601, REQ-2664, REQ-1602):

```text
REQ-0642 requirement, approved: The harness MUST resolve a citation from the identifier alone, ... (project/requirements/permanence.md#REQ-0642, front matter)
```

Each line ends with the artifact's file and where the match sits: `front
matter` for an identifier, a title or a statement, or `Summary` for a research
record's conclusion (REQ-2594, REQ-2932).

Its first line states its mode, `exhaustive: read <n> artifacts`, because it
reads every artifact under the record root (REQ-2590). Its last line counts the
artifacts that matched, `artifacts matched: <n>`, the ones past the twentieth
included, and never the lines that matched, so three matches in one
requirement count as one (REQ-2595). Where nothing matches, it prints its mode
line and `paw find: nothing in the record carries <words>`, and exits 1.

The `method` skill asserts that the record has no X only from an exhaustive
search, and from a ranked one only that the search found X (REQ-2592). It
reads an artifact with `show` before it quotes a hit (REQ-2594, REQ-2932). Where a unit
reads through an index, the index is a cache: the unit refreshes it before it
relies on a miss, resolves each hit to its file before citing it (REQ-2596, REQ-2934),
and reports a result as local to this machine (REQ-2597). Every unit reads the
files themselves, so these rules hold for the first unit that reads through an
index. The `method` skill searches before it writes, follows or amends a
decision it finds, and writes a durable finding back into an artifact, and the
harness keeps no memory store apart from the record (REQ-1600, REQ-1604,
REQ-1606, REQ-1608).

### Where the record contradicts itself

`paw check` reports a done defect with an empty Closed by, and a draft or
approved decision that addresses work and carries no plan, and `paw done`
refuses to store `done` on either (REQ-0704). `check relations` reports an
identifier that resolves to no artifact in a relation, or in a draft's prose
outside code spans and fences, `check identifiers` reports a citation of a requirement that has no file, and
`status` counts the requirements in force by how each is verified and reports
how many closed non-judgement requirements carry linked `tests` versus how many
lack them, which covers both directions (REQ-0710, REQ-3230, REQ-4310).

`check coverage` walks each approved or living artifact up its relations, and
reports each provider on the way that is still a draft, naming the chain
(REQ-0139). Where the artifact is itself a draft or living, it also reports a
withdrawn, superseded or rejected provider. The walk follows none of the three
relations that name what a record moved away from or moved against:
`supersedes` and `postpones`, because the record doesn't rest on what they
name, and a defect's `violates`, because the violation is the accusation that
prompted the work and not a dependency of the specification that reaches the
defect through its descendants.

A citation is suspect when its target's `revised` date is later than the
citing record's own. A decision, a defect or an orientation `README.md` as a
target is suspect only when it is withdrawn or superseded, because each changes
after approval by design, and a `supersedes` citation is never suspect. `check relations`
reports a suspect citation in a draft or a living artifact, and in an approved
one `show` marks it in its `Names` list with the target's date (REQ-0141).

`status` reports what only a new record can fix, and fails on none of it: the
approved artifacts over a rejected provider, the suspect citations in approved
records, and each approved or living artifact that cites nothing and that
nothing cites (REQ-0143). It also counts the requirements in force by their
`verification` field, with judgement split by `verifier` and those naming none
counted, and states the share resting on evaluation or judgement (REQ-0161).
It says the record is local to this machine where its root is under no version
control or is ignored by it (REQ-0510, REQ-0527).

### How the record divides and changes

The record divides by kind, each artifact names its unit of work in its own
front matter, and the harness fixes each kind's meaning in `lib/layout.toml`
(REQ-0516, REQ-0518, REQ-0519). A status moves in the change that moves the
work, a correction to an approved artifact goes through the amendment path
`check frozen` holds, and a new requirement enters an approved set with a new
identifier (REQ-0690, REQ-0694, REQ-0696, REQ-0716).

## Failure paths

| Condition                                                  | What happens                                                    |
| ---------------------------------------------------------- | --------------------------------------------------------------- |
| An identifier with no artifact that git history never held | `show` says it resolves to nothing and exits 1                  |
| A deleted identifier                                       | `show` names the path and the commit that hold it, exit 0       |
| An identifier of a kind out of use or sourced elsewhere    | `show` names the key that decides it, exit 3                    |
| No identifier given                                        | Usage, exit 2                                                   |
| `index` for an archived or prefixless kind                 | It says so, exit 1                                              |
| `index` for a kind out of use or sourced elsewhere         | It names the key that decides it, exit 3                        |
| `index` with a flag or extra argument (such as `--write`)  | Usage, exit 2                                                   |
| `index` or `new` for a kind it doesn't know                | It names the kinds, exit 2                                      |
| `new requirement` with no `--topic`                        | It asks for the topic, exit 2                                   |
| `new epic` or `new task`                                   | Refused, saying a decision or a defect carries its plan, exit 1 |
| A kind's block of identifiers is full                      | It says so, exit 1                                              |
| `find` with no word                                        | Usage, exit 2                                                   |
| `find` that matches nothing                                | The mode line and that nothing matched, exit 1                  |
| The record's root doesn't exist                            | `show` says so and exits 1, as `check` does                     |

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
