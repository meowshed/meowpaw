---
id: RES-0370
artifact: research
status: draft # draft, then approved; a later finding is a new record
revised: 2026-12-01
elaborates: RES-0369
---

# The requirement cost is the padded index, the kept withdrawals and the write rate, not the file count

## Summary

The file count isn't what costs. Three quarters of the 997,453-byte requirement
index is column padding: collapsing it leaves 242,553 bytes of the 981,690 in
its table rows. The index also lists the 206 withdrawn requirements among the
obligations in force. The cost that grows is the write rate: Vlie added 784
requirement files in November 2026 alone, and nothing ever merges or retires
one. Reading stays fast at this size. `paw check` takes 1.01 s here and 3.45 s
on Vlie's 2,748 requirements, and `paw find` takes 0.04 s.

Decisions and defects already keep one file and one issue each, and the GitHub
projection covers only those two kinds, so a requirement storage change doesn't
touch the sync. This record compares seven requirement storage options, four
for decisions and defects and four for the sync, with the trade-offs counted
in tables. It records no decision.

## The question

The owner asks which storage and sync model the record should use for
requirements, decisions, defects and their GitHub issues, because one file per
requirement works badly as the set grows fast.

Any answer holds five constraints. An approved record is frozen, so a change to
it goes through the amendment path. An identifier keeps resolving after its
artifact is withdrawn. Each artifact is one file named for its identifier.
Claude and Pi ship the same method, so a change lands in both trees. A change
to the record's shape migrates what exists (ADR-1240).

The assumption behind the question is that the file count is the cost. Six
candidate costs were named, and the table sets each against what was measured.

| Candidate cost                | What was measured                                                                         | Verdict                              |
| ----------------------------- | ----------------------------------------------------------------------------------------- | ------------------------------------ |
| File count                    | 1,288 files here, 2,748 in Vlie; `paw check` 1.01 s and 3.45 s (M2)                       | Not a cost at this size              |
| Generated index size          | 997,453 bytes here, 4,273,500 bytes of table rows in Vlie, about 75% padding in both (M1) | A cost, and mostly padding           |
| Citation web                  | 2,473 requirement citations in 34 specifications, 260 files outside the record (F6)       | A cost of any change, not of storage |
| Write rate                    | Vlie: 2,702 files in September, 784 in November; here 127 in October, 0 in November (M3)  | The cost that grows                  |
| Withdrawn kept forever        | 206 here, 16%; 63 withdrawn or superseded in Vlie (F4, M4)                                | A reading cost in the index          |
| Review cost of a pull request | Requirements travel in their decision's pull request (SPC-1090)                           | Unmeasured                           |

The assumption fails in part. Storing each requirement in its own file is
cheap to read. Generating one padded table of every requirement isn't, and
writing a requirement per obligation with nothing that ever merges them makes
the set grow without bound.

## Method

A researcher agent read the primary sources at the trunk after #1151 on
2026-12-01, without a shell. The list is in Sources. I then took the
measurements the agent couldn't, M1 to M4 below, with the commands named in
each. Vlie was read at Vlie's trunk on 2026-12-01.

The GitHub figures come from three documentation pages fetched with WebFetch,
which returns a summary written by a small model, so they're quoted as that
summary gives them and the raw pages weren't checked.

I couldn't obtain how far the approved requirements would merge in a
consolidation, which needs their text read and judged, and the review cost of
a pull request.

## Measurements

### M1. Three quarters of each requirement index is padding

The table rows of `project/requirements/README.md` hold 981,690 bytes in 1,290
rows, and collapsing every run of two or more spaces leaves 242,553 bytes.
Vlie's index holds 4,273,500 bytes in 2,750 rows and collapses to 912,625.
Measured on 2026-12-01 with a Python script that sums the length of each line
beginning `|`, before and after the substitution `re.sub(r' {2,}', ' ', line)`.

### M2. Reading the record takes about a second here and three in Vlie

