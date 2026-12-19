---
reader: someone whose meowpaw unit just refused, blocked or reported something they didn't expect
answers: what each message a unit prints means, why it appeared and what fixes it
kind: troubleshooting
describes:
  [
    meow-core@0.14.0,
    meow-git@0.7.4,
    meow-github@0.19.2,
    meow-flow@0.57.0,
    meow-prose-gate@0.8.4,
    meow-scm@0.10.0,
    meow-checks@0.15.4,
  ]
---

# Troubleshooting

Each entry starts from the message a unit prints, or from what you see, then
says why it happened and what fixes it.

## No paw executable was found for this machine

`no paw executable was found for this machine` means a unit's program couldn't
find its binary for your operating system and processor. `meow-checks` then
reports every stage unresolved, `meow-scm` reports the message unchecked and
exits 3, `meow-github history` names the machine and exits 3, and `paw` reports
the record as not checked. A hook that stops a call denies it instead, with
exit 2: `meow-git`, `meow-github`, `meow-prose-gate` and `meow-loop`'s guard
name the machine and the command that installs `meow-core`, to run in a
terminal outside the session, because the same hook denies the command that
would run it from inside.

`meow-core` ships the shared `paw` binary for macOS, Linux and Windows on
arm64 and x86_64. If your machine is one of those six, `meow-core` was either
not installed or installed from a GitHub source copy without binaries, so
reinstall `meow-core` from the marketplace:

```bash
claude plugin marketplace update meowpaw
claude plugin install meow-core@meowpaw
```

If your machine is none of the six, the unit can't run its checks there, and
it keeps reporting them as unchecked, never as passed.

## A stage is unresolved

`unresolved` means `meow-checks` ran nothing for that stage and reports nothing
as passed. The words after it say why:

- `undeclared: the profile doesn't name it`: `.meowpaw/profile.toml` has no
  command for the stage. If your repository has that check, declare it under
  `[stages]`, such as `lint = "./scripts/lint"`. If it doesn't, unresolved is
  the right answer, and you can leave it.
- `no profile`: `.meowpaw/profile.toml` doesn't exist at the repository's
  root. Create it and declare each stage under `[stages]`.
- `malformed declaration: the value isn't one command`: the stage's value is
  a list or a table. Write one command as a string, joining several with `&&`.
- `profile unparseable`: the file isn't valid TOML, and the words after it
  say on which line and what the parser found, such as
  ``line 3: unclosed table, expected `]` ``. Fix the file.

## doctor reports a finding

`meow-checks doctor` ends each finding with what it concerns, and exits 1
where one concerns the repository and 3 where every one is this machine's:

- `finding: machine:` and a program that isn't on this machine's `PATH`: the
  stage's command starts a program your machine doesn't have. The repository
  isn't broken. Install the program, through the toolchain declaration the
  repository keeps where it keeps one, and run `doctor` again.
