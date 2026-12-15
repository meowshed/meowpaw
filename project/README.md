---
id: index
artifact: index
status: live
revised: 2026-12-14
---

# The project

What the project is obliged to do, how its parts behave, and what is still
broken. Code lives elsewhere, documentation lives in `docs/`, and the
constitution is `CLAUDE.md` at the repository root, because the platform loads
it only from there.

A reset brings the record back to the vision, the specifications, the
requirements and the open defects. Git history holds everything a reset
deleted, its mapping included, and `paw show <id>` says where.

| Kind          | Where                            | Identifier | Lifetime |
| ------------- | -------------------------------- | ---------- | -------- |
| Vision        | [`vision.md`](vision.md)         | named      | living   |
| Specification | `specs/SPC-NNNN-<topic>.md`      | `SPC-NNNN` | living   |
| Requirement   | [`requirements/`](requirements/) | `REQ-NNNN` | record   |
| Decision      | [`adrs/`](adrs/)                 | `ADR-NNNN` | record   |
| Research      | `research/`                      | `RES-NNNN` | record   |
| Defect        | `bugs/`                          | `BUG-NNNN` | record   |

A specification states a part as it is and marks under Not built yet what it
requires and doesn't do yet. A requirement is a section of its topic's file
under `requirements/`.

Record indexes are computed on demand from the tree rather than committed in
`README.md` files:

- `paw index [<kind>]` prints the index of one kind (such as `specification` in
  reading order, `requirement` by topic, `decision`, `research`, `defect` or
  `insight`) or every populated kind.
- `paw status` shows drafts awaiting approval, open decisions and defects, and
  requirement counts.
- `paw show <id>` prints one artifact, what it names and what cites it.
- `paw dash <view>` opens a live, read-only view (`attention`, `chain` or
  `requirements`).
