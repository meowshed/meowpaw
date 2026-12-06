---
id: RES-0373
artifact: research
status: approved
revised: 2026-12-05
---

# Each record kind can be switched off or sourced elsewhere by declaration, and only a snapshot in git keeps a tracker source's guarantees

## Summary

A repository could declare, for each record kind (research, requirement,
decision, defect and specification), whether the kind is in use and where it
comes from: files in this repository, files in another repository, Jira,
Confluence or GitHub. The declaration fits `.meowpaw/profile.toml` as one table
per kind, with defaults that reproduce today's record exactly. The owner's
main case is a team whose requirements and specifications are whatever tickets
it already has in Jira or GitHub, while research and decisions stay as files
that cite those tickets by key. The widest case keeps every kind, research
and decisions included, in Confluence, so the method writes its own records
there. Both cases collide with four approved rules that make the repository
the system of record. All three trackers keep an
edit history, so a decision can record the ticket's revision it relied on,
and a snapshot of that ticket committed beside the decision keeps the offline
gate and the frozen check working. The chain's gates fix which kinds each
step needs, so some combinations must be refused and others reported as
degraded. Folders split by area fit the record's rules as long as the area
sits inside a kind's directory and identifiers stay global. This record
compares the options and decides none of them.

## The question

Can a repository enable or disable each record kind separately, and take
each kind from its own source, and what does the method lose for each
choice?

The owner set the frame in four messages, which I take as given:

1. Requirements and specifications may be any Jira or GitHub tickets the team
   already has, free-form stories, bugs and epics, in place of
   `requirements/` and `specs/`. Research and decisions stay as files.
2. The choice is configurable per repository.
3. The folders that hold research and decisions are configurable, including
   folders split by area, such as `docs/adr/payments/`.
4. Each kind can be enabled or disabled separately, and each kind's source is
   configurable: this repository's record, another repository's record, Jira,
   Confluence or GitHub.
5. Every kind may live in Confluence, research and decisions included, so in
   the widest case the repository keeps no record files at all.

I challenged five assumptions before comparing options:

1. That a tracker can hold an approved input. A ticket is editable by anyone
   with access (F6), so it holds an approved input only if something records
   the revision that was approved. All three trackers keep the history that
   makes this possible (F18, F19, F20).
2. That free-form tickets can replace a requirement's guarantees. They can't:
   one obligation per requirement, a verification kind and a ground are
   content rules on the requirement kind (F11), and a ticket written by a
   person in their own way meets none of them. A ticket can stand in as an
   input, as a person's instruction already can (F7). It can't stand in for a
   checked requirement.
3. That a mode is cheap. Every gate, check and skill that reads a kind
   branches on its source (F8, F9), and each branch changes on both the
   Claude Code and the Pi side (F21).
4. That the owner needs the tracker as the store. A weaker need, the team
   seeing and discussing requirements in Jira, is met by projecting files to
   the tracker, which the harness already does for decisions and defects
   (F14). Option B below keeps that path open.
5. That every kind is optional. The decision kind carries the plan the method
   implements, so no step after design runs without it (F7).

## Method

A research agent working for me read the web pages, and I read the
repository files and ran the commands. These were read on 2026-12-05, at tree
`c1bb2d34`: `.meowpaw/profile.toml`,
`CLAUDE.md`, `plugins/meow-flow/lib/layout.toml`, `project/reset.md`, ADR-4950
and ADR-4960, the specifications SPC-1070, SPC-1080, SPC-1090 and SPC-1100,
and the requirement files `the-forge.md`, `tracker.md`, `tracker-sync.md`,
`record-storage.md`, `artifacts.md`, `adoption.md`, `onboarding.md` and
`unattended-runs.md`.

I read these primary sources on 2026-12-05: GitHub's pages on sub-issues,
issue types and the issues REST API; the adr-tools repository; the MADR
documentation; git's pages on sparse checkout and submodules; and the
Atlassian CLI overview.

I ran these on 2026-12-05: `gh api graphql` introspection of the `Issue` and
`UserContentEdit` types; and `jq` over Atlassian's published OpenAPI
specifications for the Jira Cloud platform REST API v3 and the Confluence
Cloud REST API v2, downloaded the same day.

