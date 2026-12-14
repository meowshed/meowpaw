---
id: BUG-1830
artifact: bug
status: done
pr: 1184
severity: critical
violates:
  [
    REQ-1492,
    REQ-2714,
    REQ-4100,
    REQ-4104,
    REQ-4106,
    REQ-4108,
    REQ-4112,
    REQ-4130,
    REQ-4132,
    REQ-4610,
    REQ-4612,
    REQ-4614,
    REQ-4616,
    REQ-4618,
  ]
enters: implement
found: 2026-12-14
revised: 2026-12-14
issue: 1183
projected: 9462fd47def1
tracked: ea1b25c4113d
---

# Pi packages have stale judge fragments, silent guard failures, load-order shadowing and Windows breakages

The Pi distribution diverges from Claude Code in security-critical ways and
breaks on Windows: stale `packages/meow-core/fragments/judge.md` lacks nonce
fencing while `meow-prose-gate`'s Pi launcher drops `MEOW_PROSE_GATE_UNIT`;
`meow-github` omits its skill manifest entry and ignores `deny` decisions and
non-zero exits; `meow-prose-gate` blocks on crashes instead of abstaining on
non-2 exits; `meow-core` shadows `meow-flow/bin/paw` on `PATH` and injects raw
YAML front matter into prompts; `meow-loop` omits `lib/layout.toml` and drops
`MEOW_LOOP_UNIT`/`MEOW_LAYOUT` and edit payload fields; `meow-flow` notifies
only the UI instead of injecting waiting gates into agent context and crashes
on regex metacharacters in `MEOW_NESTED_MODEL`; `install-meow.mjs` breaks on
Windows paths, quotes PowerShell unsafely, skips SHA-256 verification and
follows unbounded redirects; and all 23 Pi extensions hardcode `:` for `PATH`,
omit `cwd: ctx.cwd` and spawn `#!/bin/sh` wrappers directly on Windows.

## Reproduction

1. Inspect `packages/meow-core/fragments/judge.md` vs
   `packages/meow-prose-gate/fragments/judge.md` and
   `packages/meow-prose-gate/bin/meow-prose-gate`: the Pi launcher never sets
   `MEOW_PROSE_GATE_UNIT`, and `packages/meow-core/fragments/judge.md` carries
   the pre-nonce prompt.
2. Inspect `packages/meow-github/package.json` and `extensions/github.ts`:
   `"skills": ["skills"]` is absent under `"pi"`, and `governance()` ignores
   `permissionDecision: "deny"` and non-zero exit codes.
3. Inspect `packages/meow-prose-gate/extensions/gate.ts`: any `exitCode !== 0`
   (including crashes or timeouts) blocks publishing instead of only
   `exitCode === 2`.
4. Inspect `packages/meow-core/extensions/kernel.ts`,
   `packages/meow-flow/extensions/flow.ts`,
   `packages/meow-prose/extensions/prose.ts` and `lib/models.mjs`: `kernel.ts`
   prepends the raw `paw` directory to `PATH` ahead of `meow-flow/bin/paw` and
   leaves `---` front matter in `reply-shape.md`; `models.mjs` passes
   `preferred` unescaped to `new RegExp(preferred, "i")`, returns
   `{ ok: true, text: "" }` on whitespace-only strings and prints stale
   `meow-router:` errors.
5. Inspect `packages/meow-loop/extensions/loop.ts`, `packages/meow-loop/bin/meow-loop`
   and `packages/meow-loop/lib/`: `lib/layout.toml` is missing, the launcher
   exports neither `MEOW_LAYOUT` nor `MEOW_LOOP_UNIT`, and `loop.ts` drops edit
   payload fields (`content`, `old_string`, `new_string`) and passes lowercase
   `tool_name`.
6. Inspect `packages/meow-core/install-meow.mjs` and `packages/*/extensions/*.ts`
   on Windows: `new URL(import.meta.url).pathname` yields `/C:/...`, PowerShell
   interpolates `${tmp}` inside single quotes, redirects and digests are
   unchecked, and extensions join `PATH` with `:` and call `execFile` on
   `#!/bin/sh` wrappers instead of `MEOWPAW_BINARY`.

