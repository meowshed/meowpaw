---
artifact: requirements
topic: permanence
revised: 2026-12-01
---

# What lives, what freezes and how it is cited

## REQ-0237

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1100
- replaces: [REQ-0648]

An author MUST write only the upward relation of an artifact, so a decision
names the requirements it addresses and a requirement never names its
decision.

Only the citing artifact knows what it set out to address, and the other
direction is derived.

Amended by ADR-4990: merges REQ-0648, which stated the same obligation for every artifact and not only a decision.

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
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1070
- replaces: [REQ-0632, REQ-0613]

A living document MUST NOT carry its own history, such as a tombstone,
superseded wording, an account of what was once intended or a statement no
longer true.

A living document that only grows becomes a superset of every state the system
has had, which is a change log with the wrong title.

Amended by ADR-4990: merges REQ-0613, which required an update to remove what is no longer true, the same obligation stated as an edit.

## REQ-0614

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1230

The vision MUST be one project-level document.

Amended by ADR-4990: splits out no other artifact keeping a copy of the vision into REQ-0672.

## REQ-0672

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1230

An artifact other than the vision MUST NOT keep a copy of the vision.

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
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1230

Where a decision contradicts the vision, the harness MUST report that one of
the two is stale.

Amended by ADR-4990: splits out not proceeding with both into REQ-0674.

## REQ-0674

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1230

Where a decision contradicts the vision, the harness MUST NOT proceed with
both.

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
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1100
- replaces: [REQ-5520]

Every artifact MUST carry an identifier of its own, distinct from the
identifiers of the statements inside it.

A reused number would give every old citation a new meaning, and git history
is where a deleted artifact still lives.

Amended by ADR-4990: merges REQ-5520, which restated never reusing an identifier for a deleted artifact, and splits out allocating an identifier once and never reusing it into REQ-0676.

## REQ-0676

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1100

An artifact's identifier MUST be allocated once and never reused, even after
the artifact is deleted.

A reused number would give every old citation a new meaning, and git history
is where a deleted artifact still lives.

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
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

The harness MUST resolve an identifier to its artifact.

Amended by ADR-4990: splits out reporting every artifact that cites an identifier into REQ-0678.

## REQ-0678

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

The harness MUST report every artifact that cites a given identifier.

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
