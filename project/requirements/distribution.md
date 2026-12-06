---
artifact: requirements
topic: distribution
revised: 2026-12-01
---

# Distribution and versioning

## REQ-1480

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The harness MUST install through the standard plugin mechanism of the agent
it targets, with no installer of its own.

## REQ-1481

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Every contract between two units MUST be a file format or a command.

The platform provides no shared runtime and no memory shared between units
beyond the filesystem.

## REQ-1482

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Each unit MUST declare the units it requires.

## REQ-1483

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The harness MUST NOT depend on the order in which hooks from different units
run, because the platform defines no such order.

## REQ-1484

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

An upgrade of the harness MUST NOT discard a repository's own configuration
or artifacts.

## REQ-1485

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST publish its marketplace at one address that serves every
release, so the platform's own update brings a person a later release with
nothing downloaded by hand.

A person who has to fetch a file again to learn that a release exists
doesn't learn it, and keeps running the version with the defect a later
release fixed.

## REQ-1486

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The machine-provisioning system already in use MUST be able to install and
configure the harness with no human step.

## REQ-1488

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Machine-specific or secret configuration MUST be supplied outside the
repository and outside the installed harness files.

## REQ-1490

- class: non-functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1030

The harness MUST keep what is specific to Claude Code in the files the
platform reads, the hook declarations, an agent definition's front matter and
the plugin manifest, so a port to another agent that supports equivalent
primitives rewrites those files and reuses the rest.

Amended by ADR-4990: states as one MUST the portability it recommended with SHOULD, in the form SPC-1030 states and the Pi packages show.

## REQ-1492

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Material that is the same for every agent SHOULD be written once, not once
for each agent.

## REQ-1494

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Configuration the harness owns MUST be written in one declarative format,
the same in every unit.

## REQ-2990

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Every unit the harness ships MUST carry a version.

Without one, every installation gets whatever is current, and this tool
writes to people's repositories.

## REQ-2992

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1080

The harness MUST declare its public interface: the stages and their outcomes,
the artifact kinds and their front matter, the record's paths and identifier
formats, the profile's keys, the command surface and the evidence format.

Without the list, whether a change is breaking depends on who is asked.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2994

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The harness MUST stay at major version zero until its public interface stops
moving.

Semantic versioning provides major version zero for a design still
changing, where a claim of stability would be one nobody can keep.

## REQ-2996

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A released version MUST NOT be modified, so every change ships as a new
version.

## REQ-2998

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A pack MUST declare the range of the kernel's contract version it depends
on.

How tight that range is states how closely the pack is coupled to the
kernel.

## REQ-3000

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST NOT store anything that must survive an upgrade under a
unit's own installed root, because that path changes on update.

## REQ-3002

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A changelog MUST be written for the person whose repository changes, never
generated from commits.

## REQ-3004

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A deprecation MUST be announced in one release and removed in a later one,
with a deprecated front-matter field accepted beside its replacement
throughout that window.

A user can then upgrade, remove what is deprecated and upgrade again, and
what breaks here is a corpus somebody already wrote, which can't be changed
the way a caller can.

## REQ-3006

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

Where the harness recommends an installation, it MUST say how each unit the
installed unit requires is enabled: the core unit by the platform, which keeps
it enabled while the unit is on, and any other only by installing it beside
the unit.

Amended by ADR-4990: the platform enables only the core unit with another, because a unit names only the core under `dependencies` (REQ-4502), so a page tells the reader to install any other required unit.

## REQ-3160

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

A unit's catalogue entry MUST link to that unit's documentation page.

The entry is the only route a reader has from the catalogue to anything
longer than a paragraph.

## REQ-3162

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1110

A unit's catalogue entry MUST carry the fields the platform displays before
an install: the description, the homepage, the repository, the licence and
the keywords.

For a unit fetched from anywhere but the catalogue's own tree, the platform
shows the entry's fields alone until the unit is installed.

## REQ-3168

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

The command a person runs to check and query the record MUST be named
`paw`.

## REQ-3190

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

The unit that runs the method and checks the record MUST be named
`meow-flow`.

## REQ-3194

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1110

A unit's catalogue description MUST state what the unit does for the
reader.

That description is the whole of the documentation a person reads before
deciding to install.

## REQ-3196

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A unit's description MUST agree across its plugin manifest, its plugin
page, its package manifest and its package page, held by a check that fails
naming each copy that differs.
