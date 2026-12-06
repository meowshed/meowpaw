---
artifact: requirements
topic: the-method
revised: 2026-12-01
---

# The method

## REQ-0192

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Each step of the method MUST be invocable on its own.

## REQ-0194

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Invoking one step MUST NOT perform a later one.

The gate between two steps is where a person reads what was produced, and a step that runs on leaves the next step's input unread.

## REQ-0196

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Each step MUST state which artifact it produced and where the next step picks up.

## REQ-0198

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A step whose input artifact is missing or unapproved MUST refuse to run.

## REQ-0200

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A step that refuses MUST say what is missing, without inventing it.

## REQ-0204

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The command that drives the chain MUST stop at every approval gate, exactly as the individual step would.

Driving the chain changes how many times a person types a command, and it doesn't change how many times a person decides.

## REQ-0206

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The command that drives the chain MUST be resumable: invoked again after an approval, it continues from the step after the one approved, without redoing what is already done.

## REQ-0208

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The command that drives the chain MUST report, at every stop, which step it reached, why it stopped and what the next invocation will do.

## REQ-0209

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Research MUST challenge the assumptions behind a question before it explores alternatives to it.

An assumption every option shares becomes invisible once the options are on the table, because nothing in the comparison between them surfaces it.

## REQ-0210

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Invoked again with no approval in between, the command that drives the chain MUST report that it is waiting, without repeating the step.

## REQ-0211

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

Before research repeats a claim that one tool's published comparison makes about a competing tool, it MUST check the claim against the competing tool itself.

A comparison page is a primary source about its own tool and an interested, possibly stale source about every other one, and one such claim was found contradicted by the rival's own repository.

Amended by ADR-4990: rewords the statement so the tool the claim is checked against is named once.

## REQ-0212

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090
- replaces: [REQ-0228, REQ-0240, REQ-3666]

The method MUST proceed through six named steps in this order: research, requirements, design, spec, implement, review.

The decision carries the plan, so no step sits between the specification and the work.

Amended by ADR-4990: merges REQ-3666, which stated the same order with implement and review added.

## REQ-0213

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A requirement MUST state exactly one obligation.

Where two obligations can be satisfied independently they are two requirements, so that one check can cite each and each can be withdrawn whole.

## REQ-0214

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A requirement resting on a claim MUST be traceable to where that claim was recorded.

## REQ-0215

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A requirement MUST state what must be true and not how to achieve it.

A requirement that names a mechanism has decided something the design hasn't yet decided.

## REQ-0216

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A research artifact MUST list its sources, each identified well enough that a reader can reach it: a link for anything published, and a path with a revision for anything in a repository.

## REQ-0219

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1070

A research artifact MUST end in a conclusions section.

Amended by ADR-4990: splits out building requirements from the conclusions alone into REQ-3528.

## REQ-3528

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1070

The requirements built from a research artifact MUST come from its conclusions section and not from its body.

## REQ-0221

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A conclusion MUST state what must now be true, not what was interesting.

A conclusion nothing can be required of is a summary.

## REQ-0222

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Research MUST state the case against the alternative it leads with.

## REQ-0223

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A research document MUST NOT cite a requirement.

Requirements are written from research and cite it, so a citation in the other direction makes the pair circular and ties a record of what was found to a statement that can be withdrawn.

## REQ-0225

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Research MUST support every conclusion with a finding recorded in the same document, and report a conclusion no finding supports as an opinion.

## REQ-0226

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A claim recalled and not read MUST be researched or dropped, and is never recorded as a finding.

## REQ-0227

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Research MUST read the primary source and not a description of it.

Secondary coverage lags, and the lag is largest where a project has changed.

## REQ-0229

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Research MUST trace a figure taken from a secondary source to the source it is attributed to, and record the figure as unverified where that source doesn't contain it.

## REQ-0230

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A design MUST be expressed as satisfying requirements named by identifier.

## REQ-0231

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The notation of a requirement MUST follow the shape of the obligation: plain prose with the modal keywords for a constraint that always holds, and a trigger-and-response form for behaviour that is conditional or unwanted.

## REQ-0232

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The design step MUST produce a decision record for each decision it makes.

A design that records no decision has decided nothing, and its reasoning is lost as soon as the document is superseded.

## REQ-0233

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A decision MAY address several requirements.

One decision about shape commonly settles a dozen obligations at once.

## REQ-0234

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

The record check MUST refuse a decision record that names no requirement it addresses.

A decision addressing no requirement is a preference.

