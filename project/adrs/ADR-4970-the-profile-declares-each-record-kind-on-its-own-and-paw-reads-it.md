---
id: ADR-4970
artifact: adr
status: done
pr: 1172
revised: 2026-12-05
addresses:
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
postpones:
  [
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
    REQ-5746,
    REQ-5748,
    REQ-5750,
    REQ-5752,
  ]
supersedes: []
concerns: [upgrade]
issue: 1171
projected: d8f87f4b305c
tracked: e6c3d229fda8
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# 4970. The profile declares each record kind on its own, and `paw` alone reads the declaration

## Decision

A repository declares its record one kind at a time in `.meowpaw/profile.toml`,
and every step, check and skill learns the declaration from `paw`. The
declaration has two parts: named connections to the places a record can live,
and one table per kind saying whether the kind is in use, where it comes from,
where its files sit and where it is mirrored. Every key is optional, and a
profile that declares none of them gets exactly today's record.

The connections sit under `[sources.<name>]`, each with a `kind` of
`repository`, `jira`, `confluence` or `github` and the keys that kind needs,
so a repository can name two Jira sites or a shared record repository once and
use them from several kinds:

```toml
[sources.shared]
kind = "repository"
url = "git@github.com:acme/records.git"
revision = "v3"          # a tag, a branch or a commit

[sources.jira]
kind = "jira"
site = "acme.atlassian.net"

[sources.wiki]
kind = "confluence"
site = "acme.atlassian.net"
space = "ENG"
```

Each kind has its own table, `[record.research]`, `[record.requirement]`,
`[record.decision]`, `[record.defect]` and `[record.specification]`, with:

- `enabled`: `true` by default. `false` takes the kind out of use.
- `source`: `files` by default, meaning this repository's record root, or the
  name of a connection under `[sources]`.
- `dir`: for files, the directory under the record root, by default the one
  the layout declares.
- `areas`: for files, the area folders inside `dir`, each holding artifacts of
  this kind only.
- `[record.<kind>.select]`: for a tracker source, which artifacts count as
  this kind: an issue `type` the site already has, a `project` or `space`, and
  a `filter` in the tracker's own query language. For requirements, `topic`
  names the field that groups them, such as a component, a label or a parent
  issue.
- `[record.<kind>.mirror.<connection>]`: a tracker the kind is mirrored to
  while its source stays where it is, with the issue `type` or page
  `template` the mirror uses there.

A repository that keeps its decisions in area folders, its requirements in
Jira and mirrors decisions to GitHub declares:

```toml
[record.decision]
dir = "docs/adr"
areas = ["payments", "auth"]

[record.decision.mirror.github]
type = "Decision"

[record.requirement]
source = "jira"

[record.requirement.select]
project = "PAY"
type = "Requirement"
topic = "component"
```

`paw` validates the declaration when it reads the profile, and refuses one the
chain can't run, naming the key and the reason: the decision kind out of use
while design or a later step is in use, a kind the method writes (research,
decision or defect) on a source that can't create, update, keep metadata for
and version an artifact, an area folder outside its kind's directory, and a
`source` or `mirror` naming no connection. A step whose input kind is out of
use refuses and names the key that would enable it. A check that can't run
because a kind is out of use or sourced elsewhere reports itself as
unavailable, never as passed.

`paw record` prints the declaration as `paw` resolved it, kind by kind with
each value's origin, default or declared, so a skill and a person read the
same answer.

Once this is accepted, a repository can turn each kind on or off, move each
kind's files to a directory of its own choosing, split them into area
folders, and declare a tracker or another repository as a source or a mirror.
What doesn't work yet: `paw` doesn't read from or write to any source other
than this repository's files. A kind declared on another source reports every
read and check as unavailable, naming the decision that will build it, and
mirroring stays what it is today, one GitHub issue per decision or defect.

## Why

RES-0373 found that each kind's use and source can be declared one kind at a
time, that only the files in git keep every guarantee, and that a step must
refuse or report what a missing kind takes away (its conclusions 1 to 4).
Separating connections from kinds lets two kinds share a site and one kind
change its site in one line, which a flat key per kind can't do. Naming the
mirror apart from the source is what keeps the repository the system of
record while the team works in a tracker (RES-0373, conclusion 16).

Validating in `paw` follows the record's rule that a step asks `paw` and never
reads files itself (RES-0373, F8), so a skill on Claude Code and its copy on
Pi get one answer. Shipping the declaration before any adapter follows the
rule that each decision leaves a working system: today's record keeps
working, and every new source arrives as its own decision on top of a
declaration that already parses.

## Alternatives

| Option                                                           | Better at                                                                        | Why it lost                                                                                                   |
| ---------------------------------------------------------------- | -------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| Do nothing                                                       | Every approved rule holds and nothing changes for anyone                         | It meets none of the owner's cases: no kind can be turned off, moved or sourced elsewhere                     |
| A few named presets, such as `files`, `tickets` and `confluence` | Each preset is one tested whole, and a reader knows its guarantees from its name | The owner asked for granular configuration, and a team whose mix isn't a preset has no path at all (RES-0373) |
| One flat table of keys per kind, with the site in every kind     | Shorter for a repository that uses one tracker                                   | Two kinds on one site repeat the site, and moving a site means editing every kind                             |
| Each source and adapter decided and built in this decision       | The owner's widest case works in one release                                     | It is several pull requests' worth of work, and a decision is one reviewable change                           |

