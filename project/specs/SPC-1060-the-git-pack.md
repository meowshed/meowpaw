---
id: SPC-1060
artifact: spec
status: live
revised: 2026-12-13
states:
  [
    REQ-0079,
    REQ-1292,
    REQ-1298,
    REQ-1306,
    REQ-1312,
    REQ-1320,
    REQ-1322,
    REQ-1326,
    REQ-1328,
    REQ-2522,
    REQ-2524,
    REQ-2526,
    REQ-2528,
    REQ-2530,
    REQ-2534,
    REQ-2536,
    REQ-2538,
    REQ-2540,
    REQ-2818,
    REQ-2820,
    REQ-2822,
    REQ-3176,
    REQ-2608,
    REQ-3078,
    REQ-2610,
    REQ-2612,
    REQ-2614,
    REQ-2616,
    REQ-3082,
    REQ-2618,
    REQ-2620,
    REQ-3088,
    REQ-2210,
    REQ-1824,
    REQ-1846,
    REQ-1826,
    REQ-1828,
    REQ-2364,
    REQ-3052,
    REQ-3054,
    REQ-3056,
    REQ-1300,
    REQ-2520,
    REQ-3222,
    REQ-2532,
    REQ-2542,
    REQ-2544,
    REQ-2546,
    REQ-2550,
    REQ-2552,
    REQ-2554,
  ]
---

# The git pack

## Scope

This covers `meow-git`, the pack that refuses a commit on the trunk and checks
every commit on a branch before it is pushed. It states the `[git]` table, what
each hook checks, how it finds `meow-scm`, the restack that rebuilds a stack's
branches, and the bounds on a worktree manager or any other tool that runs
source control operations.

It leaves the message convention to SPC-1050, which the pack uses through
`meow-scm`, whether to stack pull requests to the method's chain, and the
rules every hook keeps to SPC-1240.

## Boundary

| Surface                             | What it is                                                      |
| ----------------------------------- | --------------------------------------------------------------- |
| `.meowpaw/profile.toml`, `[git]`    | The repository's trunk and whether every commit must be signed  |
| `plugins/meow-git/hooks/hooks.json` | Two `PreToolUse` command hooks, one for commit and one for push |
| `plugins/meow-git/bin/meow-git`     | The program: `commit-guard`, `push-guard` and `restack`         |
| `plugins/meow-git/README.md`        | The pack's documentation page                                   |

## Behaviour

### The `[git]` table

```toml
[git]
trunk = "main"
require_signatures = true
```

`trunk` names the branch nobody commits to directly (REQ-1292).
`require_signatures` says every commit pushed must carry a good signature from
a trusted key (REQ-1326). A key no unit reads is named as an unknown key, from
the table of keys SPC-1080 states.

### The hooks

Each hook is a `PreToolUse` command hook on the shell tool. A hook blocks by
exiting with status 2 and writing its reason to standard error, which reaches
the model as the reason the command didn't run, and lets the command through
by exiting 0.

Each guard parses the command from the hook's input with the shared shell
tokeniser, checking every `git commit` or `git push` invocation in the
command across subshells, pipelines and global options such as `-C`, `-c`,
`--git-dir` and path-qualified `git`. Where the command runs none, it checks
nothing and says so. Where the command runs git in another directory, through
`cd <dir>` or `git -C <dir>`, the guard judges that directory's repository
and branch while keeping a subshell's `cd` scoped to its subshell, and it
judges the session's directory where the named one doesn't exist. Where
`.meowpaw/profile.toml` fails to parse, both guards refuse the command rather
than letting it through.

### On commit

`commit-guard` blocks when the current branch is the declared trunk, naming the
trunk and saying to take a branch. Where no trunk is declared and the profile
parses, it blocks nothing.

### On push

`push-guard` reads every commit the push would publish: each commit reachable
from each explicit source refspec the push names, or from the current head
where the command names none, that no remote-tracking branch already has. For
each one:

- It passes the commit's full message to `meow-scm check-message`. A failure
  blocks the push, naming the commit, its subject and each line `meow-scm`
  reported. Where `meow-scm` isn't found, the hook reports the message check as
  unrun for every commit, and never as passed (REQ-0079).
- Where `require_signatures` is true, it reads the commit's signature verdict
  from git. Only a good signature from a trusted key passes (REQ-2530). A
  signed commit whose key material or list of allowed signers is missing
  locally is reported as unverifiable, and a commit with no signature as
  unsigned. Either blocks, and so does every other verdict, each named.

`push-guard` also blocks a push from a branch whose name carries a date or the
author's name, because the code host already stores both (REQ-2818). The
report names every failing commit, not only the first, so one push shows
everything to fix.

