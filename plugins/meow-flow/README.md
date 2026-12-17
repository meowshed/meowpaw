---
reader: someone choosing or running meow-flow
answers: what meow-flow does, what it adds to a session and how to run it
kind: reference
describes: [meow-flow@0.55.1]
description: "Runs the method's six steps from research to review, each refused by a native program until its input is approved, routes each request before work starts, drives the steps to the next approval gate with /meow-flow:run, and checks the record they write where .meowpaw/profile.toml declares it."
---

# meow-flow

`meow-flow` runs the method: six steps from research to review, each
writing one artifact from an approved input. It keeps the record those steps
write, the research, requirements, decisions, specifications and defects, and
checks it, reporting each finding with its file and line. It
installs on its own, with no other part of the `meowpaw` harness.

You run the record's command as `paw`, from the unit's `bin/` directory.

## Install it

Add the marketplace and install the unit:

```bash
claude plugin marketplace add https://meow.retran.me/meowpaw/marketplace.json
claude plugin install meow-flow@meowpaw
```

Installing this unit also enables `meow-core`, which ships the shared `paw` binary its launcher runs, and the platform keeps `meow-core` enabled while this unit is on, so you can't disable `meow-core` alone. It doesn't enable `meow-prose`, so install that unit beside this one, because the researcher agent preloads its writing skill:

```bash
claude plugin install meow-prose@meowpaw
```

Its launcher stops on a Claude Code older than the version its `requires.toml` names, printing both versions, because the unit's behaviour was never seen on an older one.

## Bring a repository in

<!-- host-specific: claude -->

Type `/meow-flow:init` in a repository with no `.meowpaw/profile.toml`. It
reads the repository and writes the profile from the template
`paw template profile` names, and a `CLAUDE.md` from the constitution
template where the repository has none. It writes nothing else, and it leaves
an existing `CLAUDE.md` untouched. Review both files before you commit them.

Then type `/meow-flow:onboard` to bring the repository's existing documents
into the record. It recovers the vision, the specifications and, where none
exists, the constitution, each statement ending with the file it came from and
a confidence. Where `meow-github` is installed it reads the repository's
issues, pull requests and comments too. Each obligation a document, an issue
or a pull request states becomes a draft requirement, and each choice
recorded with the alternative it rejected becomes a draft decision, citing
where it was stated; code alone yields neither, and you affirm each draft by
approving it. Without `meow-github`, the report says the history is unread. It
stops at `onboarding.md`, a draft report placing every document the
repository has, which `check coverage` holds, and waits for your approval.

Once you approve the report, run `paw onboarding remove` to finish.
It removes each document the report marks migrated, superseded or discarded,
keeps each one marked cited, and prints the count before and after. It
refuses, removing nothing, while the report isn't approved or where a
migrated document's destination doesn't exist, and it commits nothing, so you
review the removal as a change of its own.

## Upgrade a record from epics and tasks

Where your record holds `epics/` or `tasks/`, every `paw` command but `upgrade`
stops with one finding naming the upgrade, because a second working form would
never retire. Type `/meow-flow:upgrade`, which runs the two commands below and
stops between them for you to read what each will do.

```bash
paw upgrade                # previews each move and writes nothing
paw upgrade --write        # makes the moves
```

The upgrade moves `epics/` and `tasks/` to `archive/epics/` and
`archive/tasks/`, each file otherwise unchanged, and `paw` goes on reading them,
so a citation still resolves. It stores `done` on each decision and defect whose
tasks finished, because nothing can compute that once the marks are archived. It
adds each open task as a step of the `## Plan` of the live decision or defect
that authorises it, and writes `folded-into:` on the task. It archives an open
task with no live authority and reports it as needing a decision. It removes
`epic` from `[unattended] gates`. It leaves a template you override under
`.meowpaw/templates/` for a retired kind alone and reports it. Run it again on a
finished record and it says there is nothing to upgrade.

Review the result as one pull request with `paw count` before and after in its
body. Once it merges, run `meow-github upgrade` to retire the archived tasks'
issues, as `meow-github`'s page says.

## Group the requirements and reset the record

`paw upgrade` also moves each requirement held one to a file into its topic's
file, `requirements/<topic>.md`, one section each, keeping its identifier, its
fields and its text, and a second run changes nothing. A record on the old form
passes the checks it passed before until you run it.

