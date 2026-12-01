---
id: RES-0371
artifact: research
status: draft # draft, then approved; a later finding is a new record
revised: 2026-12-01
elaborates: RES-0369
---

# A reset that deletes the record fails its own gate, and the checks can't see the loss

## Summary

A reset that deletes the old records can't pass the gate as the checks stand.
Removing the decisions leaves every approved requirement without the provider
ADR-2740 requires, and removing the research breaks the `elaborates` field every
requirement carries. The checks also miss most of the loss: the frozen check
compares only files still on disk, and the identifier check reads only
requirement citations outside the record.

A reset can pass if it moves records instead of deleting them, or if it lands
with four check changes first: the provider rule, the frozen check, the
identifier check and identifier allocation. It also needs a list of retired
identifiers and a mapping table a person checks. The constitution's principle
on approved records has to name what a reset does to them.

The owner answered the two questions the comparison waited on, on 2026-12-01:
consolidated requirements replace the approved ones, and the reset lands
together with RES-0370's storage change as one change. So deletion of
withdrawn and replaced requirements is in scope, and the identifier and check
changes come first in that one change. The owner also required the reset to
be AI-driven, so an agent writes the rebuild and a program checks what it can
count. The owner then ruled out keeping an archive: the old decisions,
research, epics, tasks and closed defects are deleted, whatever is still worth
knowing moves into the specifications, and git history is the only archive.

## The question

The owner asks for a reset. The record keeps specifications, requirements and
known defects, and the old decisions, research, tasks and epics go. An AI
rebuilds the specifications, implemented and unimplemented, and the
requirements from the old records, simplifying them and dropping the cancelled
ones, and decisions start again from an empty list. RES-0370 studies how
requirements, decisions and defects are stored and synchronised with GitHub,
and this record takes that format as an input.

The assumption behind the question is that the history costs more than it
buys, and that a record without the old decisions and research still passes
the gate. Both assumptions are tested below, because an assumption every
option shares turns invisible once the options exist.

The findings answer eight questions: what the history costs, what it buys,
who reads it, whether the constitution allows a reset, which checks must
change, how the rebuild is checked, how unbuilt behaviour is marked, and where
the reset sits against the format change.

## Method

I read these sources at the trunk after #1151 on 2026-12-01: `CLAUDE.md`,
`project/README.md`, `project/vision.md`, SPC-1070, SPC-1090, SPC-1100,
`plugins/meow-flow/lib/layout.toml`, ADR-1240, ADR-2740, ADR-3090, ADR-1330,
RES-0369, BUG-1360, the front matter and opening sections of the seven
approved decisions, `crates/meow/src/record.rs` at the ranges cited, and
`crates/meow/src/record/upgrade.rs`, lines 1 to 80.

I searched the tree for approved decisions and defects by front matter and for
citations in `project/specs/` and `plugins/`. The record's counts come from
`paw count`, exit 0 at the trunk after #1151 on 2026-12-01: 1,288 requirements (1,082
approved, 206 withdrawn), 151 decisions (7 approved, 131 done, 13 superseded),
89 defects (1 approved, 87 done, 1 withdrawn), 182 research, 34
specifications, 115 archived epics and 394 archived tasks.

I didn't search `docs/`, and I didn't read the text of the 1,082 approved
requirements, so I give no estimate of how far consolidation shrinks them. The
citation counts outside `project/`, 260 files citing a requirement and 216
citing a decision, research, epic or task, come from one `grep -rl` over
`plugins`, `crates`, `docs`, `tools`, `packages` and `CLAUDE.md` and weren't
re-counted. For Vlie I counted files only (F33).

## Findings

### What the history costs

F1. The index exceeds one read. `project/README.md` runs 934 lines, and
lines 372 to 934 list the archive. A reader's tool stops at line 679 of it. I
didn't time the read or count its tokens.

F2. Search reads the whole record. SPC-1100 says `paw find` prints
`exhaustive: read <n> artifacts`, because it reads every artifact under the
root, so its cost grows with the record. I didn't measure it.

