---
id: BUG-1860
artifact: bug
status: done
pr: 1196
revised: 2026-12-17
severity: major
found: 2026-12-17
enters: implement
violates:
  [
    REQ-0012,
    REQ-0014,
    REQ-0070,
    REQ-0072,
    REQ-0954,
    REQ-1186,
    REQ-1426,
    REQ-1484,
    REQ-1488,
    REQ-1492,
    REQ-1754,
    REQ-2210,
    REQ-2576,
    REQ-2712,
    REQ-2996,
    REQ-3000,
    REQ-3002,
    REQ-3192,
    REQ-3196,
    REQ-4142,
    REQ-4146,
    REQ-4300,
    REQ-4500,
    REQ-4502,
    REQ-4508,
    REQ-4622,
    REQ-4628,
    REQ-5654,
  ]
issue: 1195
projected: 3cc276e7a4d6
tracked: 939d707e3dcd
---

# CI, release pipeline, repository checkers and dash terminal test defects

## Reproduction

1. `mise.toml` gate gaps and redundant builds:
   - List `tools/test_*.py` against `mise.toml:159-162` -> 8 test files (`test_check_kernel.py`, `test_crate_format.py`, `test_crate_lint.py`, `test_dependencies.py`, `test_gate_tasks.py`, `test_release_layout.py`, `test_secrets_rule.py`, `test_test_stage.py`) are silently unrun by `mise run test-tools` and `mise run all`.
   - Run `mise run all` -> `[tasks.prompts]` runs a second full LTO release compile into `target/author` instead of depending on `build` and invoking `plugins/meow-author/bin/meow-author check`.
   - Run `mise run shell-fmt` or `mise run shell-lint` -> only `plugins` and `crates/meow` are checked, missing all 22 shell launchers under `packages/`.
   - Inspect `[tools]` -> `claude`, `markdownlint-cli2`, and `npm:prettier` float at `"latest"`, and no task checks syntax of the 28 JS/TS files under `packages/`.
2. Workflow and release pipeline defects (`.github/workflows/`, `renovate.json`):
   - `ci.yml` runs `attribution` on `push` to `main` without a PR guard, swallows `git log` errors in a pipeline without `pipefail`, and has no Rust build cache.
   - `rust-tool.yml` compiles `--all-features --release` twice per target (6 duplicate LTO builds), floats `rust-toolchain@stable` instead of matching `mise.toml`'s `1.100`, omits `apt-get update`, leaves `cargo-xwin` unpinned, and hardcodes `0.1.0` instead of reading `crates/meow/Cargo.toml`.
   - `claude-release.yml` uses unescaped `$version` regex in `awk`, inline `--notes "$(cat ...)"`, lacks `--branch main` and artifact-expiry validation when fetching `rust-tool.yml`, and does not validate tag unit/version against `plugin.json`.
   - `pi-release.yml` breaks `*-pi-v*` tags (`GITHUB_REF_NAME%-v*` leaves a `-pi` suffix so zero packages publish), leaks all 6 platform binaries into `meow-core-pi-*.zip` because `-x "bin/*-*/"` excludes only directories, skips `tools/check_release.py` on a shallow checkout, writes broken lone-row release notes without changelog or `--notes-file`, uses hardcoded `/tmp/publish.log`, and races `npm view` against npm CDN lag.
   - All four workflows reference Actions by mutable version tags rather than commit SHAs, and `renovate.json` lacks `"helpers:pinGitHubActionDigests"`.
3. Repository checker, test and ignore defects (`tools/`, `crates/meow/tests/dash_terminal.rs`, `.gitignore`):
   - `tools/check_release.py` returns `False` from `ships_binary("meow-core")` because `plugins/meow-core/bin` has no tracked files, ignores `packages/` changes and version parity, allows version downgrades, and uses `\b` in `has_notes`.
   - `tools/check_standalone.py` skips `packages/`, misses `packages/meow-*` and `../meow-b` without trailing `/`, recomputes dependencies per file, and reads binary files.
   - `tools/check_layers.py` forks git once per first-parent commit in `trunk()` (625+ forks), leaks a temp directory in `commits()`, and runs 4 git forks per branch commit.
   - `tools/check_workflows.py` invokes `meow-github governance-guard` ~490 times across non-`gh` lines with a fresh uncached temp directory each time.
   - `tools/test_plugin_contract.py` re-runs ~983 plugin tests sequentially without checking exit status and leaves read-only directories in cleanup.
   - `tools/check_docs.py`, `tools/check_links.py`, `tools/check_language.py`, `tools/check_subagent_shape.py`, and `tools/check_unit_copies.py` mishandle fenced code blocks, code spans, query strings, root-relative links, `packages/` coverage, `UnicodeDecodeError`, and version parity.
   - `crates/meow/tests/dash_terminal.rs:549-558` returns from `wait_within` on a partial PTY frame (`> 10` matches of `" in force"`) before ratatui flushes the full topic list and footer, flaking intermittently on CI.
   - `.gitignore` leaves `.claude/settings.local.json` and `.claude/worktrees/` untracked.

