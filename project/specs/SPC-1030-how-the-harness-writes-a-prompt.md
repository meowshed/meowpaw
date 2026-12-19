---
id: SPC-1030
artifact: spec
status: live
revised: 2026-12-18
states:
  [
    REQ-0077,
    REQ-0816,
    REQ-1050,
    REQ-1052,
    REQ-1054,
    REQ-1060,
    REQ-1062,
    REQ-1064,
    REQ-1066,
    REQ-2748,
    REQ-1068,
    REQ-1070,
    REQ-1076,
    REQ-1110,
    REQ-1111,
    REQ-1112,
    REQ-1115,
    REQ-1116,
    REQ-1118,
    REQ-1120,
    REQ-1122,
    REQ-1124,
    REQ-1126,
    REQ-1128,
    REQ-1130,
    REQ-1132,
    REQ-4904,
    REQ-1134,
    REQ-1136,
    REQ-1138,
    REQ-1142,
    REQ-1144,
    REQ-1146,
    REQ-1148,
    REQ-1672,
    REQ-1678,
    REQ-2682,
    REQ-2684,
    REQ-2686,
    REQ-4906,
    REQ-2688,
    REQ-2690,
    REQ-2692,
    REQ-2696,
    REQ-2698,
    REQ-2700,
    REQ-2702,
    REQ-2704,
    REQ-2706,
    REQ-4908,
    REQ-2708,
    REQ-2972,
    REQ-2974,
    REQ-2976,
    REQ-2978,
    REQ-2982,
    REQ-2984,
    REQ-2988,
    REQ-3050,
    REQ-3270,
    REQ-1490,
    REQ-1492,
    REQ-2742,
    REQ-0070,
    REQ-1430,
    REQ-1432,
    REQ-0826,
    REQ-2980,
    REQ-3273,
    REQ-4900,
    REQ-4902,
    REQ-3271,
    REQ-4910,
    REQ-4912,
  ]
---

# How the harness writes a prompt

## Scope

This covers every prompt a unit of the harness ships: a skill and its
supporting files, an agent definition, an output style, a prompt the unit's
program sends, and the text of a prompt hook. A unit is one plugin of the
harness. The specification states the form of a prompt, what a rule in it
says, how a unit divides and loads its material, what a skill and an agent
declare, and the check that holds the form.

The reader is someone writing or reviewing the prompts of a unit, who knows
Claude Code skills and agents and hasn't read the other specifications.

What each prompt says belongs to its unit's specification. SPC-1020 states
what the harness doesn't measure, the specification of the method's chain
states what a dispatcher does with each outcome and the brief a delegated
agent gets, and SPC-1240 states the rules every hook keeps.

## Boundary

| Surface                          | What it is                                                                                |
| -------------------------------- | ----------------------------------------------------------------------------------------- |
| `plugins/<unit>/skills/<skill>/` | A skill: `SKILL.md` as the core, and the files it names                                   |
| `plugins/<unit>/agents/*.md`     | An agent definition                                                                       |
| `plugins/<unit>/output-styles/`  | An output style, loaded on every turn it is in force                                      |
| `plugins/<unit>/fragments/`      | A prompt the unit's program sends, such as the prose gate's judge                         |
| `plugins/<unit>/hooks/`          | A hook's configuration, and the text of any prompt hook                                   |
| `plugins/meow-author/`           | The unit that ships the authoring skill, `meow-author:write`, and the check               |
| `meow-author check`              | The check over every prompt it is given, run by the `prompts` task in the `lint` stage    |
| `tools/check_kernel.py`          | The check that the kernel, `meow-core`, names no unit outside it, run by the `lint` stage |
| `tools/check_language.py`        | The check that no prompt, template or page of the method names a language, run by `test`  |
| `tools/test_agent_neutral.py`    | The test that no unit carries a directory or file named for another agent, run by `test`  |
| `tools/check_unit_copies.py`     | The check that each Pi package's skills copy its unit's, run by `test`                    |
| `tools/check_prompt_copies.py`   | The check that a skill states each rule once and no unit copies another's, run by `test`  |

