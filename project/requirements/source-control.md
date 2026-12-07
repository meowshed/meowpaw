---
artifact: requirements
topic: source-control
revised: 2026-12-01
---

# Source control

## REQ-1290

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1050

The harness MUST follow the commit message convention the repository declares.

## REQ-1292

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST NOT commit directly to a protected branch.

## REQ-1294

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1050

The harness MUST NOT place attribution to itself, to the agent or to any vendor
in a commit message, pull request text, a review comment, issue text, a tag
annotation or release notes, whatever the surrounding tooling does by default.

A trailer naming a human author is the opposite obligation, and this one doesn't
touch it.

## REQ-1295

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1050

A mechanical check over the text the harness produces MUST enforce the
attribution ban before that text is committed or filed.

The rule fails by being forgotten, not by being disagreed with, and the
instruction to add attribution usually arrives later in a session than the rule
forbidding it.

## REQ-1298

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST NOT merge, tag, release or publish without explicit
instruction.

## REQ-1300

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1060
- replaces: [REQ-2356]

The harness MUST detect the version control system a repository uses and work through its commands, never assuming the default one.

Amended by ADR-4990: merges REQ-2356, which stated the same obligation.

## REQ-1302

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1050

A commit subject MUST state what changed in the imperative.

Amended by ADR-4990: splits out the character limit into REQ-3198.

## REQ-3198

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1050

A commit subject MUST stay within the character limit the repository declares.

## REQ-1304

- class: functional
- status: approved
- revised: 2026-12-06
- verification: judgement
- verifier: agent
- elaborates: SPC-1050

A commit body MUST say why the change was made.

Amended by ADR-4990: splits out appearing only where the reason isn't evident
into REQ-3218, and never being a transcript of the work into REQ-3220.

## REQ-3218

- class: functional
- status: approved
- revised: 2026-12-06
- verification: judgement
- verifier: agent
- elaborates: SPC-1050

A commit MUST carry a body only where the reason for the change isn't evident
from the change itself.

## REQ-3220

- class: functional
- status: approved
- revised: 2026-12-06
- verification: judgement
- verifier: agent
- elaborates: SPC-1050

A commit body MUST NOT be a transcript of how the work was done.

## REQ-1306

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The work of a record MUST reach the trunk as one squashed commit of its pull
request.

Intermediate commits on the branch exist for review and don't survive the merge.

## REQ-1308

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1050

The commit convention MUST declare which trailers a commit carries.

## REQ-1310

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1050

The harness MUST write every trailer the commit convention declares.

## REQ-1312

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1060
- replaces: [REQ-1324]

Where a repository requires a developer certificate of origin, the harness MUST
write the sign-off trailer naming the human author, in addition to the signature
where the repository also asks for one.

The certificate is a statement a person makes and the harness only transcribes
it, and a signature says the claim wasn't forged while a sign-off says who makes
it, so neither stands in for the other.

## REQ-1314

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1050

The harness MUST check its own message against the commit convention and its
declared trailers before committing, and report a violation without committing.

The platform has no rule that matches a message, so nothing downstream catches
this one.

## REQ-1316

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1140
- replaces: [REQ-2354]

Where a repository declares its tasks through a runner, the harness MUST invoke
work through those declared tasks and not through the underlying commands.

The task list is the surface a repository grants and withholds.

Amended by ADR-4990: merges REQ-2354, which stated the same obligation.

## REQ-1318

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1050

The commit convention MUST state what each type means for a release.

Choosing between a fix and a feature is then understood as a release decision
and not as a label.

## REQ-1320

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Every commit the harness makes MUST be cryptographically signed.

## REQ-1322

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1060

A repository MUST name the keys whose signatures it accepts, so that someone who
clones it can verify a signature with nothing else.

## REQ-1326

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Where signing is configured and a commit can't be signed, the harness MUST NOT
commit unsigned, and reports the failure.

The push rejects a commit that can't be signed, so producing it turns a clear
failure here into an obscure one there.

## REQ-1328

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Work MUST happen on short-lived branches taken from one long-lived trunk, with
no parallel long-lived branch kept beside it.

A branch that lives longer than the change it carries gathers divergence nobody
sees until merging it is expensive, and an agent working on one can't notice
that from inside it.

## REQ-2206

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1050

The sign-off chain MUST record the route a change actually took, with the first
entry naming its author, and not serve as a list of people who approved.

## REQ-2208

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1050

The harness MUST NOT write a trailer naming a person without that person's
explicit permission, except a trailer that records where something came from.

## REQ-2212

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1050

A commit that breaks an interface MUST say so in the commit itself.

Left out, the break has to be remembered when the release is cut.

## REQ-2520

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1060

Where a tool documents one of its output formats as stable, the harness MUST
treat only that one as a contract.

