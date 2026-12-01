---
artifact: requirements
topic: tracker-sync
revised: 2026-12-01
---

# Tracker synchronisation

## REQ-4700

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A synchronisation MUST apply the change of the one side that changed since the
last synchronisation, and the record's change where both sides changed.

A tracker keeps one time for a whole issue and the record keeps none, so the
sides are told apart by a fingerprint of each at the last synchronisation.

## REQ-4702

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

A synchronisation MUST NOT write a title or a body from the tracker into an
approved record, and reports the difference instead.

The issue's state still flows to the record.

## REQ-4704

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The tracker mapping MUST carry a fingerprint of the tracker side at the last
synchronisation, beside the fingerprint of the record side.
