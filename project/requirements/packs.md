---
artifact: requirements
topic: packs
revised: 2026-12-18
---

# What a pack does

## REQ-2410

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190

Where a pack resolves a stage to a tool that covers less than the ecosystem's
default, the pack MUST run the remainder as well or report what is no longer
checked.

A substitution that is faster and narrower reports success while a whole
category stops being checked, and nothing in the result says so.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2412

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190

Where a language runs the examples in its documentation as tests, the test
stage MUST run them, never resolving to a runner that silently omits them.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2414

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190

Where a language ships a detector for the defect class its programs most
often have, the test stage MUST enable it by default, with any repository that
turns it off having that recorded.

A run without it is evidence about everything except the thing most likely
to be wrong.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2416

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190

A pack MUST collect a stage's result in the machine-readable report format the
ecosystem provides for it, and where none exists, say that the result is
captured output.

The result has to be readable after the terminal has scrolled away, and a
reader must be able to tell a parsed result from a transcript.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2418

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190

Where a stage's tool writes files that are deleted unless the run asks for
them, the pack MUST ask for them and name where they were kept.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2420

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190

Where several tools serve one stage in an ecosystem, the pack MUST resolve the
stage from what the repository configured, never choosing between them on its
own.

Running the tool the project didn't choose reformats or re-lints the whole
repository, which is the largest false difference a pack can produce.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2422

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190

A pack MUST NOT enable a lint group, a strictness setting or an analysis
level the repository didn't ask for.

The findings that result are style preferences the reader can't tell from
defects, and in a compiled language they block the build, not only the
lint.

## REQ-2424

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190

A pack MUST read a tool's configuration as structured data, never as text.

A structured file admits several spellings of the same thing, and a textual
read picks the wrong one in exactly the cases that matter.

Amended by ADR-4990: governs how a pack reads a tool's configuration, because REQ-0082 now forbids the edit it governed.

## REQ-2426

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190

Where a project declares an environment or a package manager, the pack MUST
invoke tools through it, never through whatever the shell resolves.

Otherwise the result depends on shell state nobody recorded, and the same
command passes on one machine and fails on another for no reason in the
code.

## REQ-2428

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190

Where a repository pins a toolchain version, the pack MUST report any
difference between the pinned version and the one installed.

Amended by ADR-4990: the tool that honours the pin, such as rustup, the Go toolchain switch, corepack or uv, runs the stages under it, and the pack compares and reports without switching a version.

## REQ-2430

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190

The harness MUST NOT apply a fix that the tool producing it classifies as
unsafe.

The tool declined to call it safe, and a mechanical step is no place for a
change to behaviour.

## REQ-2432

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190
- replaces: [REQ-2444]

When a pack reports a stage as clean, it MUST report which rule groups or
analyses were enabled and, where the tool suppresses findings below a level
by default, the level it ran at.

A clean result under a default configuration is a statement about the
configuration, not about the code, and reading it as the second is how a
security rule that was never on gets counted as passing.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2434

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190

Where a stage's meaning depends on settings, not on the command, the pack MUST
read those settings and report a setting that is absent as a finding.

No diagnostic can report that no diagnostic was produced.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2436

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190

A supply-chain check MUST state whether it covers transitive dependencies and
whether it reports presence or reachability.

A finding about a vulnerable version that nothing calls and a finding about
one the code reaches are different claims, and a gate treating them alike is
disabled within a week.

## REQ-2438

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190

A check that failed because a source couldn't be reached or was
misconfigured MUST be reported as such, never as a finding about the
work.

## REQ-2440

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190

A suggestion that code could use a newer feature MUST be reported during a
check, never applied.

It is a fifth kind of finding, not a defect, a style preference, a
vulnerability or a type error, and a check that rewrites files does
something a check must not.

## REQ-2442

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190

A stage MUST NOT leave files in the working tree, so where its tool writes
output by default, the pack directs that output to a directory outside the
tree, one for each working tree.

A check that modifies what it checks can't be trusted about what it
found.

Amended by ADR-4990: says stage for verb, and that the output directory belongs to one working tree, as the packs now name it.

## REQ-2446

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190

Where a language is evaluated by a host or has several implementations, the
pack MUST report every stage unresolved until it has detected which one
applies.

A command from the wrong implementation often succeeds and does something
else, so a zero exit from an unidentified one isn't evidence.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2448

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190

Where a build step has a prerequisite that another form of the same step
performs implicitly, the pack MUST perform that prerequisite explicitly.

Otherwise a clean checkout fails in a way that reads as a defect in the
project, when it is a missing step nobody wrote down.

## REQ-2450

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190

A pack MUST state which of an ecosystem's generated files are project state
to be committed and which are cache to be ignored.

Ignoring the first breaks every collaborator while working for the author,
and committing the second fills the history with files that can be
regenerated.

## REQ-2452

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1195

Where a document format renders differently between targets, the repository
MUST declare which target its documents are written for.

Front matter, admonitions and diagram blocks differ between targets, so a
check with no target checks a dialect nobody uses.

## REQ-2454

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1195

A check that can fail for a reason outside the repository MUST declare its
offline behaviour, its retries and whether it uses a cached result.

A link to a site that is down makes a check fail, and that is no defect in
the document.

## REQ-2456

- class: functional
- status: approved
- revised: 2026-12-18
- verification: judgement
- verifier: person
- elaborates: RES-0378
- imposed: the owner's instruction of 2026-12-18 that a skill names the source of guidance a model already knows and never restates it

A language pack's review guide MUST NOT restate guidance that the official
guides of its language hold, and names those guides in its place.

A current model knows those guides, so a restated rule costs every review that
loads it and adds nothing the name doesn't. The owner judges a guide against
this requirement.

## REQ-2458

- class: non-functional
- status: approved
- revised: 2026-12-18
- verification: evaluation
- elaborates: RES-0378

When a pack's review guide loses a rule because a model already knows the
guidance, a review run on Sonnet 5 and on Opus 5.5 with the shorter guide MUST
still report each defect the removed rule targeted.

A model can know guidance and still skip it by default, so the cut is safe
only where a run shows the reviewer still finds what the rule asked for.

## REQ-2514

- class: functional
- status: approved
- revised: 2026-12-18
- verification: behavioural
- elaborates: RES-0377

When meow-rust's review meets `unwrap` or `expect` outside a test, it MUST NOT
report one in the startup code of `main`, or an `expect` that follows a check
establishing the invariant its message names.

The rest stay findings. Those two cases are accepted Rust practice, so
reporting them gives the author a finding nobody would fix.

## REQ-2516

- class: non-functional
- status: approved
- revised: 2026-12-18
- verification: judgement
- verifier: person
- elaborates: RES-0377

A pack MUST NOT carry text copied from a third-party rule set, and cites the
source of each rule it paraphrases from one.

Copied text carries its licence's notice obligations, such as those of
BSD-3-Clause and MIT, into every copy the harness ships. The reviewer of the
pull request judges this.