## What the system does

- `tools/launchers.toml` overrides `prologue = ''''''` on
  `[launcher.meow-prose-gate.pi]` and `[launcher.meow-loop.pi]`, stripping
  `MEOW_PROSE_GATE_UNIT`, `MEOW_LOOP_UNIT` and `MEOW_LAYOUT` from the Pi
  launchers; stale `packages/meow-core/fragments/judge.{md,schema.json}` remain
  committed, and `packages/meow-loop/lib/layout.toml` is absent.
- `packages/meow-github/package.json` omits `"skills": ["skills"]`;
  `extensions/github.ts` returns `undefined` on `decision === "deny"` or
  non-zero exits, parses JSON with regexes and omits `cwd: ctx.cwd`.
- `packages/meow-prose-gate/extensions/gate.ts` blocks on every
  `exitCode !== 0` rather than only `exitCode === 2` and omits `cwd: ctx.cwd`.
- `packages/meow-core/extensions/kernel.ts` defaults unknown architectures to
  `x86_64`, prepends the raw `paw` directory to `PATH`, and passes raw YAML
  front matter from `reply-shape.md` into `promptGuidelines` (same in
  `flow.ts` and `prose.ts`).
- `packages/meow-loop/extensions/loop.ts` passes lowercase `tool_name` without
  edit/write payload fields, parses JSON with regexes and omits `cwd: ctx.cwd`.
- `packages/meow-flow/extensions/flow.ts` displays `paw status --waiting` only
  in a UI toast, never injecting it into model context; `lib/models.mjs` (in
  both `meow-flow` and `meow-prose`) throws on regex metacharacters in
  `preferred`, accepts whitespace-only strings, tries unbounded model lists and
  prefixes failures with `meow-router:`.
- `packages/meow-core/install-meow.mjs` uses `new URL(...).pathname`, defaults
  unknown architectures to `x86_64`, interpolates paths into PowerShell, skips
  SHA-256 verification and lacks redirect limits, HTTPS host validation,
  timeouts and error handlers.
- All 23 Pi extensions and `tools/generate_launchers.py`'s `EXTENSION` template
  join `PATH` with `:` without deduplication and execute `#!/bin/sh` wrappers
  rather than `MEOWPAW_BINARY` directly when available.

## What it should do, and why

- Remove stale `packages/meow-core/fragments/judge.{md,schema.json}`, restore
  `prologue` on `[launcher.meow-prose-gate.pi]` and `[launcher.meow-loop.pi]`
  in `tools/launchers.toml`, regenerate launchers, and bundle
  `packages/meow-loop/lib/layout.toml` so both packages resolve their own
  runtime assets (REQ-4130, REQ-4612).
- Declare `"skills": ["skills"]` in `packages/meow-github/package.json`
  (REQ-4100); block on `decision === "deny"` and non-zero exits in
  `extensions/github.ts`, use `JSON.parse` and pass `cwd: ctx.cwd`
  (REQ-4104, REQ-4106).
- Block only on `exitCode === 2` in `packages/meow-prose-gate/extensions/gate.ts`
  and pass `cwd: ctx.cwd` so crashes or timeouts abstain rather than blocking
  legitimate publishes (REQ-2714, REQ-4106).
- Reject unsupported CPU architectures in `kernel.ts` and `install-meow.mjs`,
  append (and deduplicate) the raw `paw` directory to `PATH` in `kernel.ts` so
  it never shadows `meow-flow/bin/paw`, and strip YAML front matter from
  `reply-shape.md` at runtime in `kernel.ts`, `flow.ts` and `prose.ts`
  (REQ-4108, REQ-4112, REQ-4612).
- Normalise `tool_name` (`Edit`/`Write`) and forward full tool input fields in
  `packages/meow-loop/extensions/loop.ts`, use `JSON.parse`, and pass
  `cwd: ctx.cwd` across all handlers (REQ-4104, REQ-4616).
- Inject `paw status --waiting` into `before_agent_start` context in `flow.ts`
  (with `cwd: ctx.cwd`) in addition to UI notification, and fix `models.mjs`
  (both copies) to escape regex metacharacters, reject blank string responses,
  cap fallback attempts and replace `meow-router:` with `meow:` (REQ-4104,
  REQ-4618).