A format with no compatibility promise changes between versions and with the
user's configuration, and a parser built on one fails on somebody else's machine
for reasons the repository cannot show.

Amended by ADR-4990: splits out reading any other format as best effort into
REQ-3222.

## REQ-3222

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1060

Where a tool documents one of its output formats as stable, the harness MUST
read any other format it emits as best effort.

A format with no compatibility promise changes between versions and with the
user's configuration, and a parser built on one fails on somebody else's machine
for reasons the repository cannot show.

## REQ-2522

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Where a tool escapes special characters in paths by default, the harness MUST
request the unescaped form.

Otherwise a filename with a quote, a newline or a non-ASCII character is parsed
into a path that doesn't exist.

## REQ-2524

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Where a tool offers a way to inspect state without taking a lock or refreshing
what it stores, the harness MUST use it.

A read that writes contends with the person's own work and makes the harness's
observation part of what it observed.

## REQ-2526

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST invoke source control in a reading environment with prompting,
paging, advice and machine-wide configuration disabled, except for work that
records authorship, which runs in the user's own environment.

Work that records authorship carries the user's identity and signing key, and a
reading environment that replaced it would sign commits as nobody.

## REQ-2528

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

On a route with no person, the harness MUST disable interactive prompting so
that a missing credential fails and doesn't wait.

## REQ-2530

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

A signature gate MUST pass only the verdict that means a good signature from a
trusted key, reporting a verdict that describes missing local key material as
unverifiable and not as unsigned.

Several verdicts describe a good signature made with a key that shouldn't be
trusted, and all of them pass a test written as not bad.

## REQ-2532

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST record the signer, the key and the fingerprint alongside a
signature verdict, so the verification can be re-checked later.

## REQ-2534

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST NOT check out one branch in two working trees, and uses a new
branch or a detached checkout for parallel work.

## REQ-2536

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST NOT treat parallel working trees as separate repositories.

They share objects and references, so a branch or a tag made in one is visible
at once in the others, and a second copy of an operation isn't isolation.

## REQ-2538

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST mark a working tree it is using in the way that resists
reclamation, recording a reason with the mark.

## REQ-2540

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST NOT write machine-wide or user-wide configuration, and writes
only a repository's own configuration and its committed control files.

## REQ-2542

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Where a source-control tool has no read-only invocation, the harness MUST
inspect through the read-only commands of the tool beneath it.

In at least one of them every command snapshots and commits the working copy, so
inspecting with it changes the thing being inspected.

## REQ-2544

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Where an operation is recorded in a log that makes it reversible, the harness
MUST state that rather than rely on it silently.

## REQ-2546

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1060
- replaces: [REQ-2548]

Where the source-control tool in use can't do something the repository depends
on, the harness MUST report that capability as absent, the checks a
repository's hooks carry included, and never assume the two tools are
equivalent.

Hooks that don't run, attribute files that have no effect, annotated tags that
can't be made and so can't be signed, and configuration that is inert are each
a process the repository believes it has and doesn't.

Amended by ADR-4990: merges REQ-2548, of which this was the narrower case for hooks.

## REQ-2550

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Where the tool is configured to drop signatures during ordinary work, the
harness MUST report that for a repository that requires signatures.

## REQ-2552

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Where a tool provides an identifier that survives a rewrite of the change it
names, the harness MUST cite that identifier rather than the one that does not.

The habit of citing the rewritten identifier makes every citation in the record
stale the first time the change is amended.

## REQ-2554

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Where the harness asks a tool for machine-readable output through a template,
the template MUST be one the harness stores and owns rather than a string
assembled per call.

## REQ-2816

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1050

The harness MUST refuse a commit subject that describes the process and not the
change.

Addressing review comments and fixing the build say nothing about what the
repository now does differently.

## REQ-2818

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1060

A branch name MUST NOT carry information the code host already stores, such as
the author or the date.

## REQ-2820

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1060

A branch that has grown past one reviewable change MUST be split and not
extended.

Review effectiveness falls with the size of what is in front of the reader, so
past a point the review becomes an approval.

## REQ-2822

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST disclose a force push over a branch that has been reviewed.

The force push removes the evidence of what was reviewed.

## REQ-2824

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A proposal's description MUST state what changed in the terms of the requirement
it serves, why, and the evidence, rather than leaving the reviewer to derive the
intent from the difference.

## REQ-3176

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1060

A record MUST cite a change by the pull request that carried it and not by a
commit hash, including in a field naming the revision a check ran at.

Any rewrite of the message or the history rebuilds a hash, so a record citing
one loses its evidence the first time somebody corrects a subject, while a pull
request number survives a rewrite and the commits it merged are reachable from
it.

## REQ-3192

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A commit marked as breaking an interface MUST map to a major version in the
release it lands in, or to a minor version while the major version is zero.

Major version zero is where anything may change, and the harness stays there
until its interface stops moving.
