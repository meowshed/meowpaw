---
artifact: requirements
topic: shared-binary
revised: 2026-12-01
---

# The shared binary

## REQ-4500

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The core unit MUST ship, in its Claude Code plugin and in its Pi package, the
one build of the native tool for every platform the harness supports, with
every unit's program in it.

## REQ-4502

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A unit that runs a program of the native tool MUST declare the core unit
under `dependencies` in its manifest as the only unit it depends on.

The dependency points down at the kernel, so adopting a subset of the units
still adopts the core.

## REQ-4504

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A unit's launcher MUST find the shared binary through a path the platform
documents.

The cache layout isn't one: the platform can change it, and several versions
of the core unit sit in it.

## REQ-4506

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A unit whose launcher finds no shared binary MUST report each of its checks
as unresolved, naming the core unit as what would supply the binary.

## REQ-4508

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

Each unit MUST release on its own tag and its own version number,
independently of every other unit.

Installing and removing a unit depend on the core unit, and the version still
doesn't.

## REQ-4510

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A unit's launcher MUST resolve its binary's path once per machine and reuse
that resolution, never probing the machine again or walking the core unit's
data directory on each guarded call.

## REQ-5200

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1240

Where a launcher can't resolve a binary for an install whose marketplace source ships none, its diagnostic MUST name that cause and the address of the marketplace that does.

Otherwise the diagnostic's one remedy is a reinstall that already ran, and the person it stops can't tell from the message why the remedy did nothing.

## REQ-5202

- class: non-functional
- status: approved
- revised: 2026-12-17
- verification: static
- elaborates: RES-0375

Every Cargo feature of the native tool crate MUST compile independently while
sharing single implementations for run-state path resolution, hook JSON
envelopes, shell command splitting and stage declaration parsing.

Independent feature compilation prevents hidden cross-feature coupling, and
single shared modules prevent hook, state and shell bugs from recurring across
units.

## REQ-5204

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: RES-0375

Invoking the native `paw` binary with `--help`, `-h`, `--version` or `-V` MUST
print its carried subcommands or package version to standard output and exit 0.

Users and scripts inspecting the shared binary directly expect standard help
and version flags to succeed rather than returning a usage error.

## REQ-5206

- class: non-functional
- status: approved
- revised: 2026-12-17
- verification: static
- elaborates: RES-0375

The record implementation in the native tool crate MUST be organised into
cohesive submodules under `crates/meow/src/record/` with every filesystem write
call tracked in the crate's write audit table.

Keeping layout loading, document parsing, checks, run boundaries, queries and
mutations in focused modules keeps each responsibility readable and preserves
exact write-boundary auditing.