### Finding `meow-scm`

The pack uses `meow-scm` only where it is installed, and never installs it
(REQ-0079). Where `MEOW_SCM` is set, it uses that path and looks nowhere
else. Otherwise it looks at `meow-scm` in the same marketplace directory, then
at the newest version of `meow-scm` in the platform's plugin cache.

### The program

The program is the `git` subcommand of `paw`, the native tool SPC-1080 states.
Where the pack's launcher finds no binary for the machine, it denies the
commit or the push, as the specification of the hooks the harness ships states
for every blocking hook.

### Source-control discipline

Every git read in the native tool goes through one helper, which turns off
prompting, paging, advice and the machine-wide configuration (REQ-2526,
REQ-2528) and sets `GIT_OPTIONAL_LOCKS=0`; a unit test fails on git started
anywhere else in the native tool (REQ-2524). Every list of paths the native
tool reads from git is NUL-separated with `-z`, so an unusual path reads as it
is (REQ-2522). The harness writes git configuration only inside the
repository, and a unit test fails where the native tool, a shipped prompt or a
workflow names `git config` with `--global` or `--system` (REQ-2540).

A program holds two more rules: the first sign-off names the commit's author,
which `meow-scm check-message` holds where the trailer is required
(REQ-1312), and a line added to the record cites a pull request, never a
commit hash, which `paw check frozen` holds (REQ-3176). The `commit` skill
carries the rest: one decision or defect, one branch, one pull request and one
squashed commit on the trunk; short-lived branches from the one trunk; no
merge, tag, release or publish without an instruction; one branch in one
working tree, and a locked tree with its reason; a grown branch split; a force
push over a reviewed branch disclosed; and every commit signed and signed off
where the repository asks (REQ-1298, REQ-1306, REQ-1320,
REQ-1322, REQ-1312, REQ-1328, REQ-2534, REQ-2536, REQ-2538, REQ-2820,
REQ-2822).

Every commit reaching the trunk leaves it building with its checks passing
(REQ-2210): a record's work lands only as one squashed commit of a pull
request whose gate passed on its branch, `commit-guard` refuses a commit on
the trunk, and in this repository CI's `gate` job runs `mise run all` on every
pull request and on every push to the trunk.

### Restacking

`meow-git restack <branch>...` rebuilds a stack, given its branches from the
bottom layer up. It rebases each branch onto the one below it, the first onto
the trunk, in that order, and a branch whose base hasn't moved is left as it
is. Where `require_signatures` is true, the rebase signs again every commit it
writes, so the rebuilt stack stays signed. It pushes nothing. For each branch it updated, it prints
`updated: <branch>` and the push that publishes it,
`git push --force-with-lease=<branch>:<revision> origin <branch>`, where
`<revision>` is the remote-tracking revision it read before rewriting, so a
force push replaces only the revision last seen (REQ-1828).

A conflict stops the restack at that branch: it aborts the rebase, so neither
side is discarded, prints `conflict: <branch>` with the files in conflict, and
exits 1 (REQ-1826). Wherever it stops, it prints `updated:` for each branch it
rewrote and `not updated:` for each it didn't reach, and it never runs again on
its own to cover the gap (REQ-1824, REQ-1846). A branch with uncommitted changes in its
working tree, or checked out in another one, stops it before it rewrites
anything (REQ-2534), and so does a `[git]` table that declares no trunk.

### Tools that run operations

Where a tool such as a worktree manager documents no machine-readable output,
the harness uses it only to run an operation, and reads the state that results
from git (REQ-2608, REQ-3078). The harness calls no command that writes a message,
commits, rebases and removes a working tree in one go, such as worktrunk's
merge, and the `commit` skill lists each such command it never runs
(REQ-2610). Every commit message the harness uses is written by the `commit`
skill and passes `meow-scm check-message`, and a message a tool generated is
never used (REQ-2612). Where `require_signatures` is true, the harness uses no
workflow that rebases on its own, and a rebase after signing is a change the
harness signs again (REQ-2614). A summary a model wrote is never cited as
evidence, and appears only where a person reads a list (REQ-2616, REQ-3082).

The worktree manager the harness works with is worktrunk, which runs several
branches at once in working trees of one repository, each its own checkout,
and the harness uses it only through the operations above (REQ-2364).

The harness removes a working tree only in the foreground, when the person or
the step that made it asks, and never from a background job (REQ-2618). Where
working trees share files, they share only ignored build output and never
tracked source, and the harness reports a filesystem that can't share it
(REQ-2620, REQ-3088). The `commit` skill carries these rules beside its rules for one
branch in one working tree.

