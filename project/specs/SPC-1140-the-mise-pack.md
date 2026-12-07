---
id: SPC-1140
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-0133,
    REQ-1316,
    REQ-2460,
    REQ-2462,
    REQ-2464,
    REQ-2465,
    REQ-2466,
    REQ-2467,
    REQ-2468,
    REQ-2470,
    REQ-2472,
    REQ-2473,
    REQ-2474,
    REQ-2476,
    REQ-2478,
    REQ-2479,
    REQ-2482,
    REQ-2490,
    REQ-2492,
    REQ-2496,
    REQ-2512,
    REQ-2500,
    REQ-2504,
    REQ-2506,
    REQ-2484,
    REQ-2488,
    REQ-2494,
    REQ-2498,
    REQ-2502,
  ]
---

# The mise pack

## Scope

This covers `meow-mise`, the pack that reads what mise resolves in a work tree
and binds the five stages to the tasks a repository declares. It states where
the pack detects mise, what `status` reports, what `bind` prints, what `check`
finds, and how each unresolved state reads.

It leaves running a stage to SPC-1040, which `meow-checks` implements: a bound
stage is a command in the profile like any other. The go-task pack shares
this pack's reports.

## Boundary

| Surface                                  | What it is                                                     |
| ---------------------------------------- | -------------------------------------------------------------- |
| `plugins/meow-mise/bin/meow-mise`        | The program: `status`, `bind` and `check`                      |
| `plugins/meow-mise/skills/mise/SKILL.md` | The skill that tells the model to use the program, never guess |
| `plugins/meow-mise/README.md`            | The unit's page                                                |
| `.meowpaw/profile.toml`, `[stages]`      | What `check` reads; the pack never writes it                   |

## Behaviour

### What the program runs and writes

The program writes no file, in the repository or outside it, and
`mise.local.toml` least of all, because that file is the user's and isn't
committed (REQ-2504). It runs `mise` for the version, the trust state, the
task listing, the configuration listing and one setting, and
`mise tasks info` for a task that declares arguments. It never runs
`mise trust`, never passes `--yes` and never runs a task (REQ-2466).

It exits 0 when the command reports what it was asked, 1 when `check` finds a
finding, 3 when a directory it reads is in one of the unresolved states under
"Failure paths", and 2 on a usage error.

### Detection

A directory is one mise configures when git tracks one of these in it, and the
program starts no `mise` where git tracks none (REQ-0133, REQ-2472):

- a configuration file: `mise.toml`, `.mise.toml`, `mise/config.toml`,
  `.mise/config.toml`, `.config/mise/config.toml` or `.config/mise.toml`;
- a `.toml` file directly under `mise/conf.d/`, `.mise/conf.d/` or
  `.config/mise/conf.d/`;
- an environment file, `mise.<name>.toml` or `.mise.<name>.toml`;
- a file under a task directory: `mise-tasks/`, `.mise-tasks/`, `mise/tasks/`,
  `.mise/tasks/` or `.config/mise/tasks/`.

The detection reads tracked paths alone, so it starts no `mise`.

### What `status` reports

`meow-mise status` reports once for each detected directory. Each report opens
with `scope: <directory>`, or `scope: <part> <directory>` where the profile's
`[parts]` declares a part holding it, `.` standing for the root, and a
`marker: <file>` line for each file that matched. It then reports, in this
order:

1. mise's version, from `mise --version` (REQ-2496, REQ-2512).
2. Each configuration directory's trust state, from `mise trust --show`.
3. A line saying the listing ran mise over the configuration, naming each
   committed configuration file whose templates call `exec`, because listing a
   trusted file evaluates them (REQ-2473).
4. The tasks, from `mise tasks ls --json --hidden`, under the heading
   `tasks resolved in this work tree, which may differ from what the
repository declares:`, never as what the repository declares (REQ-2460,
   REQ-2464).
5. The pinned tools each committed configuration file declares under
   `[tools]`, as `<tool> = <version> (<file>)`, and whether `mise.lock` is
   committed, present and not committed, or absent (REQ-2482).
6. The files mise loads configuration and environment from: each path
   `mise config ls --json` lists, and each `_.file` and `_.source` a committed
   file declares under `[env]`. It prints paths only and never a value
   (REQ-2490).
7. Each idiomatic version file at the root, `.python-version`,
   `.node-version`, `.nvmrc`, `.ruby-version`, `.go-version`,
   `.java-version` or `.terraform-version`, as `possibly inert` unless
   `mise settings get idiomatic_version_file_enable_tools` names its tool
   (REQ-2506).

Each task carries its source and one of three origins (REQ-2465):

| Origin           | Means                                                              |
| ---------------- | ------------------------------------------------------------------ |
| `repository`     | The listed source is a file git tracks in this repository          |
| `work tree only` | The listed source is inside the work tree and git doesn't track it |
| `outside`        | The listed source is outside the work tree                         |

A task a committed file declares, whose listed source is another file, is
reported as `replaced by <source>` (REQ-2500). A committed file declares a
task through a `[tasks.<name>]` table or as a file task under one of the five
task directories.

Under `blocked:` each task carries every block that stops `bind` using it:

| Block               | When                                                                                         |
| ------------------- | -------------------------------------------------------------------------------------------- |
| `hidden`            | The listing's `hide` is true (REQ-2479)                                                      |
| `asks for a person` | Its committed definition sets `confirm`, as a TOML key or a `#MISE confirm=` line (REQ-2478) |
| `needs <args>`      | `mise tasks info <name> --json` lists a required argument, named here (REQ-2476)             |
| `not committed`     | Its origin isn't `repository`, or it is replaced (REQ-2465, REQ-2500)                        |
| `unknown <field>`   | The listing lacks a field the block needs, so the program can't tell (REQ-2462)              |

A task declaring both `sources` and `outputs` carries `can skip as fresh:
freshness decided by mise, by a method it doesn't report`, which isn't a
block: `bind` binds it with `--force` (REQ-2470). A task outside a committed
file carries `confirm unknown`, because the program reads only committed
definitions.

### What `bind` prints

`meow-mise bind` prints a `[stages]` table to paste into the profile, from the
tasks resolved at the root. For each of the five stages it binds the task
whose name equals the stage, and no other: a task named `tests` or `unit`
isn't bound to `test` (REQ-2474). It never reads a task's `run` or `depends`
to choose (REQ-2492). It binds a task that carries no block, as:

```toml
[stages]
test = "mise run --force test"
```

`--force` makes mise run a task it would skip as fresh, so a bound stage that
passes ran (REQ-2468). Every binding carries it, so a task that gains
`sources` later stays bound correctly. Each stage it doesn't bind is printed as
a comment with the reason, such as `# lint: no task named lint` or
`# test: task test is blocked: asks for a person`. Work then goes through the
repository's own tasks, because each bound stage's command is the task
(REQ-1316).

### What `check` finds

`meow-mise check` reads the profile's `[stages]` and splits each stage's
command on `&&`, `||` and `;`. Each part that starts `mise run` names a task:
the first word after `mise run` and its flags. For each named task it reports
every block `status` would give it as a finding, and a task that can skip as
fresh, or that the listing can't say about, as a finding where the part lacks
`--force` or `-f`. A task the listing doesn't hold is the finding
`no task named <name>`. `check` ends with the count of findings and exits 1 on
any finding and 0 on none. A profile with no `mise run` in any stage reports
`nothing to check` and exits 0.

### Not built yet

These are required and not built. Each waits on the condition it names, and
the record reads it as open until this section stops listing it.

- Scripts declared in a package manager's manifest MUST be read only by the language pack that owns the manifest, and never also as a runner's tasks. (REQ-2484) It waits until mise reports in its listing which method decides freshness and whether a task asks for confirmation, or a repository depends on one of these.
- The harness MUST surface a warning that a remote source's checksum changed as a supply-chain event, and never as a difference in the work. (REQ-2488) It waits until mise reports in its listing which method decides freshness and whether a task asks for confirmation, or a repository depends on one of these.
- Where a runner's task can be shadowed by a file of the same name, the harness MUST report a task that isn't protected against it as unreliable. (REQ-2494) It waits until mise reports in its listing which method decides freshness and whether a task asks for confirmation, or a repository depends on one of these.
- The harness MUST NOT attribute interleaved output or a summarising exit status to one task where the run was parallel without output synchronisation or continued past its first failure. (REQ-2498) It waits until mise reports in its listing which method decides freshness and whether a task asks for confirmation, or a repository depends on one of these.
- Where the harness changes a declared tool version, it MUST update the lock recording the resolved version in the same change. (REQ-2502) It waits until mise reports in its listing which method decides freshness and whether a task asks for confirmation, or a repository depends on one of these.

## Failure paths

Four states would otherwise read as "no tasks", and each command reports
each as itself, unresolved, with exit status 3 (REQ-2467, REQ-2496, REQ-2512):

| State                             | Reported as                                                                                                                                                      |
| --------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| No detection marker               | `unresolved: not a mise repository`                                                                                                                              |
| `mise` isn't on `PATH`            | `unresolved: mise not found`                                                                                                                                     |
| Standard error says `not trusted` | `unresolved: untrusted <directory>; a person runs mise trust <directory> after reading it`, or `unresolved: untrusted: <last lines>` where no directory is named |
| mise rejects a flag               | `unresolved: environment: mise <version> predates <flag>`, or `unresolved: meow-mise defect: <flag>` at or above 2026.9.11                                       |

A listing that isn't a JSON array of objects each holding a string `name` and
`source` is `unresolved: unrecognised shape`, with the first 200 characters
of what mise printed (REQ-2462). Any other non-zero exit from the listing is
`unresolved: mise failed`, with its exit status and the last lines of its
standard error, and never an empty list.

The pack was tested on mise 2026.9.11, so a flag mise rejects below that
version is the environment's failure, and one it rejects at or above it is a
defect in the pack.

`check` with no profile, or a profile that doesn't parse, reports it as
unresolved with exit status 3, because a check that read nothing hasn't
passed.

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Binds the five stages to the tasks mise resolves in a work tree.

### What it depends on

`meow-mise` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-mise` in its `requires.toml`.

### Where its data lives

It reads the runner's configuration in the work tree, and the bindings it prints belong in `[stages]` of the profile.

### What crosses a trust boundary

It runs `mise` to list tasks, which evaluates a trusted file's templates. It never runs `mise trust` and never passes `--yes`, and an untrusted directory is reported as unresolved.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-mise` installs as a plugin from the marketplace, `plugins/meow-mise/`, and ships as the Pi package `packages/meow-mise/`.
