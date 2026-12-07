---
id: SPC-1410
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-5700,
    REQ-5702,
    REQ-5704,
    REQ-5706,
    REQ-5708,
    REQ-5710,
    REQ-5724,
    REQ-5726,
    REQ-5730,
    REQ-5734,
    REQ-5754,
    REQ-5712,
    REQ-5714,
    REQ-5716,
    REQ-5718,
    REQ-5720,
    REQ-5722,
    REQ-5728,
    REQ-5732,
    REQ-5736,
    REQ-5738,
    REQ-5742,
    REQ-5744,
    REQ-5748,
    REQ-5750,
    REQ-5752,
  ]
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# Declaring the record

## Scope

How a repository declares, in `.meowpaw/profile.toml`, which record kinds it
keeps, where each kind's artifacts come from, where its files sit and where it
is mirrored, and how `paw` resolves, validates and reports that declaration.
Reading from or writing to a source other than this repository's files isn't
built, and `Not built yet` under "Behaviour" lists what each part waits on.
Where the record's root lies belongs to the specification of checking the
record.

## Boundary

`paw` alone reads the declaration. Every step, check and skill asks `paw
record` or another `paw` subcommand, and none reads the profile's record
tables itself (REQ-5730), so a skill on Claude Code and its copy on Pi get one
answer, and a test covers each refusal where a prompt couldn't. The layout,
`lib/layout.toml`, supplies each kind's default directory and index, and the
declaration overrides them. The declaration names connections; it holds no
credential.

## Behaviour

### The connections

`[sources.<name>]` names one place a record can live, with a `kind` of
`repository`, `jira`, `confluence` or `github` and the keys that kind needs:
`url` and `revision` for a repository, `site` for Jira, `site` and `space`
for Confluence, and `repository` for GitHub. `paw` refuses a connection that
declares no `kind` or one outside those four, and reports a key outside
`kind`, `url`, `revision`, `site`, `space` and `repository` as unknown. Several
kinds may name one connection, and a repository may declare several
connections of one kind.

Connections sit apart from the kinds so that two kinds on one site name it
once, and moving a kind to another site is a one-line change; a key per kind
holding the site would repeat it in every kind and need every kind edited.

### The kinds

Each of `[record.research]`, `[record.requirement]`, `[record.decision]`,
`[record.defect]` and `[record.specification]` takes:

| Key                   | Default                | Meaning                                                                                                        |
| --------------------- | ---------------------- | -------------------------------------------------------------------------------------------------------------- |
| `enabled`             | `true`                 | Whether the kind is in use (REQ-5700)                                                                          |
| `source`              | `files`                | `files` for this repository's record root, or a connection's name (REQ-5702)                                   |
| `dir`                 | the layout's directory | Where the kind's files sit under the record root (REQ-5726)                                                    |
| `areas`               | none                   | Area folders inside `dir`, each holding artifacts of this kind only (REQ-5724)                                 |
| `select`              | none                   | For a tracker source: the issue `type`, `project` or `space`, `filter`, and for requirements the `topic` field |
| `mirror.<connection>` | none                   | A tracker the kind is mirrored to, with the issue `type` or page `template` it uses there                      |

Each kind's keys are independent of every other kind's (REQ-5754), because a
team whose mix of kinds and sources matches no named preset would otherwise
have no way to declare it. A profile with no `[sources]` and no
`[record.<kind>]` table resolves to the record the layout describes, unchanged
(REQ-5704).

`source` and `mirror` are separate keys because keeping a kind's source in this
repository's files and mirroring it to a tracker is the one arrangement that
keeps the repository the system of record (`tracker.md`) while the team works
in the tracker.

An area folder sits inside its kind's directory, because the record is divided
by kind and never by anything else (`artifacts.md`), and identifiers stay
unique across every area, because numbering per area, as MADR (Markdown
Architectural Decision Records) numbers per category, gives two artifacts one
identifier.

### What `paw record` prints

One line per connection, then one block per kind: whether it is in use, its
source, its directory, its areas, its `select` keys where it declares any, and
its mirrors, each value marked `declared` or `default`, then each refusal.
`paw record` exits 0, or 1 where it refuses the declaration. Which of the
method's guarantees hold now depends on the profile, so a skill and a person
read them from `paw record` and get the same answer.

### What `paw` refuses

`paw` refuses the profile, naming the key and the reason, where:

- the decision kind is out of use while design or a later step is in use
  (REQ-5710);
