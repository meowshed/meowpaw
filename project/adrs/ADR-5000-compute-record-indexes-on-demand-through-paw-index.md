---
id: ADR-5000
artifact: adr
status: approved
revised: 2026-12-14
addresses: [REQ-5418, REQ-5420]
supersedes: []
concerns: [upgrade]
issue: 1185
projected: 8781a814196b
tracked: 99a48871dca0
---

# 5000. Compute record indexes on demand through `paw index` instead of committing `README.md` files

## Decision

The record no longer stores or checks committed `README.md` index files under
`project/`. Every `[[kind]]` entry in `layout.toml` drops its `index` path,
`paw check` removes the `index` check, writing commands (`paw approve`,
`paw withdraw`, `paw done`) stop rewriting `README.md` files, and `paw index`
becomes a read-only query (`paw index [<kind>]`, with `--write` removed) that
computes and prints the index for any non-archived kind with a prefix directly
from the tree — including specifications in topological reading order
(`REQ-0525`), requirements grouped by topic (`REQ-2871`, `REQ-5406`), and
research, decisions, defects, insights and user-declared kinds in identifier
order (`REQ-2870`, `REQ-2872`, `REQ-2873`).

In this repository, `project/requirements/README.md`, `project/adrs/README.md`
and `project/research/README.md` are deleted, and `project/README.md` drops its
`## Defects` and `## Specifications` lists, keeping only a short orientation
overview pointing readers to `paw index`, `paw status` and `paw dash`.

Once accepted and implemented, parallel pull requests that add, update or close
records touch only their own artifact files and never collide on shared
`README.md` index files. The user-facing documentation index `docs/README.md`
(checked by `tools/check_docs.py` and `tools/check_index.py`) is unchanged.

## Why

Every pull request that records a defect, decision, research note, requirement
or specification had to modify `project/README.md` or a generated
`project/<kind>/README.md`. Parallel branches therefore conflicted on the index
files on nearly every merge, even when their actual records were completely
disjoint. Because `paw index`, `paw status`, `paw show`, `paw find` and
`paw dash` already parse the record tree directly in milliseconds, keeping a
committed Markdown mirror in `README.md` added merge friction and drift checks
without providing information `paw` does not already compute on demand.

The owner instructed on 2026-12-14 to remove committed record indexes in
`README.md` and rely on `paw` to return the same information (`REQ-5418`,
`REQ-5420`).

## Alternatives

| Option                                     | Better at                                                        | Why it lost                                                                                                             |
| ------------------------------------------ | ---------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| Do nothing                                 | Browsing record summaries directly on GitHub's directory view    | Every pair of parallel PRs touching records conflicts on `project/**/README.md`, slowing merges and requiring re-runs.  |
| Keep `README.md` indexes with a merge hook | Preserving GitHub directory tables while reducing manual merges  | Custom git merge drivers are not installed by default on contributors' machines or GitHub's web merge button.           |
| Generate `README.md` indexes in CI on push | Keeping `README.md` out of feature branches                      | Creates extra bot commits on `main` after every merge, breaking fast-forward history and still keeping a second source. |

## What it costs

- Readers browsing `project/requirements/`, `project/adrs/`, `project/research/`
  or `project/` directly on GitHub's web interface see file listings rather
  than an inline summary table; they run `paw index <kind>` or `paw dash`
  locally for the formatted view.
- Existing repositories upgrading to this version of `meow-flow` that still run
  `paw index <kind> --write` or `paw check index` in scripts must drop those
  calls (addressed under `concerns: [upgrade]` in `SPC-1070`, `meow-flow`
  skills and unit READMEs).

## What would reverse it

- A code host or contributor workflow where local `paw` execution is
  unavailable and directory-level Markdown tables in GitHub's web view are
  required despite merge conflicts.

## Consequences

- `REQ-0522`, `REQ-0524`, `REQ-0575`, `REQ-5410` and `REQ-5416` are withdrawn
  and replaced by `REQ-5418` and `REQ-5420`.
