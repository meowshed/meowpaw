---
artifact: requirements
topic: licensing
revised: 2026-12-06
---

# Licensing

## REQ-1008

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1120
- replaces: [REQ-1018]

The harness MUST give code the licence and copyright header the repository declares, in the declared form and never in a default form of its own.

## REQ-1016

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1120

The form of the licence header MUST be declarable per repository.

## REQ-1020

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1120

Where a repository declares licence headers, the harness MUST be able to apply them to documents as well as to code, by a means the document's format permits.

## REQ-1022

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1120

A licence declaration MUST carry both the copyright and the licence identifier.

One without the other is an incomplete statement.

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
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1120

The harness MUST NOT declare a licence on a project's behalf.

Amended by ADR-4990: splits out copying the style the repository already uses
into REQ-3236, and reporting where the repository declares nothing into
REQ-3238.

## REQ-3236

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1120

The harness MUST write licensing in the style the repository already uses.

## REQ-3238

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1120

Where the repository declares no licence, the harness MUST report that it
declares none.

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
