---
id: BUG-1890
artifact: bug
status: done
pr: 1202
revised: 2026-12-17
severity: major
found: 2026-12-17
enters: implement
violates:
  [
    REQ-0077,
    REQ-0287,
    REQ-0704,
    REQ-1956,
    REQ-1960,
    REQ-2252,
    REQ-4100,
    REQ-4500,
  ]
issue: 1201
projected: fb6c7e598c43
tracked: ec1611696580
---

# Documentation, llms.txt, vision.md and specification drift

## Reproduction

1. Read `README.md:67-94`: still lists `## The proposed plugins` instead of the twenty-five shipped units by layer.
2. Read `llms.txt`: omits seventeen shipped units under `## Units`, omits `docs/interface.md`, and carries a stale `meow-github` description.
3. Read `docs/README.md`: lines 96, 104-105, 114 (`0.12.0`) and `## Planned` (lines 150-161) drift from shipped units and versions.
4. Read `docs/tutorial.md` and `docs/troubleshooting.md`: still refer to per-unit binaries instead of the shared `paw` binary in `meow-core`, show outdated `status`/`run` output shapes, and omit the `reply-shape` hook behaviour.
5. Read `plugins/meow-core/README.md`: lines 11-12, 49-51 and 71-92 reference the retired `mise run eval` command and omit the shared `paw` binary and reply-shape framing (without naming any other unit under `plugins/`, per `REQ-0077`).
6. Read `{plugins,packages}/meow-{author,checks,code,licence,scm}/README.md`: ten files have broken `## What it costs you` headings where the first word of the paragraph (`The` or `Each`) merged onto the heading line.
7. Read `packages/*/README.md`: twenty-five Pi package READMEs cite internal requirement identifiers `(REQ-4612)` and `(REQ-4126)`; `packages/meow-{code,prose}/README.md:18-25` carry a false `paw`/launcher install block; `packages/meow-prose/README.md:71-77` has a mismatched `## Tools` section that belongs only to Claude Code.
8. Read `project/specs/SPC-1080`, `SPC-1090`, `SPC-1200` and `SPC-1300`: `### Not built yet` sections carry garbled wait conditions (`SPC-1080`, `SPC-1090`, `SPC-1200`) or an empty section (`SPC-1300`).
9. Read `project/specs/SPC-1050` and `project/specs/SPC-1120`: `SPC-1050` still describes per-unit binaries; `SPC-1120` carries first-person rationale (`REQ-2859`) and lags the `BUG-1870` `REUSE.toml` precedence and header-cap fixes.
10. Read `project/specs/SPC-{1000,1010,1040,1070,1090,1201,1240,1300}`: `### What crosses a trust boundary` answers remain `unanswered` despite clear boundaries stated in each specification.
11. Read `project/vision.md:123-157`: makes five stale claims and cites six retired or dangling record identifiers (`BUG-1040`, `ADR-2980`, `ADR-2690`, `ADR-2380`, `ADR-2880`, `ADR-3090`).

## What the system does

Public documentation (`README.md`, `llms.txt`, `docs/*.md`, `plugins/meow-core/README.md`, `packages/*/README.md`) and living records (`project/vision.md`, `project/specs/SPC-*.md`) disagree with the shipped twenty-five units, shared `paw` binary, retired commands, and current behaviour.

## What it should do, and why

Every introductory page, routing index (`llms.txt`), unit README, specification and vision document must accurately describe the shipped harness, keep `meow-core` kernel-clean (`REQ-0077`), keep Pi package READMEs free of internal `REQ-` citations, preserve every unbuilt `REQ-NNNN` tracking entry, answer trust-boundary questions factually, and keep `project/vision.md` free of dangling citations and within its shape limits.

## Triage

All twelve documentation, vision and specification items violate approved requirements in force (`REQ-0077`, `REQ-0287`, `REQ-0704`, `REQ-1956`, `REQ-1960`, `REQ-2252`, `REQ-4100`, `REQ-4500`). No new architectural decision is required; the defect enters directly at `implement`.

## Plan

1. Add failing tests verifying `llms.txt` lists all twenty-five units and `docs/interface.md`, `## What it costs you` headings are clean, `packages/*/README.md` carry no internal `REQ-` citations, and `project/vision.md` cites no missing record IDs; observe them fail and commit them first.
2. Update `README.md`, `llms.txt`, `docs/{README,tutorial,troubleshooting}.md`, `plugins/meow-core/README.md`, the ten broken `## What it costs you` READMEs, `packages/*/README.md`, `plugins/meow-prose/README.md`, `project/vision.md`, and the affected specifications (`SPC-1000`, `SPC-1010`, `SPC-1040`, `SPC-1050`, `SPC-1070`, `SPC-1080`, `SPC-1090`, `SPC-1120`, `SPC-1200`, `SPC-1201`, `SPC-1240`, `SPC-1300`).
3. Verify with `mise run all` and independent review before closing `BUG-1890`.

## Closed by

PR #1202 (`tools/test_units_and_docs.py::Bug1890DocsAndSpecs`, `tools/test_spec_questions.py`, `tools/check_docs.py`, `tools/check_kernel.py`, `tools/check_unit_copies.py`, `tools/check_links.py`, and `paw check` under `mise run all`).
