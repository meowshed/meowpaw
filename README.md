# meowpaw

A universal, specification-driven harness for Claude Code, shipped as a plugin
marketplace.

`meowpaw` is what's left when you take the working parts of six harnesses -
`meowctl`, `meowg1k`, `vlie`, `hephaestus`, `meowhub`, `meowary` - drop
everything specific to one language, one engine or one household, and keep the
method. Nothing ships that a requirement doesn't describe, every requirement
traces to the check that proves it, and a human approves wherever approval is
the whole value.

Universal means two things here. The method knows nothing about your stack, so
a Rust workspace, a Godot game, a Compose deployment and a Markdown knowledge
base all move through the same six steps. The parts that _must_ know your
stack - how to format, how to lint, how to run one test - arrive as small packs
answering a fixed contract.

## The method

Every unit of work, in any repository, moves through the same six steps, and
each one writes a single artifact:

```text
research -> requirements -> design -> spec -> implement -> review
```

The vision, the constitution and the specification are living documents. They
describe the present and you rewrite them freely, because the history already
lives in the records. Everything else is a record - research, requirements,
decisions, defects - open while it's a draft and frozen once
approved, so a later truth becomes a new record and never an edit to an old
one.

Design produces decision records. A decision or a defect is the one unit of
work: one record, one issue when you use a tracker, one branch and one pull
request, and the record carries its own plan.

Each step of the plan is its tests first, then the change, its documentation
and its record marks. Review runs last, inside that pull request, which fixes
what the review finds.

A step refuses to run when its input is missing or unapproved, and that refusal
is the only thing enforcing the order. Trivial work skips the chain: the
harness classifies the request first and tells you which class it picked,
because a harness that demands six steps for a typo is one you'd work around.

## Status

The harness is built by its own method, so its artifacts come before its code.
[`project/README.md`](project/README.md) describes the record, and `paw index`,
`paw status` and `paw dash` show what's decided, what's in force and what's
open. Each requirement carries one obligation, names the specification it rests
on, and declares what would verify it, and a reset brings the record back to
specifications, requirements and open defects.

## Read in this order

| Document                                       | Answers                                                                                                                              |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| [project/vision.md](project/vision.md)         | What this is, who it's for, what it won't do, and how you'd judge whether it worked.                                                 |
| `project/research/`                            | Research records: what was read and what it showed. The record holds none since the reset; git history holds the research before it. |
| [project/requirements/](project/requirements/) | What the harness must do: one file per topic, one obligation per section, each resting on a specification.                           |
| [project/README.md](project/README.md)         | The record: which kinds accumulate, where each lives, and the `paw` commands that query it.                                          |
| [CLAUDE.md](CLAUDE.md)                         | The constitution for working _in this repository_.                                                                                   |

## Shipped units

```text
packs   language   meow-rust  meow-go  meow-python  meow-typescript
                   meow-csharp  meow-lua  meow-godot
                   meow-starlark  meow-scheme  meow-markdown
        runner     meow-mise  meow-gotask
        tool       meow-git  meow-github

practice           meow-author  meow-checks  meow-code  meow-licence
                   meow-loop  meow-prose  meow-prose-gate  meow-scm
                   meow-unattended

method             meow-flow

kernel             meow-core
```

Everything above the packs knows nothing about your stack. A language pack
binds the five stages - `format`, `lint`, `check`, `test`, `build` - checks
that tool's configuration, and adds the idioms a reviewer needs. A runner pack
reads the tasks your project already declares. A tool pack teaches the harness
an external command-line tool, and every one of those is optional.

The twenty-five shipped units follow this layering - a kernel, a method layer,
a practice layer, and packs - so you install `meow-core` and the few units you
need instead of the whole catalogue. Each unit ships as a Claude Code plugin under `plugins/`, a Pi package under
`packages/`, and a native Google Antigravity CLI plugin under `agy/`.

## Install

Add the marketplace and install the plugins you want by name:

```bash
claude plugin marketplace add https://meow.retran.me/meowpaw/marketplace.json
claude plugin install meow-core@meowpaw
```

[`docs/README.md`](docs/README.md) lists every plugin with its page. A later release reaches you when you run
`claude plugin marketplace update meowpaw`, or by itself once you turn on
auto-update for `meowpaw` in the **Marketplaces** tab of `/plugin`.

For Google Antigravity CLI (`agy`), build the shared binary with
`crates/meow/build-units` and register the plugins under `agy/` as described in
[`docs/antigravity.md`](docs/antigravity.md).

A [dotmeow](https://github.com/meowshed/dotmeow) component will do this on a
machine it manages. None exists yet.

## Licence

Apache License 2.0.