- `finding: repository:` and a stage that is unresolved: the profile declares
  no command for the stage there. A part's profile declares every stage the
  part needs, because a part never takes the root's. The kinds are those
  under [A stage is unresolved](#a-stage-is-unresolved).
- `finding: repository:` and a path the repository doesn't hold: the command
  names a relative path that doesn't exist, such as a script nobody
  committed. Commit it or correct the command.
- `finding: repository:` and an unknown key: see
  [A setting has no effect](#a-setting-has-no-effect).

A pack missing from the `pack:` lines isn't installed beside `meow-checks`,
so it couldn't report its marker. Install it to see what it detects.

## --part names no declared part

`meow-checks run: --part <name> names no declared part, so nothing ran` means
the root profile's `[parts]` has no part of that name. The message lists the
parts it does declare. Run again with one of them, or declare the part under
`[parts]` as `<name> = "<directory>"`.

## A setting has no effect

`unknown key: stages.tset` means `.meowpaw/profile.toml` holds a key that no
unit of the harness reads, so the setting did nothing. Every command that
reads the profile names such a key and goes on with the exit status it would
have had, because a profile written for a newer unit must still work with an
older one. Correct the key's spelling, here `test`, or remove it. If the
documentation of a unit names the key, update that unit, because the
installed version predates the key.

## A commit on the trunk was refused

``refused a commit on `main`, the trunk this repository declares`` means
`meow-git` stopped a commit on the branch you declared as the trunk under
`[git]`, so every change reaches it through a branch and a review. Create a
branch and commit there:

```bash
git switch --create fix/the-change
```

## A push was refused

`refused the push; 1 problem in the 1 commit it would publish` means
`meow-git` checked the branch and each commit the push would publish and
found a problem, listed under the message. The problem is one of these:

- `branch name: it carries a date` or `the author's name`: the code host already
  stores both. Rename the branch for the change, with
  `git branch -m fix/the-change`.
- `is unsigned`: the repository declares `require_signatures = true`, and a
  commit carries no signature. Sign the latest commit with
  `git commit --amend -S --no-edit`, or every unpublished commit with
  `git rebase --exec 'git commit --amend -S --no-edit' origin/main`.
- `signed by a key this repository doesn't trust`: the key isn't in the
  allowed signers file git reads. Add your public key to that file.
- `is signed, but the signature is unverifiable here`: git has no allowed
  signers file configured, so it can't check any signature. Run
  `git config gpg.ssh.allowedSignersFile <path to the repository's list>`.
- a message problem, such as a subject over the limit: the commit message
  breaks the convention `meow-scm` checks. Reword it with
  `git commit --amend`.

## A commit message has problems

`don't use this message until they are fixed` means `meow-scm` found the
message breaks the convention your profile declares under `[commits]`, or
credits a tool. Each problem names its line and what is wrong, such as
`subject length: 74 characters, over the limit of 72`. Fix each line it names
and check the message again.

If `meow-scm` exits 3, your profile declares no convention, so it checked the
ban on crediting a tool alone. Declare your convention under `[commits]` to
have it checked.

## The prose gate blocked a publish

`meow-prose-gate` blocked a commit, a pull request, an issue, a comment or a
release note, and Claude Code shows its reason as `P1 | "span" | fix`, one line
per problem. P1 is an idiom from the gate's list of fifteen, P2 a line holding
only bold text, and P3 text hidden in a file the gate can't read. J1 is any
other idiom, J2 an acronym used before it is expanded, and J3 a bold phrase
opening a paragraph. A model judged J1 to J3 twice, and the gate blocked only
because both judgements reported the same span. The span is copied from the
command, so you can find it there. Claude Code rewrites the text from the
reason and publishes again. If you ran the command yourself, or the retry is
blocked too, apply the fix the reason names. If the span is inside code or a
path the gate should have skipped, or a J finding names text that breaks no
rule, that is a defect in the gate: report it with the command.

If the gate denies a command with `denied` and `no paw executable was found`, the
unit carries no binary for your machine, so it stopped the command it would
have checked, and that includes every `git` and `gh` command its hook matches.
Reinstall `meow-core` from a terminal outside the session.

If Claude Code shows `the judged rules were not checked`, the gate couldn't
ask its judge, and the message names why: `claude` isn't on the path, a call
failed or ran past 45 seconds, or the answer didn't match the gate's schema.
The gate checked P1 to P3 only and let the publish through. Check that
`claude -p` runs in your shell, and publish again if you want J1 to J3
checked.

## A step is not ready

`paw ready implement: not ready` means the step you asked for needs an
approved input, and `paw` lists what is missing below the message, such as a
decision that carries no plan. Approve the input or write what it lacks, then
run the step again. If you run `/meow-flow:run` with
nothing newly approved, it says what it is waiting on.

## The record holds epics or tasks

`the record holds epics or tasks, a form SPC-1070 states is retired; run paw upgrade` means
your record still has `epics/` or `tasks/` at its root, and every `paw` command
but `upgrade` stops until you move it. Run `/meow-flow:upgrade`, which previews
the move with `paw upgrade`, makes it with `paw upgrade --write` and leaves the
result in one pull request. Once that merges, run the skill again to retire the
archived tasks' issues with `meow-github upgrade`.

## meow-verbs is now meow-checks

`meow-verbs is now meow-checks` means the unit you installed as `meow-verbs`
was renamed, and the copy under the old name is a stub with no skill and no
program. The marketplace no longer lists the stub, so an install made before
the removal keeps its cached copy and goes on printing this notice. Move the
install:

```bash
claude plugin install meow-checks@meowpaw
claude plugin uninstall meow-verbs@meowpaw
```

Your `.meowpaw/profile.toml` stays as it is: the `[stages]` table and the five
stage names didn't change.

## meow-method is now meow-flow

`meow-method is now meow-flow` means you still have the stub installed under
the unit's old name. The marketplace no longer ships it, so it gets no update.
Move the install:

```bash
claude plugin install meow-flow@meowpaw
claude plugin uninstall meow-method@meowpaw
```

## GitHub's client couldn't run

`gh couldn't run` means `meow-github` couldn't start GitHub's own client,
`gh`, which it reads GitHub through. Install `gh` and sign in:

```bash
gh auth login
```

`unread` means `gh` ran, but a listing failed. The report names the listing
and what GitHub said, and lists what was read before it stopped. Fix what
GitHub reported, such as a missing permission, and run it again.

## Replies don't follow the reply shape

`meow-core` sets the shape of every reply: the command or path first, a
failure as its cause, location and fix, and no preamble or recap. Its
`SessionStart` hook (`reply-shape`) injects the reply shape automatically on
start, resume, clear and compaction, so replies follow it even without
selecting the output style. If the hook is disabled or you want the output
style active explicitly, select it yourself:

```text
/output-style meow-core:meow
```
