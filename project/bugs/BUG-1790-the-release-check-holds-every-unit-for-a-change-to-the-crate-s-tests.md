---
id: BUG-1790
artifact: bug
status: done
pr: 1170
severity: major
violates: REQ-2996
enters: implement
found: 2026-12-06
revised: 2026-12-06
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# The release check holds every unit for a change to the crate's tests

`tools/check_release.py` counts a commit to `crates/meow/tests/` as a change
to every unit that ships the native tool, so a fix that touched only the
crate's tests refuses every release until 20 units take a version that
changes nothing they ship.

## Reproduction

At `02a9b549`, with meow-flow 0.55.1 and meow-loop 0.18.3 raised and every
other unit at its released version:

1. Run the Claude release with `publish=true`, run 47649980358.
2. Read the step "Refuse a breaking change the version doesn't show".

## What the system does

The step exits 1 and refuses 20 units, each with:

```text
meow-go: tracked files changed since the tag meow-go-v0.2.2 while its version still equals it, and a released version is never modified; the change ships as a new version (REQ-2996)
```

The only commit under `plugins/meow-go` or `crates/meow` since that tag
is #1166, which changed `crates/meow/tests/record_help.rs` and
`crates/meow/tests/record_speed.rs`.

## What it should do, and why

A unit's release holds what its archive ships: its own tracked files and the
native tool built from the crate. The crate's tests are in neither, so a
change to them changes no released version, and REQ-2996 doesn't hold it.
The check reads the unit's files and the crate without `crates/meow/tests/`.

## Triage

It enters at implement, because REQ-2996 already covers it and the fix is
one path the check excludes. It is major: every release after a change to
the crate's tests is refused, and the only way round it is a version for
units that didn't change.

## Closed by

`test_a_change_to_the_crate_s_tests_holds_no_unit` in
`tools/test_check_release.py`, passing.

## Plan

1. The release check reads the crate without `crates/meow/tests/`, both
   where it asks whether a unit changed and where it looks for a breaking
   commit, and its fixtures show a change there holds no unit.