I couldn't obtain these, so no finding rests on them: log4brains'
documentation (404); a Backstage page on decision records; GitHub
Discussions' API; Xray and R4J, two Jira requirements tools; the `acli`
command reference; and any run against a live Jira, Confluence or GitHub
project.

## Findings

### The record as it stands

F1. The profile declares `[tracker] kind = "github"` and
`[record] root = "project"`. Source: `.meowpaw/profile.toml`.

F2. A profile key the harness doesn't list is reported as unknown, and each
new key needs an entry, with its reason, in the table of keys. Source:
SPC-1080, "The profile".

F3. The layout fixes each kind's directory and statuses: specifications in
`specs/` with the one status `live`, research in `research/`, decisions in
`adrs/`, defects in `bugs/`, and requirements grouped by topic, one file per
topic under `requirements/` with each requirement a section of its own, as
ADR-4950 made them. Source: `plugins/meow-flow/lib/layout.toml`.

F4. Every identifier in a relation field must resolve to an artifact that
exists. A ticket key such as `PROJ-123` or `#456` resolves to no file, so a
decision citing one fails the relations check today. Source: SPC-1100,
"Relations".

F5. The frozen check reads each record's status at a base revision through
git and compares the working file with it. A ticket isn't in git, so the
check has nothing to compare. Source: SPC-1070, "The frozen check".

F6. SPC-1080's threat model treats an issue's title and body as text "which
anyone with access to the tracker can write". Source: SPC-1080, "The threat
model".

F7. The gates are: research always; requirements needs each named research
record approved; design needs each named requirement approved; spec needs the
named decision approved; implement needs an approved decision or defect with
a plan, and every requirement the decision addresses stated by a
specification. A requirement names its ground: research, a specification, or
a person's instruction. Sources: SPC-1090, "The gate", and SPC-1070.

F8. A step calls a `paw` subcommand for each count, resolution and match, and
doesn't compute one by reading files itself. Source: SPC-1080.

F9. A requirement's state is derived: closed when a done decision addresses
it and no approved decision still in work does, not built yet where a
specification lists it under `Not built yet`. The coverage check reports a
requirement a decision addresses and no specification states. Sources:
SPC-1100 and SPC-1070.

F10. Identifiers are allocated once and never reused: `paw new` counts every
identifier git has seen under the record root on any branch. Source:
SPC-1100, "Allocating identifiers".

F11. A requirement carries one obligation, stands alone and names one of four
verification kinds, which the requirement kind's content rules check. Source:
`plugins/meow-flow/lib/layout.toml`.

F12. The record root may lie outside the repository, or in another
repository's checkout. Source: SPC-1070, "Where the record lives".

F13. `artifacts.md` identifies an artifact by its declared path and its own
metadata, never its file name, and divides the layout by kind, never by the
unit of work that produced an artifact. Source: `artifacts.md`.

F14. The harness already projects decisions and defects onto GitHub issues,
with fingerprints, and its sync never rewords an approved record from the
tracker. `meow-github history` reads a repository's issues, pull requests and
comments without writing. Source: SPC-1080.

F15. The approved rules that make the repository the record: in
`the-forge.md`, the repository's artifacts are the system of record for what
is built and decided and a tracker only a projection of them; the method
completes with no tracker at all; the tracker mapping is recoverable from the
repository alone. In `artifacts.md`, artifacts live in the repository under
version control. Sources: those files.

F16. The approved rules a configurable record already serves, in
`adoption.md`: a repository can adopt any subset of the disciplines, can
override any convention by a file in the repository, gets its existing
convention used where it has one, and has an unavailable capability reported
with what would make it available, never replaced by a weaker one. Source:
`adoption.md`.

F17. `onboarding.md` already recovers each obligation a repository's
documents, issues or pull requests state, as a draft requirement citing its
source, for a person to approve. Source: `onboarding.md` and SPC-1090,
"Bringing a repository in".

F18. A GitHub issue exposes `lastEditedAt`, `updatedAt` and
`userContentEdits`, and each `UserContentEdit` carries `diff`, `editedAt`,
`editor`, `createdAt`, `updatedAt`, `deletedAt` and `deletedBy`. Source:
`gh api graphql` introspection, run 2026-12-05.