- `REQ-0525`, `REQ-2870`, `REQ-2871`, `REQ-2872`, `REQ-2873` and `REQ-5406`
  remain in force as the ordering and formatting obligations of `paw index`.
- `SPC-1070`, `SPC-1080`, `SPC-1090`, `SPC-1100` and `SPC-1410` are updated to
  describe on-demand `paw index [<kind>]` and the removal of committed record
  indexes and `paw check index`.
- `plugins/meow-flow/lib/layout.toml`, `packages/meow-flow/lib/layout.toml`,
  `plugins/meow-loop/lib/layout.toml` and `packages/meow-loop/lib/layout.toml`
  drop all `index = "..."` keys while keeping `index_name = "README.md"` so
  orientation `README.md` files continue to be skipped during record walks.
- `crates/meow/src/record.rs` (and `record/declaration.rs`, `tests/writes.rs`,
  `docs/interface.md`) drops `paw check index`, `paw index --write`, and
  post-write index regeneration, and extends `paw index [<kind>]` to render
  every non-archived prefixed kind (including topological reading order for
  specifications).
- `project/requirements/README.md`, `project/adrs/README.md` and
  `project/research/README.md` are removed; `project/README.md` drops its
  `## Defects` and `## Specifications` lists; `README.md`, `CLAUDE.md`,
  `plugins/meow-flow/`, `packages/meow-flow/`, `plugins/meow-loop/` and tests
  are updated accordingly.

## How I will know it was realised

1. `paw check` succeeds with 0 findings in a repository that has no
   `project/requirements/README.md`, `project/adrs/README.md`,
   `project/research/README.md` and no per-record list in `project/README.md`.
2. `paw index` (all kinds) and `paw index <kind>` print computed indexes on
   stdout for `specification` (in topological reading order), `research`,
   `requirement` (grouped by topic), `decision`, `defect`, `insight` and
   declared kinds, and `paw index <kind> --write` exits with usage status 2
   without writing any file.
3. `paw approve`, `paw withdraw` and `paw done` modify only the target record
   files and never create or modify any `README.md`.
4. `mise run all` passes with `project/requirements/README.md`,
   `project/adrs/README.md` and `project/research/README.md` deleted and
   `project/README.md` containing no per-record listings.

## What this does not settle

- The documentation index `docs/README.md` and `tools/check_index.py` /
  `tools/check_docs.py` (`REQ-0523`, `REQ-3134`, `REQ-3154`, `SPC-1110`), which
  index user-facing documentation outside the record.
- Whether `paw index` later adds a `--json` output mode (left to a separate
  CLI contract decision).

## Plan

1. Add failing tests in `plugins/meow-flow/tests/test_record.py` and
   `crates/meow/tests/record_declaration.rs` verifying that `paw check` needs no
   `README.md` index files, `paw index` prints every non-archived kind
   (including specifications in topological reading order and all-kinds output
   with no argument), `paw index <kind> --write` is rejected, and `paw approve`
   writes no `README.md`.
2. Update `crates/meow/src/record.rs`, `crates/meow/src/record/declaration.rs`,
   `crates/meow/tests/writes.rs`, and all four `layout.toml` copies
   (`plugins/meow-{flow,loop}/lib/layout.toml` and
   `packages/meow-{flow,loop}/lib/layout.toml`).
3. Update `SPC-1070`, `SPC-1080`, `SPC-1090`, `SPC-1100`, `SPC-1410`,
   `docs/interface.md`, `README.md`, `CLAUDE.md`, `plugins/meow-flow/`,
   `packages/meow-flow/`, `plugins/meow-loop/`, `packages/meow-loop/`,
   delete `project/{requirements,adrs,research}/README.md`, trim
   `project/README.md`, and update existing record tests.
4. Run `mise run all`, resolve independent read-only review findings, open the
   pull request and mark `ADR-5000` done.
