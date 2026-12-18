---
id: ADR-5050
artifact: adr
status: approved
revised: 2026-12-18
addresses: [REQ-2456, REQ-2458, REQ-2514, REQ-2516]
supersedes: []
---

# 5050. Pack review guides cite their language's official guides and keep only what those guides miss

## Decision

Each of the nine language packs' `reviewing.md` opens its rules with one
rule naming the official guides of its language as the standard a reviewer
holds code to. It keeps only the rules no stage, no command and no named guide
covers. These are the named guides:

| Pack            | Guides the first rule names                                                                 |
| --------------- | ------------------------------------------------------------------------------------------- |
| meow-rust       | the Rust API Guidelines, the Rust Style Guide and clippy's lint descriptions                |
| meow-go         | Effective Go and Go Code Review Comments                                                    |
| meow-typescript | the TypeScript handbook and typescript-eslint's `strict-type-checked` rules                 |
| meow-python     | PEP 8, PEP 484 and the typing documentation                                                 |
| meow-csharp     | the .NET Framework Design Guidelines and the .NET async and `Dispose` guidance              |
| meow-lua        | the Lua reference manual for the runtime in use and Neovim's `:help lua-guide`              |
| meow-godot      | the GDScript style guide and the Godot documentation's best-practice pages                  |
| meow-starlark   | the Starlark language specification and Bazel's documentation on macros and rules           |
| meow-scheme     | R7RS, and the manual of the implementation in use                                           |

meow-rust's guide also says when `unwrap` and `expect` are accepted outside a
test: in the startup code of `main`, and an `expect` that follows a check
establishing the invariant its message names (REQ-2514). No guide carries text
copied from a third-party rule set. A rule paraphrased from one cites it
(REQ-2516).

Each pack keeps its `<example>`, which shows a review that cites the guide by
name where the old example restated it. Before the change ships, a review run
on Sonnet 5 and on Opus 5.5 with each shorter guide must report every defect
that a removed rule targeted. The run uses a fixture for each pack that seeds
those defects, and its results go in the pull request (REQ-2458).

Once this is accepted, the nine guides are shorter by about 1,000 words, and a
review still finds what the removed rules asked for. A review of a language
nobody's guide names still works as before, because the pack's skill and its
stages don't change. What still doesn't work: the eval runs locally by hand,
because no model call runs in CI, so nothing re-runs it when a guide changes
later.

## Why

RES-0378 found that the review guides for Go, Rust, Lua, Starlark, Godot and C#
mostly restate official guides, about 980 words. The owner ruled on 2026-12-18
that a skill names guidance a model already knows and never restates it.
RES-0377 found that the three Rust sources the owner named add one correction
to meow-rust: R3 flags `expect` where Rust practice accepts it. The other two
rules RES-0377 proposed were a clone rule and a sharper `// SAFETY:` wording.
Both are in clippy's descriptions and the Rust API Guidelines, so under the
owner's rule they become part of the reference. Neither becomes a rule of its
own, which resolves the tension between the two records' conclusions.

## Alternatives

| Option                                    | Better at                                                                 | Why it lost                                                                                              |
| ----------------------------------------- | ------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| Do nothing                                | Keeps the behaviour the current guides produce, with no eval to run       | Restates about 1,000 words of official guidance against the owner's ruling, and keeps R3's false positive |
| Cite the guides and keep every rule too   | No behaviour can change, because nothing is removed                       | Adds a line and saves nothing, so the guide still restates what it cites                                 |
| Cite the guides and drop the restatements | Shortest guide, one source of truth per language, behaviour checked by eval | Chosen                                                                                                    |
| Adopt the rewrite-rs skills for Rust      | Breadth: async, API design and performance                                | Most of it is outside SPC-1310's scope or is known guidance, and it is a young external repository (RES-0377) |

## What it costs

A reviewer reads a named guide in place of a numbered rule, so a finding cites
"Effective Go" where it cited R3. A rule the eval shows the models skip goes
back in, so the saving can be smaller than estimated. Running the eval costs
36 local model calls: nine packs, two models, and the old and new guide.

## What would reverse it

- An eval run in which Sonnet 5 or Opus 5.5 with a shorter guide misses a
  seeded defect that it finds with the old one, for a reason the named guide
  covers. The rule that targeted that defect then goes back.

## Consequences

The nine `reviewing.md` files change in `plugins/`, `packages/` and `agy/`.
SPC-1190 states that a review guide cites its guides and restates none, and
each pack's specification says what its guide now carries. Each pack's
`CHANGELOG.md` records the change at release.

## How I will know it was realised

1. `python3 -m unittest tools.test_units_and_docs` passes a test that finds,
   in each of the nine guides in both trees, the guide names the table above
   gives, and finds meow-rust's accepted contexts for `expect`.
2. The nine guides hold under 1,200 words together, against 2,745 at
   `a08e0e01`.
3. The pull request carries an eval table, with nine packs and two models, in
   which each shorter guide reports every seeded defect the old guide reports.

## What this does not settle

- The packs' `SKILL.md` files, the cross-pack rules such as "never guess a
  command", and the writing standard. RES-0378 covers them, and a later
  decision takes them.
- Whether `meow-rust status` reports the style edition, which waits on the
  verifications RES-0377 names.
- The contradiction between the packs' descriptions and their profile rule,
  which RES-0378 records as a defect of its own.

## Plan

1. Add a test to `tools/test_units_and_docs.py` that fails until each guide in
   `plugins/` and `packages/` names the guides in the table, and meow-rust's
   guide states the accepted contexts for `expect`. Commit it failing
   (REQ-2456, REQ-2514).
2. Rewrite the nine `plugins/meow-*/skills/*/reviewing.md` to cite their
   guides and keep only the rules the guides miss, with an `<example>` that
   cites by name. Copy no third-party text. Sync with
   `tools/sync_packages.py --write` and `tools/sync_agy.py --write`
   (REQ-2456, REQ-2514, REQ-2516).
3. Update SPC-1190's clause on the skill and each pack's specification to say
   what its guide carries (REQ-2456).
4. Seed a fixture for each pack with the defects the removed rules targeted.
   Run a review with the old and the new guide on Sonnet 5 and Opus 5.5, and
   put back any rule whose defect the new guide misses. Record the table in the
   pull request (REQ-2458).
5. Run `mise run all`, open the pull request, and close ADR-5050 with
   `paw done`.
