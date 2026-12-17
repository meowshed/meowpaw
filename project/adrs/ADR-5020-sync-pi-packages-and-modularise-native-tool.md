---
id: ADR-5020
artifact: adr
status: done
pr: 1206
revised: 2026-12-17
addresses: [REQ-4630, REQ-5202, REQ-5204, REQ-5206]
supersedes: []
issue: 1205
projected: 00f0b871df02
tracked: 5425eeae42ea
---

# 5020. Synchronise Pi packages and modularise the native tool crate

## Decision

Introduce four coordinated architectural improvements before adding further host distributions:

1. **Deterministic Pi package synchronisation (`tools/sync_packages.py`):** add a generator/checker supporting `--write` and `--check` (wired into `mise.toml` `test-tools`) that derives every shared Pi package asset from `plugins/`: `skills/` (via `check_unit_copies.host_skill()`, excluding skills replaced by `registerCommand`), `templates/`, `fragments/`, `lib/layout.toml`, `prompts/reply-shape.md` (from `plugins/meow-core/output-styles/meow.md`), `lib/models.mjs` (from a single canonical copy), and `package.json` `version` and `description` fields, leaving hand-written Pi adapters (`extensions/*.ts`, `install-meow.mjs`, host-specific `README.md` sections, and Pi-specific `package.json` fields) untouched (`REQ-4630`).
2. **Shared native modules and independent feature compilation (`crates/meow/src/`):**
   - Extract `crates/meow/src/state.rs` (single `MEOWPAW_STATE` / `MEOWPAW_STATE_DIR` / `XDG_STATE_HOME` / `LOCALAPPDATA` resolver, zero writes) used by `verbs/ledger.rs`, `record/route.rs` and `pack.rs`.
   - Extract `crates/meow/src/hook.rs` (shared bounded stdin JSON reader and Claude Code hook JSON emitters) used by `attended.rs`, `git.rs`, `github/guard.rs`, `prose.rs`, `unattended.rs`, `record/route.rs` and `runloop.rs`.
   - Fix `mod shell` gating in `crates/meow/src/main.rs` so every Cargo feature compiles independently with `--no-default-features --features <feature>`, and centralise `[stages]` table parsing (`profile::stage_commands`) and shell quoting (`pack::sh_quote`) (`REQ-5202`).
3. **Decompose `crates/meow/src/record.rs`:** replace the 6,579-line monolithic file with `crates/meow/src/record/mod.rs` plus cohesive submodules (`layout.rs`, `model.rs`, `check.rs`, `run.rs`, `query.rs`, `mutate.rs`) beside existing `dash.rs`, `declaration.rs`, `reset.rs`, `route.rs` and `upgrade.rs`, preserving all `crate::record::*` re-exports and updating `crates/meow/tests/writes.rs` (`record/check.rs` = 1, `record/mutate.rs` = 3) (`REQ-5206`).
4. **Top-level `paw` CLI ergonomics:** handle `--help` / `-h` (printing usage and carried subcommands to stdout, exit 0) and `--version` / `-V` (printing `paw <version>` to stdout, exit 0) directly in `crates/meow/src/main.rs` (`REQ-5204`).

## Why

`RES-0375` showed that manual copying across 25 Pi packages, a 6,579-line `record.rs`, duplicated state/hook/stage code and a broken `mod shell` feature gate create recurring maintenance friction and would multiply duplication when adding a third coding-agent host. Cleaning these boundaries first gives every future host a single hook envelope and a single package sync pattern.

## Alternatives

| Option                                                                  | Better at                              | Why it lost                                                                                                                                         |
| ----------------------------------------------------------------------- | -------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| Do nothing                                                              | Zero short-term churn                  | Leaves manual Pi copying, broken single-feature builds, duplicated hook JSON code and a 6,579-line `record.rs` in place before adding a third host. |
| Generate entire Pi packages including `README.md` and `extensions/*.ts` | Uniformity                             | Host-specific extensions and README sections cannot be templated cleanly without hiding host differences.                                           |
| Split into multiple Rust crates in a workspace                          | Enforced compile-time crate boundaries | Adds workspace release/manifest complexity without changing the single `paw` binary contract (`REQ-4500`).                                          |

## What it costs

- One larger structural refactor pull request moving ~6,500 lines of `record.rs` into `crates/meow/src/record/*.rs`.
- One additional fast Python check (`python3 tools/sync_packages.py --check`) in `mise.toml`'s `test-tools` task.

## What would reverse it

- If a host distribution diverges enough that `plugins/` is no longer the shared source of truth for skills and templates, `tools/sync_packages.py` would be replaced by a neutral source directory.
- If a feature genuinely required a separate binary outside `paw`, a separate crate could be introduced without undoing `state.rs`, `hook.rs` or `record/`.

## Consequences

- `tools/sync_packages.py` and `tools/test_sync_packages.py` enforce derived Pi package parity on every gate run.
- `crates/meow/src/{state.rs,hook.rs}` centralise run-state path resolution and hook JSON envelopes.
- `crates/meow/src/record.rs` is replaced by `crates/meow/src/record/{mod,layout,model,check,run,query,mutate}.rs` with updated `WRITES` entries in `crates/meow/tests/writes.rs`.
- Single-feature builds (`cargo check --no-default-features --features <feature>`) compile cleanly across every unit feature.
- `paw --help` / `-h` and `paw --version` / `-V` exit 0 on stdout.

## How I will know it was realised

1. `tools/test_sync_packages.py` verifies `sync_packages.py --check` passes on the repository, flags drifted derived files, syncs them cleanly on `--write`, and leaves Pi-only files untouched.
2. `crates/meow/tests/cli_top_level.rs` verifies `paw --help`, `paw -h`, `paw --version` and `paw -V` exit 0 on stdout while unknown subcommands still exit 2 on stderr.
3. Every individual Cargo feature (`record`, `verbs`, `scm`, `git`, `github`, `licence`, `author`, `mise`, `gotask`, `prose`, `markdown`, `rust`, `go`, `typescript`, `python`, `csharp`, `lua`, `godot`, `starlark`, `scheme`, `unattended`, `loop`, `dash`, `interface`) passes `cargo check --no-default-features --features <feature>`.
4. `mise run all` passes with 0 failures (`crates/meow/tests/writes.rs` included).

## What this does not settle

- Adding a third coding-agent host distribution (deferred to the next decision after this refactor lands).
- Changing any existing subcommand output format, exit code or hook JSON schema.

## Plan

1. Add failing tests (`tools/test_sync_packages.py` and `crates/meow/tests/cli_top_level.rs`), observe them fail and commit them first.
2. Implement `tools/sync_packages.py` (`--write` / `--check`) and wire `--check` into `mise.toml`.
3. Extract `crates/meow/src/state.rs` and `crates/meow/src/hook.rs`, fix `mod shell` gating, deduplicate `profile::stage_commands` and `pack::sh_quote`, and add top-level `--help`/`--version` in `crates/meow/src/main.rs`.
4. Decompose `crates/meow/src/record.rs` into `crates/meow/src/record/{mod,layout,model,check,run,query,mutate}.rs` and update `crates/meow/tests/writes.rs`.
5. Verify single-feature compilation across all features, run `mise run all`, address independent review findings, and close `ADR-5020`.
