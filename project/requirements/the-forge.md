---
artifact: requirements
topic: the-forge
revised: 2026-12-01
---

# The code host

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
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Synchronisation MUST be deterministic and idempotent.

A synchronisation that is neither is one nobody dares replay, which is the
moment it is most needed.

## REQ-1356

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

An issue the harness projects MUST state its dependencies and the reason for
each.

## REQ-1358

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A plan MUST mark a step that follows another only for convenience as not
blocking.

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

## REQ-2556

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST take the field names it requests from the tool or the schema
and not assume them.

A field that was removed then fails by name.

## REQ-2558

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST NOT parse output intended for a person, and calls the interface
beneath the tool where the tool offers no structured output.

## REQ-2560

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A query the harness pages through MUST request the paging information it needs,
or the harness reports the result as a first page.

A single page returned as though it were everything is a short answer that looks
complete.

## REQ-2562

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Where a client offers both a converted and a literal form for a field value, the
harness MUST choose between them deliberately rather than by default, because
the conversion changes what the service receives.

## REQ-2564

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST cache reads from the code host.

Quota, not time, is the binding constraint on a long run.

## REQ-2566

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST read the limit and reset signals on every response and wait
exactly as long as a stated wait before retrying.

Retrying before the stated time worsens the limit, and a loop with no person in
it can spend an hour's quota in minutes.

## REQ-2568

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST account separately for each limit the service imposes,
including limits on creating content, limits that differ by how the run is
authenticated and limits that apply only inside an automated workflow.

A write costs several times a read, so re-reading state after every write isn't
a cheap safety measure.

## REQ-2570

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST report a forge status as passing, failing or pending, and MUST
NOT collapse pending into either of the others.

## REQ-2572

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Where a sequence of writes stops part way, the harness MUST report the result as
partial, naming what succeeded.

A throttled filing loop leaves an incomplete set that looks like a complete one.

## REQ-2574

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080
- replaces: [REQ-3324]

The harness MUST report a permission failure with the endpoint it called, the
permission that was missing and the reason the service gave for the refusal.

A credential's scope is invisible until the call that needs it, and the
permission headers say what an endpoint accepts and not why this credential was
refused, so a refusal caused by single sign-on reads as a missing permission
without the service's own words.

## REQ-2576

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST NOT change repository settings, branch protection, required
checks or a team's workflow configuration unless asked to.

That is governance and not work, and the two aren't approved by the same person.

## REQ-2578

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A wait the harness derives from a service's response MUST use the unit that
service documents.

The units differ between services that are otherwise used the same way, so a
shared helper that assumes one is wrong by a factor of a thousand.

## REQ-2580

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Where a service bills by query cost rather than by request count, the harness
MUST ask few wide questions rather than many narrow ones, and MUST NOT poll
items individually.

## REQ-2582

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST record which form of authentication a run used.

The limits differ by form.

## REQ-2584

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST use a keyword that closes a tracked item only where merging the
change finishes the work, and MUST reference rather than close from one part of
a series.

## REQ-2586

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST report which link it made and MUST NOT report the status that
will result, because the mapping from an event to a status is team configuration
the harness cannot see.

## REQ-2588

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Where a tracker derives its link from a branch name, the harness MUST cite the
tracker's own identifier and MUST put it in the branch name.

The branch name survives an edit to the change's title, which is the part a
person retypes.

## REQ-2824

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A proposal's description MUST state what changed in the terms of the requirement
it serves, why, and the evidence, rather than leaving the reviewer to derive the
intent from the difference.

## REQ-2826

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A code host pack MUST be able to read a repository's issues, pull requests,
conversation comments and review comments in full, as structured data.

Onboarding recovers obligations and decisions from these, and a partial read
loses them without saying so.

## REQ-2832

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Reading a code host's history MUST NOT write to the code host.

A read that changes the code host can't be repeated to see what it would find.

## REQ-2906

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A pull request read from a code host MUST carry whether it was merged.

A pull request closed without merging records a rejected alternative, and
without the flag it reads as an accepted one.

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
