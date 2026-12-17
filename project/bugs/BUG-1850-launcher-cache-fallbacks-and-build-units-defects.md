---
id: BUG-1850
artifact: bug
status: done
pr: 1194
revised: 2026-12-16
severity: major
found: 2026-12-16
enters: implement
violates:
  [
    REQ-1186,
    REQ-1426,
    REQ-1738,
    REQ-2716,
    REQ-2928,
    REQ-4142,
    REQ-4500,
    REQ-4504,
    REQ-4506,
    REQ-4510,
    REQ-4610,
    REQ-4612,
    REQ-4624,
    REQ-5200,
  ]
issue: 1192
projected: 0ae10aa30080
tracked: 0aca87f12324
---

# Launcher caching, fallbacks, generator validation and build-units defects

## Reproduction

1. Launcher platform version check and cache defects (`tools/generate_launchers.py`):
   - Invoke a Claude launcher twice with `CLAUDE_PLUGIN_DATA` set and a `requires.toml` present -> the second invocation still spawns `claude --version`, `sed`, and six `printf | cut` pipelines on every call.
   - Return non-version text from `claude --version` -> `sed` prints the raw text into `$reported` and the shell integer test fails.
   - Upgrade `meow-core` (updating `meow-root` while leaving the previous binary on disk) or build a checkout binary after caching an installed one -> the cache hit runs the stale binary instead of invalidating.
   - Export an unrelated `root=/tmp` environment variable with no `meow-core` installed -> `CORE_PROBE` reads the caller's `$root` and falsely reports a `github`-source install; `CORE_PROBE` also globs `$root/bin/*-*-*/` on every cold start even when a binary was found.
   - Run concurrent launcher calls or `plugins/meow-core/hooks/write-root` hooks -> in-place truncation of `$cache` and fixed temp filename `meow-root.tmp` race and lose data.
2. Pi launcher and fallback defects (`tools/generate_launchers.py`, `tools/launchers.toml`):
   - Run any Pi launcher with `MEOWPAW_BINARY` set -> it still runs `uname -s` and `uname -m` before checking `MEOWPAW_BINARY`, and has no sibling `../../meow-core/bin/` fallback when `MEOWPAW_BINARY` is unset.
   - Run `packages/meow-flow/bin/paw` with a caller-provided `MEOW_LAYOUT` -> the Pi prologue overwrites `MEOW_LAYOUT`.
   - Trigger missing-binary fallbacks on Pi launchers -> `REASON_PI`, `meow-flow.pi`, and `meow-git.pi` tell the user to `reinstall the unit` instead of naming `@meowshed/meow-core`.
   - Invoke missing-binary fallbacks for `meow-github protections`, `meow-godot toolchain`, `meow-markdown diagrams`, `meow-python toolchain`, `meow-typescript toolchain`, `meow-loop.pi prompt|stop|purge`, or `meow-git restack` -> they hit wrong exit codes or usage errors; `meow-author.pi` still carries a removed `cost` arm; `meow-checks status --json` interpolates `$reason` raw without JSON escaping.
3. Generator and `build-units` defects (`tools/generate_launchers.py`, `crates/meow/build-units`):
   - `chmod 644` a generated launcher and run `python3 tools/generate_launchers.py --check`, or pass an unknown flag `--chec` -> `--check` ignores missing execute bits and unknown flags silently regenerate files instead of exiting 2.
   - Run `crates/meow/build-units` with no argument on Linux or native Windows -> Linux builds a glibc binary without `--target` and copies it into `*-unknown-linux-musl/`; native Windows invokes cross-compiler `cargo xwin build` and reads the wrong `target/full/release/` path.

## What the system does