F19. Jira Cloud's REST API v3 has `GET /rest/api/3/issue/{issueIdOrKey}/changelog`
("Get changelogs"), and each change carries `field`, `fieldId`, `from`,
`fromString`, `to` and `toString`, where `fromString` is "the details of the
original value as a string". Source: Atlassian's OpenAPI specification for
the Jira platform REST API v3, version `1001.0.0-SNAPSHOT`, downloaded
2026-12-05.

F20. Confluence Cloud's REST API v2 lists a page's versions at
`GET /pages/{id}/versions` and reads one at
`GET /pages/{page-id}/versions/{version-number}`, and `GET /pages/{id}` takes
a `version` parameter that "allows you to retrieve a previously published
version". Source: Atlassian's OpenAPI specification for Confluence REST API
v2, version 2.0.0, downloaded 2026-12-05.

F21. Every unit ships through both Claude Code and Pi, and a skill that
changes changes in both trees in the same pull request. Source: `CLAUDE.md`,
`claude_pi_parity`.

F22. An unattended run may amend an approved requirement or withdraw an
approved decision only where the repository declares it may. It is a
declared permission for one act, not a general switch for gates. Source:
`unattended-runs.md`.

F28. Confluence Cloud's REST API v2 creates a page with `POST /pages` and
updates one with `PUT /pages/{id}`, labels a page through
`/pages/{id}/labels`, lists a page's children through
`/pages/{id}/children`, and keeps key-value properties on a page through
`/pages/{page-id}/properties`. I didn't read the request schemas. Source: the
same specification as F20.

F29. Since ADR-4950, requirements sit grouped by topic, one file per topic,
and `paw new requirement --topic <topic>` allocates the next identifier
within that topic. A ticket has no topic file, so the grouping would have to
come from something the tracker holds, such as a label, a component or a
parent issue. Sources: `plugins/meow-flow/lib/layout.toml` and the method's
requirements step.

F30. GitHub keeps three entities besides issues that could hold a record
outside the repository's files. A Discussion has a `category`, `labels`, a
`body`, an `answer`, `lastEditedAt` and `userContentEdits`. A Projects (v2)
field is one of `TEXT`, `SINGLE_SELECT`, `MULTI_SELECT`, `NUMBER`, `DATE`,
`ITERATION`, `ISSUE_TYPE`, `PARENT_ISSUE`, `SUB_ISSUES_PROGRESS` and others,
so a project can hold a status per item. An `IssueType` has a `name`,
`description` and `isEnabled`. Source: `gh api graphql` introspection of
`Discussion`, `ProjectV2FieldType` and `IssueType`, run 2026-12-05. This
repository has `has_wiki` and `has_projects` on and `has_discussions` off
(`gh api repos/meowshed/meowpaw`, run the same day). `git ls-remote` on the
wiki's address asked for credentials, so I didn't confirm the wiki is a git
repository a check could read offline.

### Trackers and folders elsewhere

F23. GitHub sub-issues nest up to eight levels, a parent holds up to 100, and
a sub-issue may come from another repository. GitHub has three default issue
types, task, bug and feature, and allows 25 per organisation. Sources:
GitHub's pages on sub-issues and issue types, both undated.

F24. The Atlassian CLI page, last updated 2025-06-12, says Atlassian
recommends the Teamwork Graph CLI, keeps `acli` supported for now and plans
to deprecate it, and documents no JSON output. Source:
developer.atlassian.com/cloud/acli.

F25. adr-tools keeps decisions in `doc/adr` by default, and the directory can
be set when the log is created. The page says nothing about subdirectories.
Source: the adr-tools repository page.

F26. MADR suggests `docs/decisions/` with files named `NNNN-title.md`, says it
"does not enforce any repository or directory organisation structure", and
allows subdirectories by category, in which case numbers are unique only
within a category. Its latest release is 4.0.0, dated 2024-09-17. Source:
adr.github.io/madr.

F27. A submodule pins a repository to one commit of another, stored by the
superproject, and moving the pin is a commit. A sparse checkout narrows the
working tree to chosen directories without rewriting commits. Sources: git's
book chapter on submodules and the `git-sparse-checkout` page (git 2.55.0).

## Comparisons

