---
id: SPC-1010
artifact: spec
status: live
revised: 2026-12-18
states:
  [
    REQ-0990,
    REQ-0991,
    REQ-0992,
    REQ-0993,
    REQ-0994,
    REQ-0995,
    REQ-0996,
    REQ-0997,
    REQ-0998,
    REQ-0999,
    REQ-3756,
    REQ-1000,
    REQ-1671,
    REQ-1674,
    REQ-3182,
    REQ-3183,
    REQ-3758,
    REQ-3184,
    REQ-3760,
    REQ-3740,
    REQ-3742,
    REQ-3744,
    REQ-3748,
    REQ-3750,
    REQ-3752,
    REQ-3188,
    REQ-1012,
    REQ-1013,
    REQ-1024,
    REQ-1026,
    REQ-4914,
    REQ-4916,
  ]
---

# The writing standard

## Scope

This covers two units. `meow-prose` carries the skill stating the writing
standard and the reviewer that reads a finished text; `meow-prose-gate` carries
the hook that blocks a publish. It also covers how a repository replaces the
standard.

It leaves licence headers to the licensing unit's specification, which asks
whether a header of a declared form is present, the shape of a reply to SPC-1000, the form of the
prompts both units ship to SPC-1030, and the rules every hook keeps to
SPC-1240.

## Boundary

Two units ship, and either installs without the other (REQ-0012).

| Surface                                     | What it is                                                                |
| ------------------------------------------- | ------------------------------------------------------------------------- |
| `plugins/meow-prose/skills/writing/`        | The standard, loaded before anything is written                           |
| `plugins/meow-prose/agents/prose.md`        | The reviewer, dispatched on request and at the review step                |
| `plugins/meow-prose-gate/hooks/hooks.json`  | `PreToolUse` command hooks on Bash that run `meow-prose-gate check`       |
| `plugins/meow-prose-gate/fragments/`        | The judge's prompt, `judge.md`, and the schema of its answer              |
| `plugins/meow-prose-gate/evals/hand_run.py` | The run by hand that shows the judged rules before a release              |
| `MEOW_PROSE_GATE_JUDGE`                     | A program the gate runs in place of `claude`, which only its fixtures set |
| `.meowpaw/prose/`                           | A repository's replacement standard, which replaces the shipped one whole |

Installing either unit adds no task to a repository's runner, writes nothing
into its tree and changes no build.

## Behaviour

### The standard

The harness holds one writing standard over everything it produces, including
artifacts, prompts, code comments, commit messages, review findings and its
replies (REQ-0990). The skill carrying it loads before anything is written
(REQ-0992), because a standard applied afterwards is a rewrite and gets skipped
when time is short.

The standard is British English where a repository declares no language
(REQ-0995), one language per repository and
declarable there as `[prose] language` in `.meowpaw/profile.toml` (REQ-0996),
and a technical term keeps the spelling its own domain uses (REQ-0997). Every
rule it states carries its reason (REQ-0994). A document names the reader it is
written for (REQ-0993), and a sentence names the actor and uses the verb
(REQ-0991).

The standard covers the shape of a document as well as its sentences: which
sections each document type carries, and in what order (REQ-0998). The
skill's core holds the rules every text needs, and names a file of rules for
documents, one patterns file per prose language and one skeleton per document
type, each with when to read it.

The standard names the published guides it follows and states only what this
harness adds to them (REQ-4914): plainlanguage.gov's guidelines and Orwell's
rules for word choice, the "Write for a global audience" page of the Google
developer documentation style guide for a second-language reader, Diátaxis for
the tutorial, how-to, reference and explanation types, and Keep a Changelog
1.1.0 for the changelog. A rule leaves the standard because a model already
knows it only after a run on Sonnet 5 and on Opus 5.5 shows the behaviour held
without it (REQ-4916).

Prose carries its content in the fewest tokens the content allows, and loses no
content to get shorter (REQ-3188). What goes is the frame announcing a claim,
the sentence restating its neighbour, the paragraph introducing the next one,
and the hedge with nothing under it.

### Loading the standard

The skill's description loads it. The description states the obligation in the
form SPC-1030 gives and names each word a writing request uses for the work,
written, rewritten, reworded, edited or reviewed, so the skill
loads on a one-line commit message as well as on a document. `meow-prose`
ships no hook for loading, because a `SessionStart` line naming the skill
didn't change what the model did. Review holds whether the skill is in context
when a writing request arrives, and SPC-1020 states that no measurement counts
it.

### Comments in code

A comment is prose, so the standard holds it (REQ-0990) and the reviewer reads
it. Finding a comment with a pattern would mean knowing the language's
grammar, which the method names nowhere (REQ-0016), and a model recognises one
without that grammar.