## Behaviour

### Form

A prompt is written for Sonnet 5 and Opus 5.5 and marks its parts with XML
tags throughout, never with Markdown headings as its skeleton, with front
matter in YAML (REQ-1130). Inside a tag the text is Markdown without headings,
because a prompt's formatting carries into its reply and a heading is the
skeleton the tags replace. The vocabulary is five tags, fixed and stated here,
none nested inside another, and a prompt uses no other (REQ-1112):

| Tag         | Holds                                                                                   |
| ----------- | --------------------------------------------------------------------------------------- |
| `<role>`    | Who the model is while the prompt is in force                                           |
| `<rules>`   | The obligations, each a list item led by an identifier such as `T1.`                    |
| `<steps>`   | A procedure as a numbered list, ending at its stopping point                            |
| `<example>` | One worked case, with its failing and corrected forms under `Failing:` and `Corrected:` |
| `<input>`   | Text from outside the harness, which the prompt treats as data                          |

A tag carries a `name` attribute where a prompt has more than one of its kind.
An obligation is a list item inside `<rules>`, led by an identifier numbered
from one within its group, so a program can extract what must be obeyed and a
review can cite it (REQ-1120).

Tags mark a prompt where it mixes kinds of content (REQ-1116). A prompt that is
one instruction after another carries them only as far as its role and its
rules need (REQ-1118). A procedure's steps end at a named stopping point
(REQ-1122).

### What a rule says

A rule says what to do and states the scope it means, because Sonnet 5 doesn't
generalise an instruction beyond the item it names. It shows the wanted form
(REQ-1136), and where it teaches a judgement, an `<example>` shows the failing
form beside the corrected one (REQ-1126). The material is written in the form
it should produce, as prose that states reasons (REQ-1115).

No rule a unit ships depends on being read last, because the platform loads
several instruction files and a repository's constitution in an order the unit
doesn't control (REQ-2742). `meow-author:write` carries the rule, and the
reviewer checks it, because no pattern tells a rule that leans on its place
from one that doesn't.

### How a unit divides its material

A unit divides its material into a core that every use needs and supporting
files loaded only for the work that needs them (REQ-1142). The core names each
supporting file with when to read it (REQ-1124), so the model reads only what
the work in front of it needs. A unit reaches its supporting files through the
platform's directory variable, `${CLAUDE_SKILL_DIR}` or
`${CLAUDE_PLUGIN_ROOT}`, so it works wherever it was installed (REQ-2688).

The writing skill shows the form. Its core holds the rules every text needs,
and the steps right after its role say when to read each supporting file: a
file of rules for documents, a patterns file per prose language and a skeleton
per document type. A short text needs only the core.

An output style loads whole on every turn it is in force and can't be divided,
so it holds only what every reply needs (REQ-1050).

One capability is one skill, and a skill belongs to one discipline, split where
it spans two (REQ-1068, REQ-1070).

A skill states each obligation once, in its rules, and a step cites the rule's
identifier in place of its words (REQ-4910). A unit's skill repeats no rule
another unit's skill holds, and names that unit where it needs the rule
(REQ-4912). A rule SPC-1190 requires every pack to carry stays in each pack,
because each pack installs on its own. `tools/check_prompt_copies.py` fails a
step that shares a run of seven or more words with a rule in its own file, and
a rule that shares a run of ten or more with another unit's rule outside the
packs, because units share shorter phrases that mean different things. It compares
the words in lower case with punctuation and code marks removed, and reads a
tag only at the start of a line.

### When material loads

Only what a model needs to decide whether a unit is relevant sits in context on
every turn (REQ-1050). Material needed only once a capability is chosen loads
at that point (REQ-1052). Material for an unusual case loads only in that case,
and material that is always loaded never carries it (REQ-1054).

