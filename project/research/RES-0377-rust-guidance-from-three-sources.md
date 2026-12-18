---
id: RES-0377
artifact: research
status: approved
revised: 2026-12-18
---

# Three Rust sources earn meow-rust one reference line and three rule changes

## Summary

Of the three sources the owner named on 2026-12-18, only the rewrite-rs skills
add anything the meow-rust pack lacks. That addition is a rule on clones made
only to satisfy the borrow checker, a sharper wording of the `// SAFETY:`
rule, and accepted contexts for `expect` that remove a false positive from R3.
rust-anything is a tool for porting code to Rust. No part of it is a review
rule or a stage binding. The Rust Style Guide is the reference rustfmt
implements, and the pack already binds `cargo fmt --check`. The guide, the
rest of the rewrite-rs material and the Rust API Guidelines are guidance a
current model already knows, so `reviewing.md` names them in one line and
restates none of it. This record covers what the three sources say and what
meow-rust can use. It doesn't cover the rewrite-rs skills it lists under
Method as unread.

## The question

What in <https://rewrite.rs>, <https://github.com/erkamyaman/rust-anything> and
<https://doc.rust-lang.org/style-guide/> can meow-rust use, and in which form?

The owner asked to "include everything usable", which assumes that usable
means worth carrying. I challenged that assumption. The owner also ruled that a
skill never restates what a model already knows and names the source instead.
The repository's prompts earn each rule by evidence, and SPC-1310's Scope
leaves supply-chain checks, coverage, unused dependencies, API compatibility
and slow correctness tools unbound. So a rule is usable here only where it is
non-obvious, can be acted on within the pack's scope, and isn't already
covered. Everything else is a reference or nothing.

## Method

The `meow-flow:researcher` agent read the sources on 2026-12-18 through a fetch
tool that returns summaries. It got no verbatim files, so every rewrite-rs and
rust-anything finding below rests on a summary of the file and not on its
text. It read these:

- rewrite.rs, its home page and `/skills`.
- The rewrite-rs/skills repository listing and its `LICENSE`, and six of its
  skills: `rust-code-review`, `rust-errors`, `unsafe-rust`,
  `ownership-not-clone`, `rust-testing` and `rust-supply-chain`.
- The rust-anything README, `LICENSE-MIT`, its skill directory and its latest
  commit, and the skill files `SKILL.md`, `whole-app.md` and `new-app.md`.
- The Rust Style Guide's index, and its chapters on principles, items,
  statements, expressions, types, advice, `Cargo.toml` and editions.
- SPC-1310 and meow-rust's `SKILL.md` and `reviewing.md`, at `a08e0e01`.

These weren't obtained:

- 23 rewrite-rs skills, among them `idiomatic-rust`, `rust-api-design`,
  `async-rust`, `rust-concurrency` and `rust-performance`, and its shared files
  such as `REVIEW-PASSES.md` and `PANICS.md`.
- rust-anything's `languages/` directory.
- The Rust API Guidelines.
- rustfmt's own documentation.

So three things are unverified: which parts of the style guide rustfmt
implements, the name of the `rustfmt.toml` key that selects a style edition,
and the style guide's licence.

## Findings

### rewrite.rs publishes its rules in a separate repository under BSD-3-Clause

The site describes "Guides, tools, and AI-agent instruction files" and marks
Guides and Tools "Coming soon". Its rules live in
<https://github.com/rewrite-rs/skills>, which is licensed BSD-3-Clause,
"Copyright (c) 2026-Present, rewrite.rs". That repository lists 28 Rust skills,
7 porting skills, 4 workflow skills and 6 others. Its page shows 106 commits
and no date, so I couldn't tell how current it is.

### rust-anything is a porting tool under MIT, and none of it is a review rule