F3. Old text drifts from the new form. RES-0369 counts 139 requirements that
use "task" or "epic", 79 of them stating the old decomposition itself. This is
a measured cost of old requirement text, and it argues for consolidating
requirements, not for deleting decisions.

### What the history buys

F4. A deleted record stops resolving. SPC-1100 says a withdrawn artifact
resolves and prints its status, "so an identifier resolves forever", and
deletion ends that guarantee.

F5. Twelve requirements stay closed only through archived tasks. RES-0369
found twelve closed requirements with no done decision behind them, and
SPC-1100 closes a requirement on a done decision or a done archived task.
Deleting the archive reopens them.

F6. The decisions hold the only record of rejected options. The vision names
a reader who wants "a record of what was decided and why, that outlives the
tool" (`project/vision.md`, Who it is for), and each decision's Alternatives
section says why each option lost. Deleting the decisions deletes those
reasons.

F7. The last retirement rejected deletion. ADR-3090 lists "Delete the old
records" among its alternatives, and it lost because 138 citing records would
dangle and history would leave the record. ADR-3090 also leaves "Whether
requirements themselves are worth keeping" open.

### Who reads the old records

F8. Every specification cites old records. All 34 files in `project/specs/`
cite requirement identifiers, 2,473 times in all, and the same 34 cite
decision, research, task or epic identifiers.

F9. Skills, tests and the program cite decisions. At least 80 files under
`plugins/` cite a decision, research, task or epic identifier, including the
method skill, the route skill, the implement step and
`plugins/meow-flow/tests/test_record.py`. The search stopped at 80, so the
total can be higher. Nineteen of the first 80 are changelogs. The program's
own message names ADR-3090 (`crates/meow/src/record.rs`, line 4531).

F10. The program reads decisions and research for its gates. `paw ready` for
requirements needs each named research record approved, and for design each
named requirement approved (SPC-1090, The gate). `paw status` derives each
requirement's state from the decisions and archived tasks that address or
close it (SPC-1100).

### What a deletion does to the gate

F11. The provider rule fails every approved requirement no approved decision
addresses or postpones. The relations check holds it (`record.rs`, lines 1675
to 1695), as ADR-2740 decides, so deleting every decision leaves all 1,082
approved requirements unprovided.

F12. The seven approved decisions are postponing decisions. Each has
`addresses: []`, and together they carry 50 postponements: ADR-3010 11,
ADR-1340 8, ADR-1360 1, ADR-3030 1, ADR-2430 8, ADR-2440 5 and ADR-3000 16. A
postponed requirement's provider is its postponing decision (ADR-1330), so
dropping the seven drops 50 providers.

F13. Deleting the research breaks the requirements. A requirement carries
`elaborates` as a required field (`layout.toml`, the requirement kind), and the
relations check reports a relation naming a missing file (`record.rs`, lines
1600 to 1606). The research index is itself a research record,
`research/RES-0001-synthesis.md` (`layout.toml`, line 86).

F14. The frozen check can't see a deleted approved record. `check_frozen`
walks the records still on disk (`record.rs`, lines 629 to 641), so a deleted
file is never compared. Only the loop runner's `crossings` reports an approved
record gone from its path (`record.rs`, lines 3339 to 3346), and only inside a
run. A deletion passes `paw check frozen`.

F15. The identifier check misses most dangling citations. It reports a
missing file only for requirement citations in the record and in other
Markdown (`record.rs`, lines 1555 to 1569). For other kinds it checks relation
fields and links in the record (`record.rs`, lines 1574 to 1608). A deleted
decision named in a specification's body or under `plugins/` passes every
check.

F16. Allocation can reissue a number no file names. `paw new` treats a number
as taken only while a file names it (`record.rs`, lines 4551 to 4560), and the
retired names in `layout.toml` cover fields, statuses and sections and no
identifiers. A deleted, uncited identifier can be issued again, which ADR-1240
forbids because reuse gives old citations a new meaning and nothing fails.

F17. Withdrawal needs a live authority and live replacements. `paw withdraw`
refuses unless `--by` names a decision in the record and each `--replaced-by`
names an existing record (`record.rs`, lines 4867 to 4902). Withdrawal keeps
the file as a tombstone (SPC-1070), so consolidation by withdrawal runs before
the old decisions go and doesn't reduce the file count.

