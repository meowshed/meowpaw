---
id: SPC-1130
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-0090,
    REQ-0092,
    REQ-0094,
    REQ-0096,
    REQ-0098,
    REQ-1010,
    REQ-1015,
    REQ-1890,
    REQ-1892,
    REQ-1894,
    REQ-1896,
    REQ-1898,
    REQ-1900,
    REQ-1902,
    REQ-2010,
    REQ-2014,
    REQ-2016,
    REQ-2018,
    REQ-2070,
    REQ-2072,
    REQ-2074,
    REQ-2076,
    REQ-2078,
    REQ-2598,
    REQ-2936,
    REQ-2600,
    REQ-2602,
    REQ-2938,
    REQ-2604,
    REQ-3076,
    REQ-2606,
    REQ-2607,
    REQ-2840,
    REQ-2842,
    REQ-2844,
    REQ-2846,
    REQ-2848,
    REQ-2362,
    REQ-2366,
  ]
---

# The coding unit

## Scope

This covers `meow-code`, the practice-layer unit that carries how the harness
changes code, writes a check and debugs a defect. It leaves which tool serves
which language to packs, and running the checks to `meow-checks`, which
SPC-1040 states.

## Boundary

| Surface                                    | What it is                                                  |
| ------------------------------------------ | ----------------------------------------------------------- |
| `plugins/meow-code/skills/change/SKILL.md` | The skill, loaded before code is changed or a check written |
| `plugins/meow-code/skills/debug/SKILL.md`  | The skill, loaded before the cause of a defect is sought    |
| `plugins/meow-code/README.md`              | The unit's page                                             |

## Behaviour

### When the skills load

`meow-code:change` loads before the model edits, writes, refactors or deletes
code and before it writes a test or other check, and `meow-code:debug` loads
before the model looks for the cause of a defect, each by a description that
says so. Neither skill names a language, a tool or a file extension.

### How code is changed

The model makes the smallest change that is correct, and never reformats while
it changes behaviour (REQ-0090, REQ-0098). It reads a file before writing to it
(REQ-0092). A question about a symbol goes to a language server where the
session offers one, and an answer from a text search states what the search
can't cover (REQ-0094, REQ-0096). The model prefers a semantic edit for a
symbol, a structural edit for a mechanical rewrite and a textual edit only for
a literal, and makes a change one structural edit can express as that one edit
(REQ-2010). It batches reads and edits that don't depend on each other
(REQ-2014). After an edit the model reads the file's diagnostics before
claiming anything about it, and its evidence comes from the verification
stages, never from diagnostics (REQ-2016, REQ-2018). Every publicly reachable
declaration carries documentation, and an example the language runs as a check
is preferred where it runs them (REQ-1010, REQ-1015).

### How a check is written

The model checks an obligation statically where it can, behaviourally where
it can't, and by evaluation only where neither can (REQ-2076). It sees a check
fail before the work that makes it pass, where the language and the pack
support it (REQ-2072). It reports a weak or tautological assertion as a defect
in the check, and rewrites a check that wouldn't fail if its requirement were
violated, never adding a second one beside it (REQ-2070, REQ-2078). Where the
ecosystem provides mutation testing, it runs the tool the repository or a pack
names when asked whether the checks would catch a change, and reports the
survivors. Where nothing names a tool, it says how to declare one and runs
nothing in its place (REQ-2074).

### How a defect is debugged

The model reproduces the defect first, as small as it can make it, and keeps the
reproduction (REQ-1890). It records what the system actually does before it
offers a cause (REQ-1892). It holds one falsifiable hypothesis at a time and
tests it by trying to refute it (REQ-1894), and bisects once the hypotheses run
out (REQ-1896). The evidence that closes the defect is the reproduction failing
before the change and passing after it (REQ-1898). The model fixes the cause,
and says so where it treated only the symptom (REQ-1900). Where the defect
shows a requirement to be wrong, the model routes the defect through an
amendment and patches nothing (REQ-1902).

### Not built yet

These are required and not built. Each waits on the condition it names, and
the record reads it as open until this section stops listing it.

