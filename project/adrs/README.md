---
id: index
artifact: index
status: live
revised: 2026-12-01
---

# Decisions

Every approved decision below is in force, and a draft is listed but binds
nothing. The record starts its decisions again from ADR-4950, which reset it;
git history holds every decision before it, and `paw show` says where.
`paw index adr --write` generates everything below from the tree, and
`paw check index` reports it when it falls out of date.

<!-- meow-flow index -->

5 decisions in all: 1 approved, 4 done.

| Identifier                                                                                               | What it concluded                                                                                                          | Status   |
| -------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- | -------- |
| [ADR-4950](ADR-4950-the-record-resets-to-specifications-grouped-requirements-and-open-defects.md)        | The record resets to specifications, grouped requirements and open defects, and an agent rewrites it                       | done     |
| [ADR-4960](ADR-4960-paw-upgrades-requirements-to-the-grouped-form-and-runs-a-reset-in-any-repository.md) | `paw` upgrades requirements to the grouped form and runs a reset in any repository                                         | done     |
| [ADR-4970](ADR-4970-the-profile-declares-each-record-kind-on-its-own-and-paw-reads-it.md)                | The profile declares each record kind on its own, and `paw` alone reads the declaration                                    | done     |
| [ADR-4980](ADR-4980-the-method-views-are-paw-subcommands-drawn-with-ratatui-read-only-first.md)          | The method's views are read-only `paw` subcommands drawn with ratatui, starting with attention, the chain and requirements | done     |
| [ADR-4990](ADR-4990-the-record-resets-again-once-the-decisions-in-work-are-done.md)                      | The record resets again once the decisions in work are done                                                                | approved |

<!-- /meow-flow index -->