A comment exists only where the code can't explain itself, other than a
licence header or the documentation of a publicly reachable declaration, so it
never restates what the code says (REQ-1012). Where a name can carry the
meaning, the name is improved in place of a comment, unless the name is an
interface others depend on (REQ-1013). A comment is short and plain, one line
where one line will do, and says why the code does what it does.
Commented-out code doesn't survive a change (REQ-1024), and a marker for later
work carries an issue or a record (REQ-1026).

### Replacing the standard

A repository writes its own standard in `.meowpaw/prose/`, and the replacement
is total (REQ-1000). The skill and the reviewer read those files alone and
never merge them with the shipped standard, because two standards disagreeing
in one repository leave an author no way to tell which applies.

### The reviewer

The `prose` agent in `meow-prose` reads a text line by line when somebody asks
and at the review step (REQ-3184, REQ-3760). A pattern reads words, and the defects that
reach a branch are mostly shape: a paragraph opening with a bold verdict, an
opener announcing how many items follow, a claim written as a proverb with its
reason missing. A model reading line by line is the reader that finds them.

The reviewer reports and never edits: a finding names the line, the rule and
what the text would say instead, and the author decides, because an edit hides
which changes are style and which changed a fact. It never blocks, because a
long reading varies between runs and a gate that varies is one people route
around. On a source file it reads the whole file to find a few lines of
comment, so it runs on the files a change touched.

A quotation is read and never judged, so the wording and spelling its author
used survive (REQ-0999, REQ-3756).

### The gate

`meow-prose-gate` is a unit of its own, so a repository takes the standard
without the gate, the gate without the standard, or both (REQ-0012). It runs a
program of the native tool, so it depends on `meow-core` alone (REQ-4502) and
carries its own criteria in that program.

Its `PreToolUse` hooks run `meow-prose-gate check` before a text is published,
and publishing covers a commit, an issue, a pull request body, a review comment
and a release note (REQ-3182). The program reads the shell command from the
hook's input and finds each `git commit` and each `gh` command in it, a global
option before the subcommand included, such as `git -C dir commit`,
`git -c key=value commit` or `gh -R owner/repo pr create`. It takes the text
from `-m` and `--message` for `git`, from `-t`, `--title`, `-b`, `--body`, `-n`
and `--notes` for `gh`, and from each heredoc or here-string the command reads.

#### The exact rules

Three rules name their defect exactly, so the program settles each the same way
every time and calls no model for them (REQ-3740):

- P1, a phrase from a closed list of fifteen idioms, matched
  case-insensitively as whole words with any spaces, line breaks or hyphens
  between its words.
- P2, a line holding only bold text, such as `**Why.**` or `__Why.__`, with an
  optional colon or full stop after it.
- P3, a text hidden behind a path the hook can't read: the value of `-F` or
  `--file` for `git`, or of `-F`, `--body-file` or `--notes-file` for `gh`,
  other than `-`, `/dev/stdin` or `/dev/fd/0`, which name standard input; or a
  substitution such as `$(cat notes.md)`, `$(< notes.md)` or `` `cat notes.md` ``,
  which the hook sees before the shell expands it. `-F -` with a heredoc and
  `$(cat <<'EOF' ... EOF)` are readable and pass.

P1 and P2 skip fenced code, code spans and URLs, and P1 also skips a token
holding a path, a file name or an underscore. On a finding the program exits 2
and prints one line per finding to standard error as `P1 | "span" | fix`,
where the span is the text it matched, verbatim from the command as written
(REQ-3183, REQ-3758), and the fix names what to write instead. Claude Code hands the
lines to the model as the reason, and the model corrects the text and
publishes again. A text with no finding goes on to the judged rules.

#### The judged rules

With no finding on P1 to P3, the program asks a judge twice, in two calls
started side by side, whether the text breaks a judged rule. The judged rules
are a closed list, and a rule joins or leaves it only by a decision of its own
(REQ-3742):

- J1, an idiom, saying or culture reference that P1's list doesn't spell,
  outside code font, URLs and identifiers.
- J2, an acronym used before it is expanded, or never expanded, outside code
  font, URLs, identifiers and a commit subject's type and scope.
- J3, a paragraph or list item opening with a bold phrase that goes on in the
  same line, outside code font and fenced code.

A judgement is one run of `claude -p --safe-mode --tools "" --no-session-persistence --max-turns 1 --model sonnet --output-format json --json-schema <schema>`,
so the judge loads no hook, plugin, skill, MCP server, project instruction or
tool (REQ-3750). The prompt is `fragments/judge.md`, and the text reaches the
judge as data inside an `<input>` tag whose opening and closing tags carry an
identifier the program generates for each check (REQ-1132). The schema allows only `J1`, `J2` and
`J3` as the rule, and the program rejects an answer outside it.

