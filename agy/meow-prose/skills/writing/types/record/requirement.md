<role>
A requirement states one obligation as a `## REQ-NNNN` section inside
`requirements/<topic>.md`, so it can be closed, tested and withdrawn on its own.
</role>

<rules name="sections, in order">
1. Fields: `- status:`, `- revised:`, `- topic:`, `- class:`, `- verification:`
   (`static`, `behavioural`, `evaluation` or `judgement`, with `- verifier:`
   when `judgement`), and its ground (`- elaborates:` or `- imposed:`).
2. Obligation: One sentence with MUST or MUST NOT naming what it binds, with
   no second keyword and no negated "No X MUST Y" phrasing.
3. Reason: One short paragraph explaining why, so a reader can tell whether a
   new case falls under it.
4. Withdrawing it: A wrong requirement is withdrawn with a first line naming
   the decision and its replacement, never reworded, and its identifier is
   never reused.
</rules>

<rules name="done">
It is done when the obligation stands alone and can be checked by one static,
behavioural, evaluation or judgement check named in its fields.
</rules>