## What the system does

The gate silently skips 8 tool test suites, 22 Pi shell launchers, and 28 Pi JS/TS files while performing redundant LTO builds, ~1,100 unnecessary checker forks, and a vacuous 983-test contract rerun. Release workflows duplicate 6 LTO builds, fail to parse `*-pi-v*` tags, leak binaries into `meow-core-pi-*.zip`, skip `check_release.py` before npm publish, and fail to track `crates/meow` changes against `meow-core`. `dash_terminal.rs` flakes on partial PTY frames under load, and `.gitignore` omits local Claude settings and worktrees.

## What it should do, and why

`mise.toml` must discover all `tools/test_*.py` suites, reuse `build` for `prompts`, format and lint `packages/` shell launchers, check `packages/` JS/TS syntax, and pin tool versions (`REQ-1186`, `REQ-1754`, `REQ-4300`, `REQ-4500`). Workflows must pin Actions by commit SHA with Renovate digest pinning, avoid duplicate LTO builds, guard `attribution` to pull requests with `pipefail`, cache Rust builds, align Rust `1.100`, fix `*-pi-v*` tag parsing and zip exclusions, gate npm publishes with `tools/check_release.py`, and pass `--notes-file` (`REQ-2210`, `REQ-2996`, `REQ-3002`, `REQ-3192`, `REQ-4142`, `REQ-4146`, `REQ-4508`, `REQ-4628`). Repository checkers must run without fork storms, cover both `plugins/` and `packages/`, enforce real read-only contracts, and handle fences, links, and `meow-core` binary tracking accurately (`REQ-0012`, `REQ-0014`, `REQ-0070`, `REQ-0072`, `REQ-0954`, `REQ-1484`, `REQ-1492`, `REQ-2576`, `REQ-2712`, `REQ-3000`, `REQ-3196`, `REQ-4502`, `REQ-4622`). `dash_terminal.rs` must wait for the complete snapshot frame (`REQ-5654`), and `.gitignore` must ignore local Claude settings and worktrees (`REQ-1488`).

## Triage

Enters at `implement`: every defect violates existing requirements in force covering verification completeness, release integrity, standalone packaging, checker accuracy, and CI reliability. Severity is `major` because release pipelines silently drop `*-pi-v*` releases, leak binaries into Pi archives, skip release gates on npm publish, and miss `meow-core` crate changes, while 8 test suites and Pi shell/JS/TS scripts are unverified in CI.

## Closed by

Pull request #1196 pinned floating tools in `mise.toml`, switched `test-tools` to `unittest discover -s tools`, reused `build` in `prompts`, extended shell checks to `packages/`, added `pi-check` via `tools/check_pi_scripts.mjs`, pinned every GitHub Action by commit SHA with Renovate digest pinning, hardened all four workflows, fixed all ten repository checkers, guarded `crates/meow/tests/dash_terminal.rs` against partial PTY frames, and ignored local Claude settings and worktrees in `.gitignore`.

## Plan

1. Add failing tests covering `mise.toml` discovery/packages/pinning/JS-TS check, workflow fixes and SHA pinning, `check_release.py` (`meow-core`, `packages/`, downgrade, `has_notes`), `check_standalone.py`, `check_docs.py`, `check_links.py`, `check_language.py`, `check_subagent_shape.py`, `check_unit_copies.py`, and `.gitignore`; commit them first.
2. Fix `mise.toml`, `tools/check_pi_scripts.mjs`, `.github/workflows/{ci,rust-tool,claude-release,pi-release}.yml`, `renovate.json`, and `.gitignore`.
3. Fix all 10 `tools/` checkers and test invariants (`check_standalone.py`, `check_release.py`, `check_layers.py`, `check_workflows.py`, `test_plugin_contract.py`, `check_docs.py`, `check_links.py`, `check_language.py`, `check_subagent_shape.py`, `check_unit_copies.py`, `test_shell_verbs.py`, `test_unattended_install.py`, `test_check_workflows.py`) and the `crates/meow/tests/dash_terminal.rs` partial-frame race.
4. Run `mise run fmt` and `mise run all`, address up to two rounds of independent read-only review findings, open the pull request, and close `BUG-1860`.
