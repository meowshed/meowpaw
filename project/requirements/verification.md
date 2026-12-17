---
artifact: requirements
topic: verification
revised: 2026-12-01
---

# Verification stages and judgement

## REQ-0130

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1040
- replaces: [REQ-0131, REQ-2908]

The harness MUST expose exactly five verification stages, named `format`, `lint`, `check`, `test` and `build`, for formatting, static analysis, type checking, tests and build, with no unit adding a sixth.

The five are the contract every pack implements and every report is read against, and a sixth stage is a command with no agreed meaning across repositories.

## REQ-0132

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Everything the harness settles mechanically MUST go through the five verification stages.

## REQ-0133

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190

A pack MUST identify the toolchain it serves by a marker file in the repository.

Detection is then a fact and not a guess, and it resolves per location in a repository holding several toolchains.

## REQ-0134

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

A stage MUST resolve to a concrete command from the repository's own declaration first and an installed unit's detection second, and from nothing else.

## REQ-0135

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

A failing stage MUST be reported with the failing portion of its output in context.

## REQ-0136

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

When a stage resolves to no command, the harness MUST report it as unresolved, never as passed.

## REQ-0137

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

Checking the record MUST change nothing in it.

No status describes the corpus, so the check has nothing to move.

## REQ-0139

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

Checking coverage MUST report an item whose own links resolve where a provider further up its chain is uncovered.

## REQ-0140

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST be able to run a stage over a subset of the work, such as one test, one file or one directory, where the underlying tool supports it.

## REQ-0141

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

A citation MUST be reported as suspect where the artifact it names was revised after the citation was written.

## REQ-0142

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

Where the underlying tool can't run over a subset, the harness MUST say so in place of running the whole and reporting it as the subset.

## REQ-0143

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

An artifact that nothing cites and that cites nothing MUST be reported.

It is either work nobody connected or a document that shouldn't exist.

## REQ-0144

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1040

A stage's result MUST record the exact command executed, its exit status and its output.

## REQ-0145

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

Checking the record MUST check the shape of each artifact.

A research document with no conclusions and a requirement carrying two obligations are defects in the corpus like any other.

## REQ-0146

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1040

Evidence MUST cite a recorded stage result in place of restating it.

## REQ-0147

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A judgement MUST be declared as a judgement and never encoded as a check.

A check that encodes a judgement fires on the wrong thing and is switched off, which loses both.

## REQ-0148

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST NOT report work as complete while a stage relevant to the change is failing or unresolved, unless a person has explicitly accepted that state.

## REQ-0149

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

An agent MUST NOT judge work it produced.

A model evaluating its own output is measurably biased in a direction capability doesn't correct.

## REQ-0150

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST be able to report, for every stage, whether it resolves, to what and from where, without running any of them.

## REQ-0151

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

A judge MUST NOT be told which candidate it produced.

Amended by ADR-4990: splits out reporting the result as self-assessed where that can't be arranged into REQ-4302.

## REQ-4302

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

Where a judge can't be kept from knowing which candidate it produced, the result MUST be reported as self-assessed and not as a judgement.

## REQ-0154

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

When a stage is unresolved, the harness MUST state whether nothing can resolve it for this language or nothing in this repository has.

The first is a fact about the ecosystem and the second a gap in the repository's declaration, so they lead to different actions, and a report that collapses them tells the reader neither.

## REQ-0157

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

An agent's judgement MUST NOT be reported as a person's.

An agent covers more and answers faster, and it can't answer whether the work should exist.

## REQ-0158

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

The harness MUST NOT substitute a command it guessed for a stage that doesn't resolve.

A guessed command that exits zero is indistinguishable in the record from the check the repository meant to run.

## REQ-0161

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

The harness MUST be able to report how much of its requirement set rests on judgement and how much on a mechanical check.

## REQ-2830

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

A rule that doesn't state its reason MUST be reported as a finding.

A rule without its reason can't be applied to a case nobody foresaw.

## REQ-2928

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A check this repository runs against its own tree MUST run the binary that tree builds, never an installed release of the harness.

Where the launcher prefers the install, a result attributed to the tree describes the installed binary, which once produced two false defect records in one day. A suite that runs a unit's launcher pins the launcher's data directory, so the fallback build beside the unit is what runs.

## REQ-4200

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1040