### What each kind's source can support

| Source                      | List and read      | Revision of an approved input    | History                  | Offline              |
| --------------------------- | ------------------ | -------------------------------- | ------------------------ | -------------------- |
| Files in this repository    | Yes                | The commit                       | git (F5)                 | Yes                  |
| Files in another repository | Through a checkout | The pinned commit (F27)          | That repository's git    | Only from a checkout |
| GitHub issues               | Yes (F14)          | `lastEditedAt`, an edit id (F18) | `userContentEdits` (F18) | Only from a snapshot |
| Jira issues                 | Yes                | The changelog entry (F19)        | The changelog (F19)      | Only from a snapshot |
| Confluence pages            | Yes                | The version number (F20)         | Versions (F20)           | Only from a snapshot |

Every source can name the revision a decision relied on, so every source can
show a later edit. Only a source in git can run the gate and the frozen check
with no network.

### What disabling a kind does to the chain

Read from the gates (F7):

- Research off: the requirements step has no research to name, and a
  requirement grounds itself on a specification or a person's instruction
  instead. That works today, because the ground rule already accepts both.
- Requirements off, with tickets as input: design takes ticket keys where it
  took requirement identifiers. The one-obligation, verification and coverage
  checks have nothing to check, so they must be reported as unavailable, not
  skipped quietly (F16).
- Specifications off: the implement gate's check that a specification states
  every requirement, the coverage check and the `Not built yet` state can't
  run (F9). They must be reported as unavailable.
- Decisions off: design, spec and implement all need an approved decision,
  and the plan lives in it, so every step after design must refuse (F7).
- Defects off: the route's defect path has nowhere to write, so the route
  must refuse a defect and say why.

### How the owner's main case could work

Option A: do nothing. Keep files, and the existing projection of decisions
and defects onto GitHub issues (F14). Its advocate says it passes every rule
and the team already sees decisions in its tracker. The case against: a team
that works in Jira never sees its own requirements as the input.

Option B: project requirements and specifications to the tracker as well,
and bring tracker edits back as draft amendments. Its advocate says files
stay the record, every rule holds, and the team discusses requirements where
it works. The case against: requirements and specifications don't project
today, an amendment through the method is slow for a team used to editing a
ticket, and each tracker needs its own mapping.

Option C: tickets as input, snapshotted. A decision cites ticket keys in its
front matter, and at approval `paw` commits a snapshot of each cited ticket
beside the decision, with its revision (F18 to F20) and a fingerprint. The
gate and the frozen check read the snapshot, and `paw` compares the snapshot
with the tracker when the network is there. Its advocate says the team's own
tickets are the input, the method still completes offline, and the
repository still holds what was decided and on what text. The case against:
a snapshot is a second copy, the four rules in F15 have to be withdrawn or
narrowed for requirements and specifications, and the requirement's content
rules (F11) have nothing to check.

Option D: tickets as input, live, with no snapshot. Its advocate says there
is no copy to drift. The case against: no gate runs offline, the frozen check
can't verify an input, and anyone with tracker access changes an approved
input without a trace in the repository (F6).

Option E: requirement- and specification-shaped tickets, with `paw` parsing
their sections from the ticket body. Its advocate says it keeps the content
rules. The case against: it parses text people write freely, the owner asked
for any tickets, not shaped ones, and every check goes through the network.

Option F: the whole record in Confluence. Research, decisions, defects,
requirements and specifications are pages, and the method writes its own
records there: a page property holds what front matter holds today, a label
holds the kind and status, and child pages hold the areas (F28). A version
number is the revision an approval names (F20). Its advocate says a team
that already lives in Confluence keeps one place for everything, and
`adoption.md` already lets a repository keep no record in it. The case
against: the repository then holds nothing the method decided, so git history
can't say why code changed; every rule in F15 goes for every kind; `paw new`
can't count identifiers through git (F10); every step needs the network
unless a snapshot of the whole record is committed; and the page-property
schemas the design would depend on are unread (F28).

Option G: the record in GitHub's own entities. Research and decisions as
Discussions in their own categories, requirements and defects as issues of
their own issue types, and each item's status as a Projects field (F30). Its
advocate says GitHub already keeps each entity's edit history, labels and
nesting, so a team on GitHub needs no other tool. The case against is the
same as option F's, and a repository has to turn Discussions on first.