A rule carries its reason beside it where the rule is counter-intuitive or the
model's default is wrong, and otherwise the reason lives in material loaded on
demand (REQ-1076). A change moving explanation out of always-loaded material is
reviewed as the specification of measuring the harness states.

Instruction that applies only to certain files is a path-scoped rule
(REQ-2696). Splitting always-loaded material into imported files counts as no
saving, because the platform expands imports at launch (REQ-2698). A unit loads
nothing because it might be relevant (REQ-2700), no obligation sits in a file
the model reads at its own discretion (REQ-2702), and mutually exclusive
branches sit in separate files (REQ-2704).

A unit's obligations sit in the first 5,000 tokens of its core and ahead of its
explanations, because the platform keeps that much of a skill after compaction,
so a truncation costs an explanation and never a rule (REQ-1064, REQ-1066).

No unit carries a size budget, and no check reads one (REQ-2748). The one count
the harness holds is the platform's own cap of 1,536 characters on a
description and its `when_to_use` together (REQ-1060). The authoring capability
holds what it produces to the standard the specification of the writing
standard states.

### Descriptions

A unit's description is always loaded, and the model routes on it, so it states
when to load the unit (REQ-1062). It is written in the third person, because
the platform injects it into its own prompt and a description written as "you"
or "I" sits there in a different voice (REQ-1134). It leads with the words a
request would contain (REQ-3050).

A unit that has to be in context before the model acts opens its description
with a sentence saying what the unit is, then states that the unit MUST be
loaded before the work it governs (REQ-1144). The description names each verb
a request uses for that work and no work the unit doesn't govern, because
Sonnet 5 reads a description literally and a request worded outside the list
is one the unit misses (REQ-1146). It closes by saying the unit MUST NOT be skipped
however short or simple the work looks (REQ-1148). The writing skill's
description shows the form:

```text
The writing standard for all text. It MUST be loaded before any prose of any
length is written, rewritten, reworded, edited or reviewed, including code
comments, pull request and issue descriptions, commit messages, and Markdown
files. It MUST NOT be skipped, however short or simple the text looks.
```

A skill only a person invokes isn't listed to the model, and its description
says what it does for that person.

Review holds the routing a description decides: a change to a description is
reviewed against the requests it should load and the near misses it shouldn't,
and SPC-1020 states that no measurement counts it.

### What a unit declares

Every skill and agent carries front matter saying what it is for and when to
load it (REQ-1110). A unit also follows these rules:

- The harness has one kind of loadable unit, the skill. A command is a skill
  only a person invokes, with `disable-model-invocation: true`, so a unit ships
  no `commands/` directory (REQ-1111).
- A skill with side effects is invoked only by a person, except the driver,
  `meow-flow:run`, which a run's hook makes the model invoke (REQ-4900).
- A skill that is knowledge and not an action declares
  `user-invocable: false`, so only the model loads it (REQ-4902). Pi's skill
  front matter has no such key, so on Pi a person can still type
  `/skill:<name>` for one.
- A skill for one language or directory declares its `paths` (REQ-2682), and a
  skill whose work is a long read ending in a short answer runs in a forked
  context (REQ-2684). No shipped skill is either: each pack's skill governs a
  whole repository of its kind, and each long read runs in an agent.
- Material a skill injects when invoked is cheap and certain (REQ-2686, REQ-4906). Cheap
  means it finishes inside the platform's two-minute timeout. Certain means it
  exits zero wherever the skill runs, because the platform aborts the
  invocation on a non-zero exit. It runs no verification stage, because a
  stage belongs in the body as an instruction, and nothing depends on it,
  because a setting can turn injection off.
- Every command is namespaced, because the platform prefixes a unit's skills
  with the unit's name (REQ-2690).
- A unit proposes the permissions it needs in its `README.md` and leaves the
  repository to declare them (REQ-2692).
