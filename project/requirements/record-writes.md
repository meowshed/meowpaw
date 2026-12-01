---
artifact: requirements
topic: record-writes
revised: 2026-12-01
---

# Commands that write the record

## REQ-4602

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1070

A command that writes a record MUST change only the lines it owns, leaving a
result that passes `paw check` without the command's help.

A hand edit stays valid, so the record can be read and written with an editor
and without the tool.
