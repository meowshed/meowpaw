---
id: REQ-5510
artifact: requirement
topic: the-reset
class: functional
status: approved
revised: 2026-12-01
elaborates: RES-0371
verification: behavioural
---

# REQ-5510

The frozen check MUST pass the deletion of an approved record only where a decision in the same change names the deleted record.

Without an authority every deletion would fail, and without the check none would be seen.
