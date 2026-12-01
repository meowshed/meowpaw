---
artifact: requirements
topic: unresolved-binary-message
revised: 2026-12-01
---

# The message for an unresolved binary

## REQ-5200

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1240

Where a launcher can't resolve a binary for an install whose marketplace source ships none, its diagnostic MUST name that cause and the address of the marketplace that does.

Otherwise the diagnostic's one remedy is a reinstall that already ran, and the person it stops can't tell from the message why the remedy did nothing.
