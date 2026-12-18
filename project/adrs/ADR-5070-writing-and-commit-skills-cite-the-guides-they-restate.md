---
id: ADR-5070
artifact: adr
status: approved
revised: 2026-12-18
addresses: [REQ-4914, REQ-4916]
supersedes: []
issue: 1216
projected: 920e16da18ab
tracked: 5a18024f6a71
---

# 5070. The writing and commit skills cite the guides they restate

## Decision

Three skills stop restating published guidance and name it instead:

- `meow-prose:writing`
  - D1 and D3 to D9 become one rule, D1, which names plainlanguage.gov's
    guidelines and Orwell's rules for choosing words. It lists each habit in
    a phrase.
  - H1 to H6 and H8 become one rule, H1, which names the "Write for a global
    audience" page of the Google developer documentation style guide.
  - B4 folds into T3.
  - D2, D10, D11 and H7 stay, because the skill's check steps search their
    word lists and H7 sets the repository's own formats.
- The `tutorial`, `how-to`, `reference` and `explanation` document types name
  the matching Diátaxis type. They keep only the house clauses: a tutorial
  offers one path, a how-to warns before a step that is hard to undo, a
  reference lists each error with its exact text, and an explanation states
  its costs. The `changelog` type names Keep a Changelog 1.1.0.
- `meow-scm:commit`
  - B2 goes, because it is trunk-based development as the constitution's
    `reviewable_history` already states it.
  - The last sentence of B4 goes, because it is a fact about git.
  - B7 goes, because it is ordinary review etiquette.
  - T3 goes, because T10 is the one case of it this skill needs.
  - M2 and M4 stay, because SPC-1050 makes them the two rules no program can
    decide.

Before the change ships, an eval gives each model the old and the new skill
for the same five tasks. The models are `claude-sonnet-5` and
`claude-opus-5-5`. The tasks are a pull request body, a how-to, an explanation
for a second-language reader, a changelog entry and a commit message. A free
grader counts in each output what the removed rules asked for:

- the words B5, B6 and D2 list, and the empty frames check step 2 names;
- phrasal verbs, idioms and nominalisations;
- sentences over 35 words;
- the Diátaxis and Keep a Changelog sections;
- whether `meow-scm check-message` passes the commit message.

A rule goes back where its count rises with the new skill on either model
(REQ-4916).

Once this is accepted, the writing skill, which loads for every text, is
shorter, and so are the five types and the commit skill. Behaviour the grader
measures is unchanged. What still doesn't work: the grader counts markers, so
a habit with no marker, such as a pronoun that drifted from its noun, is
judged by reading the outputs, and one run per cell measures little.

## Why

RES-0378 found that `meow-prose:writing` restates plain-language guidance in
about 630 words, that the four Diátaxis types and `changelog` restate their
sources, and that `meow-scm:commit` restates ordinary git practice. The owner
ruled on 2026-12-18 that a skill names guidance a model knows. The writing
skill loads for every text, so it is where a cut saves the most turns.

## Alternatives

| Option                                     | Better at                                                                  | Why it lost                                                                  |
| ------------------------------------------ | -------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| Do nothing                                 | Keeps the standard the constitution names exactly as it is                 | Restates published guidance against REQ-4914                                 |
| Cut every rule RES-0378's review marked    | The largest saving, about 1,800 words                                      | Cuts rules the check steps search and the house formats, so the checks break |
| Merge the restated rules and keep the rest | Saves the restatement and keeps every rule a check or a house choice needs | Chosen                                                                       |

## What it costs

A reader of the writing skill learns D1 and H1 as lists of habits with a named
source, where each habit had its own rule and reason. A finding that cited D4
now cites D1. The eval costs 20 local model calls.

## What would reverse it

- The eval shows a marker's count rising with the new skill on either model.
  The merged rule then splits back out for that habit.

## Consequences

`plugins/meow-prose/skills/writing/SKILL.md`, five files under its `types/`,
and `plugins/meow-scm/skills/commit/SKILL.md` change in `plugins/`, `packages/`
and `agy/`. SPC-1010 says the standard names the guides it follows.

## How I will know it was realised

1. `wc -w` over the three skills and five types is lower than at `2ae6f1b4`,
   and the pull request gives both numbers.
2. The pull request carries the eval table, and no marker the grader counts
   rises with the new skill on either model.
3. `MISE_DISABLE_TOOLS=duckdb mise run all` exits 0.

## What this does not settle

- The other cuts RES-0378's review marked as opinion, in `meow-flow` and
  `meow-code`, and the record skeletons in `meow-prose`.
- Whether the prose gate's judge rules match the merged rules.

## Plan

1. Add a test to `tools/test_units_and_docs.py` that fails until the writing
   skill names plainlanguage.gov and the Google guide's global-audience page,
   the four types name Diátaxis and `changelog` names Keep a Changelog. Commit
   it failing (REQ-4914).
2. Merge and cut the rules the decision names, in `plugins/`, and regenerate
   `packages/` and `agy/` (REQ-4914).
3. Run the eval, put back any rule whose marker rose, and record the table in
   the pull request (REQ-4916).
4. Update SPC-1010, run `mise run all`, open the pull request, and close
   ADR-5070 with `paw done`.
