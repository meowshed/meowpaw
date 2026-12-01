---
artifact: requirements
topic: test-stage-speed
revised: 2026-12-01
---

# Speed of the test stage

## REQ-4300

- class: non-functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The `test` stage MUST finish within 300 seconds on the owner's machine, with the units' binaries already built.

The bound sits above the slowest suite, 162 seconds, and below every duration measured on 2026-10-09 and 2026-10-10.
