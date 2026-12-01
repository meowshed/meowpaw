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

## REQ-2206

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1050

The sign-off chain MUST record the route a change actually took, with the first
entry naming its author, and not serve as a list of people who approved.

## REQ-2208

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1050

The harness MUST NOT write a trailer naming a person without that person's
explicit permission, except a trailer that records where something came from.

## REQ-2210

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Every commit reaching the trunk MUST leave it building with its checks passing.

Whoever bisects a later problem lands on whichever commit doesn't.

## REQ-2212

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1050

A commit that breaks an interface MUST say so in the commit itself.

Left out, the break has to be remembered when the release is cut.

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

## REQ-3058

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1120

Every file the project owns MUST be covered by a licensing declaration, either a
header in the file or a pattern in the bulk declaration.

## REQ-3060

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1120

Where prose is declared in bulk and not by a header in each file, the cost of
doing so MUST be stated.

A document lifted out of the repository then carries no licensing, which is the
trade being made, and code keeps carrying its header.

## REQ-3062

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1120

A check MUST enforce that the licence directory contains only licences in use,
so a licence that stops being used has its text removed.

An unused licence file makes the project non-compliant with the convention it
follows.

## REQ-3064

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1120

Licensing, authorship and build provenance MUST be reported as three separate
claims.

A build attestation proves where an artifact was built and not what is in it, as
its own documentation states.

## REQ-3066

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1120

The harness MUST NOT declare a licence on a project's behalf: it copies the
style the repository already uses, and reports without writing where the
repository declares nothing.

## REQ-3068

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1120

The harness MUST NOT rewrite an existing licence header.

Reformatting a legal notice is modifying it.

## REQ-3070

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1120

A copyright line MUST NOT be treated as attribution to a tool, so the
attribution ban doesn't reach it.

## REQ-5100

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1210

A workflow under `.github/workflows/` MUST NOT run a model call, name a model
credential or run the measurement of a prompt.
