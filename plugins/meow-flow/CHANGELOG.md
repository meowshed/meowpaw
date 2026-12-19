# meow-flow

## 0.57.0

- Removes the `route-guard` and `route-prompt` hooks on Claude Code, Pi and Antigravity: a tool call no longer waits for a route report, and the route skill alone asks for it.
- The method's steps and the route and onboard skills cite the rules they apply by identifier, where they restated them.
- The specification template gains a `### Not built yet` clause.

## 0.56.0

- Adds optional language-neutral `tests` links on requirements, verified by `paw check` (`tests-exist`), allowed on approved requirements by `paw check frozen`, and displayed in `paw show`, `paw status` and `paw dash requirements`.
- Computes record indexes on demand through `paw index` instead of committing generated `README.md` index files.
- Adds live terminal views through `paw dash attention`, `paw dash chain` and `paw dash requirements`.
- Allows declaring each record kind's use and directories individually under `[record.<kind>]`, and lets `/meow-flow:reset` run without an authorising decision and clean up `reset.md` once merged.
- Hardens the route guard, launcher cache resolution, and Pi and Antigravity parity.

## 0.55.1

- A research record is indexed by `research/README.md`, so the first research written after a reset has an index to join (BUG-1780).

## 0.55.0

- Requirements live one file per topic, `requirements/<topic>.md`, one section each, and `paw` reads, resolves, freezes and indexes each section on its own.
- `paw upgrade --write` moves requirements held one to a file into their topic files. Run it, then `paw index requirement --write`, because the requirement index is now a list by topic.
- `paw reset` and `/meow-flow:reset` reset a record to its specifications, consolidated requirements and open defects under an approved decision, with every deleted artifact given an outcome in `reset.md`.
- A requirement needs no decision: where none names it, its state comes from the specifications, and a specification lists what isn't built under `Not built yet`. A draft requirement names its ground, `elaborates` or `imposed`.
- `paw check frozen` reports an approved record deleted since its base unless a decision or the reset's mapping names it, and `paw new` never issues a number git has seen on any branch.

## 0.54.1

- Its launcher runs the build beside it in a checkout. An installed unit resolves its binary as before.

## 0.54.0

- The method has six steps, research, requirements, design, spec, implement and review: a decision or a defect is one issue and one pull request, and carries a `## Plan`. Epics and tasks are retired, and `paw` reads them only from `archive/`.
- `/meow-flow:upgrade` and `paw upgrade` move a repository to this form, archiving epics and tasks, storing `done` on finished records and adding open tasks to their record's plan.
- `paw done`, `paw brief` and `paw ready implement` take a decision or a defect, and a defect can store `done`.
- This release retires epics and tasks. Before using it, run `paw upgrade` to preview and `paw upgrade --write` on a branch: `paw` refuses a record holding `tasks/` or `epics/` until then.

## 0.53.1

- Its launcher runs the shared executable, which now carries `serde_json` 1.0.154 and `sha2` 0.11.1; the unit itself is unchanged.

## 0.53.0

- Every unit's `requires.toml` now states its layer, the units it needs and, in a pack, the range of `meow-core` versions it works with, and the check fails a unit missing one.
- Its launcher stops on a Claude Code older than the version its `requires.toml` names, printing both versions.
- The method runs each push, merge, release, issue write and governance change as its own command, so the platform asks for each one, and never asks for an approval that covers the next.

## 0.52.0

- The method's steps work from a Pi package, and the session routes each request itself.
