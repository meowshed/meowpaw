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

## REQ-0366

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: RES-0374

Before running a `Write`, `Edit`, `NotebookEdit` or `Bash` tool call in a session, the harness MUST refuse the call unless visible assistant text in the current turn already reports the route (`size`, `shape`, `reason`, `ambiguous` and `override words`).

## REQ-0376

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: RES-0374

When the host supplies no conversation context to the route guard, the guard MUST abstain silently and keep prompts, transcripts and tool inputs out of files written to disk.

## REQ-0378

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: RES-0374

The route guard MUST exempt explicit method or loop slash-command turns and active unattended loop runs, enforcing the same validation logic on both Claude Code and Pi.

## REQ-0380

- class: functional
- status: approved
- revised: 2026-12-19
- verification: behavioural
- elaborates: BUG-1910

When the route guard refuses a tool call, its refusal MUST state that only visible assistant text written in the current turn counts as the route report.

A model that reported the route in an earlier turn, or only in its thinking, reads a refusal that doesn't say this as a guard that can't see its report, and stops working.

## REQ-0382

- class: functional
- status: approved
- revised: 2026-12-19
- verification: behavioural
- elaborates: BUG-1910

The route skill and the route guard's refusal MUST name Read as the tool for reading before the route report, and name Grep and Glob only as tools a host may not offer.

A host can ship without Grep and Glob, and a model told to read only with tools it lacks can't gather the evidence its route needs.
