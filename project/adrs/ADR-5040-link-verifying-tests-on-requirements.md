---
id: ADR-5040
artifact: adr
status: done
pr: 1210
revised: 2026-12-17
addresses: [REQ-4304, REQ-4306, REQ-4308, REQ-4310, REQ-4312, REQ-4314]
supersedes: []
issue: 1209
projected: 35555e4ffb3f
tracked: 8551a31b4788
---

# 5040. Link verifying tests on requirements

## Decision

Add an optional, language-neutral `tests` field to requirements so each implemented requirement can point directly to the test files, fixture directories or test cases that verify it, checked mechanically by `paw check`:

1. **Schema and language-neutral syntax (`REQ-4304`):**
   - Add `"tests"` to `optional_fields` and `"tests-exist"` to `rules` for `kind = "requirement"` in `plugins/meow-flow/lib/layout.toml` (and keep `checked-at` retired in `[retired.fields]`, because `tests` names checking artifacts rather than a run timestamp).
   - Document `- tests:` as an optional field in `plugins/meow-flow/templates/requirement.md` using language-neutral examples (`path/to/test-file#case_name`, `path/to/fixtures`).
   - Accept either a single entry or a list (`[entry1, entry2, ...]`, single-line or wrapped across indented continuation lines). Each entry has the form `<repo-relative-path>` or `<repo-relative-path>#<test-name>`, where `#` separates the repository-relative path from an optional test or case identifier without tying the syntax to any programming language or test runner.
   - Keep `tests` out of `relations` so `check relations` never treats file paths as artifact identifiers, and leave `stands-alone` scoped to the requirement statement paragraph so `tests` never triggers false positives.

2. **Frozen-record interaction (`REQ-4308`):**
   - Extend `paw check frozen` in `crates/meow/src/record/check.rs` so that for `kind.name == "requirement"`, changing only the `tests` and `revised` fields of an approved requirement is permitted without an amendment line, matching the existing tracker-metadata exception (`["issue", "projected", "tracked", "revised"]`) on decisions and defects.
   - Any change to a requirement's obligation statement, `status` (outside `withdrawn`/`superseded`), `class`, `verification`, `verifier`, or relation fields continues to fail `paw check frozen`.
   - Allow both direct edits and future tooling to update `tests` cleanly while keeping approved obligations immutable.

3. **Mechanical validation (`REQ-4306`):**
   - Implement rule `"tests-exist"` in `crates/meow/src/record/check.rs`, running on every requirement (draft or approved) that carries a `tests` field:
     - Reject an empty list (`tests:` or `tests: []`).
     - Reject `tests` on a requirement whose `verification` is `judgement` (judgement requirements are verified by review, not automated tests).
     - Reject malformed entries (empty entries, absolute paths, `..` traversal components, drive-prefixed paths, or an empty suffix after `#`).
     - Verify each `<repo-relative-path>` exists under `record.repository` (file or directory). When `#<test-name>` is present, verify the path is a UTF-8 readable file and contains `<test-name>`.

4. **Display across `paw show`, `paw status` and `paw dash requirements` (`REQ-4310`, `REQ-4312`):**
   - `paw show <REQ-NNNN>` prints a `Tests` section right after `State` whenever the requirement carries `tests`, listing one entry per line. Because `paw dash requirements` renders requirement detail through `show_lines`, the dashboard detail pane shows linked tests automatically.
   - `paw status` prints one summary line under `Requirements` whenever closed non-judgement requirements exist: `tests linked: <linked> of <total> closed requirements (<unlinked> without linked tests)`.
   - `paw dash requirements` includes linked-test counts per topic (`<linked>/<total> tests linked`) when closed non-judgement requirements exist in that topic.

5. **Method skills and multi-host parity (`REQ-4314`):**
   - Update `plugins/meow-flow/skills/method/steps/implement.md` so implementing a decision or defect records verifying tests in `- tests:` on closed non-judgement requirements (keeping wording strictly language-neutral).
   - Update `plugins/meow-flow/skills/method/steps/review.md` so review verifies that closed non-judgement requirements link their tests and that linked tests fail against a wrong implementation.
   - Synchronise `packages/` (`tools/sync_packages.py --write`) and `agy/` (`tools/sync_agy.py --write`) so Claude Code, Pi and Google Antigravity CLI stay identical.

## Why

