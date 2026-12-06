---
artifact: requirements
topic: the-reset
revised: 2026-12-01
---

# The reset of the record

## REQ-5500

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1070

After a reset, the record MUST hold only the vision, the specifications, the
requirements, the defects not done, the decisions still in work, the reset's
mapping and their indexes.

Git history keeps every deleted record, and the owner ruled out an archive.
Imposed by the owner's instruction on 2026-12-01, separately from the research
that studied it.

Amended by ADR-4990: a reset keeps no decision that authorised it, because on
2026-12-06 the owner ruled that a reset needs none.

## REQ-5502

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1090

An agent MUST write the reset's rebuilt specifications, consolidated
requirements and mapping.

The person who approves the pull request judges the result. Imposed by the
owner's instruction on 2026-12-01, separately from the research that studied
it.

## REQ-5504

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

The reset's mapping MUST give every artifact the record held before the reset
exactly one outcome: kept, merged into a named requirement, moved into a named
specification, or dropped with its reason.

A deletion that no table accounts for is an obligation lost without a trace.

## REQ-5506

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A program MUST report each artifact the record held before the reset that the
mapping gives no outcome.

The mapping covers about 2,250 artifacts, more than a person can count by hand.

## REQ-5508

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1090

Before a record is deleted, every reason and every reversal condition in it
that still constrains the system MUST be stated in the specification it
constrains.

The person who approves the pull request judges it, because a reason is prose
and no program can tell whether one still constrains anything.

## REQ-5510

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1070

The frozen check MUST pass the deletion or the amendment of an approved record
only where a decision, or the reset's mapping, in the same change authorises
it.

Without an authority every deletion would fail, and without the check none
would be seen. A reset is its own authority, because the person who runs it
approves its pull request and its mapping names every deletion.

Amended by ADR-4990: the reset's mapping authorises a deletion or an amendment
with no decision, because on 2026-12-06 the owner ruled that a reset needs
none.

## REQ-5512

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

A requirement in force MUST pass the record's checks with no decision
addressing it.

Decisions start again from none after the reset, and every requirement would
otherwise fail the provider rule.

## REQ-5514

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

Where no decision addresses a requirement, the record MUST report it built
when a specification states its behaviour as built, and open otherwise.

## REQ-5516

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A specification MUST mark each behaviour it states that isn't built yet, so a
reader can tell it from built behaviour.

The rebuilt specifications state both, and a living document carries no
history to tell them apart.

## REQ-5518

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The record's checks MUST report a citation of an identifier of any kind that
resolves to no artifact, in a living document and in the repository's other
Markdown.

Today only a requirement cited outside a relation is checked, so a deleted
decision cited in a specification passes.

## REQ-5520

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

A deleted artifact's identifier MUST never be allocated again.

A reused number would give every old citation a new meaning, and git history
is where the deleted artifact still lives.

## REQ-5522

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

Every defect not done MUST keep its identifier and its file through the reset.

An open defect names behaviour that still fails.

## REQ-5524

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1220

The constitution MUST state when an approved record may be deleted, and what
records the deletion.

The person who approves the pull request judges it, because the
living-and-record principle allowed withdrawal and amendment and said nothing
about deletion.

## REQ-5526

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A requirement MUST name what it rests on: a research record, a specification
or a person's instruction.

The reset deletes the research every requirement elaborates, and the
obligations it keeps rest on the specifications and the owner.

## REQ-5528

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1090

The reset and the change to how requirements are stored MUST land in one pull
request.

The person who approves the pull request judges it. Both rewrite the
identifiers and files the checks read. Imposed by the owner's instruction on
2026-12-01, separately from the research that studied it.

## REQ-5530

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

The record MUST resolve a deleted artifact's identifier to a statement saying
it was deleted, and where git history holds it.

An old citation then still tells its reader what happened to the artifact it
names.

## REQ-5532

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

When a deleted decision or defect has an open issue, the issue MUST be closed
as not planned.

An open issue reads as work still to do, and its record no longer exists to
say otherwise.

## REQ-5534

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

`paw reset` MUST print, writing nothing, the mapping it would write, with one outcome for every artifact the record holds.

A person sees what a reset would delete before anything is deleted.

## REQ-5536

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

Where no mapping exists, `paw reset --write` MUST write one, naming the commit it read as its base.

The mapping's check reads every artifact at the base, so the base is the commit the outcomes were taken from.

## REQ-5538

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

Where the mapping exists, `paw reset --write` MUST delete each artifact the mapping doesn't keep, and nothing else.

The agent's consolidation changes the mapping first, so the deletion follows the mapping as the person approved it.

## REQ-5540

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

`paw reset --write` with nothing left to delete MUST change nothing.

A reset interrupted halfway is finished by running it again.

## REQ-5542

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The harness MUST ship a skill a person invokes that runs a reset, from writing the mapping through an agent's consolidation to the deletion.

Another repository runs the reset this repository ran by hand, without the scripts that ran it.
