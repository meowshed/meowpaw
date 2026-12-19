---
id: BUG-1910
artifact: bug
status: done
pr: 1226
severity: major
enters: requirements
found: 2026-12-19
revised: 2026-12-19
---

# The route guard's refusal doesn't say the report must be in this turn, and names tools a host may lack

A session in another repository was refused nine Bash calls in a row. The
model then said the guard couldn't see its route report. The guard refused
correctly each time. Its refusal misled the model in two ways. It never says
that only visible text in the current turn counts. It tells the model to read
only with Read, Grep or Glob, and that host offers no Grep and no Glob.

## Reproduction

At `1ef96330`, with Claude Code in a build that offers no Grep or Glob tool,
in a repository whose profile declares a record:

1. Ask for a change. The model writes a complete route report as visible
   text, then ends its turn.
2. Reply "do it". The model calls Bash with no visible text first, because it
   takes the earlier report as still in force.

## What the system does

`paw route-guard` refuses the call with: "Bash is blocked until you write the
route report as visible assistant text with all five fields … Before writing
the route report, inspect the repository only with Read, Grep or Glob." A call
to Grep or Glob then fails with "No such tool available". The transcript
`ea29610d-d73f-48bf-89d5-efbf0b97f7e7.jsonl` holds this at entries 44 to 157.
The only complete report is entry 124, in the turn before entry 129.

## What it should do, and why

The refusal should say that a report counts only as visible text written in
the current turn, and that text in thinking or in an earlier turn doesn't. It
should name Read as the tool for reading, and Grep and Glob only where the
host offers them. No requirement covers what a refusal says, so this is a gap
in the requirements. REQ-0384 fills it by removing the guard.

## Triage

This enters at `requirements`, because no requirement in force covers the
refusal's text. REQ-0366, which the guard enforces, holds as written. The
severity is major: the misleading refusal stopped a session's work, and the
person ran every command themselves.

## Closed by

ADR-5100 removes the route guard, so no tool call is refused for its route.
`tools/test_hook_layering.py` fails while any unit's hooks name
`route-guard` or `route-prompt`.
