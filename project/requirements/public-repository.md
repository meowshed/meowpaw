---
artifact: requirements
topic: public-repository
revised: 2026-12-01
---

# A public repository

## REQ-2194

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST be able to report which of a repository's branch protections
are in force and which are absent.

## REQ-2196

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1210

A workflow the harness writes MUST take a read-only token at the top level and
declare write access only on the job that needs it.

## REQ-2198

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1210

A workflow the harness writes MUST NOT check out untrusted code under a trigger
that runs with write access.

## REQ-2200

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1210

A workflow the harness writes MUST NOT let a value it doesn't control reach
anything executable.

## REQ-2202

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where the harness reviewed its own work, it MUST report the change as unreviewed
by a human and not count its own pass as a review.

## REQ-2210

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Every commit reaching the trunk MUST leave it building with its checks passing.

Whoever bisects a later problem lands on whichever commit doesn't.

## REQ-2214

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1210

A public repository MUST carry the files a newcomer needs before they can
contribute: how to contribute, how to report a vulnerability, what behaviour is
expected, who owns what, and templates for an issue and a change.

## REQ-2216

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1210

Each file a newcomer needs before contributing MUST be placed where the platform
looks for it, not where it reads well.

## REQ-2218

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A released artifact MUST carry a record of what it was built from that a
consumer can verify without trusting the publisher.

## REQ-5100

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1210

A workflow under `.github/workflows/` MUST NOT run a model call, name a model
credential or run the measurement of a prompt.
