---
id: SPC-1070
artifact: spec
status: live
revised: 2026-12-17
states:
  [
    REQ-3678,
    REQ-4602,
    REQ-0137,
    REQ-0145,
    REQ-0216,
    REQ-0219,
    REQ-3528,
    REQ-0223,
    REQ-0234,
    REQ-0246,
    REQ-0247,
    REQ-0396,
    REQ-0398,
    REQ-0514,
    REQ-0520,
    REQ-0521,
    REQ-0525,
    REQ-0530,
    REQ-0540,
    REQ-0552,
    REQ-0554,
    REQ-0556,
    REQ-0558,
    REQ-0560,
    REQ-0562,
    REQ-0568,
    REQ-0569,
    REQ-0570,
    REQ-0571,
    REQ-0572,
    REQ-0573,
    REQ-0574,
    REQ-0576,
    REQ-0578,
    REQ-0580,
    REQ-0587,
    REQ-0588,
    REQ-0592,
    REQ-0594,
    REQ-0622,
    REQ-0626,
    REQ-3676,
    REQ-0654,
    REQ-1662,
    REQ-1673,
    REQ-2668,
    REQ-2864,
    REQ-2866,
    REQ-2868,
    REQ-2878,
    REQ-2880,
    REQ-3242,
    REQ-3240,
    REQ-2882,
    REQ-2884,
    REQ-2886,
    REQ-2912,
    REQ-2914,
    REQ-2923,
    REQ-2924,
    REQ-3004,
    REQ-3008,
    REQ-3009,
    REQ-3010,
    REQ-3011,
    REQ-3012,
    REQ-3014,
    REQ-3016,
    REQ-3018,
    REQ-3019,
    REQ-3020,
    REQ-3102,
    REQ-3168,
    REQ-3190,
    REQ-3654,
    REQ-0610,
    REQ-0612,
    REQ-0628,
    REQ-0666,
    REQ-0667,
    REQ-0668,
    REQ-0670,
    REQ-2662,
    REQ-3046,
    REQ-5302,
    REQ-5304,
    REQ-5306,
    REQ-5308,
    REQ-5310,
    REQ-5312,
    REQ-5314,
    REQ-5400,
    REQ-5404,
    REQ-5406,
    REQ-5418,
    REQ-5420,
    REQ-5500,
    REQ-5504,
    REQ-5506,
    REQ-5510,
    REQ-5516,
    REQ-5518,
    REQ-5522,
    REQ-2876,
    REQ-5412,
    REQ-5414,
    REQ-5534,
    REQ-5536,
    REQ-5538,
    REQ-5540,
    REQ-4304,
    REQ-4306,
    REQ-4308,
  ]
---

# Checking the record

## Scope

This covers `paw check`, the program that checks a repository's record: where
it finds the record, the layout it reads it by, what each check reports and
how it exits. It also covers the commands that write the record, `approve`,
`done`, `withdraw`, `count`, `upgrade` and `reset`, because each leaves a
record the checks pass.

How artifacts name one another, and `show`, `index`, `new` and `find`, belong
to the specification of the record's relations. Which kinds a repository keeps and where each comes from is
SPC-1410's. The documentation index and links outside the record are this
repository's own, and `tools/` checks them.

## Boundary

| Surface                             | What it is                                                                                                          |
| ----------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `.meowpaw/profile.toml`, `[record]` | Where the record lives                                                                                              |
| `plugins/meow-flow/bin/paw`         | The program: `check`, `check <name>`, `check frozen`, `approve`, `withdraw`, `done`, `count`, `upgrade` and `reset` |
| `crates/meow/src/record.rs`         | The program's source, `meow record`, with `record/upgrade.rs` and `record/reset.rs`                                 |
| `plugins/meow-flow/lib/layout.toml` | The record's layout, as data                                                                                        |
| `plugins/meow-flow/README.md`       | The unit's documentation page                                                                                       |

## Behaviour

### Where the record lives

```toml
[record]
root = "project"
```

`root` is a path relative to the repository's root, and it may lead outside it,
to a folder or to another repository's checkout (REQ-0520, REQ-0521). Where the
profile declares no root, the record is at `project/`. Where the path doesn't
exist, the program names it, checks nothing and exits 1, because a record that
can't be found isn't a clean one.

