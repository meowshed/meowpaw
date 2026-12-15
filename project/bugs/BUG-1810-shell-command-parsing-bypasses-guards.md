---
id: BUG-1810
artifact: bug
status: done
pr: 1180
severity: critical
violates:
  [
    REQ-1292,
    REQ-1314,
    REQ-1420,
    REQ-1738,
    REQ-2406,
    REQ-2576,
    REQ-2710,
    REQ-3183,
    REQ-3718,
  ]
enters: implement
found: 2026-12-13
revised: 2026-12-13
issue: 1179
projected: be78a1e70c9b
tracked: 83b69fd97211
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# Ad-hoc shell parsing and hook filters let commands bypass the repository's guards

Every blocking and asking guard parses Bash commands with its own ad-hoc
splitter, and `meow-git`'s hook `if` filters and the launchers' version stop
compound the gaps. Ordinary shell forms such as subshells, line continuations,
piped input, global git flags and path-qualified executables bypass
`meow-git`, `meow-github`, `meow-prose-gate`, `meow-scm` and `meow-unattended`.

## Reproduction

On macOS on Apple silicon, at `ea966a98` on `main`, with `paw` built from
`crates/meow/Cargo.toml`:

1. Feed `{"tool_input":{"command":"(gh repo delete o/r --yes)"}}` to
   `paw github governance-guard`, and feed
   `{"tool_input":{"command":"paw github project <id>"}}` to
   `paw github irreversible-guard`.
2. On a repository whose `[git] trunk = "main"` and `HEAD` is on `main`, feed
   `{"cwd":"<repo>","tool_input":{"command":"(cd /tmp && true) && git commit -m x"}}`
   and `{"cwd":"<repo>","tool_input":{"command":"/usr/bin/git commit -m x"}}` to
   `paw git commit-guard`, and inspect `plugins/meow-git/hooks/hooks.json` for
   `git -C repo commit -m x`.
3. Feed `{"tool_input":{"command":"git \\\ncommit -m \"silver bullet\""}}`,
   `{"tool_input":{"command":"git commit -m \"silver \"\"bullet\""}}` and
   `{"tool_input":{"command":"cat notes.md | git commit -F -"}}` to
   `paw prose check`.
4. Feed a message carrying `Signed-off-by: Other <o@example.org>` in the body
   and a plain closing paragraph to `paw scm check-message`.
5. Test `unattended::push_denied("git push origin && true", "main")` and
   `unattended::withdraws("FOO=1 paw withdraw <req> --by <adr>")`.
6. Run a blocking guard launcher such as `plugins/meow-git/bin/meow-git` with a
   stub `claude --version` reporting `2.1.200`.

## What the system does

1. `paw github governance-guard` prints nothing and exits 0 on
   `(gh repo delete o/r --yes)`, `env -u FOO gh repo delete o/r --yes`,
   `gh -Ro/r repo delete o/r --yes` and
   `gh api -X POST repos/o/r/issues/../rulesets`, because
   `crates/meow/src/github/guard.rs` does not split `(` or `)`, skips `env`
   flag values poorly, ignores attached `-R`, and `request.rs::governance`
   normalises no dot segments. `irreversible-guard` prints nothing on
   `paw github project <id>` because it matches only `meow-github`.
2. `plugins/meow-git/hooks/hooks.json` gates `commit-guard` and `push-guard`
   behind `Bash(git commit *)` and `Bash(git push *)`, so Claude Code skips the
   hook on `git -C repo commit` and `git -c k=v commit`. Inside
   `crates/meow/src/git.rs`, `(cd /tmp && true) && git commit` leaks `/tmp`
   outside the subshell and returns exit 0 ("not inside a repository"),
   `/usr/bin/git` misses `words[i] == "git"`, `push-guard` inspects `HEAD`
   rather than explicit pushed refspecs, and an unparseable profile or
   unexpected `meow-scm` exit fails open.