### What the constitution and the vision allow

F18. The living-and-record principle allows withdrawal and amendment and
forbids rewording. `CLAUDE.md` says a later truth arrives as a new record and
a requirement is withdrawn instead of reworded. It doesn't name deletion, and
the frozen check can't see one (F14), so nothing holds the principle against
a deletion.

F19. Living documents can be rebuilt whole. SPC-1070 leaves the vision,
specifications and indexes unfrozen, so a specification can be replaced in
one change. A specification carries no history, and `layout.toml`, line 26,
lists the phrases that show it: "previously", "no longer", "used to", "an
earlier version" and "was replaced".

F20. The vision forbids deleting a document nobody placed. It says: "Delete
anything it hasn't placed. Every existing document gets one of four outcomes -
migrated, cited as a source, superseded, or discarded with the reason
recorded" (`project/vision.md`, lines 132 to 134). A reset that deletes gives
every removed record one of those outcomes.

F21. The maintenance clause names the layering model, the stage contract and
the step chain, and `CLAUDE.md` requires a decision before a change to any of
them. A reset that keeps the six steps changes none, and one that removes
research from the chain changes the chain's input (SPC-1090, The steps).

F22. Archived records may escape the frozen check. SPC-1070 states that
`paw check frozen` doesn't compare an archived record, while the check's code
skips only index, living and absolute-path files (`record.rs`, lines 633 to
641). I didn't confirm how archived records enter the list the check walks.

F23. I didn't confirm whether the provider rule reads archived decisions as
providers. A reset that moves decisions into an archive depends on it.

F24. `paw upgrade` is a precedent for a repeatable record operation. It
previews with no flag, writes with `--write`, moves files and never deletes
them, and prints nothing to upgrade on a second run (SPC-1070, The upgrade).

### The approved work the reset carries

F25. The seven approved decisions are unfinished work. Each postpones
requirements that stay in force, and each stays a provider only while approved
(F11, F12).

F26. BUG-1360 is the one approved defect. It enters at research, violates a
requirement in force and reads "Not closed" under Closed by, with its cause
unknown.

### How a rebuild is checked

F27. No agent reviews a record. SPC-1090, The review, says the person who
approves its pull request reads it, so a content check of a rebuild falls to a
person or a program.

F28. The coverage check reads identifiers and not text. It checks that each
requirement an approved decision addresses appears in some specification's
`states` list (`record.rs`, lines 1893 to 1921), so it can't show that a
rebuilt specification states the obligation.

F29. A living specification can't cite a withdrawn requirement anywhere. The
withdrawn-citation rule exempts only a section whose heading begins
"Withdrawn" (`record.rs`, lines 2293 to 2315), and the spec-no-history rule
reports that heading (`record.rs`, lines 2849 to 2861). The mapping table from
old identifiers to new ones has to sit outside the specifications.

F30. Unbuilt behaviour has no marker. `project/README.md` says a
specification "states the part as it is", while the coverage check requires an
approved decision's requirement to appear in a specification (F28). Unbuilt
behaviour needs a specification statement under a convention, or a
postponement under ADR-1330. The shape check reports only missing or retired
sections, so an added "Not yet built" section would pass it.

F31. A split reset has to pass the checks at each step. ADR-3090 couldn't
land its retirement in halves because "each half leaves the record failing its
own check". A reset splits safely only where the first part deletes nothing
and adds the mapping, the new records and the changed checks. This is my
inference from F11, F13 and F14.

### Where the reset sits against the format change

F32. The reset depends on the storage format in three ways: identifiers key
the mapping table and every citation, the checks read files so a format change
alters what they see, and the gates are the format's checks. ADR-3090 chose
one coupled change because a split retirement fails its check in each part
(F31).

### Vlie

F33. Vlie, a larger repository on the same harness, holds 585 decision files,
2,749 requirement files, 171 specifications, 158 research records, 61 defects
and 258 archived files, counted with `find -name '*.md'` on 2026-12-01. Its
`requirements/README.md` is 4,308,076 bytes. I didn't read its records, so
whether a reset generalises to it is open.