`/usr/bin/time -p` on 2026-12-01 gave `paw check` 1.01 s, `paw status`
0.84 s, `paw count` 0.13 s and `paw find requirement storage` 0.04 s in this
repository at the trunk after #1151, and `paw check` 3.45 s in Vlie at Vlie's trunk on 2026-12-01. Each ran
once, warm, on one machine.

### M3. Requirements arrive in bulk, and in Vlie the rate stays high

`git log --diff-filter=A --name-only` over `project/requirements/REQ-*.md`,
grouped by month, counts the files each month first added. Here: 1,157 in
September 2026, 127 in October, none in November. In Vlie: 2,702 in September
and 784 in November, while 2,748 remain, so about 738 added files have since
been removed or renamed. Decisions and defects here: 127 in September and 113
in October. Vlie decisions: 482 in September, 69 in October and 145 in
November. The September figures include each repository's first import of its
record.

### M4. Vlie's set is mostly approved

`grep -h '^status:'` over Vlie's requirement files on 2026-12-01 gave 2,658
approved, 27 drafts, 20 superseded and 43 withdrawn, 2,748 in all. The index
header's 2,748 agrees with the file count. The earlier figure of 2,749 counted
the index itself.

## Findings

### F1. The index is one table of every requirement, padded to its widest cell

The generator writes one row per requirement, sorted by identifier, with no
filter on status, and widens each column to its longest cell
(`crates/meow/src/record.rs`, lines 4305 to 4407). One longer statement
re-pads every row, so a new requirement can rewrite every line of the table in
a diff. The generator pads because the gate runs `prettier --check`, which
aligns Markdown tables (`record.rs`, lines 4383 to 4384, and `mise.toml`).

### F2. Every `paw` verb reads every record file

`open_record` calls `read_record`, which walks every Markdown file under the
root and reads each whole (`record.rs`, lines 360 to 390, 1038 to 1109 and 1265
to 1316). Time therefore grows with files and bytes, and M2 gives its size
today.

### F3. One artifact is one file, and a withdrawn artifact still resolves

The identifiers check reports any file name not of the form prefix, number,
slug (`record.rs`, lines 1491 to 1530), and front matter is read as one block
a file (lines 1059 to 1083). `CLAUDE.md` states one artifact per file. An
identifier resolves to its artifact and what cites it, and a withdrawn
artifact resolves and prints its status (SPC-1100; ADR-1180).

### F4. 206 requirements are withdrawn, and each keeps its statement

A search for `^status: withdrawn` in `project/requirements/` finds 206 files,
16% of 1,288. Each opens its body with a line naming the record that withdrew
it and its replacement (SPC-1070, The layout), keeps its old statement under
that line, and appears in the index (F1).

### F5. Identifiers aren't a count

Allocation gives each topic a block with gaps (SPC-1100, Allocating
identifiers), and the highest requirement sits in the 5300 block, so neither
the size nor the growth of the set can be read from an identifier.

### F6. Specifications cite requirements by identifier

The 34 specifications cite requirement identifiers 2,473 times, and 260 files
outside `project/` cite them, counted with `grep` at the trunk after #1151. The `states`
lists in SPC-1070, SPC-1090 and SPC-1100 hold between about 50 and about 300
identifiers each, so any consolidation rewrites them.

### F7. The frozen check compares whole files and skips living documents

The check reads each file at the base revision and compares its lines with the
current text (`record.rs`, lines 613 to 672), and skips living kinds and
indexes (lines 633 to 638). The vision, the constitution and the
specifications are living (`CLAUDE.md`, living_and_record), so an obligation
written inside a specification isn't frozen, and a file holding several
approved requirements would freeze them all as one.

### F8. `paw new` allocates from the working tree alone

`new` reads the working tree (`record.rs`, line 4526) and takes the topic's
highest identifier from that read (lines 4579 to 4590), so two branches can
allocate the same identifier. The identifiers check reports a duplicate, which
shows on the trunk after the second merge. I saw this in this session:
`paw new research` printed RES-0370 twice in a row, because no file yet named
it.

### F9. The GitHub projection maps decisions and defects only