3. `paw prose check` exits 0 on `git \` followed by a newline and `commit`, on
   adjacent quoted pieces `"silver ""bullet"`, on piped stdin
   `cat notes.md | git commit -F -`, and on `/usr/bin/git commit`.
4. `paw scm check-message` accepts a required `Signed-off-by` trailer placed in
   the commit body while `sign_off` and `may_name` read only the trailer block.
5. `unattended::push_denied` returns `false` on `git push origin && true`,
   `git push -o x origin` and `git push origin @`; `withdraws` returns `false`
   on `FOO=1 paw withdraw ...` and `(paw withdraw ...)`.
6. Blocking guard launchers exit 3 on an older Claude Code platform, which the
   platform treats as a non-blocking hook error instead of stopping the call.

## What it should do, and why

Every guard should inspect every simple command in a shell input with one
consistent POSIX-aware parser and close each bypass above:

- `meow-git` refuses trunk commits and invalid pushes regardless of git global
  flags, paths, subshells, multiple commands or explicit refspecs (REQ-1292,
  REQ-1420, REQ-2710).
- `meow-github` asks on governance and irreversible writes across subshells,
  wrappers, attached `-R`, `paw github` and dot-segment paths (REQ-1420,
  REQ-2576).
- `meow-prose-gate` checks text across line continuations, adjacent quotes,
  piped stdin and path-qualified `git`/`gh` (REQ-3183, REQ-2710).
- `meow-scm` checks required trailers in the trailer block so DCO and
  `may_name` rules cannot be skipped (REQ-1314, REQ-2206, REQ-2208).
- `meow-unattended` denies forbidden pushes and withdrawals across command
  boundaries, git flags and wrappers (REQ-2406, REQ-3718).
- Blocking guard launchers exit 2 on an older platform while non-hook commands
  keep exiting 3 (REQ-1738, REQ-2710).

## Triage

It enters at implement, because approved requirements and specifications
already state every rule these guards enforce, and only the parsing, matching
and exit paths depart from them. It's critical, because trivial and accidental
shell forms silently disable trunk protection, governance asks, prose checks
and unattended posture limits.

## Closed by

Regression tests covering every bypass in `crates/meow/src/shell.rs`,
`crates/meow/src/git.rs`, `crates/meow/src/github/guard.rs`,
`crates/meow/src/github/request.rs`, `crates/meow/src/prose.rs`,
`crates/meow/src/scm.rs`, `crates/meow/src/unattended.rs`,
`plugins/meow-git/tests/test_git.py`,
`plugins/meow-prose-gate/tests/test_gate.py`,
`tools/test_judge_hook_matchers.py` and `tools/test_launchers.py`.

## Plan

1. Add a shared POSIX-aware shell command parser (`crates/meow/src/shell.rs`)
   and use it in `crates/meow/src/github/guard.rs` alongside dot-segment
   normalisation in `crates/meow/src/github/request.rs`, closing subshell,
   command-substitution, `env`-flag, attached `-R`, `paw github`, `.exe` and
   path-traversal bypasses in `governance-guard` and `irreversible-guard`
   (REQ-1420, REQ-2576).
2. Update `crates/meow/src/git.rs` and `plugins/meow-git/hooks/hooks.json` to
   parse commands with `shell.rs`, scope `cd` to subshells, inspect every `git`
   command and explicit push refspecs, fail closed on unparseable profiles and
   unexpected `meow-scm` failures, and remove brittle `if` filters that skip
   `git -C` and `git -c` (REQ-1292, REQ-1420, REQ-2710).
3. Update `crates/meow/src/prose.rs` to handle backslash-newline continuations,
   concatenate adjacent pieces of one word, flag piped stdin (`| git commit -F -`)
   under P3, match path-qualified `git`/`gh` and cover `gh pr merge --body` and
   `gh issue/pr close --comment` (REQ-3183, REQ-2710).
4. Update `crates/meow/src/scm.rs` to check required trailers in the trailer
   block and update `crates/meow/src/unattended.rs` to parse commands with
   `shell.rs`, closing command-boundary, valued-flag, `@` ref and wrapper
   bypasses in `push_denied` and `withdraws` (REQ-1314, REQ-2406, REQ-3718).
5. Update `tools/generate_launchers.py` and `tools/launchers.toml` so blocking
   guard subcommands exit 2 on an older Claude Code platform while CLI commands
   keep exiting 3, regenerate launchers, and update affected specifications and
   unit pages on both platforms (REQ-1738, REQ-2710).
