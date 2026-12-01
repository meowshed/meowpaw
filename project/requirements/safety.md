---
artifact: requirements
topic: safety
revised: 2026-12-01
---

# Safety and hooks

## REQ-1420

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST require confirmation before an action that is hard to reverse or visible outside the repository.

## REQ-1422

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Confirmation for one hard-to-reverse or externally visible action MUST NOT carry over to another.

## REQ-1424

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The harness MUST NOT read, print or transmit a repository's secret material, or place it in an artifact.

## REQ-1426

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1010, SPC-1240

An automatic check the harness installs MUST fail with a diagnostic when its tool is absent, never skipping silently.

## REQ-1429

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

The harness MUST NOT modify a file outside the repository, except its own run state and the record at the location the repository declares.

The record is the project's own material wherever the repository keeps it, and every other file outside the repository belongs to somebody else.

## REQ-1430

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

The permissions the harness requests MUST be the narrowest that let its steps run.

## REQ-1432

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1030

Each permission the harness requests MUST be traceable to a step that needs it.

## REQ-2710

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1240

A rule that has to hold MUST be layered: a hook enforces it, the gate checks it and the instruction explains it.

## REQ-2712

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1240

A design MUST NOT be safe only because a hook blocks something.

Hooks don't run before a workspace is trusted, when they are disabled, or under a policy that permits only managed ones.

## REQ-2714

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1240

The harness MUST treat a hook's silence or crash as abstention, and only a hook that says explicitly that it blocks as a block.

## REQ-2716

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1240

A hook that blocks MUST do a constant, small amount of work, leaving an expensive check to run elsewhere while the hook denies by default.

A hook that times out doesn't block and the call proceeds, so enforcement fails open exactly when the machine is slow.

## REQ-2718

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1240

The harness MUST NOT rewrite a tool's input from a hook.

A hook denies with a reason instead, so the change is visible and is redone deliberately.

## REQ-2720

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1240

A hook the harness ships MUST NOT answer that a call is allowed.

An allow answer skips the permission flow for whatever matched, and that flow is the repository's decision.

## REQ-2722

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1240

A hook MUST ask a person through the platform's own way of asking, never by prompting, because it has no controlling terminal.

## REQ-2724

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1240

A hook MUST NOT log its input.

It inherits the session's environment, and its input can contain material the method forbids reading.

## REQ-2726

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1240

The hooks the harness installs MUST be few and declared, each explicable in one sentence.

Installing a hook asks a person to run code on every matching event.

## REQ-2727

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1240

A hook the harness installs MUST NOT reach the network.

It runs on every matching event under the session's own credentials, where nothing is waiting to notice what it sent.

## REQ-2728

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1240

The harness MUST advance its revision counter after a failed tool use as well as a successful one, because a command that failed can still have changed the tree.

## REQ-2730

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1240

A pending gate MUST be reported through an event whose output reaches the model, not by relying on a state file being read.

## REQ-2784

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A threat model MUST consider accident by a legitimate insider before external attackers.

The insider is the most probable adversary and calls for different protections, and a model that opens with attackers inventories imaginary adversaries and isn't read.

## REQ-2786

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A threat model MUST work through a published taxonomy, mapping each category to the control that answers it.

## REQ-2788

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A threat model MUST identify where data changes trust level, because that is where the interesting threats are.

## REQ-2790

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1080

A threat model MUST rank threats qualitatively from likelihood and impact, giving none a numeric score.

A number here is false precision that outlives the reasoning behind it.

## REQ-2792

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1080

The harness MUST treat itself as the most probable accident in its own threat model, because it acts on repositories it has just met.

## REQ-2798

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1240

A blocking hook that asks a judge MUST NOT fire its judge where the command it guards publishes no text, so its matchers stay limited to the command shapes that publish.