1. Claude launchers fork `claude --version`, `sed`, and six `cut` subshells on every call, fail to escape/validate non-version output, truncate the binary cache in place, ignore `meow-root` updates and newly built checkout binaries on cache hits, strip whitespace with bare `read -r`, inherit caller `$root`, and run `CORE_PROBE` even on successful resolution. `plugins/meow-core/hooks/write-root` writes to an un-suffixed `meow-root.tmp`.
2. Pi launchers run `uname` before checking `MEOWPAW_BINARY`, omit sibling `meow-core` fallback, overwrite caller `MEOW_LAYOUT` in `meow-flow`, point missing-binary messages at the unit instead of `@meowshed/meow-core`, and lack fallback arms for `protections`, `toolchain`, `diagrams`, `prompt|stop|purge`, and `restack` (while retaining stale `meow-author.pi cost`). `meow-checks status --json` interpolates `$reason` unescaped.
3. `tools/generate_launchers.py` ignores executable mode bits in `--check` and accepts invalid CLI arguments silently. `crates/meow/build-units` omits `--target` on Linux musl auto-detection, runs `cargo xwin` on native Windows with mismatched output paths, and leaves stale `meow` binaries beside `paw`.

## What it should do, and why

Launchers must cache both the resolved binary path and the `claude --version` check atomically under `$CLAUDE_PLUGIN_DATA`, parse versions with POSIX parameter expansion and zero extra forks, invalidate on `meow-root` or checkout changes, initialise `root=''` and guard `CORE_PROBE`, and use `IFS= read -r` (`REQ-1738`, `REQ-2716`, `REQ-2928`, `REQ-4504`, `REQ-4510`, `REQ-5200`). Pi launchers must check `MEOWPAW_BINARY` before probing `uname`, fall back to sibling `meow-core`, preserve caller `MEOW_LAYOUT`, name `@meowshed/meow-core` in missing-binary diagnostics, match every declared Rust subcommand in fallbacks, and JSON-escape `$reason` in `meow-checks` (`REQ-1426`, `REQ-4500`, `REQ-4506`, `REQ-4612`). `tools/generate_launchers.py` must enforce executable permissions in `--check` and reject unknown arguments (`REQ-4624`, `REQ-1186`). `crates/meow/build-units` must pass `--target` on Linux musl, use native `cargo build` on Windows hosts, and clean up obsolete `meow` binaries (`REQ-4142`, `REQ-4610`).

## Triage

Enters at `implement`: every defect violates existing requirements in force (`REQ-1186`, `REQ-1426`, `REQ-1738`, `REQ-2716`, `REQ-2928`, `REQ-4142`, `REQ-4500`, `REQ-4504`, `REQ-4506`, `REQ-4510`, `REQ-4610`, `REQ-4612`, `REQ-4624`, `REQ-5200`). Severity is `major` because stale binary caches run outdated code across upgrades, concurrent hook writes race on shared files, missing-binary fallbacks misclassify subcommands or emit invalid JSON, and `build-units` produces wrong binaries on Linux and fails on native Windows.

## Closed by

Pull request #1194. Guarded by the regression tests in `tools/test_launcher_cache.py` (version caching, non-version output, `meow-root` and checkout cache invalidation, legacy 3-line cache upgrade, caller `root` isolation), `tools/test_generate_launchers.py` (executable mode checks, strict CLI flags, Pi `MEOWPAW_BINARY` ordering and sibling fallback, `MEOW_LAYOUT` preservation, fallback arms, `REASON_PI`, `meow-checks` JSON escaping, and stubbed `crates/meow/build-units` execution), and `plugins/meow-core/tests/test_root_hook.py`.

## Plan

1. Add failing tests in `tools/test_launcher_cache.py`, `tools/test_generate_launchers.py`, `tools/test_launchers.py`, and `plugins/meow-core/tests/test_root_hook.py` covering cached `claude --version`, atomic writes, `meow-root`/checkout cache invalidation, `root` env isolation, `REASON_PI`, `MEOWPAW_BINARY` ordering and Pi sibling fallback, `MEOW_LAYOUT` preservation, missing fallback arms, JSON escaping, strict `--check` + executable mode, and `build-units` target handling; commit them first.
2. Fix `tools/generate_launchers.py`, `tools/launchers.toml`, `plugins/meow-core/hooks/write-root`, and `crates/meow/build-units`, and regenerate all committed launchers via `python3 tools/generate_launchers.py`.
3. Run `mise run fmt` and `mise run all`, address up to two rounds of independent read-only review findings, open the pull request, and close `BUG-1850`.
