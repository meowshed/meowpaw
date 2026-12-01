---
artifact: requirements
topic: design-obligations
revised: 2026-12-01
---

# What a design must state

## REQ-1230

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A design MUST state its ergonomic cost: who does more work, what queue it creates, what it interrupts and what happens if nobody attends to it for a month.

## REQ-1231

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090
- replaces: [REQ-1233]

Each decision MUST leave the system working without anything not yet decided, so two choices that work only together are recorded as one decision.

## REQ-1232

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Anything that accumulates and then requires a person MUST have an automatic drain where draining is safe.

## REQ-1234

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Anything that accumulates MUST have a ceiling that reports once when exceeded.

## REQ-1235

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The design step MUST order its decisions as increments on a working whole, the smallest usable system first, so that stopping after any of them leaves something that works.

## REQ-1236

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A design that interrupts people MUST state its interruption budget.

## REQ-1237

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A decision MUST state what works once it is accepted and what doesn't work yet.

A reader can't otherwise tell an increment from a promise.

## REQ-1238

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A notification MUST fire once per condition and repeat only with new information.

## REQ-1239

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where a decision adds a capability, the system MUST go on working when that capability is absent.

The increment can then be removed by the same step that added it.

## REQ-1240

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A design MUST name every failure state the system can reach.

## REQ-1242

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Each named failure state MUST name its next step and exactly one audience.

## REQ-1244

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Where two failure states are deliberately indistinguishable, the design MUST say that it is deliberate.

## REQ-1246

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

Non-functional baselines such as latency, cost and size MUST live in one place per repository.

## REQ-1248

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A design that is looser than a baseline MUST justify it.

A design may be stricter than a baseline where it says so, and needs no justification for that.

## REQ-1250

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A stated baseline MUST carry the reason for its number.

A number without a reason is negotiated away.

## REQ-1252

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Exceeding a baseline MUST be recorded as a finding, never adopted as how the system behaves.

## REQ-1254

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A design with a security-relevant boundary MUST state what is protected and who it is defended against, ordered by likelihood of causing damage.

Ordering by severity spends the design's effort where the damage is imagined, not where it comes from.

## REQ-1256

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1090
- replaces: [REQ-2794]

Every surface a design adds MUST answer one question someone actually asked, and be named for that question and not for an entity.

A noun answers nothing in particular, so nobody can say whether a surface named for one is right.

## REQ-1258

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The data behind a surface MUST be named before its shape is chosen.

## REQ-2760

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A design MUST identify the person its work bottlenecks on and not require them in real time.

A system that waits on one person's attention stops when they are busy, which is most of the time.

## REQ-2762

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

A design MUST show that the system survives two weeks without the person it depends on, losing no data and leaving no queue that can't be recovered.

## REQ-2764

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

A design MUST NOT create a backlog whose likely end is being approved unread.

The record then claims a review that didn't happen, which is worse than the review being visibly outstanding.

## REQ-2766

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A design MUST NOT create an alert that can't be acted on.

An alert that will be ignored is a cost and not a safeguard, and it teaches the reader to ignore the others.

## REQ-2768

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A confirmation MUST echo what the system inferred, not what the person supplied.

Repeating their own words confirms nothing, and the inference is the part that can be wrong.

## REQ-2770

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The names for failure states MUST be shared across the whole system.

Two reports of one condition are then comparable.

## REQ-2772

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: agent
- elaborates: SPC-1090

A failure message MUST describe what the system couldn't do, not what the person did wrong.

Blame ends the investigation at the point where it should start.

## REQ-2796

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

Where the data behind a surface can't produce a number, the design MUST report it as unavailable and not promise it.

An interface promising an answer the system can't produce fails at the end of the work, not at the start.
