---
id: SPC-1000
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-0930,
    REQ-0931,
    REQ-0932,
    REQ-0933,
    REQ-0934,
    REQ-0936,
    REQ-0938,
    REQ-0940,
    REQ-0942,
    REQ-0944,
    REQ-0946,
    REQ-0948,
    REQ-0950,
    REQ-0954,
  ]
---

# The reply shape

## Scope

This covers the shape of every reply the harness makes to a person: what the
first line carries, how a report states where a run has got to, how a failure
is worded, and what a reply never opens or closes with. It also covers how
`meow-core`, the kernel, carries that shape into every session and into a
subordinate agent.

The writing standard governs the English inside an artifact, and this shape
governs the reply in the terminal. The specification of the Pi packages states
how the Pi package carries the same shape. Stage resolution, the names of the harness's
not-working states, and what a status command computes belong to other
specifications.

## Boundary

| Surface                                   | What it is                                                                                          |
| ----------------------------------------- | --------------------------------------------------------------------------------------------------- |
| `plugins/meow-core/output-styles/meow.md` | The output style, with YAML front matter, a `<role>` block and the rules block                      |
| `keep-coding-instructions: true`          | The style's front matter field that keeps the platform's engineering guidance                       |
| `force-for-plugin: true`                  | The style's front matter field asking the platform to apply the style without a person selecting it |
| `plugins/meow-core/hooks/reply-shape`     | A `SessionStart` hook that prints the style's role and rules blocks as `additionalContext`          |
| `<rules name="the reply shape">`          | The style's rules block, R1 to R11, which a unit copies into a subordinate agent's prompt           |
| `tools/check_style.py`                    | The style check, run by the `style` task in the `lint` stage                                        |

The rules block also carries the secrets rule, R11 (REQ-1424), because the
block is what a subordinate agent is handed, so the agent that reads a file or
runs a command holds that rule too.

No program reads a reply: everything behind these surfaces is prose loaded
into a context window, so the shape holds as far as an instruction in the
model's context can hold it.

## Behaviour

### Where the shape reaches

The kernel carries the shape, so a repository installing any part of the
harness receives it (REQ-0932), and no plugin, skill or step is exempt
(REQ-0930).

Two mechanisms carry it. The output style carries it where a person selects
the style. The `reply-shape` hook prints the style's role and rules blocks as
`additionalContext` at the start of every session, and again after a resume, a
clear or a compaction, because Claude Code doesn't apply a plugin's style on
its own even with `force-for-plugin` set. The hook reads the blocks from the
style file each time it runs, so the style stays the one source of the text.

A subordinate agent runs its own system prompt and the style doesn't reach it,
so the prompt a unit sends to one carries the rules block itself (REQ-0954).

### What a reply does

A reply leads with the action: the command, the path or the line, with any
prose after it (REQ-0934). A reply doesn't open by announcing what it is about
to do (REQ-0944), doesn't close by recapping what it did (REQ-0946), and
doesn't close by offering further help (REQ-0948).

A reply reporting progress states which step of how many, what is pending and
what is unresolved, and computes that from the artifacts (REQ-0936). Where the
record holds nothing to compute from, the reply says so and claims no step
count it can't support.

A reply reporting a failure gives the cause, the location and the fix
(REQ-0938), with no expression of dismay before it (REQ-0940). Where a step
stops, the reply names the command that resumes it (REQ-0942).

Completeness outranks brevity. No stage leaves a verification report, no
finding leaves a review, no question leaves a gap list, and no hedge carrying
real uncertainty is deleted: where a rule of shape would delete part of an
answer, the answer wins and the shape yields (REQ-0950).

Every rule in the style ships the condition under which it yields, as a
sentence "It yields when ..." or "It never yields" (REQ-0931).

### The pre-send check

Before sending, the reply goes through the pre-send check, rule R8 (REQ-0933).
It deletes an announcing opening, a closing offer of help, a sidebar, and a
hedging adverb carrying no information. It keeps a hedge that carries real
uncertainty, because deleting that one manufactures confidence. It then asks
whether the first line and the last line tell a reader what just happened and
what to do next.

## Failure paths

| Condition                                                     | What happens                                                                                |
| ------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| The style has no front matter                                 | The style check fails, naming the file                                                      |
| `keep-coding-instructions` is anything but `true`             | The style check fails, naming the file and the value, and the gate stops                    |
| A rule states no condition under which it yields              | The style check fails, naming the rule                                                      |
| A person has selected their own output style                  | Nothing overrides it, and the hook still hands the model the shape beside it                |
| The style file is missing, unreadable or has no rules block   | The hook prints nothing and exits 0, and the session starts in the platform's default shape |
| A unit dispatches a subordinate agent without the rules block | The subordinate answers in the platform's default shape, which is a defect against REQ-0954 |
| A reply has nothing in the record to compute progress from    | The reply says so, and claims no step count it can't support                                |
| The shape would require dropping a stage or a finding         | The shape yields and the item stays (REQ-0950)                                              |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Fixes the shape of every reply the harness makes to a person, and the rules block that carries the shape into a subordinate agent.

### What it depends on

`meow-core` lists no other unit in its `requires.toml`.

### What depends on it

Every unit except `meow-code` and `meow-prose` lists `meow-core` in its `requires.toml`.

### Where its data lives

Prose in `plugins/meow-core/output-styles/meow.md`; it holds no data.

### What crosses a trust boundary

The `SessionStart` hook (`reply-shape`) injects the unit's bundled `output-styles/meow.md` text into the session's model context, and `write-root` writes only the local plugin root path into `CLAUDE_PLUGIN_DATA/meow-root`; no repository content or network data crosses this boundary.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-core` installs as a plugin from the marketplace, `plugins/meow-core/`, and ships as the Pi package `packages/meow-core/`.
