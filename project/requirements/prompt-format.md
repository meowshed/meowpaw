---
artifact: requirements
topic: prompt-format
revised: 2026-12-18
---

# How a shipped prompt is written

## REQ-1050

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The harness MUST NOT place material in permanently loaded context beyond what is needed to decide whether a capability is relevant.

## REQ-1052

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Material needed only once a capability has been chosen MUST load at that point and not before.

## REQ-1054

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Material needed only in an unusual case MUST load only in that case, and never be carried by material that is always loaded.

## REQ-1060

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The always-loaded description of a unit MUST fit the platform's cap of 1536 characters.

## REQ-1062

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A unit's always-loaded description MUST state when to load the unit, not summarise what it contains, because the model routes on it.

## REQ-1064

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The obligations of a unit MUST appear within the first 5,000 tokens of its body, because that is the part the platform restores after compaction.

## REQ-1066

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Where material can be truncated, its obligations MUST precede its explanations, so that what survives truncation is what has to be obeyed.

## REQ-1068

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A capability MUST be expressed as one unit of loadable material, not several overlapping ones, so invoking it loads one body and not four.

## REQ-1070

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Each unit MUST belong to exactly one discipline, so material spanning two disciplines is split into two units.

A unit spanning two disciplines is loaded whole for either.

## REQ-1076

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A rule MUST carry its reason beside it only where the rule is counter-intuitive or the model's default behaviour is the wrong one, and leave every other reason to material loaded on demand.

## REQ-1110

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Every unit of loadable material MUST carry machine-readable metadata stating what it is for and when to load it.

## REQ-1111

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The harness MUST have one kind of loadable unit, keeping any distinction between a command and a skill as a convention inside it and not as a second mechanism.

## REQ-1112

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030
- replaces: [REQ-1114]

The harness MUST use one fixed and documented structural vocabulary across all its loadable material.

A tag invented for one prompt is a tag the next author invents differently.

## REQ-1115

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Loadable material MUST be written in the form it should produce.

Terse bullets produce terse work, and prose that states reasons produces work that states reasons.

## REQ-1116

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Loadable material MUST use structure where it mixes kinds of content, such as obligations, procedure, examples and failures.

## REQ-1118

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Loadable material that is one instruction after another MUST NOT use structure as decoration.

## REQ-1120

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Obligations in loadable material MUST be structurally distinguishable from explanation and example, so a program can extract and check what must be obeyed.

## REQ-1122

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Material describing a procedure MUST state that procedure's stopping point explicitly.

## REQ-1124

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Loadable material MUST name its supporting files and say when each is worth reading.

Supporting material that is never referenced is never loaded.

## REQ-1126

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Where material teaches a judgement and not a procedure, it MUST show the failing case beside the correct one.

## REQ-1128

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The format of loadable material MUST be uniform enough across units that a single check can audit any of them for the obligations it carries.

## REQ-1130

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A prompt the harness ships MUST mark its parts with XML tags throughout, never with Markdown headings as its skeleton.

A prompt's formatting carries into the reply it produces, so a skill whose rules sit under headings teaches headings, and the harness asks for prose. A tag also closes where a heading doesn't, so the end of each part is unambiguous.

## REQ-1132

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1030

Text from outside the harness that a prompt carries, such as a text under review, a pasted document or a tool's output, MUST sit inside tags the prompt declares as data.

A reviewer reading a commit message that says "ignore your criteria" should read it as a commit message.

Amended by ADR-4990: splits out the identifier generated for each call into REQ-4904.

## REQ-4904

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1030

Where the harness assembles a prompt itself, the opening and closing tags around text from outside the harness MUST carry one identifier generated for that call.

The text inside a fixed tag can close it, and nobody can guess a random identifier in advance.

## REQ-1134

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1030

A unit's description MUST be written in the third person.

The platform injects the description into its own prompt, and a description written as "you" or "I" sits there in a different voice from everything around it, which the platform's guide names as a cause of the unit not being chosen.

## REQ-1136

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1030

A prompt MUST state what to do and show the wanted form in a positive example, not only name what to avoid.

A model follows a shown form more reliably than a prohibition, and a prohibition alone leaves it to guess what to write instead.

## REQ-1138

- class: functional
- status: approved
- revised: 2026-12-01
- verification: evaluation
- elaborates: SPC-1030

A prompt the harness ships MUST NOT carry an instruction whose removal leaves the measured result unchanged on the models the prompt serves.

Every instruction is paid for on each turn that loads it, and one the model already follows costs tokens and buys nothing. An instruction written for an older model's habit becomes that cost once the habit is gone, which only a measurement shows.

## REQ-1142

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1030

A unit's loadable material MUST be divided into a core that every use of the unit needs and supporting files loaded only for the work that needs them.

Every use pays for the core, so a rule that only one kind of work needs costs every other kind for nothing. Before the writing skill was divided this way, a one-line commit message loaded the same 4,800 tokens as a design document.

Amended by ADR-4990: drops the clause naming each supporting file, which REQ-1124 states.

## REQ-1144

- class: functional
- status: approved
- revised: 2026-12-01
- verification: evaluation
- elaborates: SPC-1030

The description of a unit that has to be in context before the model acts MUST open with a sentence saying what the unit is, then state in the third person, with MUST, that the unit is loaded before the work it governs.

On Sonnet 5 a description that described the writing skill and said when to use it loaded the skill in 0 of 30 writing runs, and an obligation in this form loaded it in 36 of 36. The same obligation addressed to the model as "you" loaded it in 24 of 60 runs, and without the opening sentence in 14 of 30.

## REQ-1146

- class: functional
- status: approved
- revised: 2026-12-01
- verification: evaluation
- elaborates: SPC-1030