- a kind the method writes, research, decision or defect, names a source
  that can't create an artifact, update it, keep its metadata and name each
  of its versions (REQ-5734);
- an area sits outside its kind's directory;
- a `source` or a `mirror` names no connection;
- a connection declares no kind, or a kind outside the four;
- `enabled` isn't true or false, `source` or `dir` isn't a string, or `areas`
  isn't a list of folders.

Every subcommand that reads the record then prints each refusal and exits 1,
and no step runs.

### Steps and checks

A step whose input kind is out of use refuses and names the key that would
enable it (REQ-5706). A check that can't run because a kind is out of use, or
is sourced anywhere but this repository's files, reports itself as unavailable,
never as passed, and the subcommand exits 3 where it found nothing else
(REQ-5708), because a repository with a valid-looking profile whose coverage
check is silently skipped is the failure this declaration most risks. `paw ready` reports an input sourced elsewhere as unavailable, and
`paw show` an identifier of such a kind. Artifacts in `dir` and in every area
folder are found, indexed and given identifiers unique across the areas.

Taking a kind out of use costs the chain what its gates read from that kind:

- Research: a requirement grounds itself on a specification or a person's
  instruction, which the ground rule already accepts, so nothing refuses.
- Requirements: design has no input and `paw ready design` refuses; the
  coverage check reports itself as unavailable; the one-obligation and
  verification-kind rules have no requirement to read.
- Specifications: the implement gate's check that a specification states each
  requirement and the coverage check report themselves as unavailable, and no
  requirement can be read as not built yet.
- Decisions: design, spec and implement each need an approved decision, and
  the plan lives in it, which is why `paw` refuses this declaration.
- Defects: the defect path has nowhere to write, and `paw ready` refuses a
  defect it is given, naming the key.

No profile key takes design or a step after it out of use, so the decision
kind stays in use wherever a record is declared. Each of the four kinds of
connection can create an artifact, update it, keep its metadata and name each
of its versions, so the source refusal applies to a connection of no kind the
harness knows. The trackers' own interfaces show it, as read on 2026-12-05: a
GitHub issue carries `lastEditedAt` and `userContentEdits` (GraphQL
introspection); Jira Cloud's REST API v3 lists an issue's changes at
`GET /rest/api/3/issue/{issueIdOrKey}/changelog`; Confluence Cloud's REST API
v2 lists a page's versions at `GET /pages/{id}/versions`, creates a page with
`POST /pages`, updates one with `PUT /pages/{id}` and keeps key-value
properties at `/pages/{page-id}/properties`. A repository source names a
version by its commit. If one of these interfaces drops its history, that kind
of connection fails the source refusal for a kind the method writes.

### Upgrade

A repository that declares nothing gets the record it had, byte for byte, so
upgrading changes nothing until it declares something.

### Why

A repository declares each kind on its own, because the cases it has to serve
differ by kind: requirements and specifications kept as a team's existing Jira
or GitHub tickets while research and decisions stay as files, a whole record
kept in Confluence, and a record kept in files and mirrored to GitHub.

Only a source in git runs the gate and the frozen check with no network. Every
tracker can name the revision an approval relied on, so a later edit can show,
but its artifact isn't in git, and anyone with access to the tracker can edit
it. That is why every read from a source other than this repository's files
reports itself as unavailable until that source is built, and why a requirement
taken from a tracker stays postponed until a later decision settles how its
guarantees are kept.

The declaration parses and validates before any source but this repository's
files is read, so today's record keeps working and each new source arrives as
its own change on top of a declaration that already parses. The cost is that
`source = "jira"` is accepted today and returns only "unavailable"; each such
report names the key and says the source isn't built yet, so a reader knows it
is a promise and not a defect.

### What would change this

- If a repository needs two sources for one kind at once, such as half its
  requirements in Jira and half in files, a single `source` key per kind is the
  wrong shape and the declaration is redesigned.
- If no repository declares anything but the defaults in the two `meow-flow`
  releases after the first release that carries the declaration (the first
  after 0.55.1), the declaration costs more than it gives and is withdrawn.
- If the combinations of kinds and sources outgrow what a test suite covers,
  or the validation stops matching the chain, a few named presets replace free
  configuration per kind, and the combinations the chain can't run are refused
  whichever shape holds.

### What this does not settle

- How `paw` reads, writes, snapshots or mirrors Jira, Confluence, GitHub or
  another repository. Each is a later decision.
