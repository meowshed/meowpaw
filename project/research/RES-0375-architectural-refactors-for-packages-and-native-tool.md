---
id: RES-0375
artifact: research
status: approved
revised: 2026-12-17
---

# Architectural refactors for package syncing and native tool modularity

## Summary

Four structural issues in the repository currently create recurring drift, single-feature build failures and high maintenance cost before adding further host distributions:

1. **Manual Pi package copying (`packages/` vs `plugins/`):** 111 derived files across 25 Pi packages (66 skills, 11 templates, 2 fragments, 2 `layout.toml`, 3 `prompts/reply-shape.md`, 2 `lib/models.mjs`, plus `version` and `description` in 25 `package.json` files) are edited by hand and checked only after the fact.
2. **Monolithic `crates/meow/src/record.rs` (6,579 lines):** layout loading, document parsing, all six checks, `ready`/run boundary helpers, read-only query commands and mutating commands sit in one file, making navigation, ownership and write auditing harder than needed.
3. **Duplicated run-state, hook-envelope and pack helpers, plus a broken single-feature gate:** `MEOWPAW_STATE`/`MEOWPAW_STATE_DIR`/`XDG_STATE_HOME` resolution is duplicated across three modules; hook JSON stdin parsing and stdout decision emission are duplicated across seven modules; `[stages]` table parsing and shell quoting are duplicated across four modules; and `crates/meow/src/main.rs` gates `mod shell` out for six features that call `crate::shell`, breaking single-feature builds.
4. **Top-level `paw --help` and `paw --version` ergonomics:** running `paw --help`, `-h`, `--version` or `-V` falls through to exit 2 on stderr instead of answering cleanly on stdout with exit 0.

## Method

Inspected `tools/check_unit_copies.py`, `tools/generate_launchers.py`, `tools/test_pi_extensions.py`, `mise.toml`, `crates/meow/Cargo.toml`, `crates/meow/src/main.rs`, `crates/meow/src/record.rs`, `crates/meow/src/{pack,perdir,tree,runner,markdown,profile,attended,git,prose,unattended,runloop}.rs`, `crates/meow/src/verbs/ledger.rs`, `crates/meow/src/record/route.rs`, `crates/meow/src/github/guard.rs`, and `crates/meow/tests/{writes,unit_help,record_help}.rs` directly on 2026-12-17.

## Findings

### 1. Derived Pi package copies

- Across all 25 units (`plugins/` and `packages/`), every skill file (`66` files in `21` units, excluding skills replaced by `registerCommand`), `templates/` (`11` files), `fragments/` (`2` files), `lib/layout.toml` (`2` files), `prompts/reply-shape.md` (`3` files, derived from `plugins/meow-core/output-styles/meow.md`), `lib/models.mjs` (`2` identical copies), and `package.json` `version`/`description` fields (`25` files) follow deterministic rules already encoded in `tools/check_unit_copies.py` and `tools/test_pi_extensions.py` (inspected 2026-12-17).
- Hand-written Pi-only files (`extensions/*.ts` outside generated `bin.ts`, `install-meow.mjs`, Pi-specific `package.json` keys, and host-specific `README.md` sections) must remain untouched.

### 2. Monolithic `record.rs`

- `crates/meow/src/record.rs` spans 6,579 lines (`6,309` lines of production code plus `270` lines of unit tests, inspected 2026-12-17).
- It already delegates to five submodules (`dash`, `declaration`, `reset`, `route`, `upgrade`), and divides cleanly into `record/mod.rs` (CLI dispatch, `COMMANDS` table, re-exports), `record/layout.rs`, `record/model.rs`, `record/check.rs` (1 write call in `onboarding`), `record/run.rs` (`ready` + `#[cfg(feature = "loop")]` helpers), `record/query.rs` (read-only queries) and `record/mutate.rs` (3 write calls in `write_text`).
- `crates/meow/tests/writes.rs` tracks exact write-call counts per relative path under `crates/meow/src/`.

### 3. Shared `state`, `hook`, `shell` and `profile` helpers