## REQ-0235

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A requirement MAY be addressed by several decisions.

A requirement is often satisfied by a combination of choices, and a later decision may change how an earlier one satisfied it.

## REQ-0236

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The design step MUST state its non-goals.

## REQ-0242

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The specification MUST state what the system must do now, derived from the requirements in force and the decisions that shape them.

## REQ-0243

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where two decisions in force address the same requirement and contradict each other, the harness MUST report the contradiction without choosing between them.

Which of the two is stale is a judgement.

## REQ-0244

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

Every statement in the specification MUST trace to a requirement in force.

Amended by ADR-4990: splits out the specification stating every requirement in force into REQ-3530.

## REQ-3530

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

Every requirement in force MUST be stated by the specification.

## REQ-0245

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A user story MUST NOT stand in for a requirement.

A user story records why someone wants something, and a requirement records what the system must do.

## REQ-0246

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

Checking the record MUST report both directions of the trace between the specification and the requirements in force.

## REQ-0247

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1070

A decision record MUST carry its title, its status, the context, the decision and the consequences.

## REQ-0248

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The specification MUST be project-level and not owned by the record whose work changed it.

## REQ-0249

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The design step MUST close with a premortem: what would have gone wrong, written as though it already had.

## REQ-0250

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The specification MUST be divided by the system's own parts and not by how the system is distributed.

A project may be split into parts and still install as one thing.

## REQ-0251

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The harness MUST carry a fixed question set to fall back on when elicitation runs out of ideas.

An exhausted line of questioning then still has somewhere to go.

## REQ-0253

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A requirement MUST describe observable behaviour and not a product.

Observable behaviour is what lets work that isn't code pass through the same chain.

## REQ-0255

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Recurring work MUST be authorised once, by the record that establishes it, and needs no new record on each occurrence.

## REQ-0257

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Before an amendment blames an artifact, the harness MUST check the check itself.

A failing check may be wrong about what it measures.

## REQ-0259

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

An amendment MUST stop for approval as a change reviewable on its own, apart from the work that revealed the need for it.

## REQ-0267

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Implementation MUST read the record it implements and every requirement that record addresses in full, and not a summary of either.

## REQ-0268

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

An unknown MUST be recorded as an open question classified by what it blocks.

## REQ-0269

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

Implementation MUST halt when work it depends on has failed.

Amended by ADR-4990: splits out reporting without halting when work beside it fails into REQ-3532.

## REQ-3532

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

Where work running beside it has failed, implementation MUST report the failure and go on without halting.

## REQ-0270

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

An open question MUST NOT stop a step unless it blocks that step.

## REQ-0271

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The requirements step MUST choose a default for every question it didn't ask, so that no obligation is left unstated.

## REQ-0272

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Under the full method, the harness MUST NOT implement behaviour that no requirement describes.

## REQ-0273

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The requirements step MUST record each default it chose as a choice that was made.

An unrecorded default can't be told apart from a gap nobody noticed.

## REQ-0274

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

When implementation contradicts an approved requirement, the harness MUST stop, and doesn't proceed with code the requirement forbids.

## REQ-0276

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A contradiction between the implementation and an approved requirement MUST be routed through an explicit amendment stating the blast radius and the migration.

## REQ-0277

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

The record MUST be checked by the verification stages on every change.

The record's consistency is a property of the whole corpus, not of any one piece of work.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-0285

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The harness MUST derive the kind of a piece of work from the record that authorised it, and keeps no taxonomy of work types.

A maintained taxonomy is a boundary argument that never ends, and every type anyone proposed for it already routes through a decision or a defect.

## REQ-0298

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A record MUST NOT be reported as done while documentation its work invalidated is still published.

## REQ-0300

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Where documentation is deliberately not updated, the reason MUST be recorded.

## REQ-0305

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

A unit of work MUST mark any condition it adds to the repository's definition of done as an addition.

An unmarked addition can't be told apart from the shared definition, and the next piece of work copies it.

Amended by ADR-4990: splits out never removing a condition into REQ-3534.

## REQ-3534

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

A unit of work MUST NOT remove a condition from the repository's definition of done.

## REQ-0306

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Review MUST end in one verdict from a fixed set.

## REQ-0310

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

Review MUST NOT report what a check already settles, and spends its findings on what only a reader can see.

Checking the record and the stages run on every change, so attention spent there is attention not spent where nothing else looks.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-0311

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Review MUST read the difference against a recorded base, not against whatever the branch currently sits on.

