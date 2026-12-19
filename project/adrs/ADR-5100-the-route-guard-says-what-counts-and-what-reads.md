---
id: ADR-5100
artifact: adr
status: approved
revised: 2026-12-19
addresses: [REQ-0380, REQ-0382]
supersedes: []
issue: 1225
projected: dcd06e7a0017
tracked: 41ad03887de9
---

# 5100. The route guard's refusal says what counts as a report and what reads

## Decision

`paw route-guard` refuses with this text:

> paw route-guard: Bash is blocked: no visible assistant text in this turn
> reports the route. Write the five fields (size:, shape:, reason:,
> ambiguous:, override words:) as visible text in this turn, before the next
> tool call, as meow-flow:route says. A report in your thinking, or in an
> earlier turn, doesn't count. Until then, read only with Read, or with Grep
> and Glob where this host offers them.

The route skill's step 2 and rule R1 say "with Read, or with Grep and Glob
where the host offers them", and SPC-1090 says the same. When to refuse
doesn't change, and REQ-0366 holds as written.

Once this is accepted, a refused model learns from the refusal how to comply:
in this turn, as visible text, before the call. It is never sent to tools its
host lacks. It is still refused on a bare "do it" after a report in the
previous turn. That is REQ-0366's choice, and only a new requirement would
change it.

## Why

BUG-1910 records a session that was refused nine times. The model then told
the person that the guard couldn't see its report. The transcript shows the
guard was right every time. The model had written its report in the turn
before, and its host offered no Grep or Glob for reading.

## Alternatives

| Option                                        | Better at                                      | Why it lost                                          |
| --------------------------------------------- | ---------------------------------------------- | ---------------------------------------------------- |
| Do nothing                                    | No change to a hook every session runs         | Leaves the next session misled the same way          |
| Carry a report across a one-word reply        | Spares a second report after "do it"           | Changes REQ-0366, and a short reply can be a new ask |
| Allow read-only Bash before the report        | Reads on a host without Grep or Glob           | Needs a list of safe commands nothing checks yet     |
| Say in the refusal what counts and what reads | Tells the model how to comply, changes no rule | Chosen                                               |

## What it costs

The refusal grows from 46 words to about 60, and each refused call carries it.

## What would reverse it

- A session that reads the new refusal and still answers that the guard can't
  see its report.

## Consequences

`crates/meow/src/record/route.rs` changes its refusal, and
`crates/meow/tests/route_guard.rs` asserts the new text. The route skill
changes in `plugins/`, `packages/` and `agy/`. Pi and Antigravity call the
same binary, so they refuse with the same text.

## How I will know it was realised

1. `cargo test --test route_guard` passes, and the assertions on "this turn",
   "thinking" and "where this host offers them" fail at the base.
2. `MISE_DISABLE_TOOLS=duckdb mise run all` exits 0.

## What this does not settle

- Whether a bare confirmation such as "do it" should carry the previous
  turn's route.
- A read-only Bash allowance before the report, on hosts without Grep or Glob.

## Plan

1. Assert the new refusal in `crates/meow/tests/route_guard.rs`, and commit it
   failing (REQ-0380, REQ-0382).
2. Change the refusal in `route.rs`, and the route skill's step 2 and R1.
   Update SPC-1090, regenerate `packages/` and `agy/`, and close BUG-1910 and
   ADR-5100 with `paw done` (REQ-0380, REQ-0382).