- `MEOWPAW_STATE` / `MEOWPAW_STATE_DIR` / `XDG_STATE_HOME` / `LOCALAPPDATA` resolution is duplicated verbatim in `crates/meow/src/verbs/ledger.rs`, `crates/meow/src/record/route.rs` and `crates/meow/src/pack.rs` (inspected 2026-12-17).
- Hook JSON stdin reading and PreToolUse/PostToolUse/UserPromptSubmit/Stop stdout formatting are duplicated across `attended.rs`, `git.rs`, `github/guard.rs`, `prose.rs`, `unattended.rs`, `record/route.rs` and `runloop.rs` (inspected 2026-12-17). Centralising them in `crates/meow/src/hook.rs` also prepares a single adapter boundary for additional coding-agent hosts.
- `crates/meow/src/main.rs` gates `mod shell;` on `any(feature = "git", feature = "github", feature = "unattended", feature = "loop")`, omitting `mise`, `gotask`, `markdown`, `godot`, `starlark` and `scheme`, all of which call `crate::shell` (inspected 2026-12-17).
- `[stages]` command extraction (`string` vs `{ command, subset }` table) is duplicated in `runner.rs`, `perdir.rs` and `tree.rs`; shell single-quoting is duplicated verbatim between `pack::sh_quote` and `perdir::sh`.

### 4. Top-level CLI help and version

- `crates/meow/src/main.rs` matches only unit feature names and sends `--help`, `-h`, `--version` and `-V` to the catch-all usage error (stderr, exit 2, inspected 2026-12-17).

### Options compared

| Option                                                                                                                                                        | Better at                                                                                      | Why it loses or wins                                                                                                                                                  |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Do nothing                                                                                                                                                    | Zero churn before adding new hosts                                                             | Leaves manual Pi copying, a 6,579-line `record.rs`, broken single-feature builds and duplicated hook envelopes in place, compounding effort when adding a third host. |
| Full rewrite of `packages/` from templates (including READMEs and extensions)                                                                                 | Maximum code generation                                                                        | Over-reaches: custom Pi extensions and host-specific README sections cannot be templated cleanly without losing clarity.                                              |
| Targeted sync tool + focused Rust module extraction (`tools/sync_packages.py`, `record/` split, shared `state`/`hook`/`shell`/`profile`, top-level CLI flags) | Preserving every existing contract while removing duplication and fixing single-feature builds | Keeps hand-written host adapters untouched, stays 100% deterministic and verifiable by `mise run all`, and creates clean extension seams for future hosts.            |

Case against the leading option: moving 6,500 lines across submodules in `crates/meow/src/record/` increases diff size in one pull request and requires careful re-exports so `record/dash.rs`, `record/upgrade.rs`, `record/reset.rs`, `runloop.rs` and `tests/writes.rs` remain unchanged in behaviour. Keeping all public/crate re-exports in `record/mod.rs` and running the full test matrix plus single-feature checks mitigates that risk.

## Conclusions

1. A deterministic synchronisation tool must derive every shared Pi package file (`skills/`, `templates/`, `fragments/`, `lib/layout.toml`, `prompts/reply-shape.md`, `lib/models.mjs`, and `package.json` `version`/`description`) from `plugins/` with `--write` and `--check` modes enforced by the gate.
2. Every Cargo feature of `crates/meow` must compile on its own, sharing single implementations for run-state paths (`state.rs`), hook envelopes (`hook.rs`), shell parsing (`shell.rs`) and `[stages]` extraction (`profile.rs`).
3. `crates/meow/src/record.rs` must be decomposed into cohesive submodules under `crates/meow/src/record/` with exact write-call tracking preserved in `crates/meow/tests/writes.rs`.
4. Top-level `paw --help` / `-h` and `paw --version` / `-V` must print carried subcommands or the binary version to stdout and exit 0.

## Sources

- `tools/check_unit_copies.py` (inspected 2026-12-17)
- `tools/generate_launchers.py` (inspected 2026-12-17)
- `tools/test_pi_extensions.py` (inspected 2026-12-17)
- `crates/meow/Cargo.toml` and `crates/meow/src/main.rs` (inspected 2026-12-17)
- `crates/meow/src/record.rs` (inspected 2026-12-17)
- `crates/meow/src/{pack,perdir,tree,runner,markdown,profile,attended,git,prose,unattended,runloop}.rs` (inspected 2026-12-17)
- `crates/meow/src/verbs/ledger.rs`, `crates/meow/src/record/route.rs`, `crates/meow/src/github/guard.rs` (inspected 2026-12-17)
- `crates/meow/tests/{writes,unit_help,record_help}.rs` (inspected 2026-12-17)
