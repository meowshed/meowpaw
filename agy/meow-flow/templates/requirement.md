---
artifact: requirements
topic: <topic> # this file holds the requirements of one topic, one section each
revised: YYYY-MM-DD
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# <The topic, as a short title>

## REQ-NNNN

- class: functional # functional | non-functional
- status: draft # draft, then approved; a requirement that stops holding is deleted, named by the decision that ends it
- revised: YYYY-MM-DD
- elaborates: SPC-NNNN # the specification or research it rests on, or `imposed:` naming the person's instruction
- verification: behavioural # static | behavioural | judgement | evaluation
- tests: [path/to/test-file#case_name] # optional once implemented (omit for draft or judgement): repo-relative paths or path#test_name

The <subject> MUST <one observable obligation>.

The reason, where the obligation would otherwise look arbitrary, and nothing
where the sentence above already carries it. One obligation per section,
stating what must be true and never how, because a requirement that names a
mechanism has decided what the design hasn't. A later requirement in this topic
is another `## REQ-NNNN` section below this one.