rust-anything ports code to Rust, migrates whole applications and starts new
CLI applications. Its skill loops through profiling, planning, porting one
unit, proving it by diff and benchmark, shadowing and gating. Its licence is
MIT, "Copyright (c) 2026 Erkam Yaman (erkamyaman)". Its latest commit was
"Release 6.3.0" at 2026-12-18 21:07:44 UTC, so it changes often. One of its
rules, "return errors, don't panic", overlaps R3. Its rules on `unsafe`
overlap R5. Everything else in it describes how to write a port, which is not
one of the five stages.

### rewrite-rs's review skill mostly duplicates what meow-rust already does

`rust-code-review` sets out 50 points. Twelve of them are already in meow-rust:

- take the edition from the manifest (M4);
- name the lint groups that ran (M5);
- pedantic findings are proposals (M6);
- `unwrap` on a caller's path (R3);
- unused `pub` (R6);
- the `// SAFETY:` comment (R5);
- report what couldn't run (the check steps);
- the `lint` stage itself, among others.

Its severity tiers, report format and review passes are that skill set's own
conventions. They conflict with the reporting the harness already prescribes.
Its other points, such as stringly-typed parameters, blocking in async code
and `#[expect]` over `#[allow]`, are ordinary Rust review advice.

### rewrite-rs accepts `expect` where meow-rust's R3 flags it

`rust-errors` accepts `unwrap` and `expect` during startup in `main` and after
a check that establishes the invariant, provided `expect` describes it. It
rejects any `unwrap` on input-derived values in a library. R3 flags every
`unwrap` and `expect` outside a test, so it reports the accepted cases as
findings.

### rewrite-rs requires the `// SAFETY:` comment to state the invariant

`unsafe-rust` requires the comment to state the invariant the code relies on,
and not to describe what the block does. R5 asks for "the invariant it relies
on written beside it". It doesn't rule out a comment that only restates the
code, which gives a reviewer nothing to check.

### rewrite-rs treats a clone that only silences the borrow checker as a deferred design decision

`ownership-not-clone` requires every `clone` to have a one-sentence reason
other than "the borrow checker complained". meow-rust's R1 covers borrowed
against owned parameters in signatures. It says nothing about clones at call
sites. The same skill relies on clippy's `borrowed_box` and `ptr_arg` for
argument types that are too narrow. Both lints are on by default, so the
`lint` stage already reports them.

### rewrite-rs agrees with M3 and differs from SPC-1310 on clippy's flags

`rust-testing` runs `cargo test --doc` alongside the test suite, which matches
M3. It runs clippy as `cargo clippy --all-targets --all-features` and adds
`-D warnings` only where the repository has no lint configuration. SPC-1310
always binds `-D warnings`, and adds `--all-features` only where a manifest
declares features. SPC-1310 states the reason for both choices, so the
difference is a choice SPC-1310 made deliberately and not a defect.

### rewrite-rs's supply-chain skill is outside the pack's scope

`rust-supply-chain` covers advisories, licences, bans, duplicates and
maintenance through cargo-deny and cargo-audit. SPC-1310's Scope leaves
supply-chain checks unbound, and M8 keeps those findings out of `lint`.

### The Rust Style Guide is the reference rustfmt follows

The guide says the default Rust style is the reference for tools such as
rustfmt. Its chapters on items, statements, expressions and types are layout
rules. Its formatting conventions set 4-space indentation, 100-character lines,
trailing commas and the order of items. It says a formatter might skip
comments. Its advice chapter names the casing rules: UpperCamelCase for types,
snake_case for functions and SCREAMING_SNAKE_CASE for constants. Its
`Cargo.toml` chapter sets layout and metadata conventions for publishing. The
`format` stage already binds `cargo fmt --check`, so the layout rules need no
reviewer rule. I didn't verify whether rustc's or clippy's default lints
enforce the naming rules.

### Style editions are selected apart from the Rust edition

The guide's editions page says a style edition is a versioned set of default
formatting rules, separate from the Rust edition. By default, code uses the
style edition that matches its Rust edition. Rust 2015, 2018 and 2021 share one
style edition. On 2026-12-18 the page called the 2024 style edition
"currently nightly-only", which might be stale. The page doesn't name the
configuration key, and I didn't verify it.