## The options

I lead with compaction, because it's the only option that keeps every
citation resolvable and every approved record in the tree. Each option states
its case against.

### Do nothing

Its advocate says nothing is lost, each decision keeps its reasons and search
answers the reader. It's better at losing nothing and needing no migration.
Against it: the index exceeds one read (F1), search reads everything (F2) and
79 requirements contradict the current form (F3), so every cost stays where it
is and grows.

### Full reset, as asked

Its advocate says a new reader meets only what the product must do now, and
git keeps the history. It's better at giving the smallest record to read and
no archive. Against it: it fails the gate (F11, F13), the frozen check passes
the deletion (F14), dangling citations pass the checks (F15), deleted numbers
can return (F16) and the vision forbids deleting documents nobody placed
(F20). It repeats the case ADR-3090 rejected (F7).

### Compaction without deletion

Its advocate says to move decisions, research and done defects into
`archive/`, as ADR-3090 moved epics and tasks, so citations keep resolving and
the reader meets the living set first. It's better at breaking no citation,
keeping the reasons, reversing by moving files back, and following the
`paw upgrade` precedent (F24). Against it: archived records may escape the
frozen check (F22), the provider rule has to accept moved decisions (F23), the
file count falls less than the owner wants, and search still reads the archive
(F2).

### A harness operation

Its advocate says one command, such as `paw compact`, previews first, keeps
the mechanical part apart from the editorial part and counts before and after,
as ADR-1240 asks. It's better at repeating across repositories, Vlie included,
with a checked mechanical part. Against it: it builds a capability before one
repository has run the reset by hand, the editorial part stays with a person
because no program can review it, and Vlie's records are unread (F33).

### Specifications absorb requirements

Its advocate says one living kind states the obligations, so no provider gap
and no duplicate statement exist. It's better at removing the provider gap
(F11) and the identifier-only coverage (F28) with one kind fewer. Against it:
obligations lose the freeze, because a living document changes freely (F19),
decisions have no requirement left to name in `addresses`, the per-requirement
check kind ADR-1510 decided has no home, and every requirement citation
breaks.

### What each option removes and breaks

The 1,129 and 414 totals are sums of the `paw count` figures.

| Option                             | Records removed or moved                                                                         | Requirements after                                     | Specifications citing a removed identifier | Outside citations at risk                                                     | Files and checks to change                                                                                                 |
| ---------------------------------- | ------------------------------------------------------------------------------------------------ | ------------------------------------------------------ | ------------------------------------------ | ----------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| Do nothing                         | None                                                                                             | 1,288 files, 1,082 approved                            | None                                       | None                                                                          | None                                                                                                                       |
| Full reset                         | 1,129 removed: 144 decisions, 88 defects, 182 research, 509 archived, 206 withdrawn requirements | At most 1,082 before merges, merge count not estimated | All 34                                     | 216 files citing decisions, research, tasks or epics, 260 citing requirements | `CLAUDE.md`, index, `layout.toml`, SPC-1070, SPC-1090, SPC-1100, provider rule, frozen check, identifier check, allocation |
| Compaction                         | None removed, 414 moved                                                                          | 1,082 approved, merges not estimated                   | None, if the archive resolves              | None, if the archive resolves                                                 | `layout.toml` archived kinds, provider rule, frozen check for archived records, SPC-1070, `CLAUDE.md` layout               |
| Harness operation                  | As the mode chosen: full reset or compaction                                                     | As the mode                                            | As the mode                                | As the mode                                                                   | A new command, a retired-identifier list, and the changes of the chosen mode                                               |
| Specifications absorb requirements | 1,288 requirement files removed                                                                  | None as files, obligations not counted                 | All 34, with 2,473 requirement citations   | 260 files citing requirements                                                 | Requirement kind, provider rule, coverage, the check kind, decision `addresses`, SPC-1070, SPC-1100                        |

### How each option fails

