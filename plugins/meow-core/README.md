---
reader: someone choosing or running meow-core
answers: what meow-core does, what it adds to a session and how to run it
kind: reference
describes: [meow-core@0.14.0]
description: "Shapes every reply Claude Code makes to you: the action first, a failure as cause, location and fix, and no preamble, recap or offer of further help. It replaces your own output style while it is enabled."
---

# meow-core

`meow-core` is the kernel of the `meowpaw` harness. It ships two things: the
shape of every reply Claude Code makes to you, and the shared `paw` native
binary that other units run.

## What you get

Replies lead with the command, the path or the line. A failure arrives as its
cause, its location and its fix, with no dismay in front of it. Nothing opens
by announcing what is about to happen, and nothing closes by recapping it or
offering further help. Where a run stops, the last line names the command that
resumes it.

Nothing is dropped for the sake of brevity. A verification report keeps every
stage, a review keeps every finding, a gap list keeps every question, and a
hedge that carries real uncertainty stays, because deleting it manufactures
confidence you have not earned.

## Subordinate agents

<!-- host-specific: claude -->

A subordinate agent runs its own system prompt, and an output style never
reaches it. If you write a prompt that dispatches one, include the style's
`<rules name="the reply shape">` block from
`${CLAUDE_PLUGIN_ROOT}/output-styles/meow.md` in it as it stands, and the
subordinate answers in the same shape. A fork inherits the style and needs
nothing.

## The secrets rule

The style's last rule says never to read, print or transmit a repository's
secret material, and never to place it in an artifact, a commit or a reply,
because what reaches one of them is published and can't be taken back. It
never yields, and the block a subordinate agent is given carries it too.

## What it costs you

<!-- host-specific: claude -->

The unit declares its style as one that replaces the output style you
selected for yourself, because a reply shape that a person can switch off is
switched off in the report that most needs it. Its `SessionStart` hook delivers
the reply shape automatically on start, resume, clear and compaction, and you
can also select the output style directly with `/output-style meow-core:meow`.

It keeps the platform's own software engineering instructions, so you lose none
of them by enabling it.

## Install it

Add the marketplace and install the unit:

```bash
claude plugin marketplace add https://meow.retran.me/meowpaw/marketplace.json
claude plugin install meow-core@meowpaw
```

Check what you got:

```bash
claude plugin details meow-core@meowpaw
```

## Hooks

`write-root` stops nothing: at the start of a session it records where the unit is installed, so the other units find the shared binary.

`reply-shape` stops nothing either: at the start of a session, and again after a resume, a clear or a compaction, it hands the model the reply shape that `output-styles/meow.md` states, so the shape holds when nobody selected the style.

## What it needs

<!-- host-specific: claude -->

Claude Code 2.1.283 or later, the version this unit was tested on, declared
in `plugins/meow-core/requires.toml`. It relies on these platform behaviours,
each documented by Claude Code:

- an output style with `force-for-plugin`, meant to apply the reply shape to every reply, which Claude Code doesn't yet honour: [documentation](https://code.claude.com/docs/en/output-styles.md)