Under the root, each kind's directory is the one the layout declares, unless
`[record.<kind>]` declares another with its area folders, and a kind the
profile takes out of use or sources elsewhere is read from no file, as
SPC-1410 states. Every subcommand reads the kinds through that one resolution,
and `paw record` prints it.

### The checks

`paw check` runs six checks and `paw check <name>` runs one:

| Check          | Reports                                                                                                                                                                                                                                                          |
| -------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `front-matter` | A missing field its kind requires, a field its kind forbids, an empty field its kind must fill, a revision that isn't a past date, a status outside its kind's vocabulary, a retired field or status, and a profile's declared kind that is malformed (REQ-0573) |
| `identifiers`  | A file whose name and identifier disagree, an identifier used twice, a second vision, and a citation that resolves to no artifact and that git history never held                                                                                                |
| `relations`    | An identifier in a relation field that doesn't resolve, a link inside the record whose target doesn't exist (REQ-0654), and a conflict between ranked kinds                                                                                                      |
| `coverage`     | A requirement an approved decision addresses that no specification states (REQ-0246), a draft or retired provider up an artifact's chain, and an onboarding report that misplaces a document                                                                     |
| `shape`        | An artifact missing a section its kind requires or not opening with the one it must (REQ-0145), a retired section, a directory named for an archive, and a living document citing a withdrawn requirement                                                        |
| `rules`        | Each named content rule the layout declares, which a section or a field can't express                                                                                                                                                                            |

The coverage check is the decomposition's named coverage check, and `check`
runs it on every change (REQ-3102). It also prints how many requirements in
force land in a decision or an archived task, and says an empty record's
coverage is zero and not complete. A decision may address any number of
requirements, and any number of decisions may address one requirement.

Each finding is printed as `<file>:<line>: <what>`, or `<file>: <what>` where no
one line holds it, with the file relative to the repository's root, or absolute
where the record lies outside it. Each check ends with a line counting its
findings. No check writes a file (REQ-0137).

`paw check` exits 0 when no check found anything and 1 when any did. A check
that needs a kind the profile takes out of use or sources elsewhere, which is
coverage for requirements, specifications and decisions and relations for
every kind, prints `<check>: unavailable:` with the key that decides it, and
`paw check` exits 3 where nothing else was found, because a check that couldn't
run hasn't passed (SPC-1410).

### The layout

The unit carries the layout `CLAUDE.md` states, as data: for each kind, its
prefix, its directory under `root` or its one file, its required, optional and
forbidden front matter fields, its status vocabulary, the sections it must
carry, and its content rules. The record keeps no committed `README.md` index
files (REQ-5420); `paw index` computes any kind's listing on demand directly
from the tree (REQ-5418), while any orientation `README.md` in a directory is
skipped during record walks. The kinds are
the vision, the reset's mapping, the onboarding report, specifications,
research, requirements, decisions, defects and insights, and the epic and the
task as archived kinds, which "Archived kinds and the upgrade" below states.

One file holds one artifact, named for its identifier, in the directory of its
kind, with its kind, status and revision in its front matter (REQ-0514). The
requirements are the exception, grouped one topic to a file, as "Grouped
requirements" states. The numbered kinds are research, requirement, decision,
defect and insight, the archived epic and task keep their numbers, and the
vision, the mapping and the onboarding report are named (REQ-0540).

The stored statuses come from one vocabulary, `draft`, `approved`, `done`,
`withdrawn`, `rejected`, `superseded` and `live`, and each kind declares which
it stores (REQ-0587, REQ-0588). A decision keeps `withdrawn`, `rejected` and
`superseded` as three statuses (REQ-2668). Of the kinds in use, only decisions
and defects store `done`, which `paw done` writes (REQ-3678). Observed statuses
such as `open`, `in-progress` and `closed` are derived and never stored, as the
specification of the record's relations states.

A grouping field is one of `milestone`, `parent`, `project`, `sprint`,
`iteration`, `label` and `labels`. The layout forbids each on the decision and
the defect, so the front matter check reports one whatever the record's
status, because a decision or a defect is its own unit of work, as the
specification of the chain states, and nothing else groups it. A grouping written under a field name outside that
list isn't reported.