Derived requirement state (`closed`, `not built yet`, `postponed`, `open`) tells a reader whether a requirement has landed, not which test proves it. Without explicit test links checked against the repository tree, finding the proving test requires grepping the codebase and deleted or renamed tests silently sever traceability. Extending `paw check frozen` with a narrow `tests` + `revised` exception mirrors how decisions and defects already allow tracker metadata updates after approval without weakening immutability of the approved requirement text.

## Alternatives

| Option                                                                                        | Better at                                          | Why it lost                                                                                                                                                  |
| --------------------------------------------------------------------------------------------- | -------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Require `Amended by ADR-NNNN` whenever `tests` is added or updated on an approved requirement | Zero special cases in `check_frozen`               | Forces spurious amendment lines into requirements every time tests are refactored or renamed, conflating test maintenance with obligation changes.           |
| Store test links in a separate mapping file outside `project/requirements/`                   | Leaving requirement files untouched after approval | Splits a requirement from its proof across two files, invites drift, and requires a second lookup instead of reading the requirement or `paw show`.          |
| Use `::` as the test-name separator (`path::name`)                                            | Familiarity for Rust/pytest users                  | Leaks language-specific syntax into a universal method (`REQ-0070`), whereas `#` is standard, language-neutral and never collides with POSIX relative paths. |
| Add a dedicated `paw link-tests` mutator without allowing hand edits in `check_frozen`        | Controlled mutation                                | Violates `REQ-4602` (hand edits to the record must pass `paw check` without requiring a mutator command).                                                    |

## What it costs

- One new rule (`tests-exist`) reading referenced test files when `#<test-name>` is used during `paw check`.
- One narrow field-level exception (`tests`, `revised`) for requirements in `paw check frozen`.
- Updates to `layout.toml`, `templates/requirement.md`, `implement.md` and `review.md` synced across `plugins/`, `packages/` and `agy/`.

## What would reverse it

- If test links ever move to an external verification index generated by language packs, removing `tests` from `optional_fields` and retiring it in `[retired.fields]` cleanly winds down the field without breaking older records.

## Consequences

- `paw check` catches missing test paths, missing `#<test-name>` identifiers, empty `tests: []` lists, and `tests` placed on `verification: judgement` requirements.
- `paw check frozen` permits updating `tests` (and `revised`) on approved requirements while continuing to reject any change to the requirement's statement, status or other fields.
- `paw show`, `paw status` and `paw dash requirements` surface test traceability directly.
- All three distributions (`plugins/`, `packages/`, `agy/`) carry the updated layout, template and method skills with zero drift.

## How I will know it was realised

1. Unit and integration tests in `crates/meow/tests/record_tests_link.rs` and `plugins/meow-flow/tests/test_record.py` prove: valid file, directory and `path#test_name` links pass `paw check`; missing paths, missing symbols, directory-with-`#`, traversal/absolute paths, empty `tests: []`, and `tests` on `verification: judgement` each fail `paw check`; `paw check frozen` allows updating only `tests` + `revised` on an approved requirement and still fails if its obligation or other fields change; `stands-alone` and `check relations` produce zero false positives; `paw show`, `paw status` and `paw dash requirements` display linked tests and counts accurately.
2. `tools/sync_packages.py --check`, `tools/sync_agy.py --check`, `tools/check_language.py` and `mise run all` pass with 0 findings.

## What this does not settle

- Backfilling `tests` onto all existing historical requirements in this repository (new requirements and touched requirements adopt it incrementally).
- Running tests directly from `paw show` (test execution stays in `meow-checks`).

## Plan

1. Add failing tests (`crates/meow/tests/record_tests_link.rs` covering schema, `tests-exist` validation, `check_frozen` exception, `stands-alone`/`relations` compatibility, `paw show`, `paw status`, and `paw dash requirements`), observe them fail and commit them first.
2. Update `plugins/meow-flow/lib/layout.toml` and `plugins/meow-flow/templates/requirement.md` with optional `tests` and rule `tests-exist`.
3. Implement `tests-exist` validation and `check_frozen` `tests`/`revised` exception in `crates/meow/src/record/check.rs`, plus `Tests` display in `crates/meow/src/record/query.rs` (`show`, `status`) and `crates/meow/src/record/dash.rs` (`requirements`).
4. Update `plugins/meow-flow/skills/method/steps/implement.md` and `review.md`, link verifying tests on `REQ-4304..REQ-4314` themselves, and sync `packages/` and `agy/` via `tools/sync_packages.py --write` and `tools/sync_agy.py --write`.
5. Run `mise run all`, address two rounds of independent code review, open one PR, close `ADR-5040` and merge once CI is green.