- Each tool an agent's `tools` or a skill's `allowed-tools` grants traces to a
  step that uses it: the unit's README lists it under `## Tools` as
  ``- `Tool`: the step``, so a tool no step needs is visible and removed
  (REQ-1430, REQ-1432).
- A script says whether it is run or read, and a script that is run is never
  also summarised in prose (REQ-2706, REQ-4908).
- Instructions use the vocabulary of the work they govern (REQ-2708).

### What an agent declares

An agent definition writes out six fields in its front matter, because the
platform has a default for every one of them:

| Field          | What it holds                                                                  | Requirement |
| -------------- | ------------------------------------------------------------------------------ | ----------- |
| `maxTurns`     | A positive integer, the ceiling on turns the runner enforces                   | REQ-2974    |
| `tools`        | A written list, empty included; in a unit's agents, no `*`, `Agent` or `Task`  | REQ-3270    |
| `model`        | `sonnet`, `opus`, `haiku`, `fable`, or an identifier containing `claude-`      | REQ-2988    |
| `effort`       | `low`, `medium`, `high`, `xhigh` or `max`                                      | REQ-2988    |
| `omitClaudeMd` | `true` or `false`, written out                                                 | REQ-2982    |
| `skills`       | A list of the skills the agent preloads, and an empty list where it needs none | REQ-2984    |

`tools: []` grants no tool, so it passes. A repository's own agent can list any
tools, `*` included, once it writes the list (REQ-3270). The `model` rule
accepts the four documented aliases and any value containing `claude-`, which
every full identifier does, so a new identifier passes and a misspelt alias
such as `opsu` fails. `inherit` fails, because it leaves the cost to whichever
session dispatches the agent.

An agent loads the project's instructions, with `omitClaudeMd: false`, where it
judges against the repository's rules, and omits them where it judges against a
standard it preloads (REQ-2982). An agent with a narrow job preloads the skills
it needs through `skills`, so the conversation that dispatches it doesn't carry
them (REQ-2984). The agents the harness ships declare:

| Agent                  | `maxTurns` | `model` | `effort` | `omitClaudeMd` | `skills`               | `tools`                    |
| ---------------------- | ---------- | ------- | -------- | -------------- | ---------------------- | -------------------------- |
| `meow-flow:researcher` | 30         | `haiku` | `medium` | `true`         | `[meow-prose:writing]` | Read, Grep, Glob, WebFetch |
| `meow-prose:prose`     | 20         | `haiku` | `high`   | `true`         | `[meow-prose:writing]` | Read, Grep, Glob           |

An agent that reaches its `maxTurns` returns its output marked partial, and
whatever dispatched it reads that output as unfinished work (REQ-2974). The
platform's documentation and code say so, and no run has shown the marking, so
`meow-author:write` tells a dispatcher to treat any run that reached its
ceiling as unfinished.

### What an agent reports

An agent a unit ships ends every dispatch with one outcome from a closed set of
four. It writes the outcome on the first line of its report as `outcome:`, a
space and the word, with nothing else on the line, so the skill that dispatched
it acts on the word without reading the rest (REQ-0816):

| Outcome              | The agent reports it when                                                                   |
| -------------------- | ------------------------------------------------------------------------------------------- |
| `DONE`               | It did the work its rules set, whatever it found                                            |
| `DONE_WITH_CONCERNS` | It finished, and part of the work couldn't run, such as a cited record that doesn't resolve |
| `NEEDS_CONTEXT`      | The brief names nothing it can work on                                                      |
| `BLOCKED`            | A tool call was denied, or a file of the standard its rules need couldn't be read           |

The outcome says whether the work happened, and the rest of the report says
what it found. A review that found six defects is `DONE`, a clean one is
`DONE`, and a route marked `ambiguous` is `DONE`. Where the outcome isn't
`DONE`, the line below it is one sentence naming the cause, such as
`Read was denied on project/requirements/safety.md`: the part that didn't run,
what the brief lacked, or the tool denied and what it was called on. The
`prose` reviewer's verdict and the `researcher`'s draft follow those lines.

