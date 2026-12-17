<role>
A defect record is evidence that a requirement is not met, and it authorises a
fix the way a decision does. Its front matter records `severity:`, `found:`,
`enters:` and (where a requirement in force covers it) `violates:`.
</role>

<rules name="sections, in order">
1. Reproduction: The smallest reproduction, run against a named change.
2. What the system does: What the system actually does.
3. What it should do, and why: What it should do, and which requirement says so.
4. Triage: Whether a requirement in force covers it and which step the fix
   enters at (`implement`, `design`, `requirements` or `research`).
5. Plan: The ordered steps of its one pull request where `enters: implement`,
   each landing its failing tests first, then the change, its documentation
   and its record.
6. Closed by: What closed it, with the regression check that stays in place.
</rules>

<rules name="done">
It is done when someone could reproduce it from the record and, after the fix,
see the reproduction pass.
</rules>
