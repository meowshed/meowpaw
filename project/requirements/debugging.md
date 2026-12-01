---
artifact: requirements
topic: debugging
revised: 2026-12-01
---

# Debugging

## REQ-1890

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

Debugging MUST begin by reproducing the defect as small as it can be made, in a reproduction that is kept.

## REQ-1892

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST record what the system actually does before it offers a cause.

A cause offered before an observation is a guess with a narrative.

## REQ-1894

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST hold one falsifiable hypothesis at a time and test it by trying to refute it.

With two hypotheses at once neither is tested, and whichever is abandoned first is abandoned for the wrong reason.

## REQ-1896

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

Where the hypotheses are exhausted, the harness MUST bisect in place of guessing further.

## REQ-1898

- class: functional
- status: approved
- revised: 2026-12-01
- verification: static
- elaborates: SPC-1130

The evidence that closes a defect MUST be the reproduction failing before the change and passing after it.

A reproduction never seen to fail is a check that proves the defect was never there.

## REQ-1900

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

The harness MUST fix the cause of a defect, or say so where it has treated only the symptom.

## REQ-1902

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

A defect that reveals a requirement to be wrong MUST be routed through amendment, never patched in the code.
