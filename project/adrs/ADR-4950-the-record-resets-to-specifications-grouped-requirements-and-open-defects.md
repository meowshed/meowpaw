---
id: ADR-4950
artifact: adr
status: approved
revised: 2026-12-01
addresses:
  [
    REQ-5400,
    REQ-5402,
    REQ-5404,
    REQ-5406,
    REQ-5408,
    REQ-5410,
    REQ-5500,
    REQ-5502,
    REQ-5504,
    REQ-5506,
    REQ-5508,
    REQ-5510,
    REQ-5512,
    REQ-5514,
    REQ-5516,
    REQ-5518,
    REQ-5520,
    REQ-5522,
    REQ-5524,
    REQ-5526,
    REQ-5528,
    REQ-5530,
    REQ-5532,
  ]
supersedes: []
issue: 1159
projected: 808009cd78c4
tracked: db33ec7bce08
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# 4950. The record resets to specifications, grouped requirements and open defects, and an agent rewrites it

## Decision

The record holds requirements grouped by topic, one file per topic, each
requirement a section headed by its own identifier and carrying its own status,
class, verification and ground. `paw` resolves, freezes, indexes and allocates
each requirement on its own, and its index lists statements without padding.

In the same pull request an agent resets the record. It rebuilds the
specifications so they state what is built and mark what isn't, consolidates the
requirements in force into the grouped files, and writes a mapping that gives
every artifact the record held one outcome. Then the old decisions, research,
epics, tasks, insights and done defects are deleted. The record keeps the
vision, the specifications, the requirements, the defects not done, this
decision, the mapping and their indexes, and git history is the only archive.

After the reset no decision addresses a requirement. A requirement in force
needs none, and the record reports it built where a specification states its
behaviour as built and open otherwise. A deletion of an approved record passes
the frozen check only where a decision in the same change names it, and a
deleted identifier is never allocated again and resolves to a statement that it
was deleted. This decision names its deletions through the mapping, whose
`dropped`, `merged` and `moved` rows are the records it deletes. The
constitution states when an approved record may be deleted.

From the reset on, a requirement that stops holding is deleted, named by the
decision that ends it, and a requirement that replaces others names them. A
deleted decision or defect whose issue is open has that issue closed as not
planned.

Once this is accepted, the record is about a tenth of its size and new
decisions start from this one. Until its plan lands, nothing changes: `paw`
reads the record as it is, so the decision can be reviewed before any record
moves.

## Why

The cost was never one file per requirement. RES-0370 measured that about 75%
of each requirement index is padding, that reading stays near a second, and
that the set only grows, because nothing merges a requirement: Vlie added 784
in November 2026. Grouping by topic puts related obligations in one file and
gives the merge a place to happen, and the owner asked for the storage to
change.

RES-0371 found that a reset which deletes the record fails its own gate in four
places: the provider rule, the `elaborates` field, the frozen check and the
identifier checks. This decision changes each of them in the same pull request,
because a reset split in two leaves each half failing its checks (RES-0371,
F31). The owner chose deletion over an archive, consolidation over keeping the
approved requirements, an agent to do the rewriting, and one pull request for
the storage change and the reset together.

## Alternatives

| Option                                               | Better at                                                          | Why it lost                                                                                                        |
| ---------------------------------------------------- | ------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------ |
| Do nothing                                           | Breaks nothing, keeps every citation and reason                    | The index stays 75% padding and the set grows without bound (RES-0370, M1, M3)                                     |
| Fix the index only, keep one file per requirement    | The smallest change: one generator, no record moves                | It slows nothing that grows, and the owner asked for the storage to change                                         |
| Move old records into `archive/`, as ADR-3090 did    | Every citation keeps resolving, and every reason stays in the tree | The owner ruled out an archive, and search and the index still read it all (RES-0371, F2)                          |
| Requirements inside the specification they constrain | A specification and its obligations can't drift apart              | A specification is living, so the frozen check skips it and an approved obligation loses its freeze (RES-0370, F7) |
| One TOML table per topic                             | A program reads it without parsing Markdown                        | A person reviews a row diff and not a sentence, and a requirement is read more often than it is parsed             |
| Two pull requests: storage first, then the reset     | Each is smaller to review                                          | Each half fails the checks the other changes (RES-0371, F31), and the owner chose one                              |

## What it costs

One pull request deletes about 2,000 files and rewrites every specification,
which breaks D30's limit on a reviewable change on purpose: the owner chose it,
and the mapping and its check are what make it reviewable.

Every reason a deleted decision held, and the alternatives it rejected, leave
the tree for git history, except what the agent moves into a specification.
About 216 files outside `project/` cite a decision, research, epic or task, and
260 cite a requirement, so each is rewritten or loses its citation. The
specifications, the method skill, its steps and the requirement template change
in both `plugins/` and `packages/`.

A repository on an older `meow-flow`, such as Vlie, keeps one file per
requirement until it upgrades, so `paw` reads both forms for one release.

