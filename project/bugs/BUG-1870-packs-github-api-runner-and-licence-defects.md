---
id: BUG-1870
artifact: bug
status: done
pr: 1202
revised: 2026-12-17
severity: major
found: 2026-12-17
enters: implement
violates:
  [
    REQ-0134,
    REQ-0140,
    REQ-1022,
    REQ-1429,
    REQ-1756,
    REQ-2194,
    REQ-2290,
    REQ-2304,
    REQ-2420,
    REQ-2424,
    REQ-2426,
    REQ-2428,
    REQ-2430,
    REQ-2432,
    REQ-2434,
    REQ-2436,
    REQ-2440,
    REQ-2442,
    REQ-2446,
    REQ-2448,
    REQ-2450,
    REQ-2454,
    REQ-2460,
    REQ-2465,
    REQ-2468,
    REQ-2474,
    REQ-2478,
    REQ-2479,
    REQ-2480,
    REQ-2486,
    REQ-2487,
    REQ-2500,
    REQ-2558,
    REQ-2560,
    REQ-2564,
    REQ-2566,
    REQ-2568,
    REQ-2576,
    REQ-2800,
    REQ-2826,
    REQ-3058,
    REQ-3062,
    REQ-3226,
    REQ-4002,
    REQ-4202,
    REQ-4704,
    REQ-4708,
    REQ-5532,
  ]
issue: 1199
projected: 94b30f0465cd
tracked: d6359517f14d
---

# Licensing, GitHub API, runner and language pack defects

## Reproduction

1. Licensing checker (`crates/meow/src/licence.rs`):
   - Track a Git submodule (mode `160000`) and run `meow-licence check` -> `tracked()` lists gitlinks via `git ls-files -z`, and `check()` reports the submodule directory as unlicensed.
   - Run `meow-licence check` on a repository with large tracked files -> `read_header()` reads every file completely into memory before inspecting the first 20 lines.
   - Match `**/*.md` against root `README.md` or `foo/**/bar.txt` against `foo/bar.txt` -> `glob_regex()` translates `**` to `.*` without making the following `/` optional, so zero-directory matches fail.
   - Declare `REUSE.toml` annotations with `precedence` (`closest`, `aggregate`, `toml`, `override`) or overlapping specificity -> `annotations()` ignores `precedence`, picks only the first match, never aggregates multiple annotations with file headers, and leaks overridden file headers into `in_use`.
2. GitHub API client and tracker commands (`crates/meow/src/github/`):
   - Feed `HTTP/1.1 100 Continue` or a `301`/`302`/`307`/`308` redirect chain followed by `HTTP/2 200` to `request::parse()` -> fails to skip interim status blocks and errors with `gh printed no JSON`.
   - Call `resource_of()` or `next_page()` on GitHub Enterprise URLs (`https://ghe.example.com/api/v3/...`) -> hardcoded `https://api.github.com/` prefix fails to strip GHE prefixes, misclassifying `search`/`graphql` as `core` and leaving full URLs in `next_page()`.
   - Trigger a failing initial request before `offset` is set, or run write retries -> `request.rs` sets `sent = true` before execution, counts cached replays without a baseline offset toward primary and secondary budgets, overcounts failed writes, and uses wall-clock `SystemTime` for elapsed intervals and sleeps.
   - Supply a non-numeric `issue:` field in front matter to `project`, `retire`, or `upgrade` -> interpolated directly into `repos/{repo}/issues/{issue}` without digit validation.
   - Run `protections` on a trunk branch containing `/` or `#`, run `retire` on a non-ASCII path without `git ls-tree -z`, fold `TSK-1000` when text contains `TSK-10000`, or call `record_mapping()` on a record lacking closing `---` -> endpoints fail or corrupt, substring match false-positives, and `record_mapping()` silently writes nothing and returns `Ok(())`.
3. Task runners (`crates/meow/src/runner.rs`, `mise.rs`, `gotask.rs`):
   - Normalize Windows backslash paths in `Tree::relative()`/`Tree::origin()`, parse valued flags (`mise run -j 4 --force test`, `task -t Taskfile.yml -fv fmt lint`) or env prefixes in `bound_tasks()`, or declare table-form `[stages.<name>]` with `subset` -> paths mismatch git's `/`, valued flags corrupt task names, and `subset` is skipped.
   - Commit a file task with an extension (`mise-tasks/build.sh`) -> `declared_by_commits()` keeps `.sh` instead of stripping the leaf extension.
   - Include the same local Taskfile under two namespaces in `gotask.rs` -> `seen` keyed by path alone drops the second namespace's internal tasks; `Temporary::new()` uses non-exclusive `create_dir_all`.
   - Static `Regex::new` calls run inside per-file and per-task loops in `mise.rs` and `gotask.rs`.
