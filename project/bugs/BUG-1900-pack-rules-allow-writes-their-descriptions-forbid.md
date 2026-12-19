---
id: BUG-1900
artifact: bug
status: done
pr: 1219
severity: minor
violates: REQ-0082
enters: implement
found: 2026-12-18
revised: 2026-12-18
issue: 1218
projected: 1e4fb86475d6
tracked: 52200416a88a
---

# Pack rules allow writes that their descriptions and REQ-0082 forbid

Ten language packs have a rule that allows writing the profile, and some tool
configuration, "only when the person asks". The same skill's description says
it MUST NOT be used to write them. TypeScript M8 tells the model how to write
ESLint configuration, and Rust M9 governs editing a manifest, which the Rust
skill's description also forbids.

## Reproduction

At `a88e8500`, run this from the repository root:

```sh
grep -n "only when the person asks" plugins/meow-*/skills/*/SKILL.md
grep -n "Write only flat ESLint" plugins/meow-typescript/skills/typescript/SKILL.md
grep -n "Never edit a manifest as text" plugins/meow-rust/skills/rust/SKILL.md
```

## What the system does

The first command prints ten rules: C# C2, Go M2, Godot G2, Lua L2, Markdown
M4, Python M10, Rust M2, Scheme C3, Starlark S3 and TypeScript M10. Each one
allows the write when the person asks. The second and third commands print
TypeScript M8 and Rust M9.

## What it should do, and why

A unit that knows a tool never writes or amends that tool's configuration
(REQ-0082). SPC-1190 says the pack never writes the profile, and each skill's
step 2 gives the table to the person and stops. A rule that allows a write
contradicts all three. A model that holds two contradicting instructions
follows whichever it read last.

## Triage

This enters at `implement`. REQ-0082 is in force and covers the behaviour, so
no requirement is missing. The severity is minor: no pack program writes a
file, and the contradiction is only in the prompt text.

## Closed by

`Bug1900PackRulesForbidWrites` in `tools/test_units_and_docs.py` fails while
any pack skill, in `plugins/`, `packages/` or `agy/`, carries one of the three
forms above.

## Plan

1. Add `Bug1900PackRulesForbidWrites` to `tools/test_units_and_docs.py`, and
   commit it failing.
2. Rewrite the ten rules as bans that name the files each description names.
   Rewrite TypeScript M8 as a finding about `.eslintrc*`, and remove Rust M9.
   Regenerate `packages/` and `agy/`, then close BUG-1900 with `paw done`.
