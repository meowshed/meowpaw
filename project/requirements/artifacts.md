---
artifact: requirements
topic: artifacts
revised: 2026-12-01
---

# What an artifact carries

## REQ-0510

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

Artifacts MUST live in the repository under version control.

The record has to travel with the code it describes, be readable at any
revision, and be reviewed as a change like any other.

## REQ-0514

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

Each artifact MUST carry machine-readable metadata, in the document itself,
declaring its kind, its status and the date it was last revised.

Staleness is then visible without reading the document, and a tool that infers
a kind from a path is wrong after the first reorganisation.

## REQ-0516

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

The harness MUST fix the meaning of each artifact kind.

A kind that means something different in each repository can't be checked by
anything the harness ships.

## REQ-0518

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

The harness MUST identify an artifact by its declared path and its own
metadata, and never by its file name.

## REQ-0519

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

The record's layout MUST divide artifacts by kind, and never by the unit of
work that produced them.

A directory named for the work that produced an artifact can't hold a living
document, because the document outlives the work and the folder makes it look
like part of it.

## REQ-0520

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

The repository MUST declare the location of each artifact kind.

Adoption then costs no file moves, so a repository with an existing layout
keeps it.

## REQ-0521

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The harness MUST read and write the record where the repository declares it
lives, in its own tree, in another repository or in a folder at a path
relative to its root that may lie outside it, and in its own tree where the
repository declares nothing.

A team whose specifications serve several code repositories keeps them in one
place, and a team whose code is public can keep its record apart. The path is
relative so that it names the same place on every machine that follows the
repository's checkout convention.

## REQ-0522

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

Every artifact tree MUST have an index listing what it contains and the status
of each entry.

## REQ-0523

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

A change that adds, moves or deletes a document MUST update the
documentation's index in the same change.

## REQ-0524

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

Checking the record MUST report an index entry with no file and a file with no
index entry.

## REQ-0525

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

The specification's index MUST list a document after everything it cites, so
that reading it in order never needs a forward reference.

The order carries the layering rule, and a violation shows by reading two
identifiers. It doesn't apply to an index over a record, which is ordered by
identifier.

## REQ-0526

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A template MUST ship with the unit that owns it.

## REQ-0527

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

Where the declared location of the record is under no version control, the
harness MUST report the record as local to this machine.

A record only one machine holds is an assertion to everyone else, because
nobody on another machine can fetch it or read its history.

## REQ-0528

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A file in the repository MUST be able to override a template, so a project
adapts the harness without forking it.

## REQ-0530

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A repository MUST be able to declare project-wide principles that outrank any
individual artifact.

## REQ-0532

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Every step MUST read the repository's declared principles before it produces
anything.

## REQ-0534

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

An artifact MUST open with a section that lets a reader stop, saying what it
covers and what it doesn't.

## REQ-0535

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090
- replaces: [REQ-0537]

A template section MUST accept an answer stating that there is nothing to say,
so that an empty section is stated and never padded.

## REQ-0540

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

An artifact that exists in one copy MUST be named and not numbered.

A number tells one of many apart; where there is one, it says nothing and
invites a second.

## REQ-0544

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Review MUST NOT produce an artifact in the repository.

Its findings belong in the review system where the change is reviewed, or
nowhere where the cycle is unattended.

## REQ-0548

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

An identifier MUST become permanent when something first cites it, so it can
be reallocated only while its artifact is a draft that nothing cites.

Amended by ADR-4990: rewords the statement, with no change to the obligation.

## REQ-0550

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

The harness MUST allocate identifiers in blocks per topic, with gaps, so a
later statement joins its neighbours and doesn't land at the end, away from
what it belongs with.

## REQ-0552

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A withdrawn statement MUST be collected where it doesn't interrupt the live
document.

Left in place, it is read as current by everyone who doesn't reach the line
that says otherwise.

## REQ-0554

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

Superseded material MUST be moved to a named frozen state that says it is
historical, or discarded with a recorded reason.

## REQ-0556

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A decision MUST record the alternatives that were available.

## REQ-0558

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A decision MUST record why each alternative lost.

## REQ-0560

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A decision MUST record what would reverse it, as a condition and not as an
opinion.

## REQ-0562

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A decision MUST record what it costs.

An alternative that costs nothing wasn't an alternative.

## REQ-0564

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where a question admits them, a research record or a decision MUST compare at
least three alternatives.

## REQ-0566

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

A decision MUST be argued against before it is recorded, with the strongest
objection stated in full and not summarised away.

## REQ-0568

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The harness MUST be able to record a generalisable insight apart from
decisions, requirements and history.

## REQ-0569

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

The title of a recorded insight MUST state its claim, and not its date or its
topic, because a list of titles is how an insight is retrieved.

## REQ-0570

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A recorded insight MUST NOT duplicate activity that the version control
history holds.

