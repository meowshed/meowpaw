---
artifact: requirements
topic: unattended-runs
revised: 2026-12-01
---

# Unattended runs

## REQ-2370

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1200

Unattended approval MUST be a route the harness declares and records in the run's own report like any other classification, and never a mode it enters.

A person reading the result later can tell the gates a person passed from those the harness passed only if the route was recorded when it was taken.

## REQ-2372

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1200

An unattended run MUST NOT cross a gate beyond those fixed before it starts.

A run that widens its own authority removes the one limit a person was awake to set.

## REQ-2376

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1200

An unattended run MUST NOT merge to a protected branch unless the repository has explicitly opted in to that.

## REQ-2380

- class: functional
- status: approved
- revised: 2026-12-01
- verification: judgement
- verifier: person
- elaborates: SPC-1200

An approval the harness makes on its own behalf MUST be made against written principles, which are the constitution, the requirements in force and the record that authorised the work, and never on preference.

A judgement against a written standard is one a person can check afterwards, and a judgement on taste is one they can only accept or repeat.

## REQ-2382

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1200

An unattended run MUST find and fix its own faults in a pass separate from accepting the result.

Amended by ADR-4990: splits out that no findings is not acceptance into REQ-3734.

## REQ-3734

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1200

An unattended run MUST NOT take the absence of findings as acceptance of its result.

## REQ-2384

- class: functional
- status: approved
- revised: 2026-12-06
- verification: static
- elaborates: SPC-1200

Every artifact an unattended run approves MUST carry, in its pull request, an approval naming the harness and the run's id.

Without that the record can't tell a decision a person took from one the harness took, and the review afterwards depends on that difference.

Amended by ADR-4990: records the approval in the pull request with the run's id, as SPC-1200 states, and no longer asks for the time, which the code host keeps for the body or comment that carries it.

## REQ-2386

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1200

An unattended run MUST produce a list of what it couldn't do, built mechanically from the denials its own guards made and the gates it declined to cross.

Built mechanically, the list is complete. Left to the run to mention, it holds whatever the run remembered at the end.

Amended by ADR-4990: names the denials the harness's guards make, because the platform's own permission denials reach no hook a unit can register in every mode.

## REQ-2388

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1200

An unattended run MUST declare the permission posture it runs under, and never inherit whatever the session would default to.

## REQ-2390

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1200

Where no person is available, an unattended run MUST deny each call to a tool that requires a person, so the run decides the question itself.

A run that stalls waiting for an answer nobody will give spends its time doing nothing and reports nothing about why.

Amended by ADR-4990: says deny, because Claude Code removes a tool only through a deny rule in the person's own settings, which no unit writes.

## REQ-2396

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1200

An unattended run MUST have both filesystem and network isolation in force.

Without network isolation a compromised run sends keys out, and without filesystem isolation it writes its way to the network, so either one alone leaves the other path open.

## REQ-2398

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1200

The hosts an unattended run can reach MUST be listed one by one, and never allowed by a broad pattern.

The proxy decides from the hostname the client supplies and doesn't decrypt the connection, so a broad allowance is a path for sending data out.

## REQ-2400

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1200

Credentials MUST be removed from the environment of everything an unattended run executes.

A child process inherits the environment by default, and nobody is watching to enforce the prohibition on reading secret material.

## REQ-2402

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1200

An unattended run MUST NOT take instructions from external material it didn't fetch as a declared source.

A hostile instruction read with no person present isn't one turn away from a person noticing it.

## REQ-2404

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1200

The design of an unattended run MUST NOT treat sandboxing as a complete isolation boundary.

The sandbox's own documentation states that it reduces risk without being one, and a design that assumes otherwise has no second layer when it is wrong.

## REQ-2406

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1200

An unattended run MUST NOT amend an approved requirement or withdraw an approved decision unless the repository has declared that its unattended runs may.

Amending an approved record is the gate a loop is most tempted to cross, so it stays closed until the repository opens it.

## REQ-3714

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1200

An unattended run MUST decide each approval gate and each clarifying question itself, against the written principles, without asking the person anything.

A run that stops for a person isn't unattended, so the person reads the run's report afterwards in place of answering during it.

## REQ-3716

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1200

An unattended run MUST push its branch, open its pull request, merge it once its checks pass and run the declared release command, each on its own decision.

Amended by ADR-4990: splits out listing each of these actions in the report into REQ-3736.

## REQ-3736

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1200

An unattended run MUST list in its report, as a harness decision, each push, pull request, merge and release command it ran on its own decision.

Listing each action lets the person audit afterwards what nobody approved at the time.

## REQ-3718

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1200

An unattended run MUST keep every prohibition the constitution states, including that it merges only after the gate has passed.

A prohibition is a rule and not a question to a person, so taking the person out of the run doesn't lift it: the run still never touches secret material, never credits an AI, never commits to the trunk directly and never merges past a failing gate.

## REQ-3720

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1200

Where `paw status` has no line beginning `next:` and no decision names the open requirements, an unattended run MUST choose the next block of them itself, one topic with neighbouring identifiers that skips postponed requirements and those an approved decision addresses.

Where the block contradicts a record in force, the run writes the decision that amends that record and builds on it, because a run that leaves the contradiction for a person waits for someone who isn't there.

Amended by ADR-4990: splits out marking the choice in the report into REQ-3738.

## REQ-3738

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1200

Where an unattended run chooses the next block of open requirements itself, it MUST mark the choice in its report as a harness decision.

## REQ-3722

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1200

An unattended run MUST release only with the release command the profile declares, and report the release as unresolved where the profile declares none.

A guessed release command publishes something nobody chose to publish, and a published release can't be taken back.