Where agents work in parallel in sparse working trees, the sparse paths list
every directory any of them reads, `.meowpaw/` and `.claude/` included, so a
step in one tree finds the profile and the settings (REQ-3052). Settings that
have to apply inside a working tree live in the repository root's
`.claude/settings.json`, which every tree checks out, because a session
started in a tree loads the settings at that tree's root (REQ-3054). A read
denial in settings is a strong default and never a boundary: a shell search
in a directory holding denied files still returns them, so no step relies on
a denial to keep a file out of an agent's reach (REQ-3056). The `commit`
skill and the implement step carry these rules.

### Not built yet

These are required and not built. Each waits on the condition it names, and
the record reads it as open until this section stops listing it.

- The harness MUST detect the version control system a repository uses and work through its commands, never assuming the default one. (REQ-1300) It waits until: A repository using the harness adopts a version control tool other than git, or the owner asks for one.
- Where a tool documents one of its output formats as stable, the harness MUST treat only that one as a contract. (REQ-2520) It waits until: A repository using the harness adopts a version control tool other than git, or the owner asks for one.
- Where a tool documents one of its output formats as stable, the harness MUST read any other format it emits as best effort. (REQ-3222) It waits until: A repository using the harness adopts a version control tool other than git, or the owner asks for one.
- The harness MUST record the signer, the key and the fingerprint alongside a signature verdict, so the verification can be re-checked later. (REQ-2532) It waits until: The harness keeps its own signature verdicts beside its evidence.
- Where a source-control tool has no read-only invocation, the harness MUST inspect through the read-only commands of the tool beneath it. (REQ-2542) It waits until: A repository using the harness adopts a version control tool other than git, or the owner asks for one.
- Where an operation is recorded in a log that makes it reversible, the harness MUST state that rather than rely on it silently. (REQ-2544) It waits until: The harness runs an operation git records in its reflog, such as a rebase or a reset.
- Where the source-control tool in use can't do something the repository depends on, the harness MUST report that capability as absent, the checks a repository's hooks carry included, and never assume the two tools are equivalent. (REQ-2546) It waits until: A repository using the harness adopts a version control tool other than git, or the owner asks for one.
- Where the tool is configured to drop signatures during ordinary work, the harness MUST report that for a repository that requires signatures. (REQ-2550) It waits until: A repository using the harness adopts a version control tool other than git, or the owner asks for one.
- Where a tool provides an identifier that survives a rewrite of the change it names, the harness MUST cite that identifier rather than the one that does not. (REQ-2552) It waits until: A repository using the harness adopts a version control tool other than git, or the owner asks for one.
- Where the harness asks a tool for machine-readable output through a template, the template MUST be one the harness stores and owns rather than a string assembled per call. (REQ-2554) It waits until: A repository using the harness adopts a version control tool other than git, or the owner asks for one.

## Failure paths

| Condition                               | What happens                                                                        |
| --------------------------------------- | ----------------------------------------------------------------------------------- |
| No profile or no `[git]` table          | Commit: nothing blocked. Push: messages checked; trunk and signing undeclared       |
| A commit on the declared trunk          | Blocked, exit 2, naming the trunk                                                   |
| A message `meow-scm` fails              | The push is blocked, naming the commit and each failure                             |
| `meow-scm` not found                    | The message check is reported unrun for every commit; the push isn't blocked on it  |
| An unsigned commit, signatures required | The push is blocked, naming the commit as unsigned                                  |
| Key material missing locally            | The push is blocked, naming the commit as unverifiable                              |
| Nothing to publish                      | The push goes through, and the hook says it checked no commits                      |
| A conflict during `restack`             | The rebase is aborted, the branch and its files named, the rest not updated, exit 1 |
| A `restack` branch with local changes   | Nothing is rewritten; the branch is named, exit 1                                   |
| `restack` with no trunk declared        | Nothing is rewritten; every branch is listed as not updated, exit 1                 |
| No binary for the machine's target      | The commit or push is denied, as every blocking hook's launcher denies              |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Refuses a commit on the trunk and checks every commit on a branch before it is pushed.

### What it depends on

`meow-git` lists `meow-core`, `meow-scm` in its `requires.toml`.

### What depends on it

No unit lists `meow-git` in its `requires.toml`.

### Where its data lives

The `[git]` table of `.meowpaw/profile.toml`.

### What crosses a trust boundary

A commit's signature is checked against a trusted key, and only a good signature from a trusted key passes.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-git` installs as a plugin from the marketplace, `plugins/meow-git/`, and ships as the Pi package `packages/meow-git/`.
