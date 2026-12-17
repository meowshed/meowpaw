---
id: BUG-1880
artifact: bug
status: done
pr: 1202
revised: 2026-12-17
severity: major
found: 2026-12-17
enters: implement
violates:
  [
    REQ-0070,
    REQ-0287,
    REQ-0332,
    REQ-0336,
    REQ-0516,
    REQ-0816,
    REQ-1482,
    REQ-1544,
    REQ-2370,
    REQ-4100,
    REQ-4502,
  ]
issue: 1200
projected: aa8cb12cc401
tracked: 11a5e54c621f
---

# Plugin templates, skills, agents and requires defects

## Reproduction

1. Read `plugins/meow-flow/lib/layout.toml:75-76`, `plugins/meow-loop/lib/layout.toml:75-76` and their `packages/` mirrors alongside `plugins/meow-flow/templates/onboarding.md` and `tools/check_terms.py:40-44`: `layout.toml` still requires `## Verbs` while the onboarding template uses `## Stages`, and `check_terms.py` skips all four `layout.toml` files to hide the stale term.
2. Read `plugins/meow-flow/skills/route/SKILL.md` (and `packages/` mirror): `<input>` cites `R7` instead of `R6`, step 4 cites `R2, R4 and R5` instead of `R2, R3 and R4`, and step 5 cites `R6` instead of `R5`.
3. Read `plugins/meow-flow/skills/onboard/SKILL.md` (and `packages/` mirror): rule B2 says "and nothing else" while B3 tells onboarding to draft requirements and decisions, contradicting each other.
4. Read `plugins/meow-flow/skills/method/SKILL.md` (M19) and `steps/review.md` (W17): neither notes the unattended `meow-loop` exception documented in `run/SKILL.md`.
5. Read `plugins/meow-flow/agents/researcher.md`: step 2 omits required sections (`Summary`, `Method`, `Findings`, `Conclusions`, `Sources`) and does not match the granted tools (`Read, Grep, Glob, WebFetch`); step 3 does not state the literal `outcome: <WORD>` and second-line cause inline.
6. Read `plugins/meow-prose/README.md:69`: cites `sonnet` instead of `haiku` (`agents/prose.md` runs on `haiku`).
7. Read `{plugins,packages}/meow-prose/skills/writing/types/record/*.md`: six record skeletons (`record.md`, `requirement.md`, `vision.md`, `specification.md`, `decision.md`, `defect.md`) drift from `layout.toml` and `templates/*.md`.
8. Read `{plugins,packages}/meow-markdown/skills/markdown/SKILL.md`: lacks a `<steps>` block covering `check`, `links` and `diagrams`.
9. Read the twelve pack skills (`meow-{csharp,go,godot,lua,markdown,python,rust,scheme,starlark,typescript,mise,gotask}` in `plugins/` and `packages/`): none declares `paths:` front matter globs, and the nine language-pack `reviewing.md` files lack an `<example>` block.
10. Read `method/SKILL.md` (`M22` gap), `meow-author/skills/write/SKILL.md` (`C12` before `C11`) and `implement.md` (non-monotonic `I36`–`I43`).
11. Read `plugins/meow-flow/skills/method/steps/research.md:14-18` (mentions Pi tool name in Claude plugin), `{plugins,packages}/meow-github/skills/governance/SKILL.md:26-27` (hardcodes repo-specific `mise run test-tools`), fourteen pack `requires.toml` files (stale `kernel = "0.9"`/`"0.10"` pins), `plugins/meow-flow/requires.toml:9-15` (dead `router_allowlist_*` keys), `{plugins,packages}/meow-loop/skills/loop/SKILL.md` (missing `/meow-loop:run` deprecation note), `plugins/meow-loop/README.md:81` (`TSK-0042` instead of `ADR-0042`), `plugins/meow-checks/README.md:80` and `plugins/meow-scm/README.md:51` ("What Pi does" inside Claude Code plugins), and `plugins/meow-flow/README.md:216` (cites `REQ-0190`).

## What the system does

Shipped templates, skills, agent prompts, `requires.toml` manifests and unit READMEs carry contradictory cross-references, stale layout section names (`Verbs`), outdated kernel pins (`0.9`/`0.10`), dead `router_allowlist_*` keys, Pi host leaks in Claude Code plugins, repository-specific task names in shipped skills, missing `paths:` globs and `<example>` blocks on pack skills, and stale prose skeletons.

## What it should do, and why

Every shipped unit, template, skill, agent prompt and `requires.toml` manifest must agree with `lib/layout.toml`, `SPC-1030`, `SPC-1090`, `SPC-1080` and `meow-core` `0.12`, keep Claude Code and Pi copies in parity, stay host- and repository-neutral, and carry accurate rule numbering and examples so models and checks follow a single consistent contract.

## Triage

All sixteen findings break approved requirements in force (`REQ-0070`, `REQ-0287`, `REQ-0332`, `REQ-0336`, `REQ-0516`, `REQ-0816`, `REQ-1482`, `REQ-1544`, `REQ-2370`, `REQ-4100`, `REQ-4502`). No new design is required; the defect enters directly at `implement`.

## Plan

1. Add failing tests covering onboarding `## Stages`, pack `paths:` front matter, language-pack `reviewing.md` `<example>` blocks, `requires.toml` kernel pin freshness, dead `router_allowlist_*` removal, and Claude/Pi host wording; observe them fail and commit them first.
2. Fix all sixteen items across `plugins/`, `packages/`, `plugins/meow-flow/tests/test_record.py` and `tools/check_terms.py` while keeping `layout.toml` byte-identical across all four copies, `researcher.md` front matter and `R10 == V9` intact, and `plugins/` / `packages/` copies in sync.
3. Verify with `mise run all` and independent review before closing `BUG-1880`.

## Closed by

PR #1202 (`tools/test_units_and_docs.py::Bug1880Units`, `tools/test_shipped_agents.py`, `tools/check_terms.py`, `tools/check_unit_copies.py`, `tools/check_language.py`, `meow-author check`, and `plugins/meow-flow/tests/test_record.py` under `mise run all`).