- The harness MUST be able to work with a repository packer, packing the repository for a model without reading its secret material. (REQ-2362) It waits until: A step of the method needs the whole repository or the whole corpus read by a model in one go, or the owner asks for a packer or a query tool.
- The harness MUST be able to work with a document query tool, querying the corpus without loading it. (REQ-2366) It waits until: A step of the method needs the whole repository or the whole corpus read by a model in one go, or the owner asks for a packer or a query tool.
- The harness MUST leave a packer's credential check enabled, and never pack under a repository setting that disables it. (REQ-2598) It waits until: A step of the method needs the whole repository or the whole corpus read by a model in one go, or the owner asks for a packer or a query tool.
- The harness MUST report a repository configured to disable a packer's credential check. (REQ-2936) It waits until: A step of the method needs the whole repository or the whole corpus read by a model in one go, or the owner asks for a packer or a query tool.
- The harness MUST treat a credential check as a filter and never as proof, so the prohibition on reading or transmitting secret material holds whatever the check reports. (REQ-2600) It waits until: A step of the method needs the whole repository or the whole corpus read by a model in one go, or the owner asks for a packer or a query tool.
- Where a pack was produced in a mode that removes content, the harness MUST record the mode with every finding drawn from the pack. (REQ-2602) It waits until: A step of the method needs the whole repository or the whole corpus read by a model in one go, or the owner asks for a packer or a query tool.
- Where a pack was produced in a mode that removes content, the harness MUST use the pack only for questions about structure. (REQ-2938) It waits until: A step of the method needs the whole repository or the whole corpus read by a model in one go, or the owner asks for a packer or a query tool.
- The harness MUST check a pack's size against the budget it will be read under before sending it. (REQ-2604) It waits until: A step of the method needs the whole repository or the whole corpus read by a model in one go, or the owner asks for a packer or a query tool.
- The harness MUST divide a pack that would be truncated under the budget it will be read under before sending it. (REQ-3076) It waits until: A step of the method needs the whole repository or the whole corpus read by a model in one go, or the owner asks for a packer or a query tool.
- The harness MUST write the exclusions it needs to a file only the harness reads, and never to a file the repository uses for another purpose. (REQ-2606) It waits until: A step of the method needs the whole repository or the whole corpus read by a model in one go, or the owner asks for a packer or a query tool.
- The harness MUST disclose every exclusion with the pack it applies to. (REQ-2607) It waits until: A step of the method needs the whole repository or the whole corpus read by a model in one go, or the owner asks for a packer or a query tool.
- Where the harness answers a symbol question through a language server, it MUST name the request that produced the answer, so the answer's provenance is visible. (REQ-2840) It waits until: A unit of the harness needs to ask a language server directly, or the owner asks for one.
- The harness MUST check that a language server supports a feature before using it, reading the announced capabilities defensively. (REQ-2842) It waits until: A unit of the harness needs to ask a language server directly, or the owner asks for one.
- The harness MUST prepare a rename through a language server before applying it, so an impossible rename is refused and never half applied. (REQ-2844) It waits until: A unit of the harness needs to ask a language server directly, or the owner asks for one.
- The harness MUST keep three answer sources distinct, an answer from a language server, one from search because no server is available and one from search because the server lacks the capability, and never present a search result as a server's answer. (REQ-2846) It waits until: A unit of the harness needs to ask a language server directly, or the owner asks for one.
- The harness MUST wait for a language server that is starting, and never treat it as absent. (REQ-2848) It waits until: A unit of the harness needs to ask a language server directly, or the owner asks for one.

## Failure paths

| Failure                           | What happens                                                     |
| --------------------------------- | ---------------------------------------------------------------- |
| No language server in the session | The answer comes from a text search, stating what it can't cover |
| No mutation tool named            | The model says how to declare one and runs nothing in its place  |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Carries how the harness changes code, writes a check and debugs a defect.

### What it depends on

`meow-code` lists no other unit in its `requires.toml`.

### What depends on it

No unit lists `meow-code` in its `requires.toml`.

### Where its data lives

It holds none: it ships two skills and a page.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-code` installs as a plugin from the marketplace, `plugins/meow-code/`, and ships as the Pi package `packages/meow-code/`.
