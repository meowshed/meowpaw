---
id: RES-0378
artifact: research
status: approved
revised: 2026-12-18
---

# The harness's skills could lose about a fifth of their words by citing what they restate

## Summary

The 29 skills under `plugins/*/skills/` hold about 39,300 words. A review of
every file on 2026-12-18 estimated that about 7,600 of them, roughly 19%,
restate guidance a model already knows, say the same thing twice, or copy a
rule another unit owns. About half of that saving rests on side-by-side
evidence. Duplicates are the largest share: within a file, where a `<steps>`
block repeats its `<rules>`, and between files, such as the record skeletons in
meow-prose that copy meow-flow's templates. The other half rests on a judgement
that a current model knows the guidance, such as Effective Go, the Rust API
Guidelines, Diátaxis or plain-language rules. That judgement is unmeasured, and
meow-author's rule C6 asks for the behaviour to be reviewed before an
explanation is cut. This record covers what could be cut and how sure each cut
is. It doesn't measure any cut, and it changes no file.

## The question

Which parts of the harness's skills can become a one-line reference, or go,
without changing what the skills make a model do? On 2026-12-18 the owner ruled
that a skill never restates what a model already knows and names the source
instead, and asked for every skill to be made shorter and cleaner by that rule.

The assumption behind the question is that shorter is safe wherever the model
knows the guidance. That assumption fails in two places. A rule can be known
and still be ignored by default: the writing standard exists because models
write preamble and hedges they could name. And a skill ships to repositories
that don't carry this repository's `CLAUDE.md`, so a rule that duplicates the
constitution here is the only copy elsewhere. A cut is safe only where the
rule is both known and followed unprompted, or where another file the same
session loads still carries it.

## Method

Four agents each read one group of files in full on 2026-12-18 at `a08e0e01`
and edited nothing. They classified each rule as restate (cite the source),
cut, merge (name the other copy) or keep, and marked each verdict as evidence
or opinion. The groups were meow-prose and meow-markdown, meow-flow and
meow-author, the nine language packs, and the other ten unit skills. Word
counts come from `wc -w`. No agent ran an eval, so no verdict rests on
measured behaviour. The agents read the skills only, so agents, output styles,
hook prompts and the Pi and Antigravity copies under `packages/` and `agy/`
weren't reviewed.

## Findings

### Steps that repeat rules are the largest certain saving

In `meow-flow`, every step file, and `init`, `upgrade` and `onboard`, restate
their `<rules>` in their `<steps>`, often with the same reason clause. meow-author
rule B3 already puts every obligation in `<rules>`, so a step can cite its
rule's identifier. `meow-code/change` and `meow-code/debug` restate each rule
one for one in their steps, about 110 and 60 words. The reviewers put this
pattern at about 1,200 words across the harness, all from side-by-side reading.

### Several rules are copied between units and have started to drift

These copies were read side by side:

- `meow-prose/skills/writing/types/record/*.md` copy meow-flow's templates,
  which `paw template` prints. The `vision` skeleton lists four sections where
  `meow-flow/templates/vision.md` has three more, so the copies already
  disagree. That is about 1,100 words, and moving them is already planned.
- `meow-prose` rule S1 matches `meow-scm:commit` M2, M4 and M5 almost word for
  word.
- `meow-flow/skills/method/steps/research.md` R2 to R13 copy
  `meow-flow/agents/researcher.md` R1 to R8.
- `method` M19 matches `review` W17, and the phrase that names the record
  root repeats in five step files.
- Each of the nine language packs carries the same 27-word rule against
  guessing a command, and a near-identical rule on writing the profile.
  SPC-1190 requires each pack's skill to say the first, so moving it needs that
  specification changed first.

### The language packs' review guides mostly restate official guides

The `reviewing.md` files for Go, Rust, Lua, Starlark, Godot and C# restate
Effective Go and Go Code Review Comments, the Rust API Guidelines, the Lua
reference manual and Neovim's `:help lua-plugin`, the Starlark specification,
Godot's best-practice pages, and the .NET async and Dispose guidance. That is
about 980 words, against about 240 in the packs' `SKILL.md` files, whose rules
mostly encode program output, stage pitfalls and defaults that surprise. The
verdict is an opinion. Each pack keeps the few rules no stage or guide covers,
such as Rust's untested feature combinations and Go's standard-library calls
newer than the `go` line.

### The writing standard restates plain-language guidance, but its checks depend on parts of it