The layout records every retired field, status and section with what replaced
it, and the checks refuse a record or a kind carrying one, so a retired name is
never reused (REQ-3010, REQ-3011).

### Content rules

For each kind the layout declares its content rules, and the scope of each:
every record of the kind, or drafts only. A rule applies to drafts only where
an approved record already breaks it, because an approved record is frozen and
a check that fails on it can't be fixed without rewriting what someone
accepted. `verification-kind` reaches every requirement, because none breaks it
and `paw status` reads every approved requirement's value to report how much
rests on judgement.

| Kind        | Every record                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Drafts only                                                                                                                                                                                                                    |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| vision      | sections Who it is for, Quality goals, What it will not do and Risks; no date, no restated requirement, and at most 2,000 words                                                                                                                                                                                                                                                                                                                                                                                                    |                                                                                                                                                                                                                                |
| mapping     | `base`; every artifact the record held at the base has one outcome (`mapping-complete`)                                                                                                                                                                                                                                                                                                                                                                                                                                            |                                                                                                                                                                                                                                |
| research    | sections Summary, Method, Conclusions and Sources, opening with Summary (REQ-0216, REQ-0219, REQ-3528, REQ-2864, REQ-2866)                                                                                                                                                                                                                                                                                                                                                                                                         | each source line carries a date (REQ-2868); the body cites no requirement (REQ-0223)                                                                                                                                           |
| requirement | `topic`, `class` and `verification`; no `priority`, `owner` or `difficulty` field (REQ-2878); `verification` holds one of `static`, `behavioural`, `evaluation` and `judgement` (REQ-1662); a requirement it `replaces` is gone from the record (`replaced-gone`); optional `tests` holds non-empty repository-relative `<path>` or `<path>#<test-name>` entries resolving under the repository root (with `<test-name>` present in the UTF-8 file) and is absent on `verification: judgement` (`tests-exist`, REQ-4304, REQ-4306) | one verified by judgement carries `verifier` (REQ-2882); its statement carries one keyword, leans on no neighbour and prohibits with `MUST NOT` (REQ-2880, REQ-3242, REQ-3240); it names its ground (`names-ground`, REQ-2876) |
| decision    | `addresses` names a requirement or `postpones` does (REQ-0234); sections Decision, Why, Alternatives, What it costs, What would reverse it and Consequences (REQ-0247, REQ-0556, REQ-0560, REQ-0562); the alternatives table has a column saying why each lost (REQ-0558); each concern it names is framed by a specification heading; one that addresses work carries a `## Plan` (`plan-where-work`)                                                                                                                             | sections How I will know it was realised and What this does not settle (REQ-2884, REQ-2886)                                                                                                                                    |
| defect      | sections Reproduction, What the system does, What it should do, and why, Triage and Closed by (REQ-2912, REQ-2914, REQ-2924); no `priority` field (REQ-2923); no grouping field; `enters` names a step; a rejected one says why; a done one names the check that closed it (`closed-names-check`)                                                                                                                                                                                                                                  | `enters` once its Triage is written; one entering at implement carries a `## Plan` (`plan-where-implement`)                                                                                                                    |
| insight     | sections Evidence, What looked right and The pattern (REQ-0576); a title stating the claim, with no date and at least four words (REQ-0569); evidence holding a digit or a fenced block (REQ-0574); The pattern as the last section (REQ-0571)                                                                                                                                                                                                                                                                                     |                                                                                                                                                                                                                                |

A research record, a requirement or a decision names in `prompted-by` only a
defect or an archived task. A withdrawn record of a numbered kind opens its
body with a line naming the record that withdrew it, such as `**Withdrawn by
ADR-NNNN. Replaced by REQ-NNNN.**`, and the rules check fails one whose first
line under its title names no identifier (REQ-0628). The onboarding report's
Adoption section, where it has one, holds numbered steps.

An insight, `INS-NNNN` in `insights/`, holds one generalisable lesson apart
from decisions, requirements and history (REQ-0568). It records under What
looked right each refuted hypothesis with why it seemed correct (REQ-0576). The
`method` skill writes one only when something was learned and never on a
schedule, keeps activity in the history, and finds one with `paw find` and
never by default (REQ-0570, REQ-0572, REQ-0580). A decision records a
prediction under How I will know it was realised before the work that tests it
(REQ-0578).