### Three options were compared

Doing nothing keeps the shortest prompt and avoids any licence question. R1 to
R6 and M1 to M9 already cover the points with the most value. It leaves R3's
false positive and misses the clone rule.

Adopting a selected few rules and naming the rest by source keeps each
addition short and sourced. It sends a reviewer to depth without copying
licensed text. The case against it is that a paraphrased rule becomes this
repository's to maintain. A reference also lasts only as long as the page it
names, and rewrite.rs is young.

Adopting the sources wholesale, by copying the rewrite-rs skills or loading
them from their repository, gives breadth in API design, async code and
performance. Most of that material is outside SPC-1310's Scope or is what a
model already knows. It brings a second report format. Copied text carries
BSD-3-Clause and MIT notice obligations. A pack that depends on an external
repository which changes often reviews by content it doesn't control.

The comparison is decided in favour of the selected few. It is the only option
that fixes R3, and the owner's rule on restating known guidance excludes the
wholesale option.

## Conclusions

1. meow-rust takes no rule from rust-anything, because all of it describes
   porting, which no stage covers.
2. `reviewing.md` names the Rust Style Guide and the Rust API Guidelines in
   one line as the standards a reviewer holds Rust to, and restates neither,
   because a current model knows both and `format` already enforces the
   layout.
3. `reviewing.md` flags a `clone` whose only reason is to satisfy the borrow
   checker, because R1 covers signatures and not call sites. That a model
   misses this unprompted is an opinion, and no source shows it.
4. R5 requires the `// SAFETY:` comment to state the invariant the block
   relies on, and not to describe the code, because a comment that restates
   the code gives a reviewer nothing to check.
5. R3 accepts `unwrap` and `expect` during startup in `main`, and after a
   check that establishes the invariant where `expect` names it, because
   flagging those cases reports a finding nobody would fix.
6. meow-rust copies no text from rewrite-rs or rust-anything. It paraphrases
   and cites the source, because copied text carries the notice obligations of
   BSD-3-Clause and MIT.
7. Whether `meow-rust status` reports the style edition waits on two
   verifications: the `rustfmt.toml` key, from rustfmt's own documentation, and
   whether the 2024 style edition is stable.
8. Nothing changes in how `lint` binds `-D warnings` and `--all-features`,
   because SPC-1310 states its reasons, and rewrite-rs's different choice
   brings no evidence against them.

## Sources

- [rewrite.rs](https://rewrite.rs), read 2026-12-18: the publisher, and that
  the site holds no rules itself.
- [rewrite-rs/skills](https://github.com/rewrite-rs/skills), read 2026-12-18:
  the layout, the BSD-3-Clause licence in its `LICENSE` and the commit count.
- rewrite-rs skills, read in summary 2026-12-18: `rust-code-review`,
  `rust-errors`, `unsafe-rust`, `ownership-not-clone`, `rust-testing` and
  `rust-supply-chain`, each `SKILL.md` on `main`. They support the rewrite-rs
  findings.
- [erkamyaman/rust-anything](https://github.com/erkamyaman/rust-anything), read in summary 2026-12-18:
  its purpose, `LICENSE-MIT`, commit
  `eb1940ff64a678511e25e2cc1d4f883b210fcd73` and the porting workflow in
  `skills/rust-anything/`.
- [The Rust Style Guide](https://doc.rust-lang.org/style-guide/), read 2026-12-18:
  the chapters `principles`, `items`, `statements`, `expressions`, `types`,
  `advice`, `cargo` and `editions`, what the guide covers, and that rustfmt
  follows it.
- `project/specs/SPC-1310-the-rust-pack.md`, read 2026-12-18 at `a08e0e01`,
  with `plugins/meow-rust/skills/rust/SKILL.md` and `reviewing.md`: the pack's
  scope, bindings and rules R1 to R6 and M1 to M9.