The command maps an approved decision or defect to one issue (SPC-1080,
Projecting the record onto a tracker; ADR-3090), and requirements never
project.

### F10. Requirement state derives from decision and defect files

The layout gives `done` only to decisions and defects (SPC-1070). A
requirement reopens while an open defect names it in `violates` (SPC-1100, A
requirement's state), so without the defect's file `paw` can't derive that
state.

### F11. Done decisions are frozen whole, and deleting one leaves citations dangling

A done record is frozen whole (SPC-1070, frozen check table). ADR-3090
counted 138 citing records that deleting the old records would leave dangling,
and chose an archive. A postponed requirement's reversal condition is read
from the decision that postponed it (SPC-1100, Postponing a requirement).

### F12. The project index keeps decision and defect state as hand-written prose

`project/README.md` lists every decision with a one-line statement, and every
archived epic with a paragraph, in 934 lines that no check compares with the
record (lines 53 to 256 and 372 to 933). ADR-1180 keeps the project index as
prose outside generation, and the index command covers only the files
`layout.toml` names (`record.rs`, lines 1763 to 1768).

### F13. Sync stores a tracker-side fingerprint, and the record wins a conflict

Each mapped record keeps `issue`, `projected` and `tracked`
(`crates/meow/src/github/sync.rs`, lines 1 to 12). The fingerprint is the first
twelve hex digits of a SHA-256 hash over the title, a newline and the body
(`github/project.rs`, lines 4 to 12). ADR-2890 chose a stored tracker
fingerprint because GitHub keeps one `updated_at` for a whole issue, and names
the cost: a person who edits an issue between runs can make the stored value
stale, a stale value reads as a conflict, and the record wins. For an approved
record, the tracker's text is reported and never written in. The comment at
`github/project.rs`, line 572, says nothing is stored and cites a requirement
ADR-2890 withdrew, so the comment is stale.

### F14. GitHub limits a run to 500 created issues an hour

The rate-limit page gives 5,000 requests an hour for a personal token, and "no
more than 80 content-generating requests per minute" and "no more than 500
content-generating requests per hour". The best-practices page asks for at
least one second between writes. This repository has up to 240 records to
project and stays under the hourly ceiling. Vlie's 585 decisions and 61
defects exceed it, so a first projection there spans two runs, which ADR-1810
allows: a run stops at the ceiling and the next continues.

### F15. A change to the record's shape lands twice and migrates in counted steps

Shared skills and behaviour live in both source trees (`CLAUDE.md`,
claude_pi_parity), and ADR-3090's plan updated `plugins/` and `packages/`
together. ADR-1240 records that an unreviewed bulk rewrite corrupted the
sources twice, and ADR-3090 counted each kind before and after its move.

### F16. ADR-1180 named the condition for dropping the generated index

ADR-1180 rejected an index kept only by `show` and `find`, because a reader
without the harness has no way into the record, and named as its reversal a
record past what one read of the tree searches in about a second. M2 puts
`paw find` at 0.04 s, so the condition isn't met.

### F17. Vlie copes by searching

Vlie's `AGENTS.md` tells an agent to search the record with `paw find` before
implementing, and its `WORKFLOW.md` names GitHub issues as the work tracker.

## The options

### Requirement storage

The table counts each option against today's 1,288 files and 997,453-byte
index.

| Option                                                                                 | Files                                       | Index bytes                                | Citations and withdrawn                                        | Merge conflicts                                    | Frozen check and migration                                                   | Claude and Pi                            |
| -------------------------------------------------------------------------------------- | ------------------------------------------- | ------------------------------------------ | -------------------------------------------------------------- | -------------------------------------------------- | ---------------------------------------------------------------------------- | ---------------------------------------- |
| A1. Do nothing                                                                         | 1,288                                       | 997,453                                    | Stable, 206 withdrawn listed                                   | Every wider statement re-pads the table (F1)       | Holds per file, no migration                                                 | No change                                |
| A2. One file per topic, requirements as sections                                       | 53, the largest holding 163                 | About 242,553 if unpadded                  | Identifiers become anchors, and the one-file rule changes (F3) | Two pull requests on one topic collide in one file | A per-section frozen check first (F7), 1,288 files rewritten                 | One `paw` change in both trees           |
| A3. Requirements inside the specification they constrain                               | 34                                          | None for requirements                      | Anchors in specifications, `states` already cites them (F6)    | Specifications change in many pull requests        | Living documents aren't frozen (F7), so approved obligations lose the freeze | Template and skill changes in both trees |
| A4. Structured data, one TOML file per topic or one table                              | 53 or 1                                     | None, `paw` renders on demand              | Identifier as key, `paw show` needs a new reader               | One table conflicts on every change                | A row-level frozen check, and the one-file rule changes first (F3)           | One `paw` change in both trees           |
| A5. Consolidate into fewer, coarser requirements and delete the withdrawn              | Unmeasured, reduction needs the text judged | Shrinks with the count                     | Deletion breaks identifiers that must resolve (F3, F11)        | Fewer, larger obligations to review                | The one-obligation rule is withdrawn first, approved obligations superseded  | No code change                           |
| A6. Drop the generated index, `paw find` only                                          | 1,288                                       | 0                                          | Unchanged                                                      | No index conflicts                                 | Index removed, links to it rewritten                                         | No change                                |
| A7. Keep the files, generate the index as topic-grouped lists with the withdrawn apart | 1,288                                       | About 242,553 or less, unmeasured as lists | Unchanged, withdrawn still resolve                             | A change edits only its topic's list               | A generator change and one regeneration                                      | One `paw` change in both trees           |

A1 is better at nothing changing: every check and citation holds. Against it,
the index stays 75% padding and the set grows without bound.

A2 is better at grouping related obligations where a reader meets them
together. Against it, it trades 1,288 files for 53 that every pull request on
a topic contends for, and it needs a frozen check per section before it can
hold an approved requirement.

A3 is better at keeping an obligation next to the behaviour that meets it, so
the specification and its requirements can't drift apart. Against it, an
approved obligation written into a living document loses its freeze (F7), and
that freeze is what the living-and-record principle exists for.

A4 is better at letting a program read and render requirements without
parsing Markdown. Against it, a person reviews a table row diff and not a
sentence, and the one-file rule and the frozen check both change first.

A5 is better at attacking the cause M3 measured: nothing ever merges a
requirement, so the set only grows. Against it, deleting breaks resolution
(F3), and merging approved obligations goes through supersession, which RES-0371
treats as part of the reset.

A6 is better at removing the largest file in the record outright. Against it,
ADR-1180's reversal condition isn't met (F16), and a reader without the
harness loses the way in.

A7 is better at the measured cost: it removes the padding and lets a reader
skip the withdrawn, and it changes one generator and nothing in the record.
Against it, it does nothing about the write rate or the file count, a
list-shaped index is untested against `prettier --check`, which the gate runs
(F1), and the grouping rests on 53 topic values chosen by hand.

A7 leads for the reading cost and A5 for the growth, and the two don't
exclude each other. The owner chose on 2026-12-01 that consolidated
requirements replace the approved ones, which keeps A5 in scope, and that the
storage change lands with RES-0371's reset as one change. A7 still waits on a
list-shaped index passing the formatter. A2, A3 and A4 are deferred behind the
frozen-check change each needs, and A6 behind ADR-1180's reversal condition.

### Decisions and defects

| Option                                                                         | Files                               | What `paw` loses                                                            | Frozen check and migration                                  | Review                               | Its advocate's case                            |
| ------------------------------------------------------------------------------ | ----------------------------------- | --------------------------------------------------------------------------- | ----------------------------------------------------------- | ------------------------------------ | ---------------------------------------------- |
| B1. Keep one file each                                                         | 151 decisions, 89 defects           | Nothing                                                                     | Done records frozen whole, no migration                     | One decision, one pull request (F10) | Each record is reviewed and cited alone        |
| B2. Defects on GitHub only, a stub or nothing in the repository                | 151 decisions, 0 to 89 defect stubs | Reopened requirements (F10), stored `done`, the defect checks               | 89 defects migrated                                         | Defect discussion in one place       | Triage lives where people discuss it           |
| B3. Done decisions folded into a log or deleted once their specification holds | 7 approved decisions remain         | Reasons leave the tree, reversal conditions of postponed requirements (F11) | Approved records removed, which needs the owner's authority | A smaller active index               | The active record reads shorter                |
| B4. Generate the project index's decision and defect lists                     | 151 and 89, unchanged               | Nothing                                                                     | One generator, the prose of `project/README.md` replaced    | 934 lines of prose become generated  | The index stops drifting from the record (F12) |

B1 is better at keeping requirement state derivable, because the record reads
`done` and `violates` from the defect and decision files (F10). Against it,
the 240 files keep growing, at 113 a month in October (M3).

B2 is better at keeping triage and discussion together on the tracker. Against
it, `paw` loses the requirement state it derives from open defects (F10).

B3 is better at a short active record. Against it, it removes approved records,
whose reasons and reversal conditions nothing else holds (F11), so it falls
under RES-0371.

B4 is better at the drift F12 names: 934 lines of hand-written state that no
check compares with the record. Against it, ADR-1180 chose prose for the
project index on purpose, and a generated list loses the one-line reading
order the prose gives.

B1 with B4 leads, and the comparison is left to discretion: B2 breaks derived
state and B3 belongs to the reset.

### GitHub sync

| Option                                                 | Writes to GitHub  | Reads from GitHub            | Stored on the record            | Failure it accepts                                                                          | Migration                     | Its advocate's case                                                     |
| ------------------------------------------------------ | ----------------- | ---------------------------- | ------------------------------- | ------------------------------------------------------------------------------------------- | ----------------------------- | ----------------------------------------------------------------------- |
| C1. Today's projection, the record wins by fingerprint | Create and change | Each mapped issue a run      | `issue`, `projected`, `tracked` | A stale fingerprint reads as a conflict, and a tracker edit to a draft is overwritten (F13) | None                          | Approved records never change from GitHub, and a replay changes nothing |
| C2. One-way, record to issue                           | Create and change | Only to read back a create   | `issue`, `projected`            | A tracker edit is overwritten silently                                                      | Retire `tracked`              | One direction, no conflict, no tracker-side state                       |
| C3. Issue first, record pulled                         | Create            | The issue text is the source | `issue`                         | The issue and an approved record diverge, because the record is frozen (F13)                | The owner of the text changes | Discussion happens on the issue and the record follows                  |
| C4. No sync, pull request links only                   | None              | None                         | None                            | No issue to triage in                                                                       | Retire three fields           | One place for state and no API traffic                                  |

C1 is better at keeping an approved record safe from the tracker while still
seeing a person's edit. Against it, the stored tracker fingerprint is a second
copy of state, and its code carries a stale comment (F13).

C2 is better at simplicity: one direction and one fewer field. Against it, a
tracker edit disappears with no report.

C3 is better at meeting people where they already work. Against it, a frozen
record can't follow an issue edited after approval (F13).

C4 is better at removing the API traffic and its limits (F14). Against it, the
tracker loses the issue every decision and defect has today, which ADR-3090
made one issue, one branch and one pull request.

C1 leads and holds at this size (F14). The comparison is left to discretion:
C3 fails under the frozen rule, and the design step decides between C1 and C2
on whether the stored fingerprint earns its field.

## Conclusions

1. The generated requirement index must stop padding every row to its widest
   cell, or stop being one table, because padding is about 75% of its bytes in
   both repositories (M1, F1).
2. The index must list withdrawn requirements apart from the obligations in
   force, because they're 16% of the rows here (F4).
3. Any storage model must keep every requirement identifier resolvable,
   withdrawn ones included, because citations resolve by identifier (F3, F6,
   F11).
4. A file may hold more than one requirement only after the frozen check
   compares each requirement alone, because it compares whole files (F7).
5. No approved requirement may sit inside a living specification, because the
   frozen check skips living documents (F7).
6. Identifier allocation must reserve an identifier before the file exists and
   detect a collision before the second merge, because it reads only the
   working tree and repeats an unused number (F8).
7. Requirements must have a way to merge, because nothing retires or merges
   one today and Vlie added 784 in one month (M3), and a merge of approved
   requirements first withdraws, by decision, the rule that one requirement
   states one obligation (F3).
8. Decisions and defects must keep one file and one issue each, because
   requirement state derives from their files (F10).
9. A done decision may not be folded or deleted without the owner's authority
   for that migration, because done records are frozen whole and reversal
   conditions are read from them (F11).
10. A decision's or defect's state must be held in one place, because the
    project index's prose duplicates it and nothing compares the two (F12).
11. A change to requirement storage leaves the GitHub sync as it is, because
    the projection maps decisions and defects only (F9).
12. No sync model may write a tracker edit into an approved record, and a
    stale tracker fingerprint must not overwrite a tracker edit to a draft
    without a report (F13).
13. A sync that creates issues must stop at 500 an hour and space its writes
    one second apart, because a first projection of Vlie exceeds the hourly
    ceiling (F14).
14. Any storage or sync change lands in the Claude and Pi trees in one pull
    request and counts each kind before and after (F15).

## Sources

- `plugins/meow-flow/lib/layout.toml`, the trunk after #1151, read 2026-12-01 - the
  kinds, their fields, statuses, index files and rules.
- `CLAUDE.md`, the trunk after #1151, read 2026-12-01 - the layout,
  living_and_record and claude_pi_parity.
- `project/README.md`, the trunk after #1151, read 2026-12-01 - the decision list,
  the archive paragraphs and the defects table (F12).
- Read 2026-12-01: `project/requirements/README.md` and `project/requirements/`,
  the trunk after #1151 - the index, the withdrawn files and samples (F1, F4, M1).
- Read 2026-12-01: ADR-1180, ADR-1240, ADR-1810, ADR-2300, ADR-2740, ADR-2890
  and ADR-3090 under `project/adrs/`, the trunk after #1151 - index generation,
  migration, the request layer, closure, providers, fingerprint sync and one
  record to one issue.
- RES-0369 under `project/research/`, the trunk after #1151, read 2026-12-01 - the
  last retirement's counts.
- Read 2026-12-01: SPC-1070, SPC-1080, SPC-1090 and SPC-1100 under
  `project/specs/`, the trunk after #1151 - checks, the frozen table, projection,
  the chain and relations.
- `crates/meow/src/record.rs`, the trunk after #1151, read 2026-12-01, at the lines
  cited in F1 to F12 - reading, identifiers, the frozen check, the index
  generator and allocation.
- Read 2026-12-01: `crates/meow/src/github/project.rs` and
  `crates/meow/src/github/sync.rs`, the trunk after #1151 - the fingerprint and the
  mapped fields (F13).
- `mise.toml`, the trunk after #1151, read 2026-12-01 - the format task that runs
  prettier (F1).
- Read 2026-12-01: `~/workspace/vlie/project/requirements/`, `AGENTS.md` and
  `WORKFLOW.md`, Vlie's trunk on 2026-12-01 - the index, statuses, samples and how Vlie
  searches (M1, M4, F17).
- Read 2026-12-01: [Rate limits for the REST
  API](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api)
  through a WebFetch summary - the hourly and per-minute ceilings (F14).
- Read 2026-12-01: [Best practices for using the REST
  API](https://docs.github.com/en/rest/guides/best-practices-for-integrators)
  through a WebFetch summary - one second between writes (F14).
- Read 2026-12-01: [REST API endpoints for
  issues](https://docs.github.com/en/rest/issues/issues) through a WebFetch
  summary - one `updated_at` an issue and the `state_reason` values (F13).
- The session's commands on 2026-12-01: `paw count` (exit 0), the padding script
  (M1), `/usr/bin/time -p paw ...` (M2), `git log --diff-filter=A` by month (M3)
  and `grep '^status:'` over Vlie (M4).
