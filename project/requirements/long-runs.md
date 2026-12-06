---
artifact: requirements
topic: long-runs
revised: 2026-12-01
---

# Long runs

## REQ-0870

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1201
- replaces: [REQ-3704, REQ-3724]

An unattended run MUST repeat iterations of `/meow-flow:run` until `paw status` reports no requirement and no defect open, where a postponed requirement doesn't count as open, or until it reaches its iteration ceiling or its time limit.

A postponed requirement waits on a stated condition, so counting it would keep a run going on work nobody may start. Both bounds are counted outside the model and mean the same in every session.

Amended by ADR-4990: merges REQ-3704 and REQ-3724, which stated this rule's completion condition and its bounds.

## REQ-0874

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

A run MUST NOT extend its own completion condition or its own bounds.

## REQ-0876

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1201

A run's bounds, such as the iteration ceiling and the time limit, MUST be enforced by the program that holds the loop, and never requested of the model.

Amended by ADR-4990: names the program that holds the loop, because inside the session no program invokes the model.

## REQ-0882

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1201

A run MUST carry its progress across iterations in a durable file and the record, and never in the conversation.

Inside one session the conversation grows and compaction summarises it, so the conversation is no record of what earlier iterations did.

## REQ-0884

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201
- replaces: [REQ-3706]

Whether a run has finished MUST be computed by a program from the record at the current tree revision, and never taken from a model's judgement.

A model that judges its own finish can end a run early or never.

## REQ-0886

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201
- replaces: [REQ-3710]

A run MUST end as stuck, naming the counts, after two consecutive iterations in which the tree is unchanged and no count of open requirements or open defects fell.

A run that retries forever on work it can't do spends its bounds and tells nobody. The run waits for two iterations because one iteration can rightly only read.

## REQ-0890

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

A person MUST be able to stop a run at any point.

## REQ-0892

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

A stopped run MUST leave the repository inspectable, with a log of what each iteration changed.

## REQ-0894

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1201

An unattended run MUST be startable only by a person, and never by the model on its own initiative.

## REQ-2654

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

Each iteration of a run MUST end in a recorded, consistent state.

That boundary is the only place where stopping costs nothing, so it decides whether the run can be stopped at all.

## REQ-2656

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

Cancelling a run MUST NOT revert what the run did.

Rolling back destroys the evidence of what happened, which is what somebody stopped the run to look at.

## REQ-2658

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

A run MUST record whether it finished, reached a bound, was stuck or was cancelled as distinct endings, recording for a cancellation who cancelled it and when.

## REQ-2660

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1201

The command that stops a run MUST NOT be available to the harness.

The person's ability to stop the run is the protection the run proceeds under.

## REQ-3700

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

A run MUST start, repeat and end inside the Claude Code session where a person starts it, with no command run outside that session.

A person who works in one session can then run the chain there without a second terminal, and a command Stop hook makes this possible, because a program decides whether the session's next turn starts.

## REQ-3702

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

Each iteration MUST receive the same frozen prompt and the path of the run's progress file from the program that holds the loop.

Inside one session no iteration starts from the same context, so the same stated input is what a program can still give every iteration.

## REQ-3704

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

A run MUST repeat iterations of `/meow-flow:run` until `paw status` reports no requirement and no defect open, where a postponed requirement doesn't count as open.

A postponed requirement waits on a stated condition, so counting it would keep a run going on work nobody may start.

## REQ-3712

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

A prompt a person sends while a run is active, other than the start command, MUST end the run as cancelled.

A Stop hook doesn't fire on an interrupt, so after `Esc` the run stays active and the hook would restart it at the end of the person's next turn. Ending the run on the next prompt keeps a person in control without a second command.

## REQ-3724

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

A run MUST end when it reaches the iteration ceiling or the time limit.

Both are counted outside the model and mean the same in every session.

## REQ-3726

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

A start command that omits the iteration ceiling or the time limit MUST run with that bound's default.

A person who types the bare command still gets a run held to a ceiling and a limit, and neither a refusal nor a run with no bound.

## REQ-3728

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

A run MUST state the bounds it runs under, defaults included, before its first iteration.

A default nobody was told is a bound nobody chose.

## REQ-3730

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

A start command that names `--tokens` MUST start the run with a notice that the bound no longer exists, and the notice is withdrawn in the release after the one that adds it.

A command typed from habit isn't refused over a bound nobody enforces.

## REQ-3732

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1201

A run MUST NOT end because of a count of tokens.

The only total a hook can make from the transcript counts each cache read again and begins with the session, not the run, so it once ended a run in its first iteration at 24.7 million tokens against a stated 10 million.
