---
id: BUG-1840
artifact: bug
status: done
pr: 1188
severity: major
violates:
  [
    REQ-1556,
    REQ-2430,
    REQ-5726,
    REQ-0668,
    REQ-0398,
    REQ-3176,
    REQ-5708,
    REQ-2950,
    REQ-3040,
    REQ-2992,
    REQ-2967,
    REQ-2969,
    REQ-3084,
    REQ-2946,
    REQ-5600,
  ]
enters: implement
found: 2026-12-15
revised: 2026-12-15
issue: 1187
projected: 6daf15b93724
tracked: 9cbdeaa710e9
---

# Core `paw` crate has path traversal, record check bypass, profile, interface, ledger, runner, dash, JSONC and semver defects

The Rust core crate (`crates/meow/src/`) accepts escaping paths in onboarding removal, pack safe fixes, declared record directories and custom kind definitions; misses CRLF front matter, wrapped grouped-requirement fields, frozen-record renames, fenced code in `vision-no-date`/`hash_citations`/`cites-no-requirement`, disabled-kind checks in `paw approve`, custom-kind regexes and empty-index grammar; misreports `lua.runtime`, part profile layering, scalar-leaf tables and UTF-8 line counts in `profile.rs`; emits malformed Markdown and the wrong `meow-prose-gate` heading in `interface.rs`; has lock TOCTOU, `EVIDENCE` drift, negative-day overflow and locale-dependent `ps` in `verbs/ledger.rs`; mishandles signals, Windows `PATHEXT`/`cmd /C`, per-part `doctor`, `revision` stdin and `machine_path` in `verbs.rs`; leaves child panes stale, ignores worktree `.git` files, profile edits, `enters:` and Detail wrapping in `record/dash.rs` (plus `/dev/tty` bleed in `dash_terminal.rs`); mishandles JSONC comments/BOM in `plain_json` and pre-release versions in `detect.rs`; and flakes on temp-dir collisions in `commit_types.rs`.

## Reproduction

Observed at the trunk revision on macOS arm64 (`rustc 1.99.1`):

1. **Path traversal**: Pass `../../outside` or `/tmp/escape` in an onboarding report path (`record.rs:2744`), a pack safe fix (`pack.rs:764`), `[record.decision] dir` (`record/declaration.rs:213`), or `[record.kinds.<name>]` (`record.rs:1460, 1514`); `paw` accepts or writes/deletes outside the repository/record root.
2. **Record parsing, checks, upgrade, reset**:
   - Parse a record with `\r\n` line endings (`record.rs:1342`) or a grouped requirement whose `- imposed:` line wraps onto an indented continuation (`record.rs:1650`) -> front matter fails or fields leak into body.
   - Rename an approved record and edit its body, then run `paw check frozen --base HEAD` (`record.rs:762`) -> `frozen: 0 findings`.
   - Put a date in a fenced code block in `vision.md` (`record.rs:3489`) or a requirement identifier in a fenced code block in draft research (`record.rs:3137`) or a commit hash in a grouped requirement (`record.rs:1030`) -> false findings.
   - Run `paw approve` with `[record.specification] enabled = false` (`record.rs:5686`) -> runs checks against empty sets without reporting unavailability.
   - Inspect `project/research/README.md` (`record.rs:4188, 5133`) -> `"0 researchs in all: ."`.
3. **Profile & interface**:
   - Declare `[lua] runtime = "luajit"` (`profile.rs:49`), declare a part profile with only `[markdown]` (`profile.rs:402`), set `[git.trunk] foo = 1` or `git = "main"` (`profile.rs:440`), or trigger a TOML syntax error on multi-byte UTF-8 (`profile.rs:383, 719`).
   - Run `paw interface` (`interface.rs:54, 165-190`) -> `vision.md/`, glued backticks before `SPC-NNNN`, trailing colon on empty fields, and `### meow-prose` instead of `### meow-prose-gate`.
4. **Verbs & ledger**:
   - Contend on `verbs/ledger.rs:199` lockfile (stale-lock unlink TOCTOU) or pass a pre-1970 timestamp to `seconds_of` (`ledger.rs:323`) or compare `EVIDENCE` (`ledger.rs:709`) with JSON written at `ledger.rs:542`.
   - Run a stage whose command dies to signal via `/bin/sh` (`130`/`143`) (`verbs.rs:785`), run `doctor` with a broken part profile (`verbs.rs:622`), or prefix a machine path with `FOO=1 /opt/tool` (`verbs.rs:183`).
5. **Dash, JSONC, semver & commit_types**:
   - Drill into a topic or detail pane in `paw dash` and edit the record (`dash.rs:516`), open `paw dash` in a linked git worktree (`dash.rs:450`) or with a defect carrying `enters: research` (`dash.rs:242, 286`), or run `cargo test --test dash_terminal` from an interactive terminal (`dash_terminal.rs:185`).
   - Parse `{"a": 1, // c\n}` or a BOM-prefixed JSONC file with `plain_json` (`pack.rs:421`, `tree.rs:197`), sort `["1.0.0", "1.0.0-rc.1"]` in `detect.rs:242`, or run `cargo test --test commit_types` in parallel (`commit_types.rs:17`).

## What the system does