### Living documents

Three kinds are living, the vision, the specification and the constitution
(REQ-0610). The front matter check fails a record of any other kind that
declares `status: live`, because no other kind's vocabulary holds it. The reset's mapping is generated from the tree and keeps `status: live`. A
living document carries `live` and no other status (REQ-0592), and the
constitution outranks every artifact (REQ-0530).

A specification carries no history (REQ-0612): the `spec-no-history` rule fails
one that carries struck text, a heading naming a tombstone or a withdrawal, or
a sentence describing a past state of the system, which a list of phrases in the layout
matches. A phrase outside the list passes until it joins the list. A
specification marks what it requires and doesn't do under a `Not built yet`
heading (REQ-5516).

A living document cites no withdrawn requirement outside a `Withdrawn` section,
because the withdrawn statement stays in its own record, which names what
replaced it, and so never interrupts the living document. No directory under
the root is named for an archive, except the directories the layout declares
for an archived kind, because a superseded record carries its status and names
its replacement (REQ-0552, REQ-0554).

`paw index specification` orders each specification after every specification it
cites, so reading it in order never needs a forward reference (REQ-0525).

### Grouped requirements

The requirements of one topic sit in one file, `requirements/<topic>.md`, whose
front matter carries `artifact: requirements` and the topic. Each requirement
is a `## REQ-NNNN` section whose fields follow as `- key: value` lines, and
`paw` reads each section as a requirement of its own, so every check,
resolution and index treats it as it treats a file (REQ-5400). The frozen
check compares a section with the same section at the base and names the
changed requirement alone (REQ-5404). `paw index requirement` lists each
topic's statements as a list with no padding, so it grows with what it lists
(REQ-5406). No committed `README.md` index mirrors decision or defect state
(REQ-5420).

A requirement names its ground, `elaborates` a research record or a
specification, or `imposed` naming the person's instruction, and the
`names-ground` rule reports a draft that names neither (REQ-2876). A
requirement that replaces others names each in `replaces`, and `replaced-gone`
reports one still in the record.

Requirements are grouped by topic because the set only grows and nothing
merged it: on 2026-12-01 about 75% of the per-file requirement index was
padding, and Vlie had added 784 requirements in November 2026. One file per
topic puts related obligations side by side, which gives a merge a place to
happen. They stay Markdown sections and not TOML rows, because a person
reviews a sentence and not a row diff, and a requirement is read more often
than it is parsed. They stay outside the specifications, because a
specification is living, the frozen check skips it, and an approved obligation
inside one would lose its freeze.

### Kinds a repository declares

A repository declares a kind of its own in `.meowpaw/profile.toml`, without
changing the harness (REQ-0666):

```toml
[record.kinds.narrative]
prefix = "NAR"
lifetime = "record"
template = ".meowpaw/templates/narrative.md"
outranks = ["research"]
```

`prefix` is the identifier's prefix in capital letters and digits, `lifetime`
is `record` or `living`, and `template` is a path under `.meowpaw/templates/`.
A declaration that lacks any of the three, whose template doesn't exist, whose
prefix another kind uses, or whose name is a kind the harness ships is a
finding (REQ-0668). Files of a declared kind sit in a directory named for the
kind under the record's root. A declared kind inherits every general
obligation: its front matter, its identifiers, its relations and, as a record,
its freezing on approval, and the declaration carries no key that turns one off
(REQ-0670). `paw index` prints a declared kind on demand like any other
non-archived prefixed kind (REQ-5418).

`outranks` is optional, and lists the kinds the declared kind wins over. Where
two artifacts of kinds in that order cite each other and state different
values for one front matter field, the relations check reports the conflict,
naming both and the order, and changes neither (REQ-0667).

### The frozen check

`paw check frozen --base <rev>` reads each record whose stored status was
`approved` or `done` at `<rev>`, through git, and compares it with the current
file. A change is reported, naming the record, as one that invalidates its
approval (REQ-0396, REQ-0398, REQ-0626), unless its kind allows it:

| Kind               | May change after approval                                                                                                                                                                                                                                                                                                                |
| ------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| decision or defect | until it is done: its `## Plan`, `## Tasks` and `## Closed by` sections, its `pr` and `revised` fields, the `issue`, `projected` and `tracked` fields that projecting it onto a tracker writes, and its status from `approved` to `done` (REQ-3676). Once done, only `issue`, `projected`, `tracked` and `revised` may change (REQ-0594) |
| requirement        | its optional `tests` and `revised` fields only, so test links can be recorded and refactored after approval while its obligation, status and other fields remain frozen (REQ-4308)                                                                                                                                                       |
| every record       | the removal of a field or a section the layout retired, which is a change of format and not of what was approved; text added or changed under a retired heading is compared                                                                                                                                                              |
| every record       | its status to `withdrawn` or `superseded`, and any change that adds a line naming its authority: `Amended by` or `Corrected by` a decision or a defect, or `Amended by the reset` in a change that writes the reset's mapping (REQ-5510)                                                                                                 |
| living document    | anything: the vision, a specification and the mapping are never frozen (REQ-0622)                                                                                                                                                                                                                                                        |

An insight is a record like any other, so its whole file is frozen once
approved, and a later lesson on the same subject is a new insight that cites
it (REQ-2662).

A record approved or done at `<rev>` whose identifier no file in the working
tree carries is reported as deleted, because deleting it is the largest change
to it (REQ-0398). The deletion passes where a decision or the reset's mapping
that changed in the same change names it (REQ-5510). A record that moved keeps
its identifier at its new path, so it isn't reported as deleted, and a draft or
a living document is never reported. The check also reports a line added since
the base that cites a commit hash as the revision a check ran at, as SPC-1060
states.

Without `--base`, the check compares with `HEAD`. It isn't among the checks
`paw check` runs with no name, because it needs a base and git, and it compares
nothing where the record lies outside the repository.

### Writing the record

A status change that implies an edit to another record is one command
(REQ-3678). Each command changes the lines it owns and leaves the rest of the
file as it found it, and its result passes `paw check` without the command, so
a hand edit stays valid (REQ-4602).

- `paw approve <id>...` sets each draft to `approved` where no check reports
  anything about it, and otherwise prints those findings and changes nothing.
- `paw done <record> --pr <number>` stores `done` and `pr:` on an approved
  decision or defect, in the pull request that completes it, so the merge
  closes it (REQ-3678). It refuses a decision that addresses work and carries
  no plan, and a defect whose Closed by is empty or opens with "Not" or "Open".
- `paw withdraw <requirement> --by <decision> --replaced-by <id>...` ends an
  approved requirement. A requirement in a grouped file is deleted, and the
  decision that ends it names it, because git history keeps what it said. A
  requirement held in its own file gets the tombstone and `status: withdrawn`.
- `paw count` prints each kind's count by status and the number of
  identifiers, which a migration's evidence carries before and after
  (REQ-3020).

Writing commands touch only the target record files and write no `README.md`
index (REQ-5420).

The `method` skill runs a change to the record's shape as expand, migrate and
contract, accepting both forms until every record moves and naming the release
that removes the old form (REQ-3004, REQ-3008, REQ-3009). It migrates or
grandfathers a new obligation, edits structured data as structured data, and
splits a migration into reviewable parts with the mechanical apart from the
editorial (REQ-3012, REQ-3014, REQ-3016, REQ-3018, REQ-3019).

### Deletion and the reset

The identifiers check reports a citation of any kind's identifier, in the prose
of a living document or the repository's other Markdown outside code, that
resolves to no artifact and that git history never held (REQ-5518). A deleted
identifier resolves through git to where it was deleted, and `paw new` never
allocates a number git has seen. Git history is the only
archive, because an `archive/` directory would go on being read by search and
by `paw index`.

`paw reset` writes nothing and prints, where no mapping exists, the mapping it
would write, one outcome for every artifact the record holds (REQ-5534). A
requirement, a specification, the vision, a decision in work and an open
defect start as kept, and everything else as dropped with its reason. Where no
mapping exists, `paw reset --write` writes it with the commit it read as
`base`, and refuses while the record holds changes no commit has (REQ-5536).
Where the mapping exists, `paw reset` lists what it would delete, and
`--write` deletes each artifact the mapping doesn't keep, a section of a
grouped file included, and nothing else (REQ-5538). With nothing left to
delete it says so and changes nothing (REQ-5540).