## REQ-0571

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A recorded insight MUST end with the pattern worth carrying, generalised past
the case that produced it.

## REQ-0572

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070
- replaces: [REQ-0577]

A recorded insight MUST be written only when something was learned, and never
because a schedule asks for one.

That nothing was learned is an ordinary outcome.

## REQ-0573

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1070
- replaces: [REQ-0590]

An artifact's metadata MUST be validated against its kind's schema, a status
outside its kind's vocabulary included, before anything relies on it.

A tool that reads an unvalidated field reports a fact it didn't check.

Amended by ADR-4990: merges REQ-0590, which restated the check for one field, the status.

## REQ-0574

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A recorded insight MUST carry evidence as a number, a measurement or a
reproducible observation.

## REQ-0575

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

The harness MUST generate an index from the tree, because an index kept by
hand is a second source that drifts.

## REQ-0576

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

Where hypotheses were refuted on the way to a conclusion, the record MUST list
them with why each looked correct.

## REQ-0578

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

Where work predicts a measurable outcome, the prediction MUST be recorded
before the work that tests it.

## REQ-0580

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A recorded insight MUST be retrieved on demand, and not loaded into context by
default.

## REQ-0582

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

A decided status MUST be stored, because it records an act someone took.

## REQ-0584

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100
- replaces: [REQ-0593]

An observed status MUST be derived from the tree, and never stored in an
artifact's metadata.

A stored copy is a second answer to a question the tree already answers, and
the stored one is the one that goes stale.

## REQ-0587

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070
- replaces: [REQ-0589]

Every kind that has decided statuses MUST take them from one vocabulary shared
by every such kind, with no word of its own for an act another kind already
names.

One act named by two words is two acts to every check and every reader.

## REQ-0588

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

Each kind of artifact MUST declare the statuses it may carry.

## REQ-0590

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

Checking the record MUST report a status outside its kind's vocabulary as a
defect in the artifact.

## REQ-0591

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

The observed statuses MUST come from one shared vocabulary.

## REQ-0592

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A living document MUST carry the status `live` and no other.

The value never changes, and that is the information it carries.

## REQ-0594

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A record at `status: done` MUST stay frozen under the rules that applied when
it was approved.

## REQ-0613

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

An update to a living document MUST remove what is no longer true as well as
add what is.

A living document that only grows becomes a superset of every state the
system has had, which is a change log with the wrong title.

## REQ-2668

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A decision record MUST keep withdrawn, rejected and superseded as three
distinct states.

One was taken back, one was never taken and one was replaced, and a reader
acts differently on each.

## REQ-2732

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1220

The constitution MUST NOT be the only carrier of a rule that must hold every
time, though it may name the check that carries the rule.

## REQ-2734

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1220

The constitution MUST target under about 200 lines.

Length reduces adherence and not only cost, so a longer constitution is obeyed
less.

## REQ-2736

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1220

Every rule in the constitution MUST be specific enough to verify, naming the
command, the path or the value and not the intention.

## REQ-2738

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1220

Two rules in the constitution that pull against each other MUST be merged into
one rule that states its exception.

Contradictory rules are resolved arbitrarily and silently, which makes the
behaviour unreproducible.

## REQ-2740

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1220

Initialisation MUST NOT copy the method into a repository's constitution,
which stays a document separate from the harness's, with a different author.

## REQ-2742

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1030

A rule the harness ships MUST NOT depend on being read last, because its
constitution is one of several loaded and isn't the last.

## REQ-2744

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1220
- replaces: [REQ-2745]

The constitution MUST carry only what is always relevant, can't be checked and
can't be derived, and so no procedure, language-specific material, explanation
of the method or anything the repository already shows.

Each of those can be loaded on demand or is visible in the tree, and the
constitution is paid for in every session.

Amended by ADR-4990: merges REQ-2745, which listed what this rule already excludes.

## REQ-2745

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1220

The constitution MUST NOT carry procedure, language-specific material, an
explanation of the method or anything the repository already shows.

Each of those can be loaded on demand or is visible in the tree, and the
constitution is paid for in every session.

## REQ-2746

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1220

A rule MUST be removed from the constitution when the failure it prevents
stops recurring.

A constitution that only accumulates is paid for in every session for good.

## REQ-2850

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1230

The vision MUST state its quality goals in priority order, with ties broken.

Saying which of two true things wins is the vision's one contribution to daily
work.

## REQ-2852

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1230

Every claim in the vision MUST be made falsifiable by a requirement, or be
removed.

## REQ-2854

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1230

The vision MUST name the risks that are live now.

A document listing only the destination is an advertisement and not a
briefing.

## REQ-2856

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1230

The vision MUST NOT carry a roadmap or dates, which in a living document are
wrong on a schedule.

## REQ-2857

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1230

The vision MUST NOT repeat a requirement.

