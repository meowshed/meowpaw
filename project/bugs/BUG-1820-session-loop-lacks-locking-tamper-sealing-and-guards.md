---
id: BUG-1820
artifact: bug
status: done
pr: 1182
severity: critical
violates:
  [
    REQ-0870,
    REQ-0874,
    REQ-0876,
    REQ-2372,
    REQ-2386,
    REQ-2388,
    REQ-2406,
    REQ-2654,
    REQ-2660,
    REQ-3718,
  ]
enters: implement
found: 2026-12-14
revised: 2026-12-14
issue: 1181
projected: eebdcb1e40b8
tracked: bb71ac9fb88f
---

# Session loop runs lack locking, tamper sealing, fail-closed posture checks and full guard enforcement

A run started inside a session through `/meow-loop:run` writes and mutates its
state without a lock or atomic writes, records no integrity seal over its terms
or posture files, fails open when `.meowpaw/profile.toml` becomes unreadable,
skips gate enforcement on record edits and `paw approve`, allows Bash writes to
protected paths and edits to other runs' notes, and accepts non-finite bounds or
a malformed `started_at` that disables `--hours`.

## Reproduction

Run `meow-loop prompt`, `meow-loop guard` and `meow-loop stop` against a scratch
git work tree with `[unattended]` declared in `.meowpaw/profile.toml`:

1. Start a run with `/meow-loop:run --iterations 3 --hours 1`. Modify `run.toml`
   (raising `iterations` or `gates`), `.meowpaw/profile.toml`, or
   `.claude/settings.json` out of band, then invoke `meow-loop stop`. The hook
   blocks with the frozen prompt and continues the run under altered terms.
2. Start a run with `gates = []`. Corrupt `.meowpaw/profile.toml` so it no
   longer parses, then invoke `meow-loop guard` with `git push origin main`. The
   guard answers in silence and allows the push.
3. Start a run with `gates = []` and a draft ADR `project/adrs/ADR-0002-a-choice.md`.
   Invoke `meow-loop guard` with `Edit` changing `status: draft` to
   `status: approved`, or `Bash` running `paw approve ADR-0002`, or
   `NotebookEdit` targeting `.meowpaw/profile.toml`. Each call is allowed.
4. Start a run and invoke `meow-loop guard` with `Edit` targeting another run's
   `progress/progress.md` or `report.md`, or `Bash` running
   `echo x > .meowpaw/profile.toml` or `rm <run>/run.toml`. Each call is allowed.
5. Start a run with `/meow-loop:run --hours 999999...` (400 digits) or corrupt
   `started_at` in `run.toml`. The first starts with infinite hours; the second
   silently disables the time bound in `stop()`.

## What the system does

- `crates/meow/src/runloop.rs` writes `run.toml` directly with `std::fs::write`
  in `prompt()` and `end_run()` with no file lock serialising concurrent hooks
  or `remove_old_runs()`.
- `prompt()` writes neither `profile_sha256`, `settings_sha256` nor a `.seal`
  digest of `run.toml`, and `stop()` verifies none of them.
- `guard()` calls `posture_denial(&event)` before setting the working directory
  from `event.cwd`, and `posture_denial()` returns `None` when
  `unattended::posture(&root)` fails during an active run.
- `status_rule()` returns immediately unless `MEOW_LOOP_RUN` is set, so session
  runs never check whether an `Edit` or `Write` approves a draft at a gate
  omitted from `posture.gates`, and `posture_denial()` does not deny
  `paw approve` outside `posture.gates`.
- `plugins/meow-loop/hooks/hooks.json` matches only `Bash|Edit|Write`, omitting
  `NotebookEdit`, and `guard()` reads only `tool_input.file_path`.
- `guard()` allows `Edit`/`Write` to any run's `progress/progress.md` or
  `report.md` under `<state>/meowpaw/runs/` rather than restricting writes to
  the active run's own directory, and allows Bash commands that redirect to or
  mutate `.meowpaw/`, `.claude/` or `<state>/meowpaw/runs/`.