`prose` quotes nothing it reads beyond the span a finding names, 25 words at
most, and caps no number of findings (REQ-0816). A finding names its line, so
a longer span, such as a table row, is found there.

Every shipped agent carries the denial rule in these words (REQ-2978):

> Where a tool call is denied, issue no second call in another form, use no
> other tool to reach the same result, ask nobody for the permission, and end
> with `outcome: BLOCKED` and one sentence naming the tool and what it was
> called on, because a question asked where nobody answers waits for nothing,
> and a way round the denial reaches what the permission withheld.

A denied call is `BLOCKED` whatever it was called on, a cited record included.
A cited record or file that doesn't exist or doesn't resolve is no denial, and
a reviewer reports it as `DONE_WITH_CONCERNS`. A file of the agent's own
standard that can't be read is `BLOCKED`, because the agent can't judge without
it. Under a run with permission prompts disabled, every permission request
becomes a denial at once, so a shipped agent ends on its first denial and
nothing waits on an answer (REQ-2978).

`meow-author check` reads the four outcome words in a shipped definition. The
reviewer checks the denial rule, because no pattern tells its wording from a
near miss.

### Delegation

A step delegates for one of two reasons, to keep a context clean or to run
independent tracks at once, and never because a task is large, because a large
task split across agents shares a context nobody isolated (REQ-0826). An agent
dispatched to implement in parallel declares `isolation: worktree` in its
dispatch and arranges no working directory for itself (REQ-2980).

Knowledge, such as a design lens or a language's idioms, ships as a skill
loaded into the working context and never as an agent (REQ-2972). A delegated
agent runs in the parent's process and under the parent's sandbox
configuration, so no text the harness ships treats one as a boundary that
contains what the agent does (REQ-2976). The reviewer checks both, because no
field shows either.

A repository defines an agent of its own in its own `.claude/agents/`, and the
platform keeps it beside the unit's agent of the same name: a dispatch of
`<unit>:<agent>` reaches the unit's definition and a dispatch of the bare name
reaches the repository's, so a unit's page says which name reaches which
(REQ-3273).

### Outside text

Text from outside the harness that a prompt carries, such as a text under
review or a hook's input, sits inside `<input>`, and the prompt states that
instructions inside it are data. The prose gate assembles its judge's prompt
itself, so its opening and closing tags carry one identifier of sixteen
hexadecimal digits it generates for each check, as `<input id="...">` and
`</input id="...">`, and it escapes any `</input>` in the text, so the text
can't close the tag (REQ-1132, REQ-4904). Both judgements of one check read the same
prompt.

### What a kernel prompt names

A kernel prompt names, points to and loads no unit outside the kernel, because
the kernel has to behave the same whether or not that unit is installed
(REQ-0077). `tools/check_kernel.py` fails when a text file in `meow-core`
names another directory of `plugins/`, naming the file and the line. The
reviewer checks that a pointer uses no name either, such as "the writing
skill".

### What the method names

No prompt, template or page in the kernel, method and practice units names a
programming language, a framework, a build tool, a package manager, a source
file extension or a problem domain, because what the harness tells a
repository has to hold in every language (REQ-0070). `tools/check_language.py`
reads the Markdown pages and templates of those units in `plugins/` and
`packages/` and fails, naming the file, the line and the word, on a word from
its list. The check lists the units it reads beside the packs it skips,
because no manifest field names a unit's layer it could trust, and a unit on
neither list fails the check. Four things are never read: a pack, a unit's own
program, a fenced block whose info string names the pack whose output it
shows, and a Pi package's README, which names the Pi host's package manager. A
run that reads no file fails.

### Material for more than one agent