Source and sync are two separate settings. A kind can keep its files in the
repository as the source and still be mirrored to a tracker, as decisions and
defects already are to GitHub issues (F14), so the team sees it where it
works and the repository stays the record. This is option B, and it is the
one combination that keeps every rule in F15.

Verdict: deferred to the design step. Option C is the only one that meets the
owner's ticket case and keeps the offline gate. Option F is the owner's
widest case and keeps none of the repository's guarantees without a full
snapshot. Option A or B stays the answer if
the design step rejects withdrawing the rules in F15, and abandoning ticket
input is a possible outcome.

### How much to configure

Option A: nothing. Fixed kinds, files only.

Option B: a few named presets, for example files; files with area folders;
tickets as input with snapshots; a shared record in another repository. Its
advocate says each preset is a tested whole and a repository picks one. The
case against: a team whose mix isn't a preset has no path, and the preset
names become a second vocabulary.

Option C: free configuration per kind, with today's record as the default
when nothing is declared. Its advocate says each team sets its own mix. The
case against: five kinds and five sources make more combinations than a test
suite covers, and a reader can't tell which of the method's guarantees hold
without reading the profile.

Option D: configuration per kind, but files only, in this repository or
another, with area folders, and trackers left to a later decision. Its
advocate says it keeps every rule about files. The case against: the owner's
Jira case stays unmet.

Verdict: deferred. Option C is what the owner asked for. Option B is the
fallback if the design step finds the test matrix too large, and the
combinations the chain can't run (above) have to be refused whatever option
is chosen.

### A declaration's shape

A table per kind, under a name that doesn't clash with the existing
`[record.kinds.<name>]` tables that declare new kinds, for example
`[record.sources.<kind>]`, with:

- `enabled`, default `true`;
- `source`: `files`, `repository`, `jira`, `confluence` or `github`, default
  `files`;
- `location`: a directory under the root, a repository and path, a Jira
  project key, a Confluence space, or a GitHub repository;
- `filter`: a label, a JQL (Jira Query Language) query or a search that
  selects the tickets;
- `areas`: a list of area folders inside the kind's directory;
- `pin`: a revision, for another repository;
- `sync`: a tracker to mirror the kind to while its source stays where it
  is, as decisions and defects are mirrored to GitHub issues today (F14);
- `topic`: for requirements from a tracker, the field that groups them, such
  as a label, a component or a parent issue (F29).

Each key needs its entry in the table of keys (F2). With no table declared,
`paw` reads the record exactly as today.

### Folders split by area

An area folder inside a kind's directory, such as `adrs/payments/`, keeps the
record divided by kind, so it meets `artifacts.md` (F13), and `paw` already
finds an artifact by its path and metadata, not its file name. An area at the
top, holding research, decisions and requirements together, divides by
something other than kind, which `artifacts.md` forbids. Identifiers have to
stay global across areas: MADR's numbering per category (F26) would give two
decisions one identifier, and identifiers are allocated once across the root
(F10). This paragraph is my analysis of F10, F13 and F26.

### Identifiers from other sources

A foreign identifier needs its source in its spelling: `jira:PROJ-123`,
`gh:owner/repo#456`, `confluence:<page id>`. A bare `#456` is ambiguous across
repositories, and a Confluence page id means nothing without its site. `paw
show`, `paw find` and the relations check would resolve each through the
source's read operation, or through the snapshot offline (F4). Requirements
in another repository's record keep their `REQ-NNNN` identifiers, but the
other repository allocates them, so `paw new` can't see collisions unless
the pinned checkout is under the root it counts (F10, F27).

## Conclusions

1. A repository must be able to declare, for each record kind, whether it is
   in use and where it comes from, and a profile that declares nothing must
   give exactly today's record (F2, F16).
2. A step whose input kind is disabled must refuse, or report the input as
   unavailable with what would make it available, and must never pass
   silently (F7, F16).
3. A check that can't run because a kind is disabled or sourced elsewhere,
   such as coverage, the one-obligation rule or `Not built yet`, must be
   reported as unavailable, never as passed (F9, F11, F16).