## What it costs

The profile gains two tables and a validation that has to keep pace with
every kind and every source, and each refusal is a message to word and test.
Every skill that reads the record learns to ask `paw record` instead of
assuming the layout's directories, which is a change on the Claude Code and
the Pi side. A reader of a repository's guarantees now has to read its
profile, or run `paw record`, to know which of them hold.

The strongest objection is that this ships a declaration for sources nothing
reads yet: a repository can write `source = "jira"` today and get only
"unavailable" back, which looks like a broken feature. I accept it because
the alternative, building the declaration and the adapters together, is
several pull requests in one, and because every unavailable report names the
decision that will build the source, so the reader knows it is a promise and
not a defect.

Written as a premortem: six months on, the declaration has grown a key for
every special case, the validation table no longer matches the chain, and a
repository with a valid-looking profile gets a step that silently skips its
coverage check. That failure is why every check this declaration disables
must report itself as unavailable, and why the validation lives in `paw`,
where a test covers each refusal, and not in a prompt.

## What would reverse it

- The postponed requirements wait until this decision is done and a later
  decision builds a source or a mirror other than this repository's files.
- If a repository needs two sources for one kind at once, such as half its
  requirements in Jira and half in files, a kind's single `source` key is the
  wrong shape and this decision is revisited.
- If no repository declares anything but the defaults within two releases of
  this decision, the declaration costs more than it gives and is withdrawn.

## Consequences

`paw` gains a `record` subcommand and reads `[sources]` and `[record.<kind>]`
tables. The layout's directories become defaults the profile can override.
The table of profile keys gains each new key with its reason. The steps and
checks that read a kind call `paw` for its directory and its use. SPC-1070,
which states where the record lives, and SPC-1080, which states the profile,
change to state the declaration. The method skill and the route skill change
on both platforms. Every postponed requirement waits on a later decision for
its source or its mirror.

## How I will know it was realised

1. A profile with no `[sources]` and no `[record.<kind>]` table gives
   byte-identical output from `paw check`, `paw status` and `paw index` on
   this repository's record before and after the change.
2. `paw record` on this repository prints all five kinds as in use, sourced
   from files, in the layout's directories, each marked as a default.
3. A test profile that turns specifications off makes `paw ready implement`
   report the specification check as unavailable, and makes `paw check`
   report coverage as unavailable, each exiting non-zero.
4. A test profile that turns decisions off while design is in use is
   refused, naming `record.decision.enabled`.
5. A test record whose decisions sit in `docs/adr/payments/` and
   `docs/adr/auth/` passes `paw check` and lists both areas' decisions in
   one index with unique identifiers.
6. A test profile that sources requirements from a Jira connection makes
   `paw show` on a requirement report the source as not built yet, naming the
   decision that builds it.

## What this does not settle

- How `paw` reads, writes, snapshots or mirrors Jira, Confluence, GitHub or
  another repository. Each is a later decision.
- The spelling of an identifier from another source, which the first source
  decision settles.
- How a repository migrates its record from one source to another.
- Whether `[tracker]` stays once `mirror` tables exist. It keeps working as
  today's mirror of decisions and defects to GitHub until a later decision
  replaces it.

## Plan

1. `paw` reads `[sources.<name>]` and `[record.<kind>]` from the profile,
   resolves every key to its declared value or the layout's default, and
   prints the result with `paw record`, closing REQ-5700, REQ-5702 and
   REQ-5754. A profile with neither table resolves to today's record
   unchanged, closing REQ-5704. It touches `crates/meow/src/profile.rs`, a new
   module for the record declaration, and the table of profile keys in
   SPC-1080.
2. `paw` refuses a declaration the chain can't run, naming the key and the
   reason: decisions out of use while design is in use, a kind the method
   writes on a source that can't keep it, an area outside its kind's
   directory, and a `source` or `mirror` naming no connection, closing
   REQ-5710 and REQ-5734. It touches the declaration module and its tests.
3. Every subcommand that finds a kind's artifacts takes the directory and the
   areas from the declaration, so artifacts in `dir` and in each area folder
   are found, indexed and allocated identifiers unique across the areas,
   closing REQ-5724 and REQ-5726. It touches `crates/meow/src/record.rs` and
   the identifier allocation.
4. `paw ready` refuses a step whose input kind is out of use, naming the key
   that enables it, and `paw check`, `paw status` and `paw show` report each
   check a disabled or foreign-sourced kind prevents as unavailable, never as
   passed, closing REQ-5706 and REQ-5708. It touches the gate and the checks
   in `crates/meow/src/record.rs`.
5. The method skill and every prompt that names a record directory ask
   `paw record` instead, on Claude Code and on Pi in the same change, and
   SPC-1070 and SPC-1080 state the declaration, closing REQ-5730 and
   REQ-5740. The route skill names no kind's directory, and its rule against
   any command before its report keeps it to the profile's `[record]` root,
   so it is unchanged. It touches `plugins/meow-flow/skills/`,
   `packages/meow-flow/skills/` and the two specifications.