Living and shipped text MUST call `format`, `lint`, `check`, `test` and `build` stages, with each page that introduces the word defining them as independent.

A reader from a continuous integration tool would otherwise take them for a sequence in which a failure stops the next. A frozen record keeps the word it was written with.

## REQ-4202

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1040

A repository's profile MUST declare the five stages under a `[stages]` table.

## REQ-4204

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1040

A profile that declares the five stages under a `[verbs]` table MUST still resolve them, with a report naming `[stages]` as the table to use.

A repository's profile is a file the harness doesn't own, so a release that stopped reading `[verbs]` would report every stage unresolved on a repository that changed nothing.

Amended by ADR-4990: drops its sunset, which passed with meow-checks 0.13.0, the second release after 0.11.0 added `[stages]`, because `paw` still reads `[verbs]` and reports it as deprecated.

## REQ-4300

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The `test` stage MUST finish within 300 seconds on the owner's machine, with the units' binaries already built.

The bound sits above the slowest suite, 162 seconds, and below every duration measured on 2026-10-09 and 2026-10-10.

## REQ-4304

- class: functional
- status: approved
- revised: 2026-12-17
- verification: static
- elaborates: SPC-1070
- tests:
  [
  crates/meow/tests/record_tests_link.rs#valid_tests_links_pass_check_relations_and_stands_alone,
  crates/meow/tests/record_tests_link.rs#layout_template_and_skills_declare_tests_field_neutrally,
  ]

The record layout MUST allow an optional language-neutral `tests` field on requirements holding one or more repository-relative paths (`<path>` or `<path>#<test-name>`) without conflicting with retired `checked-at` or relation fields.

Explicit test references connect a requirement directly to the test files, fixture directories or test cases that verify it without tying the record to any language or runner.

## REQ-4306

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-1070
- tests:
  [
  crates/meow/tests/record_tests_link.rs#valid_tests_links_pass_check_relations_and_stands_alone,
  crates/meow/tests/record_tests_link.rs#invalid_tests_links_fail_check,
  ]

`paw check` MUST reject an empty `tests` list, a `tests` field on a requirement whose `verification` is `judgement`, a malformed or out-of-repository path, a missing path, or a `#<test-name>` whose target is not a UTF-8 file containing `<test-name>`.

Mechanical validation ensures deleted, moved or renamed tests surface as record check findings instead of decaying silently.

## REQ-4308

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-1070
- tests:
  [
  crates/meow/tests/record_tests_link.rs#frozen_allows_only_tests_and_revised_changes_on_approved_req,
  ]

`paw check frozen` MUST allow adding, updating or removing only the `tests` and `revised` fields of an approved requirement without invalidating its approval while continuing to report any change to its statement, status or other fields.

Test paths and case names change during implementation and refactoring after a requirement is approved, while the approved obligation itself remains frozen.

## REQ-4310

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-1100
- tests:
  [
  crates/meow/tests/record_tests_link.rs#show_and_status_display_linked_tests_and_counts,
  ]

`paw show` and `paw status` MUST surface linked requirement tests, with `paw show` printing a `Tests` section on requirements carrying `tests` and `paw status` reporting how many closed non-judgement requirements carry linked `tests` and how many lack them.

Surfacing test links in `show` and `status` lets a reader jump straight from a requirement to its proof and see traceability coverage at a glance.

## REQ-4312

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-1400
- tests:
  [
  crates/meow/tests/dash_terminal.rs#the_requirements_view_shows_linked_test_counts_and_tests_section,
  ]

`paw dash requirements` MUST show per-topic linked-test counts for closed non-judgement requirements alongside topic status counts and show a requirement's `Tests` section when opened.

Consistent traceability counts across the terminal view and CLI avoid drift between what `paw status` and `paw dash requirements` report.

## REQ-4314

- class: functional
- status: approved
- revised: 2026-12-17
- verification: static
- elaborates: SPC-1090
- tests:
  [
  crates/meow/tests/record_tests_link.rs#layout_template_and_skills_declare_tests_field_neutrally,
  ]

The `implement` and `review` method skills MUST instruct agents to record verifying tests in `tests` on closed non-judgement requirements and verify those links during review using language-neutral terms across all hosts.

Embedding test-link maintenance into the implement and review steps keeps requirement traceability current without language bias.
