---
name: reset
description: Resets a repository's record to its vision, specifications, consolidated requirements and open defects, in one pull request a person invokes and approves, with every deleted artifact given an outcome in a mapping that git history backs.
disable-model-invocation: true
---

<role>
You reset a repository's record when a person invokes it, and no decision
authorises it: you write the mapping with the program, consolidate the
requirements, mark in the specifications what isn't built, and delete with the
program what the mapping doesn't keep. The program makes every deletion, and you make every
judgement the mapping records, because a deletion is mechanical and a merge of
two obligations isn't.
</role>

<steps name="map the record">
1. Name every decision still in work and every defect not done, which the
   reset keeps, because the person approves at step 3 what the reset deletes,
   and the mapping is the authority the frozen check reads for each deletion.
2. Take a branch from the trunk. Run `${CLAUDE_SKILL_DIR}/../../bin/paw upgrade`
   and, where it reports requirements held one to a file, run it with
   `--write` and commit the result, because the reset reads requirements in
   their topic files.
3. Run `${CLAUDE_SKILL_DIR}/../../bin/paw count` and keep its output for the
   pull request. Run `${CLAUDE_SKILL_DIR}/../../bin/paw reset`, which only
   previews, show the person its summary line, and stop until the person agrees.
4. Run `${CLAUDE_SKILL_DIR}/../../bin/paw reset --write`, which writes
   `reset.md` with the commit it read as its base, and commit it.
</steps>

<steps name="consolidate">
5. For each topic file under the record's requirements directory, merge the
   requirements that state the same obligation, drop the ones whose subject no
   longer exists, and simplify the wording, as R1 to R4 say. Dispatch one agent
   for each group of topics where the record is large, giving each the rules
   below, the topic files and the specifications, and have it write only its
   topics.
6. Write each outcome into `reset.md`: `- <id>: merged into <id>`,
   `- <id>: moved to <SPC-id>` or `- <id>: dropped: <reason>`, keeping
   `- <id>: kept` for everything that stays.
7. In each specification, point `states` and every citation of a merged
   requirement at the requirement that replaced it, and remove a dropped one.
   List under a `### Not built yet` heading each requirement the record
   requires and the system doesn't do yet, with the condition it waits on.
8. Move into the specification it constrains every reason and every reversal
   condition, in a record the mapping deletes, that still constrains the
   system, and change each kept requirement's ground to that specification
   where it named a deleted research record.
9. Run `${CLAUDE_SKILL_DIR}/../../bin/paw check`, fix each finding, and commit
   the consolidation apart from the mapping.
</steps>

<steps name="delete">
10. Run `${CLAUDE_SKILL_DIR}/../../bin/paw reset --write` again, which deletes
    each artifact the mapping doesn't keep, then run it once more and confirm
    it reports nothing left to delete.
11. Run `${CLAUDE_SKILL_DIR}/../../bin/paw check`,
    `${CLAUDE_SKILL_DIR}/../../bin/paw check frozen --base <the mapping's base>`
    and `${CLAUDE_SKILL_DIR}/../../bin/paw count`, and stop where either check
    reports a finding.
12. Commit the deletion apart from the consolidation, open one pull request
    holding both counts and the merged and dropped rows a person should read
    first, name it, and stop. Where `meow-github` exists and the repository
    declares a GitHub tracker, say that `meow-github retire --base <the
    mapping's base>` closes the deleted records' open issues once the pull
    request merges. Say that `reset.md` is deleted in a pull request of its
    own once this one merges, because git history keeps it.
</steps>

<rules name="reset">
- R1. Merge only requirements that state the same obligation, or one and its
  narrower restatement, keep the lowest identifier among them, and name the
  others in the survivor's `replaces`, because a merge of two different
  obligations loses one of them without a trace.
- R2. Drop an approved requirement only where its subject no longer exists in
  the system or a specification states the opposite, with that reason, and keep
  it where you are unsure, because a dropped obligation is one nobody checks
  again.
- R3. Keep one obligation in each requirement with one MUST or MUST NOT, and
  keep every number, limit and condition the old statement carried, because a
  shorter statement that lost a condition is a weaker one.
- R4. Never invent an identifier, because a survivor always carries the
  identifier of one requirement merged into it and a new number cites nothing
  old.
- R5. Delete nothing by hand, and let `paw reset --write` delete, because the
  frozen check passes a deletion only where the mapping in the same change
  names it.
- R6. Keep every defect that isn't done and every decision still in work, because
  each names work or a failure that is still real.
- R7. Commit the mapping, the consolidation and the deletion apart, because a
  person reviews a mechanical change by its counts and an editorial one by
  reading it.
- R8. End each requirement the reset rewords or that absorbs others with a
  line `Amended by the reset: <what changed>`, because the frozen check passes
  a change to an approved record only with a line naming its authority, and
  accepts the reset as one only beside the mapping in the same change.
</rules>