`meow-prose/skills/writing/SKILL.md` restates the Google developer
documentation style guide, plainlanguage.gov and Orwell's rules in about 20
rules. Among them are T3, A1, A2, B3, I1, D1, D3 to D10, H1 to H6, H8 and F3,
about 630 words. The generic document types `tutorial`, `how-to`,
`reference` and `explanation` restate Diátaxis, and `changelog` is Keep a
Changelog 1.1.0 verbatim, about 920 words. The check steps search the word
lists in B5, B6, D2 and D11 and use C1's numbers, so those rules stay. The
constitution names this file the writing standard, and the patterns files are
the harness's own catalogue of model habits, so none of them is a restatement.
Every verdict on the writing rules is an opinion.

### The rules tied to the harness's programs earn their place

`meow-checks/verify`, `meow-loop`, `meow-mise`, `meow-gotask`,
`meow-github/governance` and `meow-licence` are almost entirely about their
programs: exit codes, `unresolved:` lines, guards and trust boundaries. The
reviewers estimate under 100 words of saving in each. `meow-author/write`
keeps its platform facts, such as `omitClaudeMd` honouring only `true` and a
missing `tools` granting every tool, because they correct defaults.

### Two platform rules repeat what Claude Code already enforces

`meow-code/change` E2 asks for a file to be read before it is edited, which
the Edit tool already refuses to skip. E5 asks for independent tool calls to
be batched, which the platform's system prompt already says. Both rest on
evidence. Neither holds on Pi or Antigravity without checking, and their copies
under `packages/` and `agy/` weren't read.

### The reviews found three defects that aren't about length

- The nine language packs' descriptions say "MUST NOT be used to write the
  profile", and their rules say "write the profile only when the person asks".
  The two contradict each other.
- `meow-flow/skills/run/SKILL.md` R2 lists this repository's own
  prohibitions, such as never crediting an AI, in a skill shipped to every
  repository.
- `meow-rust/skills/rust/SKILL.md` M9 governs editing a manifest, which the
  description already forbids.

### Three options were compared

Doing nothing keeps the behaviour that the current evals measured, and costs
about 7,600 words in the sessions that load these skills.

Applying only the evidence-backed cuts saves about 3,800 words. Those are the
steps that repeat rules, the copies between units, the in-file duplicates and
the two platform rules. It changes no rule's meaning, so it needs no eval
beyond the existing tests. The case against it is that it leaves the largest
restatements, the language review guides and the writing rules, in place.

Applying every cut saves about 7,600 words. The case against it is that half
of it rests on unmeasured judgement. The writing standard is where a model's
default is known to be wrong, and C6 forbids shipping such a cut unreviewed.

The comparison is deferred, waiting on one thing. The evidence-backed cuts can
go ahead now. The opinion cuts wait on a local eval run on Sonnet 5 and
Opus 5.5 for each skill they shorten.

## Conclusions

1. A skill states each obligation once, in `<rules>`, and its `<steps>` cite
   the rule's identifier, because a step that restates a rule is a second copy
   that drifts from the first.
2. A rule owned by one unit appears in no other unit's skill, which names the
   owner instead, because two copies have already diverged in the record
   skeletons.
3. A language pack's `reviewing.md` names the language's official guides in
   one line and keeps only the rules no stage and no guide covers.
4. A cut that rests on a model already knowing the guidance ships only after a
   local eval on Sonnet 5 and Opus 5.5 shows the behaviour unchanged, as
   meow-author C6 requires.
5. A rule that duplicates this repository's `CLAUDE.md` stays in a skill that
   ships to other repositories, because there the skill is the only copy.
6. Every cut lands in `plugins/`, `packages/` and `agy/` in the same pull
   request, because the constitution keeps Claude Code and Pi in step, and
   ADR-5030 adds Antigravity.
7. The contradiction between the language packs' descriptions and their
   profile rule, and the repository-specific prohibitions in `meow-flow` run
   R2, are corrected as defects of their own and not folded into the cuts.

## Sources

- `plugins/*/skills/**/*.md`, read 2026-12-18 at `a08e0e01` by four review
  agents: every finding above. Their reports are not kept in the repository.
- `plugins/meow-author/skills/write/SKILL.md`, read 2026-12-18 at
  `a08e0e01`: rules B3 and C6.
- `project/specs/SPC-1190-the-language-packs.md`, read 2026-12-18 at
  `a08e0e01`: that each pack's skill must carry the rule against guessing a
  command.
- `CLAUDE.md`, read 2026-12-18 at `a08e0e01`: the parity principle and the
  writing standard.
