---
id: BUG-1760
artifact: bug
status: done
pr: 1160
severity: major
violates: REQ-0398
enters: implement
found: 2026-12-01
revised: 2026-12-01
issue: 1157
projected: 481121cd2fb8
tracked: af21e6bf613c
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# The frozen check passes an approved record that was deleted

`paw check frozen --base <rev>` compares only the records still on disk, so an
approved record deleted since `<rev>` is never compared and the check passes.

## Reproduction

`paw` from `plugins/meow-flow/bin/paw` at the trunk after #1151, in this
repository, with a clean working tree:

1. Run `git rm project/requirements/REQ-0010-install-touches-nothing.md`.
2. Run `paw check frozen --base HEAD`.

## What the system does

It prints `frozen: 0 findings` and exits 0, although REQ-0010 was approved at
`HEAD` and is gone. `check_frozen` in `crates/meow/src/record.rs` walks the
documents read from the working tree, so a file that no longer exists is never
read at the base.

## What it should do, and why

It should report the deleted record as a change that invalidates its approval.
REQ-0398 says a change to an approved artifact invalidates its approval, and
deleting it is the largest change there is. SPC-1070 states that the check
reads each record whose stored status was `approved` at `<rev>`, which covers a
record the working tree no longer holds. A record that moved keeps its
identifier at a new path and isn't deleted, so the check leaves it to the
comparison it already makes.

## Triage

Enters at implement, because REQ-0398 and SPC-1070 state the behaviour and only
the walk breaks it. Major, because the record reset RES-0371 studies deletes
approved records, and this check is what has to see every one of them.

## Closed by

`plugins/meow-flow/tests/test_record.py::Frozen::test_deleting_an_approved_record_invalidates_it`
and `test_deleting_a_done_record_invalidates_it` now fail if a deleted approved
or done record passes. `test_moving_an_approved_record_is_no_deletion` and
`test_deleting_a_draft_or_a_living_document_passes` guard against reporting too
much. The reproduction now prints that REQ-0010 was approved at `HEAD` and
deleted since, and exits 1.

## Plan

1. Report each record approved or done at the base whose identifier no file in
   the working tree carries, in `check_frozen` in `crates/meow/src/record.rs`,
   with tests in `plugins/meow-flow/tests/test_record.py`, and state it in
   SPC-1070's frozen check.
