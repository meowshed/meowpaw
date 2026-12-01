---
artifact: requirements
topic: permanence
revised: 2026-12-01
---

# What lives, what freezes and how it is cited

## REQ-0237

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

The relation between a decision and a requirement MUST be authored on the
decision.

Of the two, only the decision knows which requirements it set out to address,
and the other direction is derived.

## REQ-0610

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

Exactly three kinds of document MUST be living: the vision, the constitution
and the specification.

## REQ-0611

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1230

The vision MUST be readable in one sitting, because a vision nobody re-reads
settles no argument.

## REQ-0612

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070
- replaces: [REQ-0632]

A living document MUST NOT carry its own history, such as a tombstone,
superseded wording or an account of what was once intended.

## REQ-0614

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1230

The vision MUST be one project-level document, of which no other artifact
keeps a copy.

## REQ-0616

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1230

The vision MUST name who the project is for.

## REQ-0618

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1230

The vision MUST name what those people would otherwise do, because an
audience with no alternative isn't an audience.

## REQ-0620

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1230

The vision MUST name what the project will not do, because a vision with no
non-goals can't be cited against a proposal.

## REQ-0622

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

Approval MUST NOT freeze a living document, which is revised afterwards and
differs from a record in exactly that.

## REQ-0624

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1230

Where a decision contradicts the vision, the harness MUST report that one of
the two is stale, and not proceed with both.

## REQ-0626

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A record MUST stay editable while its status is draft and freeze when it is
approved.

After approval a later truth is a new record and not an edit, which is what
lets an approval mean something a month afterwards.

## REQ-0628

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A withdrawal MUST name the decision that withdrew the statement, so the
reasoning survives where the statement doesn't.

## REQ-0638

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

Every artifact MUST carry an identifier of its own, distinct from the
identifiers of the statements inside it, allocated once and never reused.

## REQ-0640

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

An artifact's identifier MUST name its kind, so that a citation says what it
cites without resolving it.

## REQ-0642

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

The harness MUST resolve a citation from the identifier alone, with no path,
because a path changes when a repository is reorganised and a citation has to
survive that.

## REQ-0644

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

An artifact MUST declare its relations in its metadata as bare identifiers,
and not as prose or links.

## REQ-0646

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

The relation vocabulary MUST be fixed and small.

## REQ-0648

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

An author MUST write only the upward relation of an artifact.

## REQ-0650

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

The harness MUST derive the downward relation.

The author of a document can't know what will later cite it, and a reverse
list kept by hand drifts.

## REQ-0652

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

The harness MUST resolve an identifier to its artifact and report every
artifact that cites it.

## REQ-0654

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100
- replaces: [REQ-0656]

Checking the record MUST report every identifier in a relation that resolves
to no existing artifact.

## REQ-0666

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A project MUST be able to declare an artifact kind of its own without
modifying the harness.

## REQ-0667

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

Where a declared artifact kind states which kinds it outranks, checking the
record MUST report a conflict across that order and not resolve it silently.

## REQ-0668

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A declared kind MUST state its identifier prefix, whether it is a record or
living, and the template it is written from.

## REQ-0670

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A declared kind MUST inherit every general obligation, so that extending the
harness is never a way to opt out of the method.