4. The decision kind must stay enabled wherever any step after design is
   enabled, because the plan lives in the decision (F7).
5. A decision that relies on a ticket or a page from a tracker must record
   that input's revision, so a later edit shows (F6, F18, F19, F20).
6. A gate that must run offline must read a snapshot of each tracker input,
   committed in git with its revision and fingerprint, and never the live
   ticket (F5, F15).
7. An identifier from another source must carry its source in its spelling,
   and must resolve through that source or its snapshot (F4).
8. Identifiers of one kind must stay unique across every area folder and
   every source under one root (F10, F26).
9. An area folder must sit inside its kind's directory, and the kind must
   stay in each artifact's metadata (F13).
10. A kind sourced from another repository must be pinned to a revision, and
    its frozen check must compare against that revision (F5, F27).
11. Every step, check and skill must read the kind and source settings
    through `paw`, never from the profile itself (F8).
12. A change to a repository's declared sources must move every artifact by
    expand, migrate and contract, with a mapping naming each artifact's
    outcome, as `project/reset.md` does for the reset (F3).
13. Using a tracker as the source of requirements or specifications needs a
    decision that withdraws or narrows the rules that make the repository
    the system of record, because the method can't meet them for those kinds
    any other way (F15).
14. Any change to the skills that read the record must land on the Claude
    Code and the Pi side in the same pull request (F21).
15. A kind the method writes, such as research, decisions or defects, may be
    sourced only where the source can create and update an artifact, keep its
    metadata and name each version, as Confluence can (F20, F28).
16. A repository must be able to keep a kind's source in its own files and
    mirror that kind to a tracker, declared separately from the source,
    because that is the one arrangement that keeps the repository the system
    of record while the team works in the tracker (F14, F15).
17. Requirements from a tracker must still be grouped by topic, taken from a
    field the repository declares, because the requirements step and `paw new`
    allocate within a topic (F29).

## Sources

- Read 2026-12-05 at `c1bb2d34`: `.meowpaw/profile.toml`, `CLAUDE.md` and
  `plugins/meow-flow/lib/layout.toml` (F1, F3, F11, F21, F29).
- Read 2026-12-05 at `c1bb2d34`: `project/reset.md`, ADR-4950 and ADR-4960
  (F3, conclusion 12).
- Read 2026-12-05 at `c1bb2d34`: `project/specs/` SPC-1070, SPC-1080, SPC-1090
  and SPC-1100 (F2, F4 to F10, F12, F14).
- Read 2026-12-05 at `c1bb2d34`: `project/requirements/` `the-forge.md`,
  `tracker.md`, `tracker-sync.md`, `record-storage.md`, `artifacts.md`,
  `adoption.md`, `onboarding.md` and `unattended-runs.md` (F13, F15 to F17,
  F22).
- Run 2026-12-05: `gh api graphql` introspection of `Issue`,
  `UserContentEdit`, `Discussion`, `ProjectV2FieldType` and `IssueType`, and
  `gh api repos/meowshed/meowpaw` (F18, F30).
- Downloaded 2026-12-05: [the Jira platform REST API v3 specification](https://developer.atlassian.com/cloud/jira/platform/swagger-v3.v3.json),
  read with `jq` (F19).
- Downloaded 2026-12-05: [the Confluence REST API v2 specification](https://dac-static.atlassian.com/cloud/confluence/openapi-v2.v3.json),
  read with `jq` (F20, F28).
- Read 2026-12-05: [GitHub sub-issues](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/adding-sub-issues)
  and [issue types](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/managing-issue-types-in-an-organization)
  (F23).
- Read 2026-12-05: [the GitHub issues REST API](https://docs.github.com/en/rest/issues/issues)
  (F18).
- Read 2026-12-05: [the Atlassian CLI](https://developer.atlassian.com/cloud/acli/)
  (F24).
- Read 2026-12-05: [adr-tools](https://github.com/npryce/adr-tools) (F25).
- Read 2026-12-05: [MADR](https://adr.github.io/madr/) (F26).
- Read 2026-12-05: [git submodules](https://git-scm.com/book/en/v2/Git-Tools-Submodules)
  and [git sparse-checkout](https://git-scm.com/docs/git-sparse-checkout)
  (F27).
