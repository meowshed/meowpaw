---
artifact: requirements
topic: universality
revised: 2026-12-01
---

# What keeps the harness universal

## REQ-0070

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A file in the harness that carries the method MUST NOT name a programming
language, a framework, a build tool, a file extension or a problem domain.

## REQ-0072

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080
- replaces: [REQ-0084]

Knowledge of a specific language, platform, tool or domain, including an
external tool the harness itself uses, MUST be confined to separately
installable units that a repository can omit.

## REQ-0077

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A kernel unit MUST NOT name, point to or load a unit outside the kernel.

The kernel has to behave the same whether or not an optional unit is
installed. A kernel prompt that names one behaves differently when the unit
is there, and asks the model about something that might not exist when it
isn't.

## REQ-0078

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040
- replaces: [REQ-3048]

The harness MUST resolve language-specific behaviour per location in a
repository, activating each pack where its marker is found, never once for
the whole repository.

A repository with four languages then loads four packs, each applying to
the paths where it matched.

## REQ-0079

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1060

Where a unit outside the kernel uses another unit's program and that unit
isn't installed, it MUST report the check that program would have made as
unrun, never as passed.

A unit that uses the second one when present and says so when absent still
works alone, and keeps one check in one place, where a copy of the check
would drift.

## REQ-0080

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST support work that isn't code, including specifications,
documentation, decision records and configuration, through the same method
and the same gates.

## REQ-0082

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190

A unit that knows a tool MUST NOT write or amend that tool's configuration in
the repository it works in.

The configuration belongs to the repository, and a pack binds each stage from
what the repository commits, so a pack that wrote the configuration would check
the code against settings it chose itself.

Amended by ADR-4990: forbids a pack to write a tool's configuration, which it asked a pack to do, because every pack binds from the configuration the repository commits and none writes one.

## REQ-0083

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1190

A pack MUST carry the knowledge a reviewer needs for its language beyond the
commands, because what makes code wrong in one language can't be derived
from the stages.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-0085

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1190

A pack MUST state the versions of its toolchain it is current as of, because
a toolchain's defaults change under the same command name.

## REQ-0086

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080
- replaces: [REQ-0088]

The method MUST complete with no external tool and no unit for one
installed, so no step, gate or obligation of the method depends on one.

## REQ-0090

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST make the smallest change that is correct.

## REQ-0092

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST read a file before writing to it.

## REQ-0094

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

Where a language server is available, the harness MUST use it for any
question about a symbol, never a text search.

## REQ-0096

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

An answer derived from a text search MUST state what the search can't
cover.

## REQ-0098

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST NOT reformat while it changes behaviour, because the two
can't be told apart in the diff.

## REQ-3040

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST layer the profile itself, with each per-part profile
declaring what it needs, and never rely on the platform inheriting settings
from a parent directory.

The platform doesn't inherit project settings from parent directories
although it does inherit instruction files, and a design resting on that
asymmetry breaks in one of the two cases.

## REQ-3042

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1040

A gate MUST resolve its stages for the part it was invoked for and cover that
part alone.

The same command from the root and from one package does different
things.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-3043

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

Every report MUST name the scope it ran in.

A report with no scope is read as covering the repository, which is the
reading that makes a passing part look like a passing whole.

## REQ-3044

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST record the directory a run started in as part of the run's
state, because that directory decides file access, which instructions load
and which settings apply.

## REQ-3046

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

The record MUST stay at the repository root, with the specification the only
artifact divided by part.

Requirements, decisions and research are project-wide however the code is
arranged.

## REQ-3050

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A unit's description MUST lead with the words a request would contain,
which is the documented mitigation for a crowded list.

## REQ-3052

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Where parallel agents work in sparse working trees, the sparse paths MUST
list every directory any of them needs, including the repository's
configuration directory.

All the working trees in one session share the same paths, and a tree
missing the configuration directory has none of the repository's own
settings.

## REQ-3054

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Settings that must apply inside a working tree MUST live in the repository
root's settings file, because a session in a working tree loads from that
tree's root.

## REQ-3056

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1060

The harness MUST treat a read denial as a strong default and never as a
boundary, because a shell search over a directory holding denied files still
returns them.