The reset's mapping, `reset.md`, carries a `base` and one line for every
artifact the record held there: `- <id>: kept`, `merged into <id>`,
`moved to <id>` or `dropped: <reason>`. The `mapping-complete` rule reports an
artifact it gives no outcome, a kept artifact or a target not in the record,
a drop with no reason and a base git can't read (REQ-5504, REQ-5506). After a
reset the record holds the vision, the specifications, the requirements, the
defects not done, the decisions still in work and the mapping
(REQ-5500), and every defect not done keeps its identifier and its file
(REQ-5522). Once the reset merges, a change of its own deletes `reset.md`,
and git history keeps it.

A reset needs no decision. The mapping names every deletion, a requirement the
reset rewords carries `Amended by the reset`, and the person who runs the reset
approves its pull request, so the frozen check takes the mapping written in the
same change as the authority for both (REQ-5510). A line naming the reset in a
change that writes no mapping authorises nothing.

The program makes every deletion and the agent makes every judgement, because
writing the mapping and deleting what it drops are mechanical, while merging
two obligations is editorial and no program can check that a merge kept both.
The `names-ground` rule binds a draft requirement only, so a repository's
approved requirements pass the checks they passed before the rule existed.

The mapping check proves that every artifact has an outcome, not that the
outcome is right, so the person approving a reset reads every `dropped` and
`merged` row. Two conditions would change how a reset is run:

- A defect whose cause is an obligation the mapping marks dropped or merged,
  and that no requirement states, found within three months of a reset: a
  consolidation then lost obligations, and requirements go back to one
  obligation each until a program can check a merge.
- A mapping that the person approving it can't read in one sitting: the reset
  then splits by topic into several pull requests, each passing the checks,
  with the deletion last.

### Archived kinds and the upgrade

The layout declares the epic and the task as archived kinds, in
`archive/epics/` and `archive/tasks/`, with `archived = true`. `paw` reads both,
so an `EPC-` or `TSK-` citation resolves and `paw show` prints the record
(REQ-5304), and a done archived task closes the requirements it `closes`. `paw new
epic` and `paw new task` refuse with exit 1, and `paw template` knows neither
kind, so neither can be written. The layout gives the archived kinds no
content rule.

A record still holding `epics/` or `tasks/` at its root is in a retired form.
Every `paw` command but `upgrade` and `count` reports that one finding, naming
`paw upgrade`, and exits 1, because a second working form would never retire.
`paw status --waiting` lists the drafts as it always does, because it runs at
the start of every session and says nothing unless something waits.

`paw upgrade` moves a record to the form the harness requires, and
`/meow-flow:upgrade` runs it as the specification of the chain states. With
no flag it reports each move and writes nothing, and exits 0 (REQ-5302).
`paw upgrade --write` makes the moves:

1. It adds each open task as a step of the `## Plan` of its live authority, the
   draft or approved decision or defect that authorises it directly or through
   its epic, naming the archived task, and writes `folded-into:` on the task
   (REQ-5306). It opens a `## Plan` where the record has none.
2. It reports an open task with no live authority as needing a decision, leaves
   it with no `folded-into:` and places it nowhere, because placing it would
   invent an authorisation (REQ-5308).
3. It stores `done` on each approved decision and defect the old marks derive as
   complete, because nothing can compute that once the marks are archived
   (REQ-5310). The tasks' marks, an epic's Not covered section and a defect's
   Closed by feed that one reading, which `crates/meow/src/record/upgrade.rs`
   holds. A finished task whose status doesn't say so gets `done` or
   `withdrawn`.
4. It moves `epics/` and `tasks/` to `archive/epics/` and `archive/tasks/`, each
   file otherwise unchanged (REQ-5304). A file that can't be read as a record
   moves unread, and the run refuses before it writes anything where the
   archive already holds a file of the same name.
5. It removes `epic` from `[unattended] gates` in the profile, touching only that
   list (REQ-5312).
6. It moves each requirement held one to a file into its topic's file,
   appending a section that keeps its identifier, its fields in their order and
   its text, then removes the file it came from (REQ-5412).

