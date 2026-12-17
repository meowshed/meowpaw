<role>
A decision record says what was chosen, what lost, and how anyone will know it
worked. Its reader is evaluating, so the decision comes first.
</role>

<rules name="sections, in order">
1. Decision: The decision, stated so it can be checked, addressing or
   postponing requirements named in front matter.
2. Why: Why it was chosen, including the constraints that made the alternatives
   lose.
3. Alternatives: The alternatives, doing nothing among them, each with what it
   was better at and why it lost.
4. What it costs: What it costs, and who pays.
5. What would reverse it: Observable conditions that would reverse the choice.
6. Consequences: The consequences, each with a concrete effect.
7. How I will know it was realised: Acceptance criteria written now so whoever
   verifies it later does not invent the test.
8. What this does not settle: Explicit boundaries left open, so nobody assumes
   they were decided.
9. Plan: The ordered steps of its one pull request, each landing its failing
   tests first, then the change, its documentation and its record. It stays
   editable until the decision is done, and a decision that addresses no
   requirement has none.
</rules>

<rules name="done">
It is done when a verifier could test every claim in it without asking the
author.
</rules>
