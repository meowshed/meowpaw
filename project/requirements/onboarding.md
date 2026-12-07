---
artifact: requirements
topic: onboarding
revised: 2026-12-01
---

# Bringing an existing repository into the method

## REQ-1540

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090
- replaces: [REQ-1542]

The harness MUST be able to bring an existing repository into the method by reading its documentation, its existing harness and its code, and recovering from them the specification, the vision and the constitution.

## REQ-1544

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Onboarding MUST NOT invent a requirement or a decision.

Code shows what a system does, never what it must do or which alternatives lost.

## REQ-1546

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Onboarding MUST trace every recovered statement to the file it came from, and drop a statement it can't trace in place of softening it.

## REQ-1548

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Onboarding MUST give every recovered statement a confidence.

## REQ-1550

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Onboarding MUST deliver what it couldn't determine as a gap, and never omit it.

## REQ-1552

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Onboarding MUST read an existing harness as evidence before anything replaces it.

Its principles carry the defects that justify them, and nothing recoverable from code does.

## REQ-1554

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

Onboarding MUST report which stages resolve before anything else.

How a project is built and checked is computed from its files, not read from its documents.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-1556

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Onboarding MUST give every existing document exactly one outcome before the harness deletes it: migrated to a named artifact, cited as a source, superseded by a named artifact, or discarded with a recorded reason.

## REQ-1558

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Onboarding MUST stop at an approval, handing over the gap list and the outcome of every existing document.

## REQ-1560

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST be able to write a profile and a constitution into a repository that has neither.

## REQ-1561

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where a repository is inconsistent about a convention, the step that writes a profile MUST report the inconsistency without choosing one of the variants.

Choosing silently records a decision nobody took, and leaves the repository with a declared convention that half of it violates.

## REQ-1562

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The step that writes a profile MUST record the repository's existing layout and templates in place of imposing new ones.

## REQ-1563

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1090

The step that writes a profile MUST write only the files the harness owns, never creating a unit of work, running a stage, installing anything that changes what other tools do or editing a file the repository already keeps.

A person runs it to adopt the harness, not to start work, and a change to the repository's own files at that point is one nobody asked for and nobody reviewed.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-1564

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

The step that writes a profile MUST be re-runnable.

Amended by ADR-4990: splits out saying what changed on an overwrite into REQ-3234.

## REQ-3234

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

Whenever the step that writes a profile overwrites an existing profile, it MUST say what changed.

## REQ-3092

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Onboarding MUST report an observed convention as a frequency offered as a decision, never asserted as a rule.

What a repository does most often is evidence of a habit, which is a different claim from a rule somebody chose.

## REQ-3094

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Onboarding MUST NOT rewrite an existing file to match a convention the repository hasn't adopted.

## REQ-3096

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Onboarding MUST produce adoption as a sequence of steps that each leave the repository working, and not as a target state.

## REQ-3098

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST report coverage over an empty record as zero, and never as complete.

Nothing required and nothing missing look the same to a check and opposite to a reader.

## REQ-3110

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

Onboarding MUST recover as a draft requirement each obligation that the repository's documents, issues or pull requests state, citing the statement it came from.

A person wrote the obligation down, so recovering it records what somebody asked for, and code states no obligation.

Amended by ADR-4990: splits out recovering no requirement from code alone into REQ-3244.

## REQ-3244

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1090

Onboarding MUST NOT recover a requirement from code alone.

A person wrote the obligation down, so recovering it records what somebody asked for, and code states no obligation.

## REQ-3112

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Onboarding MUST recover as a draft decision each choice that a document, an issue or a pull request records together with the alternative it rejected, citing the discussion.

A pull request discussion that weighs options and merges one is the only place a rejected alternative survives, because code shows only the winner.

## REQ-3114

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Onboarding MUST write each recovered requirement and decision as a draft.

Approval makes a statement a requirement, and a person gives it, never the step that recovered the statement.

## REQ-3116

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Onboarding MUST migrate each record a repository keeps in a format of its own to the artifact kind that holds it.

A folder of decision records or a task list is the strongest evidence of what was decided, and left in its old format it is a second record.

## REQ-3118

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Once the onboarding report is approved, the harness MUST be able to remove each document the report marks migrated, superseded or discarded.

A document whose content now lives in an artifact, or which was discarded with a reason, leaves two sources of truth if it stays.

## REQ-3120

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Removing onboarded documents MUST keep each document the onboarding report marks as cited, because removing it breaks the citation.

## REQ-3122

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Removing onboarded documents MUST refuse to run while the onboarding report isn't approved.

A document is placed only when a person approves where it goes, and nothing is deleted before it is placed.

## REQ-3124

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Removing onboarded documents MUST refuse to remove a migrated or superseded document whose destination resolves to no artifact.

A document migrated to an artifact that doesn't exist was never migrated, and removing it loses its content.

## REQ-3126

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Removing onboarded documents MUST report the number of documents before and after, and each path it removed.

A document lost in a bulk change fails no other check, so the count is the only evidence that nothing else went.

## REQ-3128

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where no code host pack is installed, onboarding MUST report the code host's history as unread and name the pack that would read it.

History left unread otherwise reads as history that holds nothing.
