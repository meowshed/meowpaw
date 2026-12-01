---
artifact: requirements
topic: tracker
revised: 2026-12-01
---

# The tracker

## REQ-4002

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

Where a repository declares a tracker, the harness MUST be able to project each
approved decision or defect onto one issue, recording the issue and a
fingerprint of what it wrote on the decision or defect.

The record stays the source of truth for the work and the tracker for what is
happening to it, and a replay finds nothing to do.
