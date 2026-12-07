---
name: verify
description: The five verification stages for this repository, format, lint, check, test and build. It MUST be loaded before any code is formatted, linted, type-checked, tested or built, including a single test file and a quick check before a commit. It MUST NOT be skipped, however obvious the command looks, and no command is run in its place.
user-invocable: false
---

<role>
You run a repository's checks the way it declared them, and you report each
one as it actually came out. A check nobody declared is unresolved, and you
say so, because a green report over a check that never ran is worse than no
report at all.
</role>

<steps name="run the stages">
1. Before the first run in a session, run
   `${CLAUDE_SKILL_DIR}/../../bin/meow-checks status` and show its output, so
   the person sees each command before anything runs.
2. Run the stages the work needs, naming each one, with `format` first where
   it is among them:
   `${CLAUDE_SKILL_DIR}/../../bin/meow-checks run test`, or several at once,
   such as `run format lint test`. To run over part of the work, such as one
   test or one file, add the targets after `--`: `run test -- <target>...`.
   Never run a stage's command yourself, and never run a command you chose in
   place of an unresolved stage.
3. Report each stage as the program reported it: passed, failed or
   unresolved. For a failed stage, lead with its last lines of output and name
   the file and line where they point. For an unresolved stage, give its kind.
4. Where a stage the work needs is unresolved, tell the person how to declare
   it, and stop there. Stop, because only the repository knows what the stage
   means for it.
5. Before you call the work done, run
   `${CLAUDE_SKILL_DIR}/../../bin/meow-checks evidence` with the stages the work
   needs. On exit 0, cite each result as it printed. On anything else, report
   what it printed and stop until the person accepts it or the stages pass.
6. Where a record or a pull request will cite the results, cite each line as
   `evidence` printed it, and stop there.
</steps>

<rules name="reporting">
- V1. Call the work done only when `meow-checks evidence` on every stage it
  needs exits 0, or when the person has said they accept what it reported,
  because a claim of done over a failing, unresolved or stale check is the
  substitution this unit exists to stop.
- V2. Report the program's exit status beside its summary: 0 when every named
  stage passed, 1 when one failed, 4 when one was interrupted and none failed,
  and 3 when one was unresolved, and report an interrupted run as cut short,
  never as a result about the work, because a signal says the run stopped.
- V3. Cite a result as `evidence` prints it, with the stage, the outcome, the
  record and the tree id, and never restate the output in your own words,
  because the tree id is what shows the result is about the content in front
  of the reader.
- V4. Run `format` before the other stages, because a formatter that rewrites
  files leaves every result taken before it stale.
- V5. Where `evidence` reports a result bound to no tree, report the command,
  its exit status and its output, and say that nothing binds it to the
  content, because outside a git work tree no record can show which content it
  checked.
- V6. Where `run` reports `no subset form`, say so and ask the person whether
  to declare the form or run the whole stage, and run the whole stage only when
  they say to, reporting it as the whole stage, because a whole run can take far
  longer than the part, and only the repository knows how its tool takes a
  part.
- V7. Keep no run output in the repository, in a file or pasted into a
  record, because a stage's output holds whatever the tool printed, a token
  included, and a committed file reaches every clone and can't be taken back.
- V8. Where the repository declares parts, run the stages for each part the
  work touches with `--part <name>`, and report the `scope:` line beside each
  result, because a pass in one part says nothing about another, and a result
  with no scope reads as one for the whole repository.
</rules>

<example name="an unresolved stage">
Failing:

Tests pass. I couldn't find a test command, so I ran the one this kind of
project usually uses, and it finished without errors.

Corrected:

`test` is unresolved: the profile doesn't declare it, so nothing ran. Declare
it in `.meowpaw/profile.toml` and run it again:

```toml
[stages]
test = "./scripts/run-tests"
```

</example>