`/meow-flow:reset` resets the record under an approved decision that authorises
it, in one pull request. `paw reset` previews the mapping, an outcome for every
artifact, and `paw reset --write` writes it as `reset.md` naming the commit it
read as its base. An agent then consolidates each topic's requirements and
records each merge and drop in the mapping, and the specifications list what
isn't built under `Not built yet`. Run `paw reset --write` again and it deletes
each artifact the mapping doesn't keep, and a further run reports nothing left
to delete. Git history holds everything deleted, and `paw show` says where.

## Declare where the record lives

Put it under `[record]` in `.meowpaw/profile.toml` at the repository's root:

```toml
[record]
root = "project"
```

`root` is relative to the repository's root, and it may lead outside it, to a
folder or to another repository's checkout. Where you declare none, the record
is at `project/`.

Each `paw` command that reads the record, except the session-start
`paw status --waiting`, prints the profile's state on standard error, `profile: absent`, `profile: unparseable` or
`profile: parsed`, and then `unknown key: <path>` for each key no unit reads.
It goes to standard error because standard output is what a step reads, such
as a template or an identifier. An unparseable profile stops the command with
the parser's message, and an unknown key changes no exit status.

## Declare your own kinds

Declare a kind of artifact the harness doesn't ship under
`[record.kinds.<name>]` in the same profile, and `paw check` holds its files to
the same rules as the built-in kinds:

```toml
[record.kinds.narrative]
prefix = "NAR"
lifetime = "record"
template = ".meowpaw/templates/narrative.md"
outranks = ["research"]
```

