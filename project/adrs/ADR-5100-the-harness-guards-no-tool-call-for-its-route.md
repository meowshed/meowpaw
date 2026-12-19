---
id: ADR-5100
artifact: adr
status: done
pr: 1226
revised: 2026-12-19
addresses: [REQ-0384]
supersedes: [ADR-5010]
issue: 1225
projected: 097246b89017
tracked: e5749af9c205
---

# 5100. The harness guards no tool call for its route

## Decision

`meow-flow` ships no route guard. It loses:

- the `PreToolUse` hook that ran `paw route-guard`;
- the `UserPromptSubmit` hook that ran `paw route-prompt` to feed it;
- the Pi extension's calls to both;
- the Antigravity hooks for both;
- the two subcommands, `crates/meow/src/record/route.rs` and their tests.

The route skill, `meow-flow:route`, still asks for the route report before
any edit. Nothing refuses a tool call for want of one. The host's own
permissions decide whether a call runs: Claude Code's permission modes and
auto-mode check, Pi's and Antigravity's approval prompts.

REQ-0384 replaces REQ-0366, REQ-0376, REQ-0378 and REQ-5806, the requirements
that exist only for the guard. This decision withdraws all four. REQ-5802 still
lists the two subcommands among the hook subcommands that accept Antigravity
payloads. It stays as written, and no longer binds those two.

Once this is accepted, a session is never stopped by a hook that misread its
transcript. A route report that a session skips is caught by review, and by
the person reading the reply, as it was before ADR-5010.

## Why

BUG-1910 records a session in another repository that was refused nine
times. The person ran every command themselves, and the model reported the
guard as broken. The guard was right by REQ-0366, but its rule cost more than
the skipped route reports it caught. The owner ruled on 2026-12-19 that the
harness guards no command for its route and relies on the agent host's
guards.

## Alternatives

| Option                                   | Better at                                         | Why it lost                                        |
| ---------------------------------------- | ------------------------------------------------- | -------------------------------------------------- |
| Keep the guard as it is                  | Catches a skipped route mechanically              | Stopped a session's work in BUG-1910               |
| Keep it, with a refusal that says more   | Tells a refused model how to comply               | Still refuses correct work after a one-word reply  |
| Keep it, warning instead of refusing     | Keeps the reminder and never stops a call         | A warning on every call before the report is noise |
| Remove it, and rely on the host's guards | Nothing refuses correct work for a missing report | Chosen                                             |

## What it costs

A session can edit before it reports its route, and only review catches that.
BUG-1360 recorded that failure before the guard existed, and it can happen
again.

## What would reverse it

- Sessions that edit before they report their route, often enough that review
  keeps finding it.

## Consequences

- **Code:** `crates/meow/src/record/route.rs` goes, with its dispatch in
  `record/mod.rs` and `crates/meow/tests/route_guard.rs`. The hook tests in
  `hook_rules.rs`, `agy_hooks.rs`, `record_help.rs` and `writes.rs` lose their
  route cases.
- **Hooks:** `meow-flow`'s hooks in `plugins/` and `agy/` lose two entries,
  and the Pi extension loses its route calls.
- **Text:** SPC-1090, SPC-1240, SPC-1300 and SPC-1420 drop the guard, and so
  do the README and `docs/interface.md`. The route skill's R1 no longer says a
  hook denies the call.

## How I will know it was realised

1. No file under `plugins/`, `packages/`, `agy/` or `crates/` names
   `route-guard` or `route-prompt`, and `paw route-guard` exits as an unknown
   command.
2. `MISE_DISABLE_TOOLS=duckdb mise run all` exits 0.

## What this does not settle

- Whether the commit and prose checks should allow abbreviations such as
  "ADR" and "CI", which the owner asked for on 2026-12-19. That is a decision
  of its own.

## Plan

1. Add a test to `tools/test_hook_layering.py` that fails while any unit's
   hooks, the Pi extension or the shared binary name `route-guard` or
   `route-prompt`, and commit it failing (REQ-0384).
2. Remove the hooks, the Pi calls, the subcommands and their tests, and the
   guard from the specifications, the README, `docs/interface.md` and the
   route skill. Regenerate `packages/` and `agy/`, and close BUG-1910 and
   ADR-5100 with `paw done` (REQ-0384).
