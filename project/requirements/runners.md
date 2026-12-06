---
artifact: requirements
topic: runners
revised: 2026-12-01
---

# Task runners

## REQ-2460

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

Where a runner emits a machine-readable list of its tasks, the harness MUST enumerate the tasks through that output and never by reading the runner's configuration files.

A configuration file isn't the whole task list: tasks defined as files, supplied by includes or merged from another directory appear only in what the runner itself reports.

## REQ-2462

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

The harness MUST parse a runner's enumeration defensively, reporting an unrecognised shape as unresolved and never as an empty task list.

None of these formats promises stability, one disclaims it, and an empty list reads as a repository that declares nothing.

## REQ-2464

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

The harness MUST report an enumerated task list as resolved, and never as declared.

Every runner of this kind merges configuration from parent directories, from the user's home or from a remote source.

## REQ-2465

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1140

The harness MUST name every task that comes from outside the repository.

A stage bound to such a task doesn't reproduce for anybody else.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2466

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

The harness MUST NOT grant trust to a repository's configuration.

Granting it lets code that arrived with a repository run in the user's environment, which is the owner's decision.

## REQ-2467

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

The harness MUST report an untrusted configuration as untrusted, and never as one that declares nothing.

The two look identical and mean opposite things.

## REQ-2468

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

Where a runner skips a task as fresh or already satisfied, the harness MUST report the task as skipped, never as passed, and never cite it as evidence.

The task didn't run, so there is nothing it can be evidence of.

## REQ-2470

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

Where a runner can skip work as up to date, the harness MUST report which freshness method decided it.

A timestamp comparison in a fresh checkout reports a property of the clone, not of the work.

## REQ-2472

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

Where enumerating a runner's tasks can execute the repository's code, the harness MUST prefer a static read for detection.

At least one runner updates the files it reads while it enumerates, and neither its dry run nor its question mode prevents that.

## REQ-2473

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

Where enumeration executed the repository's code, the harness MUST state that it did.

## REQ-2474

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1140

A stage MUST bind only to a task whose name matches exactly, and report unresolved otherwise.

Where enumeration is an approximation, a near-miss name is the likeliest wrong answer, and it quietly runs something else.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2476

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

Where a task declares required arguments, the harness MUST read them from the enumeration, and never discover them by invoking the task and failing.

## REQ-2478

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

The harness MUST NOT run a task marked as requiring confirmation on a route with no person.

The task's author asked for a person.

## REQ-2479

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1140

The harness MUST NOT bind a stage to a task its author marked private.

A private task is an implementation detail, and it changes without notice.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2480

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1150

Where a task is configured to ignore an error or to suppress its failure message, the harness MUST report that a stage bound to the task can't report the failure it was told to hide.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2482

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

Where a runner declares the toolchain versions a repository pins, the harness MUST report those versions, so the language packs don't detect what is already declared.

## REQ-2484

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1140

Scripts declared in a package manager's manifest MUST be read only by the language pack that owns the manifest, and never also as a runner's tasks.

One file with two readers gives two answers for the same stage and no rule for which wins.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2486

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1150

The harness MUST report an include that brings tasks from outside the repository before those tasks are used.

The include makes the project depend on a third party at the moment the stage runs.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2487

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1150

The harness MUST NOT author an include that brings tasks from outside the repository.

The include makes the project depend on a third party at the moment the stage runs.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2488

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

The harness MUST surface a warning that a remote source's checksum changed as a supply-chain event, and never as a difference in the work.

## REQ-2490

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1140

The harness MUST name the files and settings a runner loads the environment from, without reading their contents.

What a stage ran with is part of what it proves.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2492

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

The harness MUST NOT infer what a task does, or the order its steps run in, from the task's body or its declared dependencies.

A task body can be written in another language entirely, and at least one runner executes dependencies in parallel, with documentation saying they mustn't depend on one another.

## REQ-2494

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

Where a runner's task can be shadowed by a file of the same name, the harness MUST report a task that isn't protected against it as unreliable.

Such a task stops running the moment a file of that name exists, which is usually the first time it succeeds.

## REQ-2496

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1140

The harness MUST report the runner's version.

Amended by ADR-4990: splits out reporting a failure on a feature the installed version predates into REQ-2512.

## REQ-2512

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1140

The harness MUST report a failure on a feature the installed runner's version predates as an environment failure, never as a defect in the repository.

## REQ-2498

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

The harness MUST NOT attribute interleaved output or a summarising exit status to one task where the run was parallel without output synchronisation or continued past its first failure.

## REQ-2500

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1140

Where a configuration outside the repository replaces a task the repository declares, the harness MUST report the replacement.

At least one runner replaces a task silently, so the stage runs somebody else's task under the project's name.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2502

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

Where the harness changes a declared tool version, it MUST update the lock recording the resolved version in the same change.

Otherwise a fresh machine resolves a different version from the one that was tested.

## REQ-2504

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

The harness MUST NOT write an uncommitted configuration file that belongs to the user and not to the repository.

## REQ-2506

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

Where a runner disables the idiomatic version files a language otherwise uses, the harness MUST report such a file as possibly inert, and never as the version in force.

## REQ-2508

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1150

Where a task declares inputs it requires, the harness MUST check them before invoking the task, and report a missing one as a missing input, never as a failure of the code.

## REQ-2510

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1150

The harness MUST NOT treat a runner's output-masking feature as protection for secret material.

The runner's own documentation states that masking is no substitute for secret management.