`prefix`, `lifetime` and `template` are required. `lifetime` is `record`, which
freezes a file on approval, or `living`, which you rewrite freely. `template`
is a path under `.meowpaw/templates/` to a file that exists. Files of the kind
sit in a directory named for the kind under the record's root, as
`project/narrative/NAR-0001-<slug>.md`, with the front matter every artifact
carries: `id`, `artifact` (the kind's name), `status` and `revised`.
`paw check` reports a declaration that lacks one of the three, a template that
doesn't exist and a prefix another kind uses. A key that would turn an
obligation off, such as `frozen = false`, is an unknown key, because a
declared kind is never exempt from the method. `paw index` computes and prints
a declared kind on demand like any other kind with a prefix.

`outranks` is optional. Where two artifacts of kinds in that order cite each
other and state different values for a field of their own, `paw check`
reports the pair in `relations`, naming both files and the order. It doesn't
choose between them, and the fields every artifact carries and the relations
are left out of the comparison, because they describe the artifact and not
what it claims.

## Declare each kind's use and folders

Declare under `[record.<kind>]` in the same profile whether each of
`research`, `requirement`, `decision`, `defect` and `specification` is in use
and where its files sit. Every key is optional, and a profile that declares
none gets the layout's record unchanged:

```toml
[record.decision]
dir = "docs/adr"
areas = ["payments", "auth"]

[record.research]
enabled = false
```

`dir` is the kind's directory under the record's root, and each entry of
`areas` is a folder inside it that holds that kind alone. `paw` finds, indexes
and numbers the files of every area together, so two areas never share an
identifier. `enabled = false` takes a kind out of use: a step whose input is
that kind refuses and names the key, and a check that needs the kind, such as
coverage, prints `unavailable` and exits 3, so it never reads as passed.
Decisions stay in use, because the plan the implement step follows lives in
one.

`source` names a connection declared under `[sources.<name>]`, whose `kind` is
`repository`, `jira`, `confluence` or `github`, and
`[record.<kind>.mirror.<name>]` names a connection the kind is mirrored to.
`paw` reads only this repository's files so far, so it reports every read of a
kind sourced elsewhere as not built yet. It refuses a declaration the chain
can't run and names the key: decisions out of use, an area outside its kind's
directory, and a `source` or a mirror that names no connection.

Run `paw record` to see the declaration as `paw` resolved it, with each value
marked `declared` or `default`. The skills ask `paw record` where a kind's
files sit and never read the profile for it.

## Run the method

<!-- host-specific: claude -->

Type `/meow-flow:run` to be taken to the next approval gate. It reads where
the record stands, runs the next step, and stops where that step waits for
your approval, saying what the next run will do. Run it again after you approve, and it carries on; run it with nothing approved, and it says what it
is waiting on.

To take a whole decision at once, ask for it in one pull request. Claude then
writes the research, requirements, decision with its plan and specification
changes in turn, checks each as a draft before marking it approved, implements
the plan on the same branch, and stops once at the pull request, which it opens
and names for you. Where your repository declares no code host, it stops at the
branch and names that. Merging it is your approval, and work done before you
merge is at risk if you reject the decision.

To run one step yourself, ask for it by name, such as "run the design step for
`REQ-NNNN`", and Claude loads the `method` skill. The steps, in order:

| Step           | Reads                                      | Writes                          |
| -------------- | ------------------------------------------ | ------------------------------- |
| `research`     | a question                                 | a research record               |
| `requirements` | approved research                          | requirement records             |
| `design`       | approved requirements                      | a decision record with its plan |
| `spec`         | an approved decision                       | the specification, updated      |
| `implement`    | an approved decision or defect with a plan | the change and its tests        |
| `review`       | the record's pull request                  | findings, fixed in it           |

Where a decision adds a security-relevant boundary, the design step also
updates the threat model your specification keeps, so the new threats are
ranked among those it already lists. Where your specification keeps none, the
decision says so.

The design step also names each concern a decision raises, such as
performance, security or upgrade, in the decision's optional `concerns:` front
matter, and the spec step frames each in a section of a specification whose
heading names it. The `spec` template ends with a `Questions` section of seven
questions: what the part is for, what it depends on, what depends on it, where
its data lives, what crosses a trust boundary, how it fails and how it is
deployed. Answer each from what the specification states, or leave it
`unanswered`, so a reader sees the gap instead of missing it.

A decision or a defect is one issue, one branch and one pull request, and it
carries a `## Plan` of ordered steps an implementer can follow with no access to
your conversation. The plan stays editable until the record is done, because the
work corrects it. Each plan step lands in order: its tests first, in a commit of
their own where they fail, then the implementation, the documentation it changes
and its record marks. The pull request is ready to merge when the last step is
done and `paw done` has stored `done`. Split a record that wouldn't be one
reviewable pull request before its work starts, and write two parallel streams
as two records.

The implement step writes to the documentation style you declare in
`.meowpaw/profile.toml`, as a path to your style guide or the name of an
installed unit that ships one:

```toml
[docs]
style = "docs/style.md"
```

Where you declare none, it says so and writes to the writing standard in
force. It names each page's kind before writing it, runs every example it
writes, and reports which of your stages checked the documentation.

A defect authorises work as a decision does and sits on the same level: its own
issue, branch and pull request. Where it enters at `implement`, it carries its
own `## Plan`. `paw status` lists the decisions and the defects under separate
headings.

`paw check` reports a defect carrying a grouping field, `milestone`, `parent`,
`project`, `sprint`, `iteration`, `label` or `labels`, whatever its status,
because a defect is its own unit of work.

A defect is reproduced before it is triaged, and its triage names in `enters`
the step it enters at: `implement` or `design` where it violates a requirement,
`requirements` where the requirement is wrong or none covers the behaviour,
and `research` where the cause is unknown. `paw check` reports a triaged
draft with no `enters`, a defect entering at `implement` or `design` with no
`violates`, a triage with no reproduction, a rejected report with no
reasoning, a done defect whose Closed by names no check, a defect entering at
`implement` with no plan, and a `prompted-by` naming no defect.

A step refuses when its input is missing or not approved, because the program
checks that before the step writes anything:

```text
$ paw ready implement ADR-0100
paw ready implement: not ready
  ADR-0100 carries no plan
```

`paw ready implement` asks that of a decision or a defect: it is approved or
done, it carries a plan, and a specification states each requirement a decision
addresses. It reads the approval from the working tree, so a decision approved on
its own branch is ready before its change merges, and `paw status` names it as
next.

The requirements of one topic sit in `requirements/<topic>.md`, each a
`## REQ-NNNN` section with its fields as `- key: value` lines, and `paw` reads,
resolves, freezes and indexes each section on its own. A record approved at the
base and deleted since fails `paw check frozen` unless a decision or the reset's
mapping, `reset.md`, changed in the same change names it.

`paw status` prints where the record stands, leading with whatever waits for
your approval. For an approved decision with a plan it names `implement`, and it
calls a decision closed once it stores `done`. It counts the requirements in
force by the state it derives from the decisions and defects naming them: closed,
in a decision not yet done, reopened by a defect, postponed, not built yet, or
named by no decision. Where no decision names a requirement, the specifications
decide: closed where one states it, not built yet where one lists it under a
`Not built yet` heading. A requirement closes when a done decision addresses it or a done
archived task closes it and no approved decision still in work addresses it, and
an open defect naming it in `violates` reopens it until the defect closes. It counts the requirements in force by how each is verified, states how many rest on evaluation or judgement, and reports how many closed non-judgement requirements carry linked `tests`. Under "Only a new record can
fix" it lists what `check` can't ask a change to clear, because the artifact is
approved and frozen: an approved artifact over a rejected provider, a suspect
citation in an approved artifact, and an approved or living artifact that cites
nothing and that nothing cites. None of these makes it fail. Where the record's root is under no version control, it says the
record is local to this machine. `paw status --brief` prints the same
sections, but counts the closed decisions, the postponements and the frozen
findings in place of listing them, so `/meow-flow:run` reads a page and not
the whole record. When a session starts, a hook runs `paw status
--waiting`, so Claude opens with any draft waiting for you and says nothing
when none is, except on a machine with no binary, where it says the record
wasn't checked. `paw show <id>` prints what an identifier names and every
artifact that cites it, grouped by the field that cites it, and for a
requirement each decision and archived task closing it, done or open, together
with any linked `tests`.
It marks a citation as suspect where its target was revised after the citing
artifact, which is how an approved artifact's suspect citations are reported.
`paw brief <record> [--agent <unit>:<agent>]` prints the brief a delegated
agent gets for a decision or a defect, built from the record and never from a
conversation: what to build, its plan, the constraints, the interfaces it touches
and what to report back, each under its own heading. It copies each constraint
word for word, inside a fence, from the requirements the record names and from
its How I will know it was realised. Its first line names the agent definition
the brief is written for, `general-purpose` unless you pass `--agent`, because
that's the platform's agent the implement step dispatches, and no unit ships an
implementer. It writes nothing, and it exits 1 for an identifier that names no
decision or defect.
`paw count` prints each kind's number of artifacts by status and the number of
identifiers, which a migration runs before and after to show it lost nothing.
`paw find <word>...` lists the artifacts whose identifier, title or conclusion
carry the words, headings only and at most twenty. Its first line,
`exhaustive: read <n> artifacts`, says it read every artifact, so a miss
means no artifact's identifier, title or conclusion carries the words. A
conclusion is a requirement's statement, the first sentence of a research
record's Summary, and otherwise the title, so a word elsewhere in a document
needs a search of the files. Each hit ends with its file and `front matter`
or the section it matched in, and the last line, `artifacts matched: <n>`,
counts the artifacts past the twentieth too. `paw new <kind> [--topic
<topic>]` prints the next identifier to allocate, never one any file already
carries, and it refuses `epic` and `task`, the two retired kinds.
`paw index [<kind>]` computes and prints the index of one non-archived kind with
a prefix, or every populated kind, directly from the tree on demand (ordering
specifications in reading order after every specification each cites), without
writing any `README.md` file.
`paw template <kind>` prints the template a step writes from: yours at
`.meowpaw/templates/<kind>.md` where you have one, and the unit's otherwise.

`paw --help` lists every subcommand, and `paw <subcommand> --help` prints what
it determines, a `by hand:` line naming what you read to reach the same answer
without the tool, and a `lines:` line stating the first word of each kind of
line it prints. Tests run each subcommand on a fixture record and fail a
line whose first word the help doesn't state.

## Have a change reviewed

The review step reads the record's pull request. Where the session wrote the
change, it sends the difference to an agent with read-only tools and fixes what
the agent finds in that pull request. It reports each test that would still pass against a wrong
implementation. Where the agent reports `BLOCKED`, because a tool it needed
was denied, the step reports the review as not run, and doesn't resume the
agent, send another under the same permissions or review the change itself. No agent reviews a record: you read it when you approve its
pull request.

The implement step hands work to another agent only to keep its own context
clean or to run independent tracks at once, never because the work is large.
It gives that agent the output of `paw brief <record>`, and declares
`isolation: worktree` where agents implement in parallel. A fresh agent, never
a fork of the session that did the work, reviews delegated work, and a third
fresh agent settles a disagreement between the two, given both positions and
the brief. The pull request names the record and `paw brief <record>`, and names
no agent, model or vendor.

## Write a status change in one command

A status change that touches several files is one command, so none of the
files is left out:

```bash
paw approve <id>...                      # draft to approved, where `paw check` reports nothing about it
paw done <record> --pr <number>          # done and `pr:` on a decision or defect, in the pull request that completes it
paw withdraw <requirement> --by <decision> --replaced-by <id>...
```

`approve` writes nothing and exits 1 where the check has a finding about a
record you named. `done` refuses a record that isn't approved, a decision that
addresses work with no plan, and a defect whose Closed by names no check.
`withdraw` writes the
tombstone, the status and today's date, and deletes a requirement held as a
section of its topic's file, which the decision that ends it names. Each command
changes only the lines it owns, and a result passes `paw check` without the
command, so you can still edit a record in your editor.

## Postpone requirements

A decision can postpone requirements you choose not to realise now. Give it
`postpones: [REQ-...]` beside or in place of `addresses:`, and say under What
would reverse it when they should be taken up. The requirements then read as
postponed in `show` and `status`, and stop reading as postponed once a later
decision closes them. A decision that only postpones needs no plan. `paw status` lists
every postponement under Postponed with its condition, the first entry under
the decision's What would reverse it, so you see them on each run.

## Check the record

<!-- host-specific: claude -->

From the repository, run every check, or one by name:

```bash
paw check
paw check relations
```

A run with one finding prints it and each check's count. A draft is held to
every rule of its kind, and an approved record to the rules it was approved
under, because an approved record is frozen:

```text
project/bugs/BUG-0001-a-defect.md:4: status live is not one a defect stores: draft, approved, done, withdrawn, rejected, superseded
front-matter: 1 finding
identifiers: 0 findings
relations: 0 findings
coverage: 0 findings
shape: 0 findings
rules: 0 findings
```

| Check          | Reports                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `front-matter` | A field the kind requires that's missing, a field the kind forbids, a status the kind doesn't store, a bad `revised`; a retired field or status, which `lib/layout.toml` lists with what replaced it; a kind declared under `[record.kinds]` that lacks a prefix, lifetime or template                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| `identifiers`  | A file whose name and `id` disagree, an identifier used twice, a second file carrying `id: vision`, a cited requirement not found                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `relations`    | An identifier in a relation field with no file, one in a draft's prose outside code, and a link in the record to a missing file; a suspect citation in a draft or living artifact, one whose target was revised after it, or a decision or defect it cites that is withdrawn or superseded; two artifacts across a declared kind's `outranks` order that cite each other and disagree on a field                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `coverage`     | A requirement an approved decision addresses that lands in no specification; an approved or living artifact resting on a draft anywhere up its chain, and a draft or living one resting on a withdrawn, superseded or rejected provider, each with the chain named. It also states how many requirements in force land in a record, and calls an empty record's coverage zero. Where an onboarding report exists, a document the repository has that the report doesn't place exactly once, with one of four outcomes and a destination or reason                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `shape`        | An artifact missing a section its kind carries, such as research without its conclusions; a section the layout retired, such as `## Cover`; a withdrawn requirement cited in a living document outside a Withdrawn section; a record kept in an archive directory the layout doesn't declare; a vision missing Who it is for, Quality goals, What it will not do or Risks                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `rules`        | An undated source or a cited requirement in draft research, a requirement whose `verification` isn't `static`, `behavioural`, `evaluation` or `judgement`, a judged draft requirement with no verifier, a requirement whose `tests` field is empty, attached to a `judgement` requirement, malformed, or naming a missing repository path or test name, a draft requirement carrying two keywords, leaning on a neighbour or written as "No X MUST Y", a decision or defect with no plan where it needs one, a decision's alternatives with no reason they lost, and a concern in an approved or draft decision's `concerns:` that no specification section heading names, matched by whole words without regard to case; an onboarding report whose Adoption section has no numbered steps; a vision carrying a date, a requirement stated as an obligation or a body over 2,000 words; a specification carrying struck text, a heading naming a tombstone or a withdrawal, or a phrase from `history_phrases` in `lib/layout.toml` such as "previously"; a withdrawn record whose first line under its title names no record; an insight whose title carries a date or runs under four words, whose evidence holds no number or block, or that doesn't end with The pattern |

`paw check frozen --base <rev>` reports each record approved at
`<rev>` and changed since, outside what its kind may change: until it is done, a
decision's or a defect's `## Plan`, `## Tasks` and `## Closed by`, and the fields
the tracker and `paw done` write; on a requirement, adding, updating or removing
its `tests` field (and updating `revised` alongside it). It passes a change that only
removes a retired field or section, and one that
adds a line naming its authority, such as `**Amended by ADR-0120.**`: a change
to an approved record invalidates its approval. It runs only by name, because
it needs git and a base.

It exits 0 when no check found anything, 1 when any did or the root doesn't
exist, 2 for a check it doesn't know, and 3 when the record wasn't checked.

After the checks, `paw check` counts the lines of `CLAUDE.md` at the
repository's root. Over 200 it prints
`CLAUDE.md: over its target of 200 lines at <n>; cut it`. The line is advice:
it changes no check's count and no exit status, because 200 lines is a target
and a hard limit would cut rules to fit a number. A repository with no
`CLAUDE.md` gets no line.

## Replace the researcher

<!-- host-specific: claude -->

To use a researcher of your own, put its definition in
`.claude/agents/researcher.md` in your repository. Claude Code loads it under
the bare name `researcher`, beside the unit's `meow-flow:researcher`, and
keeps both. The research step dispatches `meow-flow:researcher`, so it still
gets the unit's definition, and only a dispatch that names `researcher` gets
yours. So your definition doesn't win over the unit's name, and you ask for
`researcher` by name when you want yours.

## Watch the method in a terminal

`paw dash <view>` draws one live view of the record in the terminal you run it
in, and redraws it when a file under the record root or git's refs change.
Open each view in a terminal pane of your own:

```sh
paw dash attention     # what waits for your approval, then what fails, then each next step
paw dash chain         # each open decision and defect, its step and what paw ready says
paw dash requirements  # the requirements by topic, closed, not built yet, postponed, reopened and linked tests
```

`?` lists the keys: `j`, `k` and the arrows move, Enter opens the selection,
Escape goes back, `/` filters the list and `q` quits. No key changes anything.
Each state shows as a word and a symbol beside its colour, and with `NO_COLOR`
set a view prints no colour. The footer names the binary that drew the view,
with its version and the age of what it shows. A view needs a terminal of at
least 60 columns by 8 rows, and it gives the terminal back as it found it when
it quits or receives SIGTERM, SIGINT or SIGHUP.

## Tools

The `researcher` agent holds four tools, each for one step of its procedure:

- `Read`: step 1 reads the primary sources the brief names.
- `Grep`: step 1 finds where a source lives where the brief names no path.
- `Glob`: step 1 lists the paths that match a name the brief gives.
- `WebFetch`: step 1 reads a source the brief names by its address.

## What it costs you

<!-- host-specific: claude -->

The `method` and `route` skills' descriptions, the driver's and the
`researcher` agent's, on every turn, so Claude knows when to load each. The
program is a native binary shipped inside the unit, so it needs nothing
installed on the machine. On a machine the unit carries no binary for, it
reports the record as not checked and exits 3, and its session-start hook says
so and names `claude plugin install meow-core@meowpaw` and exits 0, so the
session begins.

## What it needs

<!-- host-specific: claude -->

Claude Code 2.1.283 or later, the version this unit was tested on, declared
in `plugins/meow-flow/requires.toml`. It relies on these platform behaviours,
each documented by Claude Code:

- a skill loaded by its description, and one only a person invokes, with `disable-model-invocation`: [documentation](https://code.claude.com/docs/en/skills.md)
- a `SessionStart` command hook whose output reaches the model before its first reply: [documentation](https://code.claude.com/docs/en/hooks.md)
- a plugin's `bin/` programs, run by path: [documentation](https://code.claude.com/docs/en/plugins-reference.md)

## Hooks

<!-- host-specific: claude -->

`status --waiting` stops nothing: at the start of a session it reports what waits at a gate, so the model sees a pending approval before it replies.

`route-prompt` stops nothing: when a prompt is submitted, it resets the turn's route state under the run state directory and marks explicit `/meow-flow:*` and `/meow-loop:*` commands exempt without persisting prompt text.

`route-guard` stops a `Bash`, `Edit`, `Write` or `NotebookEdit` call before the session writes the five-field route report as visible assistant text, which the `meow-flow:route` skill explains; there is no gate check because live turn ordering isn't visible in a git tree.

## Where it reads the record

The layout it reads each kind by is `plugins/meow-flow/lib/layout.toml`.
