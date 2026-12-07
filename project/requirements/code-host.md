---
artifact: requirements
topic: code-host
revised: 2026-12-06
---

# The code host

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
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

The harness MUST read the limit and reset signals on every response.

Retrying before the stated time worsens the limit, and a loop with no person in
it can spend an hour's quota in minutes.

Amended by ADR-4990: splits out waiting exactly as long as a stated wait into
REQ-3226.

## REQ-3226

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

Where a response states a wait, the harness MUST wait exactly that long before
retrying.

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
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

Where a service bills by query cost rather than by request count, the harness
MUST ask few wide questions rather than many narrow ones.

Amended by ADR-4990: splits out not polling items individually into REQ-3228.

## REQ-3228

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

Where a service bills by query cost rather than by request count, the harness
MUST NOT poll items individually.

## REQ-2582

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST record which form of authentication a run used.

The limits differ by form.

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