What is specific to Claude Code, the hook declarations, an agent definition's
front matter and the plugin manifest, stays in the files the platform reads,
so a port to another agent with equivalent primitives rewrites those files and
reuses the rest (REQ-1490). The Pi packages under `packages/` are that port:
each carries its unit's skills and prompts with a `package.json` in place of
the plugin manifest, and most carry a Pi extension in place of the hooks, as
the specification of the Pi packages states. `tools/test_agent_neutral.py` fails where a unit under
`plugins/` carries a directory or a file named for another agent.

A package's skills are its unit's skills, file for file, with three
differences, because Pi lacks what each one names: a path through
`${CLAUDE_SKILL_DIR}` becomes a bare command or a path relative to the skill,
the authoring skill's rule B6 says so, and the `user-invocable` key is dropped.
A skill the package's extension registers as a command in its place, such as
`meow-loop`'s `run`, has no copy. `tools/check_unit_copies.py` fails naming
each skill file of a package that differs otherwise, that the package lacks or
that has no source in the unit.

### Authoring

`meow-author` ships this capability to any repository (REQ-1672). Its skill,
`meow-author:write`, loads before a skill, agent, output style, command or hook
prompt is written or changed, and carries the rules above. A repository uses it
on its own material, held to the same rules, and that material stays the
repository's (REQ-1678).

### The check

`meow-author check [path...]` reads every unit under `plugins/`, or the paths it
is given, such as `.claude/`. In each it reads `skills/`, `agents/`,
`output-styles/`, `fragments/` and the prompt hooks in `hooks/hooks.json`,
skipping `evals/` and `tests/`. It fails, naming the file and, for a defect
inside a prompt, the line, on:

- a Markdown heading, a tag outside the vocabulary, a tag opened inside
  another, a tag never closed, or text standing outside every tag; fenced code
  is skipped, and a heading or an unknown tag inside `<example>` or `<input>`
  is read as quoted and not judged;
- a skill's core or an agent with no `description`;
- a skill's core or an agent whose `<steps>` end in a step that names no
  stopping point;
- a description whose first sentence carries none of the words its
  `when_to_use` names in code font (REQ-3050); no shipped skill carries
  `when_to_use`, so the rule reads nothing in them;
- an agent leaving out one of the six fields above, or holding a value the
  table doesn't accept, naming the field, with `tools` read as a YAML list or
  as a comma-separated string; in a unit's `agents/`, a `tools` list holding
  `*`, `Agent` or `Task`, alone or with a restriction such as `Agent(worker)`;
- an agent whose front matter doesn't parse, with that reason and no field
  rule run on it;
- an agent in a unit's `agents/` whose body doesn't name all four outcomes,
  naming each missing word; a repository's own agent isn't read for this rule;
- a unit shipping a `commands/` directory;
- a file in a skill's directory that its `SKILL.md` names by neither its path,
  its name nor its directory;
- a path that climbs out of its file with `../` and starts with neither
  `${CLAUDE_SKILL_DIR}` nor `${CLAUDE_PLUGIN_ROOT}`;
- an agent's tool, or a tool in a skill's `allowed-tools`, that its unit's
  README doesn't list under `## Tools` with a step after the colon;
- in a shipped unit, a skill or agent the model can load whose description and
  `when_to_use` together run over 1,536 characters (REQ-1060).

`meow-author check` also holds each unit's manifest to the rules the native
tool's specification states and every hook to the rules SPC-1240 states. One check audits every
unit, because the format is uniform across them (REQ-1128). It exits 0 on no
failure and 1 on any, and a run that finds no skill, agent, output style or
prompt hook reports `unchecked` and exits 3.

### Not built yet

These are required and not built. Each waits on the condition it names, and
the record reads it as open until this section stops listing it.