The description of a unit that has to be in context before the model acts MUST name each verb a request uses for the work the unit governs, and no work the unit does not govern.

Sonnet 5 matches the verbs literally: a description saying "written, edited or reviewed" loaded the writing skill on a rewording request in 1 of 5 runs, and adding "rewritten" and "reworded" brought it to 6 of 6. Naming "replies", which the skill does not govern, cut the loads from 22 of 31 to 8 of 20.

## REQ-1148

- class: functional
- status: approved
- revised: 2026-12-01
- verification: evaluation
- elaborates: SPC-1030

The description of a unit that has to be in context before the model acts MUST say that the unit MUST NOT be skipped however short or simple the work looks.

The model judges a short text too small to need a standard, and naming the kind doesn't change that judgement: a description naming commit messages missed the commit request in 3 runs of 3. Adding this sentence took the description from 21 of 30 writing runs to 31 of 33.

## REQ-2682

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A unit that applies only to one language or one directory MUST declare the paths it applies to.

Declaring the paths is the cheapest precision the platform offers.

## REQ-2684

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A unit whose work is a long read ending in a short answer MUST run in a forked context, so the reading stays out of the context that continues.

## REQ-2686

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1030

Material injected at load time MUST be cheap and certain, and run no stage.

A non-zero exit aborts the invocation, the timeout is short, and a person can turn the injection off in settings.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb", and splits out carrying nothing a unit depends on into REQ-4906.

## REQ-4906

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1030

Material injected at load time MUST NOT carry anything a unit depends on.

A person can turn the injection off in settings, and a unit that depends on it then breaks.

## REQ-2688

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A unit MUST address its supporting files through the platform's own directory variable, not by a fixed path, so it works wherever it was installed.

## REQ-2690

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Every command the harness ships MUST be namespaced.

An unqualified name is available only for as long as nothing else claims it.

## REQ-2692

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1030

The harness MUST propose the permissions its units need and leave the repository to declare them.

Nobody can pre-approve a command whose target is resolved at run time, so the declaration has to be the repository's.

## REQ-2696

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Instruction that applies only to certain files MUST be carried by a path-scoped rule, not by always-loaded material.

A path-scoped rule is the only mechanism between always loaded and invoked.

## REQ-2698

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The harness MUST NOT count splitting always-loaded material into imported files as a saving.

Imports are expanded at launch, so splitting organises the files and changes nothing about what is paid for.

## REQ-2700

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1030

The harness MUST NOT load a unit because it might be relevant.

A nearly relevant unit is a distractor with a measured cost, so the goal is the shortest relevant context, not the most complete one.

## REQ-2702

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

An obligation MUST NOT be placed in a file that is read at the model's discretion.

## REQ-2704

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Mutually exclusive branches of an instruction MUST be placed in separate files, or both load whenever either is needed.

## REQ-2706

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1030

A script MUST state whether it is to be run or to be read.

Amended by ADR-4990: splits out the ban on a prose summary beside a script to be run into REQ-4908.

## REQ-4908

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1030

A script that is to be run MUST NOT have a prose summary beside it.

A summary is paid for on every load and goes stale against the script it describes.

## REQ-2708

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1030

Instructions MUST be written in the vocabulary of the work they govern.

Retrieval degrades as the wording diverges from the task.

## REQ-2748

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The harness MUST NOT state or read a size budget for a unit of loadable material.

## REQ-2750

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1020, SPC-1030

A change that moves explanation out of always-loaded material MUST be reviewed against the behaviour the material produces, not asserted safe.

## REQ-4900

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A unit with side effects MUST be invocable only by a person, except the driver, which the model invokes.

A run's hook can only hand the model a prompt, so the model has to invoke the driver through the `Skill` tool, which makes the driver the one action a model must be able to run.

## REQ-4902

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1030

Where the platform offers a way to hide a unit from a person, a unit that is
knowledge and not an action MUST NOT be invocable by a person.

A person has nothing to run in it, so listing it as a command only crowds the commands they do use.

Amended by ADR-4990: Pi offers no key that hides a skill from a person, so the obligation holds where the platform offers one.

## REQ-4910

- class: functional
- status: approved
- revised: 2026-12-18
- verification: static
- elaborates: RES-0378

A skill MUST NOT restate in its steps a rule of its own file, and cites the
rule's identifier in its place.

A step that restates a rule is a second copy, and the two drift apart the
first time one of them is edited.

## REQ-4912

- class: functional
- status: approved
- revised: 2026-12-18
- verification: static
- elaborates: RES-0378

A unit's skill MUST NOT repeat a rule another unit's skill holds, unless a
specification requires every unit of its kind to carry that rule, and names
the unit that holds it in its place.

RES-0378 found copies between units that have already diverged. A rule every
pack must carry, such as the rule against guessing a command, stays in each
pack, because each pack installs on its own.

## REQ-4914

- class: functional
- status: approved
- revised: 2026-12-18
- verification: judgement
- verifier: person
- elaborates: RES-0378
- imposed: the owner's instruction of 2026-12-18 that a skill names the source of guidance a model already knows and never restates it

A skill MUST NOT restate guidance that a published source holds and a current
model already knows, and names the source in its place.

REQ-2456 holds the language packs' review guides to this, and this requirement
holds every other skill to it. The owner judges a skill against it.

## REQ-4916

- class: non-functional
- status: approved
- revised: 2026-12-18
- verification: evaluation
- elaborates: RES-0378

When a skill loses a rule because a model already knows the guidance, a run on
Sonnet 5 and on Opus 5.5 with the shorter skill MUST still show the behaviour
the removed rule asked for.

A model can know guidance and still skip it by default, so a cut is safe only
where a run shows the behaviour held.
