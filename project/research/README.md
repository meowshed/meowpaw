---
id: index
artifact: index
status: live
revised: 2026-12-05
---

# Research

Every research record below is evidence a requirement may cite, and a draft
is listed but supports nothing yet. The record starts its research again
after each reset, the latest being ADR-4990; git history holds every research
record before it, and `paw show` says where. `paw index research --write` generates
everything below from the tree, and `paw check index` reports it when it
falls out of date.

<!-- meow-flow index -->

2 researchs in all: 2 approved.

| Identifier                                                                          | What it concluded                                                                                                                                                                                                                                    | Status   |
| ----------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------- |
| [RES-0372](RES-0372-method-dashboards-read-what-paw-and-git-compute.md)             | The dashboards worth building for meowpaw's method render state that `paw` and git already compute: what waits on a person, where each record stands in the chain, verification per worktree, the requirements and the health of the record.         | approved |
| [RES-0373](RES-0373-each-record-kind-can-be-switched-and-sourced-by-declaration.md) | A repository could declare, for each record kind (research, requirement, decision, defect and specification), whether the kind is in use and where it comes from: files in this repository, files in another repository, Jira, Confluence or GitHub. | approved |

<!-- /meow-flow index -->
