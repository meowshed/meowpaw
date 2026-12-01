---
artifact: requirements
topic: architecture
revised: 2026-12-01
---

# The architecture description

## REQ-2250

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The harness MUST carry an architecture description organised by concern, whose
parts are the ones the repository declared for the specification.

The project then has one structure, where two would drift apart.

## REQ-2252

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The architecture description MUST answer a fixed set of questions and show
each question it leaves unanswered as unanswered.

A question that is absent can't be told from one that was answered elsewhere.

## REQ-2254

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

A design MUST frame every concern it identifies in at least one view, and
report each concern no view frames.

## REQ-2256

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

A description or a diagram MUST stay at one abstraction level and name it.

A reader can't tell which statements hold at which level once two are mixed,
for the same reason a document keeps to one kind.

## REQ-2258

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The architecture description MUST state the dependencies permitted between
parts.

A dependency that crosses a forbidden boundary is then a finding, where an
implied rule would make it a preference.

## REQ-2260

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The harness MUST check every architectural property a program can settle,
because a property left to periodic review erodes between reviews.

## REQ-2262

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The harness MUST assess every architectural property a program can't settle,
as a declared judgement.

Checking what can be checked is otherwise read as a licence to ignore the
rest, which is where a structure erodes.

## REQ-2264

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1090

The harness MUST NOT report a passing set of checks on individual properties
as an architectural pass, because a system can satisfy every one and fail in
combination.

## REQ-2266

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The implement step MUST be given the parts its work touches and the
dependencies it may use, so it doesn't infer the structure from the file tree.

## REQ-2268

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1090

The review step MUST be given the parts a change touches and the dependencies
it adds, because a structural regression doesn't show in a diff.
