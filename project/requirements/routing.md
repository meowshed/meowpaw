---
artifact: requirements
topic: routing
revised: 2026-12-01
---

# Routing a change and reading the profile

## REQ-0330

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST classify a change before work on it starts.

## REQ-0332

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST report the class it chose for a change and the reason it chose it.

## REQ-0334

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The classification MUST include at least a class requiring no artifacts, a class requiring a reduced set and a class requiring the full method.

## REQ-0336

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A person MUST be able to override the classification in one instruction, in either direction.

## REQ-0338

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where the evidence is ambiguous, the classification MUST favour the more expensive route.

## REQ-0340

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where the harness classified a change on ambiguous evidence, it MUST say so.

## REQ-0342

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST classify a change on the request and the repository together, not on keywords in the request.

## REQ-0344

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The classification MUST be able to conclude that a request is several separate changes.

## REQ-0346

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The classification MUST NOT write an artifact.

## REQ-0384

- class: functional
- status: approved
- revised: 2026-12-19
- verification: behavioural
- elaborates: BUG-1910
- imposed: the owner's instruction of 2026-12-19 to guard no tool call for its route and to rely on the agent host's own guards

The harness MUST let a tool call run whether or not the turn carries a route report, and leave the call to the host's own permissions.

The route skill still asks for the report before any edit. A guard that read the transcript for the report refused correct work in BUG-1910, and the host already asks before a call its permissions don't allow.

## REQ-0366

- class: functional
- status: withdrawn
- revised: 2026-12-17
- verification: behavioural
- elaborates: RES-0374

Withdrawn by ADR-5100, which removes the route guard; REQ-0384 replaces it.

Before running a `Write`, `Edit`, `NotebookEdit` or `Bash` tool call in a session, the harness MUST refuse the call unless visible assistant text in the current turn already reports the route (`size`, `shape`, `reason`, `ambiguous` and `override words`).

## REQ-0376

- class: functional
- status: withdrawn
- revised: 2026-12-17
- verification: behavioural
- elaborates: RES-0374

Withdrawn by ADR-5100, which removes the route guard; REQ-0384 replaces it.

When the host supplies no conversation context to the route guard, the guard MUST abstain silently and keep prompts, transcripts and tool inputs out of files written to disk.

## REQ-0378

- class: functional
- status: withdrawn
- revised: 2026-12-17
- verification: behavioural
- elaborates: RES-0374

Withdrawn by ADR-5100, which removes the route guard; REQ-0384 replaces it.

The route guard MUST exempt explicit method or loop slash-command turns and active unattended loop runs, enforcing the same validation logic on both Claude Code and Pi.