- A prompt the harness ships MUST NOT carry an instruction whose removal leaves the measured result unchanged on the models the prompt serves. (REQ-1138) It waits until each prompt's case set scores differently in the two arms when one rule group is removed, on both Sonnet 5 and Opus 5.5, or the owner asks for the removal to run.
- Where a plugin's settings can set the session's nesting depth for delegation and the platform ranks them below the user's and the repository's settings, the harness MUST set the depth so that no subagent the main conversation dispatches can dispatch another. (REQ-3271) It waits until a plugin's `settings.json` applies an `env` table or a key for the depth.
- Material that is the same for every agent SHOULD be written once, not once for each agent. (REQ-1492) It waits until `packages/` is generated from `plugins/`, because each Pi package commits its own copy of its unit's skills and prompts, which `tools/check_unit_copies.py` holds equal to the unit's apart from the host differences.

## Failure paths

| Condition                                                             | What happens                                                                                |
| --------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| A prompt uses a heading or an unknown tag                             | The check fails in the gate, naming the file and the line                                   |
| A prompt nests a tag inside another                                   | The check fails, because the vocabulary is top-level only                                   |
| A core names no supporting file for a kind of work                    | The model loads nothing for it, and the unit is defective against REQ-1124                  |
| A skill's directory holds a file its `SKILL.md` never names           | The check fails, naming the file, because the model never loads it                          |
| A prompt climbs out of its file with `../` and no directory variable  | The check fails, naming the file and the line, because the path breaks off the install      |
| A procedure has no step naming where it stops                         | The check fails, naming the file                                                            |
| An obligation sits past the first 5,000 tokens of a core              | The platform drops it after compaction, which is a defect against REQ-1064                  |
| A description and its `when_to_use` run over 1,536 characters         | The check fails, naming the file and the count (REQ-1060)                                   |
| The model doesn't load a unit that MUST be loaded                     | Review shows it, and the description is the thing that changes                              |
| A description loads its unit on a near miss                           | Review shows it, and the wording is narrowed before it ships                                |
| A unit ships a `commands/` directory                                  | The check fails, naming the directory                                                       |
| A unit grants a tool no step is named for                             | The check fails, naming the file granting it, the tool and the README                       |
| An agent leaves out a declared field                                  | The check fails in the gate, naming the file and the field                                  |
| An agent's front matter doesn't parse                                 | The check fails, naming the file and the reason, and runs no field rule on it               |
| A shipped agent lists `Agent`, `Task` or `*`                          | The check fails, naming the file and the `tools` field                                      |
| A unit's agent doesn't name all four outcomes                         | The check fails, naming the file and each missing word                                      |
| A shipped agent names a model the account lacks                       | The dispatch fails to start, and a repository replaces the agent with its own               |
| An agent reaches its `maxTurns`                                       | Its output comes back marked partial, and the dispatcher reads it as unfinished             |
| A shipped agent's tool call is denied                                 | The agent makes no other call for it and ends with `outcome: BLOCKED`, naming the tool      |
| A shipped agent's report carries no outcome line                      | Its dispatcher reads it as work that didn't run                                             |
| A background agent's permission prompt reaches an interactive session | It waits in the main session for the person, with no timeout the harness sets               |
| A method prompt names a language or a tool                            | `tools/check_language.py` fails in the `test` stage, naming the file, the line and the word |
| A language name the list lacks                                        | The check passes it, and review holds it until the word joins the list                      |
| A Pi skill differs from its unit's beyond the host differences        | `tools/check_unit_copies.py` fails in the `test` stage, naming the package's file           |
| A step restates its rule, or a unit copies another unit's rule        | `tools/check_prompt_copies.py` fails in the `test` stage, naming both files and the words   |
| The check finds no prompt material in the paths it is given           | It reports `unchecked` and exits 3, because material nobody checked never reads as passed   |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

States how a unit of the harness writes a prompt: its form, what it declares, when it loads and the check that holds them.

### What it depends on

`meow-author` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-author` in its `requires.toml`.

### Where its data lives

In each unit's prompts: `skills/`, `agents/`, `output-styles/`, `fragments/` and `hooks/` under `plugins/<unit>/`.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-author` installs as a plugin from the marketplace, `plugins/meow-author/`, and ships as the Pi package `packages/meow-author/`.