| Option                             | Review size                                                       | Risk of losing an obligation silently                                           | Reversal through git                               | Whether the AI rebuild is verifiable                                           | Whether it repeats for Vlie                     |
| ---------------------------------- | ----------------------------------------------------------------- | ------------------------------------------------------------------------------- | -------------------------------------------------- | ------------------------------------------------------------------------------ | ----------------------------------------------- |
| Do nothing                         | None                                                              | None to obligations, while the reader's cost grows                              | Not needed                                         | Not applicable                                                                 | The growth repeats                              |
| Full reset                         | About 1,100 deletions plus rewritten specifications, so it splits | High: the frozen and identifier checks pass a deletion (F14, F15)               | Full at tree level, while numbers can return (F16) | No: coverage reads identifiers and no agent reviews a record (F27, F28)        | One-off unless wrapped                          |
| Compaction                         | Large and mechanical: 414 moves                                   | Medium: archived records may escape the frozen check (F22)                      | Full, because moves keep each file unchanged       | The same gap in the rebuilt specifications, while moved files compare with git | Repeats through the `paw upgrade` pattern (F24) |
| Harness operation                  | Two parts: mechanical, then editorial                             | Medium: counts and checks hold the mechanical part, a person the editorial part | Full                                               | The mechanical part yes, the editorial part by a person                        | Built to repeat, Vlie unread                    |
| Specifications absorb requirements | Every specification and every requirement citation                | High: obligations in living specifications aren't frozen (F19)                  | Full at tree level                                 | No better than the full reset                                                  | One-off                                         |

The comparison waited on two answers, and the owner gave both on 2026-12-01.
Consolidated requirements replace the approved ones, which settles the
question ADR-3090 left open (F7). The reset and the storage change land as one
change, which settles F32. The owner also required the reset to be AI-driven:
an agent reads the old records and writes the rebuilt specifications, the
consolidated requirements and the mapping table, and the person approving the
pull request reviews the result (F27). Last, the owner ruled out an archive:
the old records are deleted and what is still worth knowing moves into the
specifications. That rejects compaction and specifications absorbing
requirements, and leaves the full reset, run by an agent. Whether the reset
also ships as a harness operation stays with the design step, held to the
conclusions below.

## Conclusions

1. A reset that removes an approved decision first moves each of its
   postponements and addresses to a decision that stays in the record, because
   a postponed requirement's only provider is its postponing decision (F11,
   F12).
2. Every removed or moved identifier goes on a retired-identifier list the
   program reads, so `paw new` never issues it again (F16).
3. `paw check frozen` reports an approved record that leaves its path, because
   until it does, a deletion passes the check unseen (F14).
4. The identifier check resolves decision, research, task and epic citations
   in living specifications and in the repository's other Markdown, because
   otherwise a deleted citation passes every check (F8, F9, F15).
5. The provider rule changes before the old decisions go, so a requirement in
   force passes it with no decision behind it until a new decision addresses
   it, because otherwise every approved requirement fails it once the
   decisions are deleted (F11).
6. Each requirement keeps a resolvable research record, or the layout stops
   requiring `elaborates`, because the front matter check and the requirement
   gate both read it (F10, F13).
7. The mapping table holds one row for each approved requirement and each
   removed or moved decision, research record and defect, each row carrying
   one of the four outcomes the vision names (F20). A program checks its row
   count against `paw count` before the reset, and a person checks the merges,
   because no agent reviews a record (F27, F28).
8. Rebuilt specifications hold no history phrase and cite no withdrawn
   requirement, so the mapping table stays outside them (F19, F29).
9. Unbuilt behaviour is stated in a specification under a convention the
   layout declares, or postponed, and the design step adds the convention
   because none exists (F30).
10. Consolidated requirements replace the approved ones by deletion, and the
    mapping table records each replaced identifier and what replaced it,
    because withdrawal keeps the file and the owner wants no tombstones (F17,
    F18).
11. A requirement's state no longer derives from archived tasks, because the
    archive is deleted: the twelve requirements closed only through archived
    tasks (F5) are stated in a specification as built, or carried as open.
