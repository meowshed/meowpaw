---
artifact: requirements
topic: record-sources
revised: 2026-12-05
---

# Record sources

Which record kinds a repository keeps, where each one comes from and where it
is mirrored.

## REQ-5700

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

A repository MUST be able to declare, for each record kind, whether the kind is
in use.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5702

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

A repository MUST be able to declare, for each record kind, where the kind's
artifacts come from: files in this repository, files in another repository,
Jira, Confluence or GitHub.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5704

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

A repository that declares nothing about its record kinds MUST get exactly the
record it gets today.

An upgrade that changes the record of a repository that changed nothing is a
breaking change nobody asked for.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5706

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

When a step's input kind is not in use, the step MUST refuse and name the
declaration that would make it run.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5708

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

When a check can't run because a kind is not in use or comes from a source that
can't support it, the harness MUST report the check as unavailable, never as
passed.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5710

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

The harness MUST refuse a declaration that takes the decision kind out of use
while any step after design is in use.

The plan the implement step follows lives in the decision.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5712

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

When a decision relies on an artifact from a tracker, the harness MUST record
the revision of the tracker artifact the decision relied on.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5714

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

When a tracker artifact a decision relied on changes after the decision's
approval, the harness MUST report the change.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5716

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

A gate MUST be able to run with no network for every kind whose source is a
tracker.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5718

- class: functional
- status: approved
- revised: 2026-12-05
- verification: static
- elaborates: SPC-1410

An identifier from a source other than this repository's files MUST carry its
source in its spelling.

A bare `#456` names a different issue in every repository.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5720

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

`paw show` MUST resolve an identifier from any declared source.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5722

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

Identifiers of one kind MUST stay unique across every folder and every source
of one record.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5724

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

A repository MUST be able to keep a kind's files in folders split by area
inside the kind's directory.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5726

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

A repository MUST be able to declare the directory that holds each kind's
files.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5728

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

A kind taken from another repository MUST be read at a revision the repository
declares.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5730

- class: functional
- status: approved
- revised: 2026-12-05
- verification: static
- elaborates: SPC-1410

Every step, check and skill MUST read the record's kinds and sources through
`paw`, never from the profile itself.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5732

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

A change to a repository's declared sources MUST move every artifact it
affects, with a mapping that names each artifact's outcome.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5734

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

A kind the method writes MUST NOT be declared on a source that can't create an
artifact, update it, keep its metadata and name each of its versions.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5736

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- elaborates: SPC-1410

When requirements come from a tracker, the harness MUST group them by topic
from a field the repository declares.

The requirements step and `paw new` allocate within a topic.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5738

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1410
- replaces: [REQ-5746]

A repository MUST be able to keep any kind, or every kind, in its own files and
mirror it to a tracker, GitHub included, with the mirror declared separately
from the source.

This is the one arrangement that keeps the repository the system of record
while the team works in the tracker.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410, and it merges REQ-5746, which required the same mirror for every kind to GitHub.

## REQ-5740

- class: functional
- status: approved
- revised: 2026-12-05
- verification: static
- elaborates: SPC-1410

Any change to a skill that reads the record MUST land on the Claude Code and
the Pi side in one pull request.

Amended by ADR-4990: it elaborated RES-0373, which the reset deleted after moving its findings into SPC-1410.

## REQ-5742

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- imposed: the owner's instruction of 2026-12-05: "any jira/github tickets instead of reqs and specs"

When a repository declares a tracker as a kind's source, the harness MUST
accept any artifact of that tracker the declaration selects as an artifact of
that kind, whatever its shape.

## REQ-5744

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- imposed: the owner's instruction of 2026-12-05: "we can keep researches and adrs and everything in confluence too"

A repository MUST be able to declare Confluence as the source of every record
kind, research and decisions included.

## REQ-5746

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- imposed: the owner's instruction of 2026-12-05: "we also need mode when we sync everything to github but keep record in repo"

A repository MUST be able to keep its whole record in its own files and mirror
every kind to GitHub.

## REQ-5748

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- imposed: CLAUDE.md, own_method_first: "A decision or a defect is one issue and one pull request", and the owner's message of 2026-12-05

Where a repository mirrors a decision or a defect to a tracker, the harness
MUST give each decision or defect exactly one issue.

## REQ-5750

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- imposed: the owner's message of 2026-12-05: "reqs can be stored in some other type of issues"

A repository MUST be able to keep requirements in tracker issues of a type
other than the type its decisions and defects use.

## REQ-5752

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- imposed: the owner's instruction of 2026-12-05: "configure for some already configured types of issues of jira and confluence"

A repository MUST be able to map each record kind onto an issue type, a page
type or a template that its Jira or Confluence site already has configured.

## REQ-5754

- class: functional
- status: approved
- revised: 2026-12-05
- verification: behavioural
- imposed: the owner's instruction of 2026-12-05: "design proper granular configuration"

A repository MUST be able to declare, for each record kind, its source, its
folders, its sync target and its tracker type independently of every other
kind.
