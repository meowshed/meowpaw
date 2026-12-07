---
id: SPC-1210
artifact: spec
status: live
revised: 2026-12-06
states: [REQ-2214, REQ-2216, REQ-2196, REQ-2198, REQ-2200, REQ-5100]
---

<!-- Written to the writing standard meow-prose ships: lead with the answer, give each rule its reason in the same sentence, and show the failing case. -->

# The repository's files on the code host

## Scope

This covers what this repository keeps under `.github/` for GitHub to read:
the files a newcomer needs before contributing, and the rules every workflow
holds. It states where each file sits, what a workflow may and may not do, and
the two checks under `tools/` that hold both.

It leaves the release's archives, its attestation and the build to SPC-1080,
signing, `.github/allowed_signers` and the push guard to SPC-1060, and the
rules a contributor follows to `CLAUDE.md`, which no file here repeats. The
harness writes none of these files into another repository.

## Boundary

| Surface                            | What it is                                                |
| ---------------------------------- | --------------------------------------------------------- |
| `.github/CONTRIBUTING.md`          | How to contribute, pointing at `CLAUDE.md` for the rules  |
| `.github/SECURITY.md`              | How to report a vulnerability privately                   |
| `.github/CODE_OF_CONDUCT.md`       | The behaviour expected of everyone taking part            |
| `.github/CODEOWNERS`               | Who owns which paths, and so who reviews a change to them |
| `.github/ISSUE_TEMPLATE/`          | The templates an issue opens with                         |
| `.github/pull_request_template.md` | The template a pull request opens with                    |
| `.github/workflows/*.yml`          | The workflows CI runs                                     |
| `tools/check_community.py`         | The check that the six community files are present        |
| `tools/check_workflows.py`         | The check that every workflow holds the rules below       |
| The `test` stage                   | Runs both checks, as `.meowpaw/profile.toml` binds it     |

## Behaviour

### The community files

The repository carries six files for a newcomer: how to contribute, how to
report a vulnerability, what behaviour is expected, who owns what, and a
template for an issue and one for a pull request (REQ-2214). Each sits under
`.github/`, where GitHub reads it for its community profile, even where the
root would read better in a directory listing (REQ-2216).

`CONTRIBUTING.md` points at `CLAUDE.md` for every rule a contributor follows
and repeats none of them, because `CLAUDE.md` is the only instruction file and
a second copy drifts. `SECURITY.md` names a private route for a report, so a
vulnerability doesn't arrive as a public issue. The pull request template asks
for what the change does, the record that authorises it, the evidence that it
works and what a reviewer reads first, in that order, as the writing standard
asks of a pull request.

`tools/check_community.py` reads `.github/` alone and fails, naming the file,
when any of the five files is missing or `ISSUE_TEMPLATE/` holds no template.
It doesn't count `ISSUE_TEMPLATE/config.yml` as a template, because GitHub
reads that file as the template chooser's settings.

### The workflows

Every workflow under `.github/workflows/` declares `permissions:` at its top
level with `contents: read` and nothing wider, and grants write access only on
the job that needs it, in that job's own `permissions:` (REQ-2196).

No workflow checks out a pull request's code under `pull_request_target`,
`workflow_run` or any other trigger that runs with a write token or the
repository's secrets (REQ-2198).

No value the workflow doesn't control reaches a `run:` line by expression: a
step passes an issue's title, a branch name, a pull request's body or any
other value of `${{ github.event.* }}`, `${{ github.head_ref }}` or
`${{ matrix.* }}` through its `env:` block, and the script reads the
environment variable (REQ-2200). A `run:` line holds no `${{` at all, so the
check keeps no list of trusted contexts.

No workflow runs a model call, names a model credential, or runs the
measurement of a prompt, because a model call costs money and the owner keeps
it out of continuous integration (REQ-5100).

No `run:` step changes how the repository is governed, because a change to a
setting, a protection or a workflow's configuration is one a person asks for.
`meow-github`'s governance guard, which the specification of the native tool
states, decides which command does, so the gate and the hook read a command
the same way.

No `run:` step pipes `npm publish` into another command, because a pipeline's
exit status is its last command's, and a failed publish would then read as
passed.

`tools/check_workflows.py` reads every workflow file and fails, naming the
file and the line, on each of these:

- a missing top-level `permissions`, or a top-level permission other than
  `contents: read`;
- `pull_request_target` or `workflow_run` in a workflow that also runs
  `actions/checkout`;
- `${{` inside a `run:` value;
- `mise run eval`, `ANTHROPIC_API_KEY` or `CLAUDE_CODE_OAUTH_TOKEN` anywhere in
  the file;
- a `run:` command the governance guard asks about;
- `npm publish` inside a pipeline.

The check fails where `.github/workflows/` holds no workflow file, because a
check over nothing is no pass.

## Failure paths

| Condition                                               | What happens                                                         |
| ------------------------------------------------------- | -------------------------------------------------------------------- |
| A community file is missing from `.github/`             | `check_community.py` fails, naming the file                          |
| A community file sits only at the root                  | It counts as missing, because the check reads `.github/` alone       |
| A workflow has no top-level `permissions`               | `check_workflows.py` fails, naming the file                          |
| A workflow grants write access at its top level         | `check_workflows.py` fails, naming the file and the permission       |
| `pull_request_target` or `workflow_run` with a checkout | `check_workflows.py` fails, naming the file and the trigger          |
| `${{` inside a `run:` value                             | `check_workflows.py` fails, naming the file and the line             |
| A workflow names the suite's task or a model credential | `check_workflows.py` fails, naming the file and the line             |
| A `run:` step changes governance                        | `check_workflows.py` fails, naming the file, the line and the change |
| `npm publish` inside a pipeline                         | `check_workflows.py` fails, naming the file and the line             |
| `meow-github` can't run to judge a command              | `check_workflows.py` fails, naming the workflow as unresolved        |
| A workflow file doesn't parse                           | `check_workflows.py` fails, naming the file and the parse error      |
| No workflow file exists                                 | `check_workflows.py` fails, saying it found none                     |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

States the files this repository keeps under `.github/` for GitHub and the rules its workflows hold.

### What it depends on

`tools/check_workflows.py` runs `meow-github governance-guard` to judge a workflow's commands.

### What depends on it

unanswered

### Where its data lives

In `.github/` in this repository.

### What crosses a trust boundary

What a workflow may and may not do is stated under this document's Behaviour, and `tools/check_workflows.py` holds it.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

GitHub reads the files from `.github/` in this repository, and the harness writes none of them into another repository.