The strongest objection is that a pull request this size gets approved unread,
and an agent's consolidation can drop an obligation that nobody notices. The
mapping's check proves only that every artifact has an outcome, not that the
outcome is right, so a person still reads every `dropped` and `merged` row. A
premortem, written as though it had already happened: the mapping was complete,
the checks passed, and three weeks later a defect showed that a postponed
requirement on unattended runs had been merged into a broader one that dropped
its condition, because the agent merged by topic and nobody read the merge.

## What would reverse it

- A defect found within three months of the merge whose cause is an obligation
  the mapping marks dropped or merged and no requirement now states: the
  consolidation lost obligations, and the record goes back to one requirement
  per obligation until a program can check a merge.
- The person reviewing the pull request finds the mapping can't be read within
  one sitting: the reset splits by topic into several pull requests, each
  passing the checks, with deletion last.

## Consequences

REQ-0658, REQ-0536, REQ-3680, REQ-3900 and REQ-0555 stop holding, because the
reset deletes what each protects, and the reset deletes them with every other
requirement the consolidation replaces. Each grouped requirement names what it
rests on: a research record, a specification or the owner's instruction.

The 50 requirements the seven approved decisions postpone have no postponing
decision once those are deleted, so the mapping gives each one an outcome, and
each that stays reads as open until a specification states it as built.

Decisions and defects keep one file each, and the project index lists them from
their files. `paw count` after the merge shows one decision, no research and no
archived kind.

## How I will know it was realised

1. `paw count` on the merged trunk reports 1 decision, 0 research, 0 epics, 0
   tasks, 0 insights and at most 400 requirements in at most 60 requirement
   files.
2. `paw check` exits 0 on the merged trunk, and the mapping check reports 0
   unmapped artifacts among the 2,259 the record held at the base.
3. The requirement index is under 150,000 bytes.
4. `paw check frozen --base <the base>` reports no deletion this decision
   doesn't name.
5. `paw show RES-0001` prints that RES-0001 was deleted and where git history
   holds it, and `paw new adr` prints a number above every number git has seen.

## What this does not settle

- The GitHub sync: it stays as SPC-1080 states it, one issue for each decision
  and defect, and requirements still don't project.
- Whether the reset becomes a harness operation that another repository, such
  as Vlie, runs: that waits until this reset is reviewed.
- How the requirements in force merge, topic by topic: the agent proposes it
  and the person approving the pull request judges it.
- The research step: it still writes research records after the reset, and
  this decision doesn't say how long they are kept.
- How another repository converts its requirement files to the grouped form:
  `paw` reads both forms for one release, and a conversion command waits on a
  decision of its own.

## Plan

Step 1 lands in the pull request that carries RES-0370 and RES-0371, on
`spec/record-reset-research`, as the owner asked. Steps 2 to 8 land in one
further pull request on its own branch, with this decision's one issue, mechanical
commits apart from editorial ones (M17) and `paw count` before and after (M18).
Each step lands its failing tests first where a program can check it.

1. Records: RES-0370, RES-0371, this decision and REQ-5400 to REQ-5532, each
   stated under Not built yet in SPC-1070, SPC-1080, SPC-1090, SPC-1100 and
   SPC-1220.
2. Storage in `paw`: read a requirement file holding several requirements beside
   the current form, resolve, find, show, freeze and index each requirement on
   its own, generate the index without padding, and let one requirement name
   those it replaces (REQ-5400, REQ-5402, REQ-5404, REQ-5406, REQ-5408), in
   `crates/meow/src/record.rs` and `plugins/meow-flow/lib/layout.toml`.
3. The reset's checks in `paw`: no provider needed (REQ-5512), state from the
   specification (REQ-5514), the unbuilt marker (REQ-5516), every dangling
   citation (REQ-5518), deleted identifiers retired and resolved (REQ-5520,
   REQ-5530), a deletion naming its authority (REQ-5510), a requirement's ground
   (REQ-5526), and the project index's generated listings (REQ-5410).
4. The mapping: its file and the check reporting each unmapped artifact
   (REQ-5504, REQ-5506).
5. Prompts and templates in `plugins/` and `packages/`: the method skill, its
   steps and the requirement template take the grouped form, with Claude and Pi
   in step.
6. The rewrite, by an agent: rebuilt specifications that mark what isn't built
   and carry every reason that still constrains (REQ-5508, REQ-5516),
   requirements consolidated into grouped files (REQ-5400, REQ-5408), the
   mapping (REQ-5502, REQ-5504), open defects kept (REQ-5522) and the project
   index regenerated (REQ-5410).
7. Deletion, last: the old decisions, research, archive, insights and done
   defects, and the citations of them outside `project/` (REQ-5500, REQ-5518,
   REQ-5528), with `paw count` before and after in the pull request, and the
   open issues of deleted decisions and defects closed as not planned
   (REQ-5532). The same step amends `CLAUDE.md`'s living-and-record principle
   and layout section to say when an approved record may be deleted
   (REQ-5524), and moves each requirement's statement out of Not built yet.
8. The release after next removes `paw`'s reading of one file per requirement,
   and its changelog says so (M14).
