---
artifact: requirements
topic: delegation
revised: 2026-12-01
---

# Delegation to subordinate agents

## REQ-0810

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST be able to delegate work to a subordinate agent whose context is built from the work's artifacts, and never from the conversation.

## REQ-0812

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A delegated brief MUST state, without reference to anything outside it, what to build, the constraints that bind it, the interfaces it touches and what it must report back.

## REQ-0814

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A brief MUST copy its constraints verbatim, and never summarise them.

## REQ-0816

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1030

A delegated result MUST be a short, structured report from a fixed set of outcomes, so that delegating doesn't refill the delegating context.

## REQ-0818

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Delegated work MUST be reviewed by a separate agent that didn't do the work, dispatched as its own agent and never as a fork of the conversation that produced the work.

A fork inherits that conversation, so it already knows whose work it is, which is the one thing a reviewer mustn't know.

## REQ-0819

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A delegation that reviews MUST be given a narrowed tool set, so a reviewer can't quietly become an implementer.

## REQ-0822

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Repair MUST stop after a finite number of rounds, and never retry findings past that bound.

## REQ-0823

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Findings left unresolved when repair reaches its bound MUST be recorded and handed to a person, and never dropped.

## REQ-0824

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where a delegated agent and its reviewer disagree, the disagreement MUST be resolved in a fresh context, and never inside the argument.

## REQ-0826

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1030
- replaces: [REQ-0828]

The harness MUST choose delegation only for context isolation or for independent tracks, and never because a task is large.

Amended by ADR-4990: merges REQ-0828, which named one reason this rule already excludes.

## REQ-0828

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1030

The harness MUST NOT choose delegation because a task is large.

## REQ-2972

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1030

Knowledge such as a design lens or a language's idioms MUST be injected into the working context, and never dispatched as a separate agent.

The knowledge is there to change how the work is done, and a separate agent would return a report and not apply it.

## REQ-2974

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1030

Every dispatched agent MUST declare a ceiling on its turns, enforced by the runner and never asked of the model.

## REQ-2976

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1030

The harness MUST NOT treat a delegated agent as an isolation boundary.

Subagents share the parent's sandbox configuration.

## REQ-2978

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1030

Where a dispatched agent's permission request would reach a session with no person in it, the dispatch MUST expect the denial, and never wait on an answer.

## REQ-2980

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1030

An agent dispatched to implement in parallel MUST declare working-tree isolation, and never arrange a working directory for itself.

## REQ-2982

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Whether a dispatched agent loads the project's instructions MUST be decided per agent, by whether the agent judges against the project's rules.

## REQ-2984

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

An agent with a narrow job MUST preload the units it needs, so the conversation that dispatched it doesn't pay for knowledge only the agent uses.

## REQ-2988

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A dispatch MUST state the model and the effort it asks for.

The same work costs differently depending on both.

## REQ-3270

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Every agent a unit of the harness ships, packs included, MUST declare a tool list that is present, holds no `*`, and names neither `Agent` nor its earlier name `Task`, alone or with a restriction such as `Agent(worker)`.

Nested delegation is where cost and incoherence grow without a matching gain, and a tool the agent doesn't hold is enforcement where an instruction is only context. A missing list and `*` both grant every tool, the platform most likely reads `Task` as `Agent`, a restricted entry still delegates, and a plugin can't set the session's nesting depth, so the delegation tool is withheld agent by agent. `disallowedTools` doesn't replace the list, because the loader is known to read it but not what it does at a dispatch. Two other paths to nested work lie outside this requirement and nothing enforces against them yet: a skill with `context: fork` run through the `Skill` tool, and a shell tool starting another model session.

## REQ-3271

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1030

Where a plugin's settings can set the session's nesting depth for delegation and the platform ranks them below the user's and the repository's settings, the harness MUST set the depth so that no subagent the main conversation dispatches can dispatch another.

A depth set in the user's or the repository's settings then wins over the harness's, because theirs is their choice. In Claude Code 2.1.280 the setting that gives that result is `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` set to `1`, and an agent the harness doesn't ship otherwise nests up to three levels by default. A plugin can't set the depth today, because a plugin's `settings.json` keeps only `agent` and `subagentStatusLine`, so until both conditions hold the check reports unresolved and never passed.

## REQ-3273

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

A page that ships an agent MUST state which name reaches the unit's definition and which name reaches a repository's own agent of the same name.

A reader who defines an agent of the same name, expecting it to replace the unit's, gets the unit's, because the platform keeps both.
