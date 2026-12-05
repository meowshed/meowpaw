---
id: SPC-1410
artifact: spec
status: live
revised: 2026-12-05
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
    REQ-5740,
    REQ-5754,
  ]
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# Declaring the record

## Scope

How a repository declares, in `.meowpaw/profile.toml`, which record kinds it
keeps, where each kind's artifacts come from, where its files sit and where it
is mirrored, and how `paw` resolves, validates and reports that declaration.
Reading from or writing to a source other than this repository's files is
outside it.

## Boundary

`paw` alone reads the declaration. Every step, check and skill asks `paw
record` or another `paw` subcommand, and none reads the profile's record
tables itself. The layout, `lib/layout.toml`, supplies each kind's default
directory and index, and the declaration overrides them. The declaration
names connections; it holds no credential.

## Behaviour

### The connections

`[sources.<name>]` names one place a record can live, with a `kind` of
`repository`, `jira`, `confluence` or `github` and the keys that kind needs:
`url` and `revision` for a repository, `site` for Jira, `site` and `space`
for Confluence, and `repository` for GitHub. Several kinds may name one
connection, and a repository may declare several connections of one kind.

### The kinds

Each of `[record.research]`, `[record.requirement]`, `[record.decision]`,
`[record.defect]` and `[record.specification]` takes:

| Key                   | Default                | Meaning                                                                                                        |
| --------------------- | ---------------------- | -------------------------------------------------------------------------------------------------------------- |
| `enabled`             | `true`                 | Whether the kind is in use                                                                                     |
| `source`              | `files`                | `files` for this repository's record root, or a connection's name                                              |
| `dir`                 | the layout's directory | Where the kind's files sit under the record root                                                               |
| `areas`               | none                   | Area folders inside `dir`, each holding artifacts of this kind only                                            |
| `select`              | none                   | For a tracker source: the issue `type`, `project` or `space`, `filter`, and for requirements the `topic` field |
| `mirror.<connection>` | none                   | A tracker the kind is mirrored to, with the issue `type` or page `template` it uses there                      |

Each kind's keys are independent of every other kind's. A profile with no
`[sources]` and no `[record.<kind>]` table resolves to the record the layout
describes, unchanged.

### What `paw record` prints

One block per kind: whether it is in use, its source, its directory, its
areas and its mirrors, each value marked `declared` or `default`.

### What `paw` refuses

`paw` refuses the profile, naming the key and the reason, where:

- the decision kind is out of use while design or a later step is in use;
- a kind the method writes, research, decision or defect, names a source
  that can't create an artifact, update it, keep its metadata and name each
  of its versions;
- an area sits outside its kind's directory;
- a `source` or a `mirror` names no connection.

### Steps and checks

A step whose input kind is out of use refuses and names the key that would
enable it. A check that can't run because a kind is out of use, or is sourced
anywhere but this repository's files, reports itself as unavailable, never as
passed. Artifacts in `dir` and in every area folder are found, indexed and
given identifiers unique across the areas.

### Upgrade

A repository that declares nothing gets the record it had, byte for byte, so
upgrading changes nothing until it declares something.

### Not built yet

These are required and not built. Each waits on the condition it names, and
the record reads it as open until this section stops listing it.

- A repository MUST be able to declare, for each record kind, whether the kind is in use. (REQ-5700) It waits until ADR-4970's plan builds it.
- A repository MUST be able to declare, for each record kind, where the kind's artifacts come from: files in this repository, files in another repository, Jira, Confluence or GitHub. (REQ-5702) It waits until ADR-4970's plan builds it.
- A repository that declares nothing about its record kinds MUST get exactly the record it gets today. (REQ-5704) It waits until ADR-4970's plan builds it.
- When a step's input kind is not in use, the step MUST refuse and name the declaration that would make it run. (REQ-5706) It waits until ADR-4970's plan builds it.
- When a check can't run because a kind is not in use or comes from a source that can't support it, the harness MUST report the check as unavailable, never as passed. (REQ-5708) It waits until ADR-4970's plan builds it.
- The harness MUST refuse a declaration that takes the decision kind out of use while any step after design is in use. (REQ-5710) It waits until ADR-4970's plan builds it.
- A repository MUST be able to keep a kind's files in folders split by area inside the kind's directory. (REQ-5724) It waits until ADR-4970's plan builds it.
- A repository MUST be able to declare the directory that holds each kind's files. (REQ-5726) It waits until ADR-4970's plan builds it.
- Every step, check and skill MUST read the record's kinds and sources through `paw`, never from the profile itself. (REQ-5730) It waits until ADR-4970's plan builds it.
- A kind the method writes MUST NOT be declared on a source that can't create an artifact, update it, keep its metadata and name each of its versions. (REQ-5734) It waits until ADR-4970's plan builds it.
- Any change to a skill that reads the record MUST land on the Claude Code and the Pi side in one pull request. (REQ-5740) It waits until ADR-4970's plan builds it.
- A repository MUST be able to declare, for each record kind, its source, its folders, its sync target and its tracker type independently of every other kind. (REQ-5754) It waits until ADR-4970's plan builds it.

## Failure paths

| Condition                         | What happens                                                                       |
| --------------------------------- | ---------------------------------------------------------------------------------- |
| A refused declaration             | `paw` exits 1 naming the key and the reason, and no step runs                      |
| A step's input kind is out of use | The step refuses, naming the key that enables it                                   |
| A check a declaration prevents    | The check reports itself as unavailable                                            |
| A kind sourced from a tracker     | Every read reports the source as not built yet, naming the decision that builds it |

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