- Harden `packages/meow-core/install-meow.mjs` with `fileURLToPath`, rejected
  unknown architectures, env-passed PowerShell paths, HTTPS host allowlist,
  relative redirect resolution, redirect cap, timeout, stream error handling,
  unique temp files and SHA-256 verification against the release digest or
  `MEOWPAW_ARCHIVE_SHA256` (REQ-4610, REQ-4612).
- Update `tools/generate_launchers.py`'s `EXTENSION` template and all 23 Pi
  extensions to use `path.delimiter` with deduplicated `PATH` entries, pass
  `cwd: ctx.cwd`, parse JSON with `JSON.parse`, and run `MEOWPAW_BINARY`
  directly when set so Windows avoids `ENOEXEC` on `#!/bin/sh` wrappers
  (REQ-4106, REQ-4132, REQ-4610, REQ-4612).

## Triage

Critical. Stale judge prompts weaken prompt-injection fencing on Pi, ignored
`deny` verdicts bypass `meow-github`'s governance guard, `meow-prose-gate`
violates REQ-2714 abstention, `kernel.ts` breaks `MEOW_LAYOUT` on load-order
variation, and Windows installs and hooks fail outright. Enters at `implement`,
because the required behaviour is already stated by REQ-1492 through REQ-4618
and SPC-1300.

## Plan

1. Add failing tests in `tools/test_pi_extensions.py` covering stale core
   fragments removal, Pi launcher `MEOW_PROSE_GATE_UNIT`/`MEOW_LOOP_UNIT`/
   `MEOW_LAYOUT` exports, `meow-loop/lib/layout.toml`, `meow-github` skills
   declaration and `deny`/non-zero handling, `meow-prose-gate` exit-2-only
   blocking, `kernel.ts` `PATH` append and front-matter stripping, `loop.ts`
   edit/write payload forwarding, `flow.ts` waiting-context injection,
   `models.mjs` regex escaping/blank text/prefix/fallback cap, `install-meow.mjs`
   hardening and Windows `delimiter`/`MEOWPAW_BINARY` usage across extensions.
2. Delete `packages/meow-core/fragments/`, copy `plugins/meow-loop/lib/layout.toml`
   to `packages/meow-loop/lib/layout.toml`, update `tools/launchers.toml` and
   `tools/generate_launchers.py`, and regenerate launchers and `bin.ts`
   extensions.
3. Update `packages/meow-core/{extensions/kernel.ts,install-meow.mjs}`,
   `packages/meow-github/{package.json,extensions/github.ts}`,
   `packages/meow-prose-gate/extensions/gate.ts`,
   `packages/meow-git/extensions/git.ts`,
   `packages/meow-loop/extensions/loop.ts`,
   `packages/meow-checks/extensions/revision.ts`,
   `packages/meow-flow/{extensions/flow.ts,lib/models.mjs}` and
   `packages/meow-prose/{extensions/prose.ts,lib/models.mjs}`.
4. Run `mise run all`, resolve independent read-only review findings and
   open the pull request.

## Closed by

PR #1184 (`fix/pi-security-parity-windows`): removes stale
`packages/meow-core/fragments/judge.{md,schema.json}`, restores
`MEOW_PROSE_GATE_UNIT`, `MEOW_LOOP_UNIT` and `MEOW_LAYOUT` on Pi launchers,
bundles `packages/meow-loop/lib/layout.toml`, declares `"skills": ["skills"]`
in `packages/meow-github/package.json`, fixes `deny`/non-zero handling in
`github.ts`/`git.ts`/`loop.ts` and exit-2-only abstention in `gate.ts`, fixes
`kernel.ts` `PATH` append order, arch validation and front-matter stripping
across `kernel.ts`/`flow.ts`/`prose.ts`, translates Pi `edit` payloads in
`loop.ts`, injects waiting gates in `flow.ts`, hardens `models.mjs` and
`install-meow.mjs`, and updates all 23 Pi extensions for Windows
`path.delimiter`, direct `MEOWPAW_BINARY` execution and safe fallback. Verified
by `mise run all`, `test-tools` (273 tests) and two read-only review rounds.
