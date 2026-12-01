---
artifact: requirements
topic: the-short-chain
revised: 2026-12-01
---

# The short chain

## REQ-3602

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The record MUST NOT store or derive any state of a requirement after closed.

A verified state written after closing stalled the flow, and the gate that closes the work already runs the checks.

## REQ-3610

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A requirement that an open defect names in `violates` MUST be reported open until the defect is closed.

A defect is evidence the requirement isn't met.

## REQ-3614

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The repository MUST NOT hold the kept output of a run of its checks.

Kept evidence grew as fast as every authored record together, and the gate that closes the work needs no stored result.

## REQ-3620

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The chain's status MUST NOT name as next a step whose work has already landed.

`paw status` once named the document step after its work had merged.

## REQ-3624

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The method MUST NOT dispatch an agent to review a record.

The owner named record review as a stall.

## REQ-3632

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Checking the documentation MUST report a living page that states a number of the method's steps other than the number the method names.

Two pages kept the old count after the chain changed.

## REQ-3634

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1040

The unit that runs a repository's declared checks MUST be named for what it does for the reader.

## REQ-3636

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

When a unit is renamed, installing or running it under its old name MUST keep working for one release and say it is deprecated.

A rename that breaks at once strands every repository still naming the old unit.

## REQ-3644

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1090

The implementation MUST NOT modify, delete, skip or weaken a test written ahead of it, except in a commit of its own whose message says why the test was wrong.

Weakening a test is the cheapest way to make it pass, and a commit of its own keeps the change reviewable without a record.

## REQ-3654

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

The marketplace MUST NOT ship a unit whose only purpose the chain no longer has, beyond the one release a rename keeps a stub.

A unit nobody needs still costs an install, a page and a slot in every listing.

## REQ-3658

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A record written on the one-pull-request path MUST meet every rule a draft of its kind meets before its status is set to approved.

The record program applies some rules to drafts alone, so a record written as approved from the start would skip them and still pass.

## REQ-3666

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The method MUST proceed through six named steps in this order: research, requirements, design, spec, implement, review.

The decision carries the plan, so no step sits between the specification and the work.

## REQ-3668

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1060

The work of one decision or one defect MUST map to one tracker issue, one branch and one pull request, from its research or its record to the merge of its completed work.

The decision and the defect are the only units of work, so a review, a merge and an issue each cover the same thing.

## REQ-3670

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1060

A decision or defect that would not be one reviewable pull request MUST be split into smaller records before its work starts.

Review turns into approval past a size, so the record is split and the pull request never is.

## REQ-3672

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A decision MUST carry a `## Plan` of ordered steps that an implementer can follow with no access to the conversation that produced it.

A decision with no plan has crossed its gate without saying how its work gets done.

## REQ-3674

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A defect whose triage enters at implement MUST carry a `## Plan` of ordered steps.

The fix is then reviewed as a change, with no second record to hold it.

## REQ-3676

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The `## Plan` of an approved decision or defect MUST stay editable until the record is done, and freeze with the rest of the record once it is.

The work corrects a plan, and an amendment for each wrong step would teach people to write plans that say nothing.

## REQ-3678

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A decision or defect whose work is complete MUST store `status: done`, set by one command in the pull request that completes it.

The merge is what closes it, and a status set later leaves a window in which the record lies.