Two copies drift, and the copy no check reads is the one people read.

## REQ-2858

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A specification document MUST state what the part is, what it is made of, how
it behaves, and what it offers and requires.

## REQ-2859

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A specification document MUST NOT state why any of it was chosen.

Why it was chosen belongs to the decision, and a copy in the specification
outlives the decision that changed it.

## REQ-2860

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A parent specification document MUST carry what is true of the whole and the
contract between its children.

## REQ-2861

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A parent specification document MUST NOT summarise a child.

A summary is a second copy that drifts, and the unchecked copy is the one
people read.

## REQ-2862

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A specification template MUST leave the order of its sections to the project,
because the trace and not the layout makes the specification correct.

## REQ-2864

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A research document MUST carry a method section stating what was read, what
was run, what was searched and what couldn't be obtained.

An absent source is invisible in every other section, and a method makes a
document about tools that move re-checkable later.

## REQ-2866

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A research document MUST open with what was found and not with what the
document is about, because that decides whether it is read.

## REQ-2868

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

Every source a research document lists MUST carry the date it was read.

## REQ-2869

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A fact that will change MUST carry its date where it is stated.

A reader meeting it in the middle of a document doesn't see the source list,
and a version number without a date is read as current.

## REQ-2870

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

An index over a record MUST be ordered by identifier, so a reader arriving
with a citation finds it at once.

## REQ-2871

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

An index MUST carry a view grouped by topic once its tree holds more than a
few dozen entries.

A hundred rows in identifier order is a list, and a reader arriving with a
subject and not an identifier needs a map.

## REQ-2872

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

An index row MUST carry what the document concluded, taken from the document's
own summary, and not what it is about.

A reader of an index is choosing between answers and not between subjects.

## REQ-2873

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1100

An index row MUST carry only a stored status.

A derived status copied into a row is wrong whenever the tree has moved and
the row hasn't.

## REQ-2874

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

A requirement MUST carry a rationale exactly where its obligation would
otherwise look arbitrary, and none where the text already carries its reason.

A rule without its reason is applied literally and wrongly, and naming a
document to read isn't a rationale.

## REQ-2876

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090
- replaces: [REQ-5526]

A requirement MUST name what it rests on: a research record, a specification,
or, where it is imposed from outside, what imposed it, such as a person's
instruction, apart from the research that noticed it.

A reset deletes the research the requirements elaborated, and the obligations
it keeps rest on the specifications and the owner.

Amended by ADR-4990: merges REQ-5526, which required every requirement to name its ground, of which an imposed one is a case.

## REQ-2878

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A requirement MUST NOT carry a priority, an owner or a difficulty.

They describe scheduling and not what must be true, and each goes stale
without the requirement changing.

## REQ-2880

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

The harness MUST check mechanically that a requirement carries one
obligation, stands alone without referring to a neighbour, and writes a
prohibition as a negated obligation and not as a negated requirement.

## REQ-2882

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A requirement verified by judgement MUST name whether an agent or a person
judges it.

## REQ-2884

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A decision MUST record, when it is made, how anyone will know it was realised.

The built work is checked against it, and an author who can't state it has
probably decided nothing checkable.

## REQ-2886

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A decision MUST state what it doesn't settle.

Decisions layer, so whether something was already settled is the commonest
question a reviewer asks.

## REQ-2888

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A decision's title MUST state the decision and not the topic, so a list of
decisions reads as a list of positions.

## REQ-2890

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

A draft decision that can't say what the system does after it that it didn't
do before MUST be merged with its neighbours, or split by capability and not
by component.

## REQ-2910

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A defect record MUST describe one defect, so that it can be closed.

## REQ-2912

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A defect record MUST state both what was expected and what happened.

## REQ-2914

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A defect record MUST give ordered steps from a stated starting state, or say
why the defect can't be reproduced and give its frequency.

## REQ-2916

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A defect record MUST state the environment and the versions exactly.

## REQ-2917

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A defect record MUST record the revision it was observed at.

A defect is evidence, and evidence names the revision it was collected at.

## REQ-2918

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A defect record MUST carry evidence.

## REQ-2919

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Evidence in a defect record MUST be sanitised.

A failing log is where a credential appears, so the ban on handling secret
material has to hold in the place it is most likely to be broken.

## REQ-2920

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A defect record MUST cite the requirement it violates, or say that none
exists.

The first makes the report a falsifiable claim with something to close
against, and the second makes it evidence that the requirements have a gap.

## REQ-2922

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A defect record MUST state why it carries the severity it does.

Severity is a property of the observation, and one stated without a reason is
renegotiated by whoever reads it next.

## REQ-2923

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A defect record MUST NOT record a priority.

Priority is a scheduling decision, taken elsewhere and against other work.

## REQ-2924

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A defect record MUST carry its triage decision, including a decision that it
wasn't a defect, so the same observation isn't reported again.
