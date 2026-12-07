---
artifact: requirements
topic: helpers
revised: 2026-12-01
---

# Helpers and the tools they wrap

## REQ-1170

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The harness MUST ship executable helpers as part of itself.

## REQ-1172

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST use a helper for every mechanical determination, such as a set difference, coverage, staleness, resolution, a count or a match, and leave only judgement to the model.

## REQ-1174

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A helper MUST report facts and leave their meaning to the model's judgement and a person's approval.

A helper that decides takes a judgement out of the place where it is reviewed.

## REQ-1176

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A helper MUST only make work cheaper, so that the work stays possible without it.

## REQ-1178

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A helper's output MUST be evidence: the command, its output and the tree revision.

## REQ-1180

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

Where a helper's answer contradicts what is otherwise visible, the harness MUST say so.

Amended by ADR-4990: splits out not deferring to the helper into REQ-2930.

## REQ-2930

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

Where a helper's answer contradicts what is otherwise visible, the harness MUST NOT defer to the helper.

## REQ-1182

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A helper MUST make exactly one determination.

## REQ-1184

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A helper's output MUST be structured and stable, so that a change to it is a change to a contract.

## REQ-1186

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1080

Helpers MUST be covered by the same verification stages as any other code the harness ships.

Amended by ADR-4990: calls the verification verbs stages, the term REQ-4200 requires.

## REQ-1190

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1080

Where a hook can run a helper before the model reads a command, the harness MUST run the helper from the hook and spend no turns computing its output.

Amended by ADR-4990: states as one MUST what it recommended with SHOULD, in the form SPC-1080 states.

## REQ-2590

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

The harness MUST record which search mode produced a result.

The modes answer different questions, and only some of them involve a model's judgement.

## REQ-2592

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

The harness MUST assert that something is absent only from a search that examines everything, and never from one that ranks.

A ranked miss says something about the ranking and nothing about the corpus.

## REQ-2594

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

Where a search returns fragments, the harness MUST cite the file and the section.

A boundary the tool guessed can fall between a claim and the qualification that limits it.

Amended by ADR-4990: splits out reading the surrounding text before quoting into REQ-2932.

## REQ-2932

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

Where a search returns fragments, the harness MUST read the text around a fragment before quoting it.

A boundary the tool guessed can fall between a claim and the qualification that limits it.

## REQ-2595

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

The harness MUST NOT report a count of hits as a count of places.

Fragments overlap, so one passage can be returned and counted twice.

## REQ-2596

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

The harness MUST treat a search index as a cache, refreshing it before a negative result is relied on.

Amended by ADR-4990: splits out resolving each hit back to its file before citing it into REQ-2934.

## REQ-2934

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1100

The harness MUST resolve each hit from a search index back to its file before citing it.

## REQ-2597

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1100

The harness MUST report a result from a local index as a fact about this machine, and never as a property of the project.

The index doesn't travel with the repository, so what it didn't find says nothing about another clone.

## REQ-2598

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1130

The harness MUST leave a packer's credential check enabled, and never pack under a repository setting that disables it.

The check is the only automatic protection between a repository's credentials and whoever receives the pack.

Amended by ADR-4990: splits out reporting a repository configured to disable the check into REQ-2936.

## REQ-2936

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1130

The harness MUST report a repository configured to disable a packer's credential check.

The check is the only automatic protection between a repository's credentials and whoever receives the pack.

## REQ-2600

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST treat a credential check as a filter and never as proof, so the prohibition on reading or transmitting secret material holds whatever the check reports.

The check matches patterns, and its own documentation promises no completeness.

## REQ-2602

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1130

Where a pack was produced in a mode that removes content, the harness MUST record the mode with every finding drawn from the pack.

A conclusion about behaviour can't come from a pack with the bodies removed, and where the boundary between kept and removed content sits changes between versions.

Amended by ADR-4990: splits out using such a pack only for questions about structure into REQ-2938.

## REQ-2938

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1130

Where a pack was produced in a mode that removes content, the harness MUST use the pack only for questions about structure.

A conclusion about behaviour can't come from a pack with the bodies removed.

## REQ-2604

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1130

The harness MUST check a pack's size against the budget it will be read under before sending it.

Amended by ADR-4990: splits out dividing a pack that would be truncated into REQ-3076.

## REQ-3076

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1130

The harness MUST divide a pack that would be truncated under the budget it will be read under before sending it.

## REQ-2606

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST write the exclusions it needs to a file only the harness reads, and never to a file the repository uses for another purpose.

## REQ-2607

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST disclose every exclusion with the pack it applies to.

A packed repository is a description, and a quiet omission makes the description wrong, not shorter.

## REQ-2608

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1060

Where a helper documents no machine-readable output, the harness MUST use the helper only to perform operations.

Amended by ADR-4990: splits out reading state from the tool that owns it into REQ-3078.

## REQ-3078

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1060

Where a helper documents no machine-readable output, the harness MUST read state from the documented output of the tool that owns that state.

## REQ-2610

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST NOT call a command that bundles several decisions the method reserves for itself, such as one that writes a message, commits, rebases and removes a working tree together.

## REQ-2612

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST NOT accept a commit message a tool generated.

A message here states why, and a generated one describes what.

## REQ-2614

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

Where signatures are required, the harness MUST NOT use a workflow that rebases automatically after signing.

A rebase after signing changes what was signed.

## REQ-2616

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1060

The harness MUST NOT cite a model-generated summary as evidence.

Amended by ADR-4990: splits out showing such a summary only where a person is reading a list into REQ-3082.

## REQ-3082

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1060

The harness MUST show a model-generated summary only where a person is reading a list.

## REQ-2618

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST NOT remove a working tree in the background.

A working tree that disappears while something is using it fails in a way that is hard to attribute.

## REQ-2620

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1060

Where the harness shares files between working trees, it MUST share only ignored build output, never tracked source.

Amended by ADR-4990: splits out reporting a filesystem that can't support the sharing into REQ-3088.

## REQ-3088

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1060

Where the harness shares files between working trees, it MUST report where the filesystem can't support the sharing.

## REQ-2840

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

Where the harness answers a symbol question through a language server, it MUST name the request that produced the answer, so the answer's provenance is visible.

## REQ-2842

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST check that a language server supports a feature before using it, reading the announced capabilities defensively.

The protocol states that not every server supports every feature, and it allows properties the reader doesn't know about.

## REQ-2844

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST prepare a rename through a language server before applying it, so an impossible rename is refused and never half applied.

## REQ-2846

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST keep three answer sources distinct, an answer from a language server, one from search because no server is available and one from search because the server lacks the capability, and never present a search result as a server's answer.

## REQ-2848

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST wait for a language server that is starting, and never treat it as absent.

Degrading at once degrades every time on a large project, which is where the server was worth having.