- The spelling of an identifier from another source. REQ-5718 requires the
  source in the spelling, for example `jira:PROJ-123`, `gh:owner/repo#456` or
  `confluence:<page id>`, and the first decision that builds a source fixes it.
- How a repository moves its record from one source to another (REQ-5732),
  which can run as expand, migrate and contract with a mapping naming each
  artifact's outcome, as a reset's mapping does.
- Whether `[tracker]` stays once `mirror` tables are read. It keeps mirroring
  each decision and defect to one GitHub issue until a later decision replaces
  it.
- Whether a tracker can be the source of requirements or specifications at
  all. A free-form ticket meets none of the requirement kind's content rules,
  one obligation, a verification kind and a ground, so it can stand in as an
  input, as a person's instruction already can, and never as a checked
  requirement. Taking either kind from a tracker needs a decision that
  withdraws or narrows the rules in `tracker.md` and `artifacts.md` that make
  the repository the system of record. The design that keeps the offline gate
  commits a snapshot of each tracker artifact a decision relies on beside the
  decision, with its revision and a fingerprint, and the gate and the frozen
  check read the snapshot and never the live ticket. A kind taken from another
  repository is read at a pinned revision, and its frozen check compares
  against that revision.

### Not built yet

These are required and not built. Each waits on the condition it names, and
the record reads it as open until this section stops listing it.

- REQ-5712: recording the revision of a tracker artifact a decision relied on.
  It waits until a decision builds a source other than this repository's
  files.
- REQ-5714: reporting a change to a tracker artifact after the decision that
  relied on it was approved. It waits until a decision builds a source other
  than this repository's files.
- REQ-5716: running a gate with no network for a kind sourced from a tracker.
  It waits until a decision builds a source other than this repository's
  files.
- REQ-5718: spelling an identifier from another source with its source. It
  waits until a decision builds a source other than this repository's files.
- REQ-5720: `paw show` resolving an identifier from any declared source. It
  waits until a decision builds a source other than this repository's files.
- REQ-5722: identifiers of one kind unique across every source of one record;
  across area folders it is built. It waits until a decision builds a source
  other than this repository's files.
- REQ-5728: reading a kind from another repository at a declared revision; the
  `revision` key parses and nothing reads it. It waits until a decision builds
  a source other than this repository's files.
- REQ-5732: moving every artifact a change of sources affects, with a mapping
  naming each artifact's outcome. It waits until a decision builds a source
  other than this repository's files.
- REQ-5736: grouping requirements from a tracker by a declared topic field;
  `select.topic` parses and nothing reads it. It waits until a decision builds
  a source other than this repository's files.
- REQ-5738: mirroring any kind kept in files, or every kind, to a tracker
  declared by a `mirror` table, GitHub included; the table parses and only
  `[tracker]` mirrors, decisions and defects to GitHub. It waits until a
  decision builds a mirror other than `[tracker]`.
- REQ-5742: accepting any tracker artifact a declaration selects as an
  artifact of its kind, whatever its shape. It waits until a decision builds a
  source other than this repository's files.
- REQ-5744: Confluence as the source of every kind, research and decisions
  included. It waits until a decision builds a source other than this
  repository's files.
- REQ-5748: exactly one tracker issue for each mirrored decision or defect,
  through a `mirror` table. It waits until a decision builds a mirror other
  than `[tracker]`.
- REQ-5750: requirements in tracker issues of a type other than the one
  decisions and defects use. It waits until a decision builds a source or a
  mirror other than this repository's files.
- REQ-5752: mapping each kind onto an issue type, page type or template a Jira
  or Confluence site already has. It waits until a decision builds a source or
  a mirror other than this repository's files.

## Failure paths

| Condition                         | What happens                                                                                    |
| --------------------------------- | ----------------------------------------------------------------------------------------------- |
| A refused declaration             | `paw` exits 1 naming the key and the reason, and no step runs                                   |
| A step's input kind is out of use | The step refuses, naming the key that enables it                                                |
| A check a declaration prevents    | The check reports itself as unavailable                                                         |
| A kind sourced from a tracker     | Every read reports itself as unavailable, naming the key and saying the source is not built yet |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Lets a repository choose, kind by kind, which record it keeps and where.

### What it depends on

The profile and the layout.

### What depends on it

Every step, check and skill that reads the record.

### Where its data lives

In `.meowpaw/profile.toml`.

### What crosses a trust boundary

Nothing: the declaration names connections and holds no credential.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

It ships in the `paw` binary the core unit carries, on Claude Code and on Pi.
