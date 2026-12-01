---
id: BUG-1770
artifact: bug
status: done
pr: 1160
severity: minor
violates: REQ-0638
enters: implement
found: 2026-12-01
revised: 2026-12-01
issue: 1158
projected: ba74eda6a452
tracked: c30691618a75
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# `paw new` gives an identifier that a deleted file or another branch already holds

`paw new` treats a number as taken only while a file in the working tree names
it, so it gives again a number whose file was deleted, and a number another
branch has already used.

## Reproduction

`paw` from `plugins/meow-flow/bin/paw` at the trunk after #1151, in a new git
repository holding the record fixture of `plugins/meow-flow/tests/test_record.py`
and a decision `ADR-0010`, committed:

1. Run `paw new adr`. It prints `ADR-0020`.
2. Delete the file of `ADR-0010` and commit the deletion.
3. Run `paw new adr`.
4. On a second branch, add a decision `ADR-0010` and commit it, then return to
   the first branch.
5. Run `paw new adr`.

## What the system does

Step 3 prints `ADR-0010`, the number of the deleted decision, and step 5 prints
`ADR-0010` too, the number the second branch holds. `new_identifier` in
`crates/meow/src/record.rs` collects taken numbers from the files it reads in
the working tree and nowhere else.

## What it should do, and why

It should skip every number git has seen on a file under the record's root, on
any branch, because REQ-0638 says an identifier is allocated once and never
reused. A citation of a reused number resolves to a record it never meant, and
no check fails. Two branches that take the same number collide only when the
second one merges.

## Triage

Enters at implement, because REQ-0638 states the behaviour and only the
collection of taken numbers breaks it. Minor, because nothing has been deleted
from this record yet, and the identifiers check reports a duplicate once both
branches reach the trunk.

## Closed by

`plugins/meow-flow/tests/test_record.py::Allocate::test_a_number_a_deleted_file_held_is_never_given_again`
and `test_a_number_another_branch_holds_is_never_given_again` now fail if
`paw new` issues either number again, and
`test_a_record_outside_git_is_still_allocated` guards allocation outside git.
The reproduction now prints `ADR-0020` at steps 3 and 5.

## Plan

1. Count as taken every identifier in a file name under the record's root that
   `git log --all` lists, in `new_identifier` in `crates/meow/src/record.rs`,
   with tests in `plugins/meow-flow/tests/test_record.py`, and state it in
   SPC-1100's allocation. The same pull request corrects the stale comment at
   `crates/meow/src/github/project.rs`, which says the fingerprints are never
   stored and cites a withdrawn requirement.