## REQ-0312

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A review finding MUST name the input or condition that makes the code wrong, and anything that can't name one is asked as a question instead.

## REQ-0313

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Review MUST assess conformance to the requirements and the quality of the work as two separate judgements.

Work that conforms and is badly made is still wrong.

## REQ-0314

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Review MUST attempt to refute each finding before reporting it.

## REQ-0315

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Review MUST post its findings to the review system only when asked to, and otherwise reports them in place.

## REQ-0316

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Review MUST report a clean result as clean, in one sentence.

## REQ-0318

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Review MUST NOT manufacture findings when there are none.

## REQ-0320

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1090

Review MUST approve work that improves the state of the codebase, even where the work could be better.

No code is perfect, only better, and a reviewer that holds a change for polish teaches its author to stop reading reviews.

## REQ-0321

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A status report MUST lead with the pending approval where there is one.

The pending approval is the only thing that changes what the reader does next.

## REQ-0322

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A review MUST order its findings worst first.

Severity is what a reader needs before anything else.

## REQ-0324

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A review finding that is a preference and not a defect MUST be marked as a preference.

An unmarked preference is the commonest way a review loses its reader, because the author can't tell what must change from what the reviewer would have written.

## REQ-0326

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A passing set of checks MUST NOT be treated as a substitute for review.

Inspection finds defects for which no test can be written, starting with everything that is missing, and a check can't fail on the absence of something nobody specified.

## REQ-0329

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The method MUST stop at whether a decision was realised, and doesn't ask whether it was right.

Whether a decision was right is answered by its reversal condition on later evidence.

## REQ-0331

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A contract spanning several parts MUST have a specification document of its own, not be filed under one of the parts it spans.

## REQ-0333

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The specification MUST nest where a part has parts, described at both levels, neither flattened into one document nor scattered across many.

## REQ-0335

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A specification document MUST have exactly one subject a reader can name in a phrase.

## REQ-0337

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

A reader with a question about one subject MUST find the answer in one specification document, not assembled from several.

## REQ-0339

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

The specification MUST describe how the system is deployed only where deployment is the subject.

Amended by ADR-4990: splits out never organising by deployment into REQ-3536.

## REQ-3536

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

The specification MUST NOT use deployment as the key it is organised by.

## REQ-0341

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A specification document's identifier MUST be allocated to its subject and not to a package.

The identifier is permanent once cited, and the packaging isn't.

## REQ-0343

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The repository MUST declare what its parts are, so that the harness never assumes a part is a unit of installation.

Only the project knows what it is built from.

## REQ-1358

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A plan MUST mark a step that follows another only for convenience as not
blocking.

## REQ-2130

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A step of the chain MUST NOT require a practice command, so each practice
command stays optional to install.

## REQ-2131

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Elicitation MUST read what the repository already contains before it asks a
question, and ask only what that reading can't answer.

A question whose answer is in the repository spends the person's attention on
something the harness could have found, which is the cost that makes people
stop answering.

## REQ-2132

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Elicitation MUST present its result in sections and stop after each, because
a design presented whole is approved whole.

## REQ-2133

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1090

Elicitation MUST refine an idea by asking about it, never by assuming what
was meant.

A session that fills the gaps itself produces a plausible idea that isn't the
person's, and the person can't see the difference until the work is built.

## REQ-2134

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Elicitation MUST NOT write an artifact.

Its output feeds the requirements step or the design step, which are the
steps that write.

## REQ-2137

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A survey of options MUST drop an option that is better at nothing, because a
survey padded with weak options looks like diligence and manufactures
consent.

## REQ-2138

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A recommendation MUST carry the condition that would reverse it, or be
marked as a preference.

## REQ-2139

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The verdicts an assessment may reach MUST include abandoning the idea.

Where the only verdicts are proceed and clarify, an idea that shouldn't be
built is refined when it should be dropped.

## REQ-2140

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

The adversarial pass over a draft MUST run before implementation.

Amended by ADR-4990: splits out producing findings and not a rewrite into REQ-3538.

## REQ-3538

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

The adversarial pass over a draft MUST produce findings against the draft, never a rewrite of it.

## REQ-2142

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The model MUST be able to record an insight without a person's prompt,
because the party that did the work and holds the numbers is the one that
can recognise the insight.

## REQ-2630

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A step MUST bound the number of clarifying questions it asks, and declare the bound.

Without a bound the step trades the person's attention for its own certainty, which is the cost it exists to avoid.

