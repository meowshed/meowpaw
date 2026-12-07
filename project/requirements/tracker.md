---
artifact: requirements
topic: tracker
revised: 2026-12-01
---

# The tracker

## REQ-1351

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Which tracker a repository uses, if any, MUST be declared in its profile.

## REQ-1354

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

An issue the harness projects MUST cite the requirement identifiers it closes
and not paraphrase them.

The specification then stays the single source.

## REQ-1355

- class: non-functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

Synchronisation MUST be deterministic.

A synchronisation that isn't deterministic is one nobody dares replay, which is
the moment it is most needed.

Amended by ADR-4990: splits out idempotence into REQ-4708.

## REQ-4708

- class: non-functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

Synchronisation MUST be idempotent.

A synchronisation that isn't idempotent is one nobody dares replay, which is the
moment it is most needed.

## REQ-1356

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

An issue the harness projects MUST state its dependencies and the reason for
each.

## REQ-1366

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Where the grouping mechanism does not support the tracker's own automatic
closing, the harness MUST say so rather than rely on it.

## REQ-1368

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST verify that a link it created exists by reading it back from
the tracker.

A keyword in a description is a claim, and the tracker's view of the link is the
fact.

## REQ-1370

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Where a link cannot be made by the mechanism the harness used, the harness MUST
report it rather than leave text that silently does nothing.

## REQ-1372

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The artifacts in the repository MUST be the system of record for what is being
built and what was decided, with a tracker only a projection of them.

## REQ-1380

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The method MUST complete with no tracker at all, with no step, gate or
obligation written to depend on one.

## REQ-1384

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The tracker mapping MUST be recoverable from the repository alone.

Losing the tracker then loses history and never knowledge.

## REQ-1390

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1080
- replaces: [REQ-2360]

The harness MUST project the record onto whichever tracker the repository declares as a mapping, never as an integration, so that no one tracker is privileged by the design.

Amended by ADR-4990: merges REQ-2360, which stated the same obligation.

## REQ-1392

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Synchronisation MUST state conflict authority for each field and not once for
all fields.

## REQ-1396

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A write that a synchronisation makes MUST be marked as coming from a
synchronisation.

## REQ-1398

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A marked write MUST NOT enqueue another synchronisation, or the synchronisation
loops.

## REQ-1400

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Synchronisation MUST poll on demand and not wait to be notified.

## REQ-1402

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST be able to project the record onto a tracker by ordinary
commands with no tool installed, producing the same mapping and the same links
the tool would.

Installing the tool later then finds a record it can continue, not one it must
reconcile.

## REQ-2584

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

The harness MUST use a keyword that closes a tracked item only where merging the
change finishes the work.

Amended by ADR-4990: splits out referencing from one part of a series into
REQ-4710.

## REQ-4710

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

The harness MUST reference a tracked item, and never close it, from one part of
a series.

## REQ-2586

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

The harness MUST report which link it made.

Amended by ADR-4990: splits out not reporting the resulting status into
REQ-4712.

## REQ-4712

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

The harness MUST NOT report the status a link will result in, because the
mapping from an event to a status is team configuration the harness cannot see.

## REQ-2588

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

Where a tracker derives its link from a branch name, the harness MUST cite the
tracker's own identifier.

Amended by ADR-4990: splits out putting the identifier in the branch name, with
its reason, into REQ-4714.

## REQ-4714

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

Where a tracker derives its link from a branch name, the harness MUST put the
tracker's own identifier in the branch name.

The branch name survives an edit to the change's title, which is the part a
person retypes.

## REQ-3322

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The read-back of the issues a projection run created MUST include every such
issue the tracker still holds, whichever request was the run's first.

A created issue the read-back misses is reported as not read back, so a run that
did all its work reports a partial result.

## REQ-3326

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

When the tracker rejects the run's credential, the run MUST NOT send another
request with it.

Several rejected requests in a short time make the tracker reject the account's
valid credentials too, for a period it doesn't state.

## REQ-4002

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Where a repository declares a tracker, the harness MUST be able to project each
approved decision or defect onto one issue, recording the issue and a
fingerprint of what it wrote on the decision or defect.

The record stays the source of truth for the work and the tracker for what is
happening to it, and a replay finds nothing to do.

## REQ-4700

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A synchronisation MUST apply the change of the one side that changed since the
last synchronisation, and the record's change where both sides changed.

A tracker keeps one time for a whole issue and the record keeps none, so the
sides are told apart by a fingerprint of each at the last synchronisation.

## REQ-4702

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A synchronisation MUST NOT write a title or a body from the tracker into an
approved record, and reports the difference instead.

The issue's state still flows to the record.

## REQ-4704

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The tracker mapping MUST carry a fingerprint of the tracker side at the last
synchronisation, beside the fingerprint of the record side.
