---
artifact: requirements
topic: prose-and-comments
revised: 2026-12-01
---

# The writing standard and code comments

## REQ-0990

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1010
- replaces: [REQ-5000]

The harness MUST hold one writing standard on everything it produces, including artifacts, prompts, code comments, commit messages, review findings and its replies.

Amended by ADR-4990: merges REQ-5000, which held the prompts the authoring unit produces to the same standard, and names prompts in the list.

## REQ-0991

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

A sentence the harness writes MUST name the actor and use the verb.

A sentence with no actor hides who has to do the thing.

## REQ-0992

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1010

The writing standard MUST be available to the model before anything is written, not applied as an editing pass afterwards.

## REQ-0993

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010
- replaces: [REQ-3142]

Every document, a draft included, MUST name the reader it is written for.

The reader decides what can be assumed, and the same subject yields a tutorial for one reader and reference for another, so the kind of a document can't be decided until its reader is named.

## REQ-0994

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

Every rule the harness states MUST have a stated reason.

A rule without one is applied literally to cases its author didn't foresee.

## REQ-0995

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

The writing standard MUST be British English.

The model's own default is American, so this rule fails without a sign unless a review reads for it.

## REQ-0996

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

The harness MUST write in one language across a repository, declarable per repository.

## REQ-0997

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

A technical term MUST keep the spelling its own domain uses, even where that spelling differs from the standard.

Changing the spelling of a term of art renames the thing.

## REQ-0998

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

The writing standard MUST cover the shape of a document as well as its sentences: which sections each document type has, and in which order.

## REQ-0999

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

A quotation MUST keep the wording and the spelling its author used, and no check applies to it.

What the harness quotes is not what the harness wrote.

## REQ-1000

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1010
- replaces: [REQ-1002]

The writing standard MUST be replaceable per repository by a standard that replaces it whole and is never merged with the default.

Two standards disagreeing about voice produce text that follows neither.

## REQ-1008

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1120
- replaces: [REQ-1018]

The harness MUST give code the licence and copyright header the repository declares, in the declared form and never in a default form of its own.

## REQ-1010

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1130

Every publicly reachable declaration MUST carry documentation.

## REQ-1012

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010
- replaces: [REQ-1014]

The harness MUST NOT write a code comment, other than a licence header or the documentation of a publicly reachable declaration, unless the code can't be made to explain itself, so it never writes a comment restating what the code says.

## REQ-1013

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

Where a name can carry the meaning, the harness MUST improve the name in place of adding a comment, unless the name is an interface others depend on.

A comment carries the meaning of an interface's name, because the name can't change without breaking its callers.

## REQ-1015

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

Where a language runs the examples in its documentation, the harness MUST prefer an executable example.

An executable example is the only form of comment a check can fail.

## REQ-1016

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1120

The form of the licence header MUST be declarable per repository.

## REQ-1020

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1120

Where a repository declares licence headers, the harness MUST be able to apply them to documents as well as to code, by a means the document's format permits.

## REQ-1022

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1120

A licence declaration MUST carry both the copyright and the licence identifier.

One without the other is an incomplete statement.

## REQ-1024

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

The harness MUST NOT leave commented-out code.

## REQ-1026

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

The harness MUST NOT write a marker for later work without an issue or a record carrying that work.

## REQ-3182

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1010

The harness MUST check every text it produces against the writing standard before publishing it, and report what the check found in place of publishing.

Publishing covers a commit, an issue, a pull request body, a review comment and a release note. A defect found afterwards costs a record, an issue and a change to correct, where the same defect found first costs one edit.

## REQ-3183

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1010
- replaces: [REQ-3746]

Where the gate blocks a text, it MUST quote the span that breaks the rule, after a program has confirmed that the span occurs verbatim in the command as written, before the shell expands or unescapes it.

An author can fix or dispute a span they can find, but a block naming a span that isn't there can only be retried. The model that found a span can't be trusted to check it, because it has quoted lines the text didn't hold.

## REQ-3184

- class: functional
- status: approved
- revised: 2026-12-01
- verification: evaluation
- elaborates: SPC-1010

The writing standard MUST be held by a model reviewing the text line by line before it is published, reporting what it found and editing nothing without a word.

A pattern reads words and the standard is mostly about shape, so a check over words passes a document that opens every paragraph in bold and buries its point. A model reading line by line is the only reader available on every text the harness produces.

## REQ-3188

- class: functional
- status: approved
- revised: 2026-12-01
- verification: evaluation
- elaborates: SPC-1010

The writing standard MUST produce prose that carries its content in the fewest tokens that content allows, without losing any content to become shorter.

Every word is paid for when it is produced and again on every turn that carries it. What can go is a frame announcing a claim, a sentence restating its neighbour, a paragraph introducing the next one and a hedge with no doubt under it. What stays is a verb in a verification, a finding in a review, a question in a list of gaps and a hedge carrying real doubt. A change to the standard aimed at length is measured on cost and quality together, and a saving that lowers quality is reported as a loss.

## REQ-3740

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

The gate MUST settle each rule that names its defect as a phrase from a closed list, a construct of Markdown syntax or an argument of the publishing command with a program that makes no model call for it.

A program gives such a rule the same answer every time, and a model asked to judge one has named phrases the text didn't hold.

## REQ-3742

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1010

The gate MUST judge with a model only the rules of the writing standard its unit lists by name, in a list that changes only by a decision of its own.

A closed list tells an author what the gate can block on before it blocks, and a rule added without a decision widens the gate where nobody looked.

## REQ-3744

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1010

The gate MUST block on a judged finding only where two independent judgements of the same text name the same rule and the same span.

A span that is in the text can still be judged wrongly, and agreement between two judgements steadies a model's answer.

## REQ-3748

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1010

Where the judge can't be started, can't be reached, runs out of time or answers outside the schema the gate asks for, the gate MUST let the publish through with a report that the judged rules weren't checked.

A judgement that didn't happen is unresolved, never passed, so the gate says so. It doesn't block, because blocking every publish on a missing part teaches people to uninstall the gate.

## REQ-3750

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1010

The model call the gate makes MUST run with no hook, plugin, skill, MCP server, project instruction or tool loaded.

A judge that loads plugins loads the gate's own hook again, and one that loads the project's instructions takes them as its own. A judge reads a text and answers, so it needs no tool.

## REQ-3752

- class: functional
- status: approved
- revised: 2026-12-06
- verification: evaluation
- elaborates: SPC-1010

Before a release ships a judged rule, a run by hand MUST show the gate passing each of the four texts it once blocked wrongly, which its tests carry, in three runs of three, and blocking one text per judged rule that breaks it in three runs of three, with no run in CI.

The four texts are the cases the gate failed on, and a run in CI would call a model on every change, which the owner ruled out. Three runs show a frequent false block and not a rare one, so the result is a smoke check and is reported as one.

Amended by ADR-4990: names the four texts by where they live, because the defect record that held them is gone from the record.