1. `onboarding remove`, `pack::apply`, `declaration::resolve` (`dir`), and `declared_kinds` (`template` / `name`) allow paths escaping the repository or record root.
2. `parse_front_matter` rejects CRLF and misparses block-list continuations; `parts_of` truncates fields on wrapped lines; `check_frozen` ignores renamed/moved approved records; `vision-no-date` ignores `masked`; `hash_citations` passes `#REQ-NNNN` to `git show`; `cites-no-requirement` miscalculates `body_start` and lacks `\b`/fence masking; custom-kind prefixes fail hardcoded `[A-Z]{3}-\d{4}` regexes; `record.rs` recompiles regexes in hot loops, parses the profile 4–5 times per command, and walks all outside Markdown eagerly; `upgrade.rs` and `reset.rs` mishandle non-`NotFound` errors, ordering, and escapes; `approve` omits `unavailable_for`; `count()`/`generate_index()` emit `"0 researchs in all: ."`.
3. `profile.rs` rejects valid `lua.runtime`, strips root `[stages]` when a part declares none, misses leaf-as-table / prefix-as-scalar errors, and slices `&text[..span.start]` without UTF-8 boundary safety.
4. `interface.rs` emits broken Markdown (`vision.md/`, missing comma before prefix, trailing colon on empty fields) and labels `meow-prose-gate` as `meow-prose`.
5. `verbs/ledger.rs` has a lockfile TOCTOU race and wall-clock deadline, stale `EVIDENCE` keys, negative-day overflow in `seconds_of`, and locale-sensitive `ps` on Linux; `verbs.rs` misclassifies `/bin/sh` signal exits (`130`/`143`) and `None` signal (`0` -> passed), lacks Windows `PATHEXT` and `cmd /C` `raw_arg`, omits part profile errors in `doctor`, buffers full stdin in `revision`, and misses `VAR=val`/multi-segment/`subset` paths in `machine_path`.
6. `record/dash.rs` leaves child panes stale on reload, does not clamp selection against filtered rows, skips `.git` worktree files and `.meowpaw/profile.toml`, ignores defect `enters:`, clips unwrapped Detail lines, and re-reads `binary()` on every frame; `dash_terminal.rs` leaks `/dev/tty`.
7. `plain_json` (duplicated in `pack.rs` and `tree.rs`) fails on trailing comma before comment and BOM; `detect.rs` ranks pre-release `1.0.0-rc.1` above stable `1.0.0`; `commit_types.rs` collides on temp directories in parallel tests.

## What it should do, and why

Every path written, deleted, or declared must stay strictly inside its allowed root (`REQ-1556`, `REQ-2430`, `REQ-5726`, `REQ-0668`). Record parsing, frozen-record enforcement, rules, approval, upgrades, resets, and indexes must be accurate across CRLF, wrapped fields, renames, fences, custom kinds, and disabled kinds (`REQ-0398`, `REQ-3176`, `REQ-5708`). Profile validation and layering must accept `lua.runtime`, preserve root stages when a part declares none, reject structural type mismatches, and never panic on UTF-8 (`REQ-2950`, `REQ-3040`). `docs/interface.md` must accurately document every unit and evidence key (`REQ-2992`). Ledger locking, time parsing, signal classification, Windows execution, `doctor`, `revision`, and `machine_path` must be race-free, portable, and fail-closed (`REQ-2967`, `REQ-2969`, `REQ-3084`, `REQ-2946`). `paw dash` must stay current across every pane, worktree, profile edit, and defect `enters:` state without leaking `/dev/tty` (`REQ-5600`). JSONC parsing, SemVer comparison, and test fixtures must be deterministic and deduplicated.

## Triage

Enters at `implement`: every issue violates existing requirements in force (`REQ-1556`, `REQ-2430`, `REQ-5726`, `REQ-0668`, `REQ-0398`, `REQ-3176`, `REQ-5708`, `REQ-2950`, `REQ-3040`, `REQ-2992`, `REQ-2967`, `REQ-2969`, `REQ-3084`, `REQ-2946`, `REQ-5600`). Severity is `major` because the bundle includes repository-escaping path traversal in file deletion/writing (`onboarding remove`, `pack::apply`, declared `dir`/`template`), a `check frozen` bypass via file rename, a lockfile TOCTOU race in the evidence ledger, and misclassified stage signal outcomes.

## Closed by

Pull request #1188. Guarded by the 17 integration tests in `crates/meow/tests/bug_1840_core_defects.rs` (path containment, CRLF/wrapped grouped fields, fenced grouped blocks, frozen-record rename and standalone-to-grouped moves, disabled-kind `paw approve`, `profile.rs`, `interface.rs`, `verbs.rs` signals, redirections and `machine_path`), unit tests in `crates/meow/src/pack.rs`, `crates/meow/src/detect.rs`, and `crates/meow/src/verbs/ledger.rs`, `crates/meow/tests/writes.rs`, `crates/meow/tests/dash_terminal.rs`, and `plugins/meow-checks/tests/test_verbs.py`.

## Plan

1. Add failing tests in `crates/meow/src/` and `crates/meow/tests/` covering path traversal guards, CRLF/wrapped grouped fields, frozen rename bypass, rule fence masking, disabled-kind `approve`, `profile.rs` fixes, `interface.rs` output, `ledger.rs`/`verbs.rs` safety, `dash.rs` panes/`enters:`/worktree, `plain_json`, `detect.rs` semver, and `commit_types.rs` uniqueness; commit them first.
2. Fix path traversal, record parsing/checks/performance, `upgrade.rs`, `reset.rs`, `profile.rs`, and `interface.rs` (regenerating `docs/interface.md` and affected indexes).
3. Fix `verbs/ledger.rs`, `verbs.rs`, `record/dash.rs`, `tests/dash_terminal.rs`, `pack.rs`/`tree.rs` `plain_json`, `detect.rs`, and `tests/commit_types.rs` (updating `tests/writes.rs` if write counts change).
4. Rebuild `paw`, run `mise run all`, resolve up to two rounds of independent read-only review findings, open the pull request, and close `BUG-1840`.