4. Shared pack layers and all language packs (`pack.rs`, `perdir.rs`, `tree.rs`, `rust.rs`, `go.rs`, `typescript.rs`, `python.rs`, `csharp.rs`, `lua.rs`, `godot.rs`, `starlark.rs`, `scheme.rs`, `markdown.rs`):
   - Table-form `[stages.<name>]` (`command`/`subset`) is ignored by `tree::declared`, `perdir::Tree::commands`, and `markdown.rs`.
   - `perdir::Tree::ignored` accepts user-global ignores (`git check-ignore -q`), and `tree::ignored`/`markdown::ignored` misparse Windows drive-letter colons (`C:/...`).
   - `pack::Pin::compare`, `rust.rs`, and `go.rs` drop `-prerelease` suffixes when truncating to shorter pins; `pack::changed()` corrupts `R`/`C` rename tokens from `git status --porcelain=v1 -z`; `pack::quoted()` omits control-character escapes; `perdir::words()`/`tree::program()` omit quote and Windows `.exe`/`\` normalisation.
   - Per-pack defects: `rust.rs` (malformed `rust-toolchain.toml` fallback, `[lints.clippy] all = "allow"`, unquoted manifest paths), `go.rs` (single-line/quoted `tool (...)`, unreadable `.golangci.*`, unquoted `cd`, `supply_chain` `subset`/separators), `typescript.rs` (leading `VAR=val`, Windows `.\` bare check, garbage stdout / `pnpm@latest`), `python.rs` (`python3.X`, `-Bm`, `uv --frozen run --python 3.12`, `--fix-only`, `ruff check format`, `--no-cache`, multiline INI `addopts`, ancestor lockfiles), `csharp.rs` (`dotnet.exe` on Windows, `>` inside XML attributes, case-insensitive MSBuild values, unquoted targets, prerelease SDK pin, `/.config/dotnet-tools.json`), `lua.rs` (nearest `stylua.toml`/`.stylua.toml` tie-break, unquoted rockspec), `godot.rs` (features with spaces or non-first version, Windows backslash and shell injection in `build_binding`, `--import` ordering), `starlark.rs` (per-command `buildifier`/`bazel` checks, space-separated flags, exact `--format`), `scheme.rs` (Racket `#|...|#` and `#;` comments, per-command `raco` checks), `markdown.rs` (CommonMark backtick fence info-string guard, inline code spans in `image_targets`, leading `./` in `diagrams`, per-command `lychee` flags, `--cache false`, explicit missing `--config`).

## What the system does

`meow-licence` misreports submodules, misses root `**/` matches, reads entire files into memory, and ignores `REUSE.toml` precedence. `meow-github` fails on interim `100`/`3xx` responses, GHE URLs, non-numeric issue fields, unencoded branch names, quoted `ls-tree` paths, unclosed front matter, and cached budget accounting. Runner and language packs miss table-form stages, Windows paths and separators, env-prefixed and per-command flag checks, pre-release pin checks, shell quoting, and pack-specific parser edge cases while recompiling static regular expressions in loops.

## What it should do, and why

Every check must honour the declared licensing, GitHub protocol, task runner, and pack contracts accurately across platforms without silent false negatives, false positives, or injection hazards (`REQ-0134`, `REQ-0140`, `REQ-1022`, `REQ-1429`, `REQ-1756`, `REQ-2194`, `REQ-2290`, `REQ-2304`, `REQ-2420`–`REQ-2487`, `REQ-2500`, `REQ-2558`–`REQ-2576`, `REQ-2800`, `REQ-2826`, `REQ-3058`, `REQ-3062`, `REQ-3226`, `REQ-4002`, `REQ-4202`, `REQ-4704`, `REQ-4708`, `REQ-5532`).

## Triage

Enters at `implement`: every defect violates existing requirements in force for licensing, code-host access, task runners, and language packs. Severity is `major` because multiple checks silently drop table-form stages, bypass safety and licensing rules, fail on valid GHE or redirect responses, or emit unsafe shell bindings.

## Closed by

PR #1202 (`cargo test --manifest-path crates/meow/Cargo.toml --all-features` covering `licence::tests`, `github::request::tests`, `github::project::tests`, `runner::tests`, `pack::tests`, `tree::tests`, `rust::tests`, `go::tests`, `typescript::tests`, `python::tests`, `csharp::tests`, `lua::tests`, `godot::tests`, `starlark::tests`, `scheme::tests`, `markdown::tests`, and `tests/writes.rs`; `mise run all`).

## Plan

1. Add failing unit and integration tests in `crates/meow/` covering the licensing, GitHub API, runner, shared pack, and per-pack defects; commit them first.
2. Fix `crates/meow/src/licence.rs`, `crates/meow/src/github/{request,project,retire,protections,upgrade}.rs`, and `crates/meow/src/{runner,mise,gotask}.rs` (including `LazyLock` regex caching).
3. Fix `crates/meow/src/{pack,perdir,tree}.rs` and all ten language/document packs (`rust`, `go`, `typescript`, `python`, `csharp`, `lua`, `godot`, `starlark`, `scheme`, `markdown`).
4. Run `mise run fmt` and `mise run all`, address up to two rounds of independent read-only review findings, open the pull request, and close `BUG-1870`.