The program keeps a judged finding only where its span is a slice of the
command as written and occurs in the text at least once outside fenced code,
code spans and URLs, and, for J1 and J2, outside a token holding a path, a file
name or an underscore (REQ-3183, REQ-3758). It blocks only on a finding whose rule and
span both judgements report (REQ-3744), and prints it as `J1 | "span" | fix`
with the first judgement's fix.

Where either judgement can't be made, because the judge can't be started, a
call exits non-zero, a call runs past 45 seconds or a reply falls outside the
schema, the program exits 0 and prints
`{"systemMessage": "meow-prose-gate: the judged rules were not checked: <cause>"}`,
so the person sees that only the exact rules ran (REQ-3748). A call that exits
non-zero adds the last line the judge wrote on standard error to the cause. The
45 seconds bound the whole call, writing the prompt included, and at the limit
the program kills the judge's process group, so a child the judge left running
can't hold the gate. Each hook's timeout is 120 seconds, so the judge's limit
fires first. The judge is the one network call a shipped hook makes, which
SPC-1240 states as the exception to its rules.

Before a release ships a judged rule, a run by hand with
`plugins/meow-prose-gate/evals/hand_run.py` shows the gate passing each of the
four texts it must never block and blocking one text per judged rule, each in
three runs of three, with the real judge. Every run calls a model, so no gate
or workflow runs it (REQ-3752).

An American spelling, and every rule of the standard outside P1 to P3 and J1 to
J3, stay with the skill and the reviewer.

#### A missing binary

Where the unit's launcher finds no binary for the machine, it denies the
publish, as the specification of the hooks the harness ships states for every
blocking hook.

### What the units owe themselves

The skill, the reviewer's own prompt and each unit's page are held to the
standard they carry (REQ-0990), and a finding in them counts as readily as a
finding anywhere else. The skill and the agent are written with
`meow-author:write` and pass `meow-author check` (REQ-1674). This repository
checks its own writing with the units it ships: `mise run layers` passes each
commit a branch adds through `meow-prose-gate check`, with the judge's call
switched off, so the gate's exact rules run through the shipped program and no
parallel one (REQ-1671).

## Failure paths

| Condition                                        | What happens                                                                                                  |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------- |
| The reviewer is unavailable                      | The harness reports the review as unrun, and a person decides whether to publish                              |
| The gate's binary is missing for the machine     | The launcher denies the publish, as every blocking hook's launcher denies; the reviewer still runs            |
| The gate blocks a text that carries no defect    | The program's reading is the defect, and it is fixed with a fixture, never by rewording the text              |
| The gate's judge can't run or answer             | The gate checks only P1 to P3, lets the publish through and tells the person the judged rules weren't checked |
| Both judgements agree on a finding that is wrong | The judge's prompt is the defect, and a defect record names the text and the finding                          |
| The reviewer's finding is disputed               | The author decides, because the reviewer reports and never edits                                              |
| The reviewer reports a preference                | The reviewer's own prompt is the defect, and the text it flagged isn't rewritten to satisfy it                |
| A repository declares a replacement standard     | The shipped standard isn't loaded, and the reviewer reads the replacement alone                               |
| A text is published with no review               | The omission is reported, because a silent skip is the substitution this harness exists to prevent            |
| The reviewer passes a text a reader later faults | The finding goes against the reviewer's own prompt, which is the thing that changes                           |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

States the writing standard every text the harness produces is held to, the reviewer that reads a finished text and the hook that blocks a publish.

### What it depends on

`meow-prose` lists no other unit in its `requires.toml`. `meow-prose-gate` lists `meow-core` in its `requires.toml`.

### What depends on it

`meow-flow` lists `meow-prose` in its `requires.toml`. No unit lists `meow-prose-gate` in its `requires.toml`.

### Where its data lives

A repository's replacement standard lives in `.meowpaw/prose/`.

### What crosses a trust boundary

Untrusted repository prose and optional `.meowpaw/prose/` style files are read into the session or into the `prose` reviewer's context (or Pi's `meow-prose-review` nested model call), and the reviewer writes nothing to disk or the network beyond the model provider API.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-prose` installs as a plugin from the marketplace, `plugins/meow-prose/`, and ships as the Pi package `packages/meow-prose/`. `meow-prose-gate` installs as a plugin from the marketplace, `plugins/meow-prose-gate/`, and ships as the Pi package `packages/meow-prose-gate/`.