The directories move after the records are written, and a requirement's file
is removed only after its section is written, so a run that stops leaves each
artifact in one place and the next run finishes it. The run also reports an
approved decision that addresses work and has no plan or task, and a template
under `.meowpaw/templates/` for a retired kind, which it leaves alone because it
is the repository's own file. On a record already in the form, the command
prints `nothing to upgrade` and changes nothing (REQ-5314).

Until a repository upgrades, its record passes the checks it passed before:
the ground rule holds a draft requirement only (REQ-5414), and no kind requires
a committed index (REQ-5420).

### The program

The program is `meow record`, the `record` subcommand of the native tool, built
as SPC-1080 states. A person runs it as `paw`, the name of the unit's launcher,
and every usage line and message it prints names it `paw` (REQ-3168). The unit
is `meow-flow` (REQ-3190), and the marketplace ships no unit whose only purpose
the chain doesn't have (REQ-3654). The launcher runs the shared binary
`meow-core` ships for the machine and names the unit's `lib/layout.toml` in
`MEOW_LAYOUT`, unless the caller named another layout. Where there is no binary
for the machine, or the layout can't be read, the record is reported as not
checked and the program exits 3, never 0.

### This repository

`.meowpaw/profile.toml` declares `root = "project"`, and the `test` stage runs
`paw check` (REQ-1673). `tools/check_index.py`, `tools/check_links.py` and the
checks over the harness's own units stay in `tools/`.

Every requirement is checkable by one of the four kinds of check its
`verification` field names, and a test pins that the rules check fails any
other value (REQ-1662). The record stays at the repository's root in a
repository with parts, and only the specification divides by part, because one
record answers what the project decided for every part (REQ-3046).

## Failure paths

| Condition                                                                                                | What happens                                                                         |
| -------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| No profile, or no `[record]` table                                                                       | The record is looked for at `project/`                                               |
| The profile can't be parsed                                                                              | The reason is printed, exit 1                                                        |
| `root` doesn't exist                                                                                     | Nothing is checked; the missing path is named, exit 1                                |
| A file of no known kind under `root`                                                                     | Reported as an artifact of no known kind                                             |
| A declared kind without its template                                                                     | A finding naming the kind and the missing key or file                                |
| The record holds `epics/` or `tasks/`                                                                    | One finding naming the upgrade, exit 1, from every command but `upgrade` and `count` |
| Two ranked kinds disagree                                                                                | A conflict naming both artifacts and the order                                       |
| A decision's concern framed nowhere                                                                      | A finding naming the decision and the concern                                        |
| `paw new epic` or `paw new task`                                                                         | Refused, saying a decision or a defect carries its plan, exit 1                      |
| `paw approve` on a draft a check reports                                                                 | The findings are printed and nothing changes, exit 1                                 |
| `paw done` on a record not approved, a decision with no plan, or a defect whose Closed by names no check | Refused, with the reason, exit 1                                                     |
| `paw reset --write` with changes no commit has                                                           | Refused, nothing written, exit 1                                                     |
| `paw check frozen` on a record outside the repository                                                    | Nothing is compared                                                                  |
| An unknown check named                                                                                   | An error naming the six checks, exit 2                                               |
| No binary for the machine, or no layout                                                                  | The record is reported as not checked, exit 3                                        |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Checks a repository's record: its layout, front matter, identifiers, relations, coverage and rules.

### What it depends on

`meow-flow` lists `meow-core`, `meow-prose` in its `requires.toml`.

### What depends on it

`meow-loop` list `meow-flow` in their `requires.toml`.

### Where its data lives

The record under the root `[record] root` names, `project/` by default, read by the layout in `lib/layout.toml`.

### What crosses a trust boundary

Repository Markdown files, `.meowpaw/profile.toml` and git object history (`git show`, `git ls-files`) are read as untrusted data by `paw`; read-only checks write nothing, and mutating commands (`approve`, `done`, `withdraw`, `upgrade`, `reset`, `onboarding remove`) write only inside the declared record root and repository.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-flow` installs as a plugin from the marketplace, `plugins/meow-flow/`, and ships as the Pi package `packages/meow-flow/`.