- `bounds()` parses `--iterations` and `--hours` through `f64` without checking
  `is_finite()` or `i64` range; `stop()` ignores a `None` result from
  `epoch(started_at)` so `--hours` stops firing; `off_step()` calls `.expect()`
  on `strip_prefix` instead of reporting an error.

## What it should do, and why

- Serialise `prompt()` and `end_run()` with a per-work-tree lock file and write
  `run.toml` atomically through a sibling temporary file and rename, so every
  iteration ends in a consistent state (REQ-2654).
- Seal `.meowpaw/profile.toml`, `.claude/settings.json` and `run.toml` at start
  and verify the seal in `stop()`, ending the turn `unresolved` without
  continuing whenever any sealed file changed (REQ-0874, REQ-0876, REQ-2372).
- Set `cwd` at entry to `guard()` and fail closed in `posture_denial()` when an
  active run cannot resolve its posture or record root (REQ-2388, REQ-3718).
- Enforce gate boundaries during active session runs in `guard()` for `Edit`,
  `Write`, `NotebookEdit` (including topic files) and `Bash` `paw approve`,
  allowing approval only for gates named in `posture.gates` while keeping
  `MEOW_LOOP_RUN` denying every decided status (REQ-2372, REQ-2406).
- Restrict run-directory writes to the active run's own `progress/progress.md`
  and `report.md`, and deny Bash mutations targeting `.meowpaw/`, `.claude/` or
  the runs directory while an active run holds the session (REQ-0874, REQ-2660,
  REQ-3718).
- Validate `--iterations` as an `i64` in `1..=i64::MAX` and `--hours` as a
  finite positive number whose duration in seconds is finite, return
  `unresolved` in `stop()` when `started_at` or bounds are invalid, and remove
  the `strip_prefix` panic in `off_step()` (REQ-0870, REQ-0876).

## Triage

Critical. Unattended session runs rely on `meow-loop`'s hooks to hold bounds,
posture and gate limits outside the model; bypassing them lets an active run
extend its own ceiling, widen its own authority or push directly to the trunk.
Enters at `implement`, because the required behaviour is already stated by
REQ-0870 through REQ-3718 and SPC-1201.

## Plan

1. Add failing tests in `crates/meow/src/runloop.rs` and
   `plugins/meow-loop/tests/test_session_run.py` covering tamper sealing,
   fail-closed posture checks, gate enforcement on `Edit`/`Write`/`NotebookEdit`
   and `paw approve`, active-run-only progress/report writes, Bash writes to
   protected paths, non-finite bounds, invalid `started_at` and `hooks.json`
   `NotebookEdit` registration.
2. Implement atomic `run.toml` writes and short-lived lock serialisation in
   `crates/meow/src/runloop.rs`, plus `profile_sha256`, `settings_sha256` and
   `.seal` verification in `prompt()` and `stop()`.
3. Fix `guard()`, `posture_denial()`, `status_rule()`, `bounds()`, `epoch()`,
   `stop()` and `off_step()` in `crates/meow/src/runloop.rs`, add gate-aware
   edit inspection in `crates/meow/src/record.rs` and `paw approve` inspection
   in `crates/meow/src/unattended.rs`, and add `NotebookEdit` to
   `plugins/meow-loop/hooks/hooks.json`.
4. Update `project/specs/SPC-1201-the-loop-runner.md` and
   `plugins/meow-loop/README.md` to match, verify `mise run all`, and resolve
   review findings.

## Closed by

PR #1182 (`fix/loop-session-safety`): serialises session run state with
`state.lock` and atomic renames, seals `run.toml`, `.meowpaw/profile.toml` and
`.claude/settings.json` with verification in both `guard` and `stop`, fails
closed on unreadable postures or layouts, enforces `[unattended] gates` across
`Edit`, `Write`, `NotebookEdit`, grouped topic files and `Bash` `paw approve`,
restricts run-directory notes to the active run, resolves dangling symlinks and
case-folded paths, blocks Bash mutations of protected paths, validates finite
bounds and `started_at`, removes the `off_step` panic, and updates `SPC-1201`
and the Claude/Pi loop documentation. Verified by `mise run all` (151
`test-loop` tests, 322 `test-flow` tests, 264 `test-tools` tests, all crate
tests) and two read-only review rounds.
