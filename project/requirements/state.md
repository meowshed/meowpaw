---
artifact: requirements
topic: state
revised: 2026-12-01
---

# Run state

## REQ-0752

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

Run state MUST be keyed by the path of the working tree it belongs to, with
the repository's identity recorded inside the state and not in its location.

Keying by the repository collides between parallel working trees and between
two clones of the same remote, which are both ordinary, and the identity
inside lets either find the state.

## REQ-0754

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST report missing or corrupt state as absent, and never assume
from it that a step completed.

## REQ-0756

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST print run state on demand in a form a person can read.

## REQ-0758

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

Concurrent sessions on one repository MUST NOT silently overwrite each other's
state.

## REQ-2958

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST place a lock or a socket in the platform's runtime directory,
which is user-owned and whose contents don't survive a restart.

## REQ-2960

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1040

A person MUST be able to move the state directory.

A harness that can't be told to write nothing outside the repository can't be
used where that is the rule.

Amended by ADR-4990: splits out turning off writing the state directory into REQ-3156.

## REQ-3156

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1040

A person MUST be able to turn off writing the state directory.

A harness that can't be told to write nothing outside the repository can't be
used where that is the rule.

## REQ-2962

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1040

Run state MUST have a bounded retention.

Amended by ADR-4990: splits out purging run state on demand into REQ-3158.

## REQ-3158

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1040

Run state MUST be purgeable on demand.

## REQ-2964

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1040

The state format MUST be either a versioned contract or private and read by
nothing else.

A format that is neither promised nor private is the failure, which this
project showed by parsing the platform's own transcripts against its stated
warning.

## REQ-2966

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST write state atomically, through a temporary file renamed into
place.

A concurrent reader then sees one version or the other and never half of each.

## REQ-2967

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

A read-modify-write of state MUST take a lock.

Two sessions in one directory happen whether or not anyone intended them.

## REQ-2968

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST record a step as started before it runs, so that on resume it
reports the step as interrupted and doesn't silently retry it.

Retrying repeats side effects that may already have happened.

## REQ-2969

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

Interrupted MUST be an outcome of a gate beside passed, failed and unresolved.

Folded into any of the other three, it becomes a claim about the work and not
about the run.

## REQ-2970

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1040

Where state exists for several working trees, the harness MUST report the
current one by default.

Amended by ADR-4990: splits out offering aggregation without assuming it into REQ-3224.

## REQ-3224

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1040

Where state exists for several working trees, the harness MUST offer to
aggregate it across them without assuming that aggregation.

## REQ-3072

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1040

Run state MUST live outside the repository, meaning what a second person on
another machine doesn't need to trust the work: the current step, the fact
that an approval is pending, the revision counter, and the harness's log of
what it did as distinct from the output it found.

Losing it costs a resumption and never the project.