12. What a deleted record still teaches, a reason an option lost or a reversal
    condition, moves into the specification it constrains before the record is
    deleted, because the specification is the only kind left to hold it (F6,
    F19).
13. BUG-1360 and the requirement it violates carry into the reset under the
    same identifiers (F26).
14. A decision that amends `CLAUDE.md`'s living-and-record principle names
    what a reset does to approved records, before any approved record is
    removed or moved (F18, F20).
15. The rebuilt specifications may replace the old ones in one change, because
    living documents aren't frozen (F19).
16. The reset and the storage change land as one change, as the owner chose,
    because both rewrite the identifiers and files the checks read (F32).
17. An agent drives the reset: it reads the old records and writes the rebuilt
    specifications, the consolidated requirements and the mapping table, while
    a program checks the mapping's counts and a person reviews the merges in
    the pull request, because coverage reads identifiers and not text (F27,
    F28).
18. Within that change, each commit passes the checks: the first adds the
    mapping, the new records and the changed checks and deletes nothing, and
    deletion lands last (F31).
19. A reset another repository runs is a harness operation with a preview, a
    write and a second run that changes nothing, as `paw upgrade` has (F24).
20. A reset becomes a harness operation only after it runs on a second
    repository whose records are read, because Vlie's records are unread (F33).
21. A reset passes the gate only with these changes: the living-and-record
    principle in `CLAUDE.md`, the layout (retired identifiers, the research
    index, the `elaborates` field), the provider rule, the frozen check, the
    identifier check, identifier allocation, and SPC-1070, SPC-1090 and
    SPC-1100 (F11 to F23).

## Sources

- `CLAUDE.md`, the trunk after #1151, read 2026-12-01 - the principles
  living_and_record and artifacts_stay_current, the layout and the maintenance
  clause.
- `project/README.md`, the trunk after #1151, read 2026-12-01 - the index, its
  counts and its archive section.
- `project/vision.md`, the trunk after #1151, read 2026-12-01 - Who it is for and
  What it will not do.
- Read 2026-12-01: `project/specs/SPC-1070-checking-the-record.md`, the trunk after #1151 - the checks, the frozen table, the archived kinds, the upgrade and
  the record's writes.
- `project/specs/SPC-1090-the-chain.md`, the trunk after #1151, read 2026-12-01 -
  the gate, the steps and the review.
- Read 2026-12-01: `project/specs/SPC-1100-the-records-relations.md`, the trunk after #1151 - identifiers, search, resolution, closure and a requirement's state.
- `plugins/meow-flow/lib/layout.toml`, the trunk after #1151, read 2026-12-01 -
  retired names, history phrases, the kinds and their fields.
- Read 2026-12-01: ADR-1240, ADR-1330, ADR-2740 and ADR-3090 under
  `project/adrs/`, the trunk after #1151 - migration of the record's shape,
  postponement, the provider rule and the last retirement.
- RES-0369 under `project/research/`, the trunk after #1151, read 2026-12-01 - the
  twelve requirements closed through tasks and the counts of drifted wording.
- BUG-1360 under `project/bugs/`, the trunk after #1151, read 2026-12-01 - the one
  approved defect.
- Read 2026-12-01: ADR-3010, ADR-1340, ADR-1360, ADR-3030, ADR-2430, ADR-2440
  and ADR-3000 under `project/adrs/`, the trunk after #1151 - the approved decisions
  and their `postpones` fields.
- `crates/meow/src/record.rs`, the trunk after #1151, read 2026-12-01, lines 629 to
  716, 1555 to 1608, 1675 to 1695, 1893 to 1921, 2293 to 2315, 2849 to 2873,
  3339 to 3346, 4531, 4551 to 4560 and 4867 to 4902 - the checks named in the
  findings.
- `crates/meow/src/record/upgrade.rs`, the trunk after #1151, read 2026-12-01, lines
  1 to 80 - the retired-kind helpers.
- `paw count`, exit 0 at the trunk after #1151, run 2026-12-01 - the record's counts.
- `~/workspace/vlie/project/`, counted with `find` on 2026-12-01 - the Vlie
  figures in F33.