## REQ-2632

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A step that validates its own output MUST cap the number of revision rounds, so that the loop ends by design and not by exhaustion.

## REQ-2638

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Where the system has an interface, the design MAY produce a contract and a rationale as separate artifacts.

A contract and a rationale are different kinds of document, read by different people.

## REQ-2640

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1090

Each option in a comparison MUST be stated in the terms its advocate would use.

A summary written by an option's opponent isn't that option, and comparing against it settles nothing.

## REQ-2642

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Each option in a comparison MUST name what it is genuinely better at.

That claim is the one a reader who knows the domain can falsify, and an option that can make no such claim is dropped.

## REQ-2644

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A comparison of alternatives, in research, in a decision or in a report of options, MUST include doing nothing and evaluate it.

The cost of a decision is only legible against the cost of not taking it.

## REQ-2648

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A comparison MUST end as decided, deferred or left to discretion, with a deferral naming what it waits on and discretion recorded as a result.

Recording discretion is what stops the same comparison being made again.

## REQ-2650

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A comparison MUST NOT record a decision, and only informs one.

## REQ-2652

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A critique of a draft MUST ask what the draft doesn't say, covering repetition, concurrency, a failure after a failure, empty and enormous input, unnamed failure states, assumed ordering, and the assumption the opposite decision would expose.

A question about a topic returns a topic, and a question about an unstated case returns a gap.

## REQ-2694

- class: functional
- status: approved
- revised: 2026-12-06
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

A rule that has to hold every time MUST be enforced by a check or a hook and not by a paragraph.

An instruction in context is usually followed, which is a different claim from always.

Amended by ADR-4990: splits out asking first whether a program could settle an instruction into REQ-3540.

## REQ-3540

- class: functional
- status: approved
- revised: 2026-12-06
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

The first question asked of any instruction MUST be whether a program could settle it.

An instruction in context is usually followed, which is a different claim from always.

## REQ-3100

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Where work is needed that nothing authorises, its record MUST be written first: a decision for new behaviour, a defect for a departure from what is already required.

## REQ-3102

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

The record's coverage check MUST be named and run, not implied by a section heading.

A heading asserts the check, and only running it performs one.

## REQ-3104

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Work found to be uncovered by a requirement MUST stop and return to the requirements step.

## REQ-3108

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A review finding MUST state its kind in its first clause.

The kind is what tells a security hole from a design objection when both are blocking.

## REQ-3172

- class: functional
- status: approved
- revised: 2026-12-06
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

An acceptance criterion MUST state something the project itself can bring about, so that where realising a decision depends on behaviour a third party controls, the criterion states what the project ships.

A criterion that asks a platform to behave is one the project can't satisfy by working harder, and a record held open by one reports nothing about the work it contains.

Amended by ADR-4990: splits out recording a third-party dependency as a risk into REQ-3542.

## REQ-3542

- class: functional
- status: approved
- revised: 2026-12-06
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

Where realising a decision depends on behaviour a third party controls, the decision MUST record that dependency as a risk.

## REQ-3202

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST provide one command that drives the whole chain, so that a record doesn't need one invocation for each of its steps.

## REQ-3203

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The instructions for each step of the method except review MUST name where the step's artifact lands, as a location or a path pattern under the record root `.meowpaw/profile.toml` resolves, or under `project/` where the profile declares none.

A step whose output lives only in a session can't be approved, cited or checked by the step after it. The obligation is on the instructions and not on the commit, because a static check can read what a step's instructions name and can't observe that a step committed anything. Review is the exception because it writes no artifact into the record.

## REQ-3216

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

An acceptance criterion no program can check MUST be named in its record as resting on judgement, with the reason, before the implementation starts.

Left unnamed, it reads as covered when nothing covers it.

## REQ-3526

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

The research step MUST dispatch the researcher as a subagent on the cheap model tier, haiku 5.5 on Claude Code and glm 5.3 flash on Pi, with the question and the sources the person named.

The researcher reads the primary sources and returns only the draft. On Pi a nested call reads nothing, so the session passes it the record template, the search results and the text of the sources it read.

Amended by ADR-4990: splits out writing the artifact itself into REQ-3544, running `paw check` on it into REQ-3546, and stopping at the gate into REQ-3548.

## REQ-3544

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

The research step MUST write the research artifact itself, from `paw template research` and the draft the researcher returns.

## REQ-3546

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

Once it has written the research artifact, the research step MUST run `paw check`.

## REQ-3548

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

Once it has run `paw check` on the research artifact, the research step MUST stop at the gate.
