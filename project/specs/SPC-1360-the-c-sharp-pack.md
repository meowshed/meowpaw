---
id: SPC-1360
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-0078,
    REQ-2340,
    REQ-2416,
    REQ-2420,
    REQ-2422,
    REQ-2424,
    REQ-2428,
    REQ-2432,
    REQ-2434,
    REQ-2442,
    REQ-2448,
    REQ-2450,
  ]
---

# The C# pack

## Scope

This covers `meow-csharp`, the language pack for C# on .NET: what `status`,
`bind` and `check` do. SPC-1190 states what every language pack keeps, and
this document states only what is C#'s. The supply-chain audit, a preview
opt-in and migrating a solution to `.slnx` are left to the skill, because no
command reports them.

## Boundary

| Surface                                                            | What it is                                            |
| ------------------------------------------------------------------ | ----------------------------------------------------- |
| `plugins/meow-csharp/bin/meow-csharp`                              | The program: `status`, `bind` and `check`             |
| Each tracked `*.sln`, `*.slnx`, `*.slnf` and `*.csproj`            | The markers, and the target each stage builds         |
| `global.json`                                                      | The pinned SDK, its `rollForward` and the test runner |
| `Directory.Build.props`, `Directory.Build.targets`, each `.csproj` | The settings `bind` and `check` read                  |
| `.csharpierrc*`, `csharpier.yaml`, `.config/dotnet-tools.json`     | What shows the repository configured CSharpier        |

Besides git, the program lists the SDK directories under the `dotnet` root to
compare them with the pin, and starts no .NET tool. The README and the skill
say the pack is current as of the .NET 10 SDK and CSharpier's `check`
command, read from their documentation and not observed running.

## Behaviour

### Detection

A directory activates the pack where git tracks a `*.sln`, `*.slnx`, `*.slnf`
or `*.csproj` file in it (REQ-2340). A project in a directory that holds a
solution, or below one, is covered by that solution and activates nothing of
its own (REQ-0078).

A directory's target is its one `*.slnx` or `*.sln`, then its one `*.slnf`,
then its one `*.csproj`. Where the first of these levels that holds any file
holds two, the directory has no target, and `bind` leaves every stage that
builds unbound, naming both files, because the pack never picks between them
(REQ-2420).

### The pinned SDK

Where `global.json`, in the directory or the nearest directory above it, sets
`sdk.version`, the pack compares the pin with the SDKs installed under the
`dotnet` root: `$DOTNET_ROOT`, or the directory holding the `dotnet` that
`PATH` finds, with links resolved (REQ-2428). The pin is met where an
installed SDK satisfies the `rollForward` policy, `patch` where none is set.
An unmet pin prints `unresolved: dotnet <pin> pinned, <installed> installed`,
naming every installed SDK or `none`. `status` and `bind` then exit 3, and
`bind` still prints its table with the pin's line above it, because every
bound command runs through `dotnet`, which applies the pin itself, so the
commands stand once the SDK is installed.

### What `status` reports

For each directory, after its scope and marker lines:

1. `sdk: <pin> pinned in <file>, rollForward <policy>, installed: <versions>`,
   or `sdk: not pinned, dotnet runs the newest SDK installed`.
2. `test runner: <runner>`, the one `global.json` selects in `test.runner`, or
   `VSTest`.
3. `formatter: CSharpier, configured in <file>`, or `formatter: none
configured`.
4. `analysis level: <level>`, or `analysis level: not set, the SDK's default
applies`.
5. `target: <file>`, or `target: none, <a> and <b> both qualify`.
6. `unresolved: <reason>` where the pin isn't met.

`status` and `bind` need no profile: with none, they go on as if it declared
no stage. Where the profile doesn't parse, they print `unresolved: the profile
doesn't parse: <message>` and exit 3, as `check` does, and `bind` prints no
table.

### What `bind` prints

Every bound command restores explicitly and passes `--no-restore` after it,
because each later command otherwise restores again (REQ-2448). Every bound
command passes one `--artifacts-path`,
`"${MEOWPAW_STATE_DIR:-${XDG_STATE_HOME:-$HOME/.local/state}/meowpaw}/packs/meow-csharp/$(git rev-parse --show-toplevel)/<directory>"`,
so `bin` and `obj` never land beside a project (REQ-2442). The shell expands
it when the stage runs, under the harness's state directory and one for each
work tree, because a profile names no path that holds on one machine alone.
`<directory>` is `root` or the directory's path, with punctuation other than
`.`, `_`, `-` and `/` turned into `-`. Below, `<restore>` stands
for `dotnet restore <target> --artifacts-path <out> &&`.

| Stage    | Printed as                                                                       | When                                                                                                                                                                                                                     |
| -------- | -------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `format` | `dotnet csharpier check .`                                                       | CSharpier's configuration is in the directory, under it or above it                                                                                                                                                      |
| `format` | `# format: unbound, ...`                                                         | Otherwise, naming that `dotnet format` restores into `obj/` beside each project                                                                                                                                          |
| `lint`   | `<restore> dotnet build <target> --no-restore --artifacts-path <out>`            | `TreatWarningsAsErrors` evaluates to `true` for every project, as `check` reads it                                                                                                                                       |
| `lint`   | `# lint: unbound, ...`                                                           | Otherwise, because the compiler then fails on no analyser finding (REQ-2422)                                                                                                                                             |
| `check`  | `<restore> dotnet build <target> --no-restore --artifacts-path <out>`            | Always                                                                                                                                                                                                                   |
| `test`   | `<restore> dotnet test <target> --no-restore --artifacts-path <out> <trx>`       | A project's `PackageReference` includes `Microsoft.NET.Test.Sdk`, `xunit`, `NUnit` or `MSTest`, or a package named for one of them with a further `.<part>`, its `Sdk` is MSTest's, or it sets `IsTestProject` to `true` |
| `test`   | `# test: unbound, ...`                                                           | Otherwise                                                                                                                                                                                                                |
| `build`  | `<restore> dotnet build <target> --no-restore -c Release --artifacts-path <out>` | Always                                                                                                                                                                                                                   |

Under VSTest, `<trx>` is `--logger trx --results-directory <out>/test`, so the
test result is a TRX report outside the tree (REQ-2416). Where `global.json`
sets `test.runner` to `Microsoft.Testing.Platform`, `test` names its target
with `--solution` or `--project` and ends with `--results-directory
<out>/test -- --report-trx`, and a comment says that mode takes
`--artifacts-path` from .NET 11 and `--report-trx` needs
`Microsoft.Testing.Extensions.TrxReport`. Under `check`, a comment names the
`AnalysisLevel` lint and check run at, or says the SDK's default applies
(REQ-2432). `build` uses the `Release` configuration, as `dotnet publish`
does by default.

Where several directories activate, each stage joins each directory's command
with `&&`, each in a subshell that changes to its directory, and each
directory that leaves the stage unbound or unresolved is a comment of one form,
`# <stage>: unbound, in <dir>, <reason>`, with `unresolved` for an unresolved
one.

### What `check` finds

The pack reads each MSBuild file as XML, so an element inside a comment sets
nothing, and reads `.config/dotnet-tools.json` as JSON, where CSharpier is
configured by a `csharpier` key under `tools` (REQ-2424). It evaluates no
`Condition`, so a property set under one counts as set.

`check` reads each project under the directory as MSBuild evaluates it: the
nearest `Directory.Build.props` above the project alone, because MSBuild stops
at the first it finds, then the project, then the nearest
`Directory.Build.targets`, which MSBuild imports after the project body. A
setting takes its last definition in that order, because a later definition
overrides an earlier one. A directory holding no project is read from its two
nearest files alone. `check` prints a finding for each setting some project
doesn't get (REQ-2434):

| Finding                                                     | When                                                |
| ----------------------------------------------------------- | --------------------------------------------------- |
| `<dir>: Nullable isn't enabled`                             | A project's `Nullable` doesn't evaluate to `enable` |
| `<dir>: TreatWarningsAsErrors isn't set`                    | A project's `TreatWarningsAsErrors` isn't `true`    |
| `<dir>: AnalysisLevel isn't set, the SDK's default applies` | A project's evaluation sets no `AnalysisLevel`      |

Where every project sets an `AnalysisLevel`, `status` and the note under
`check` name each level the projects set.

An unmet pin prints `unresolved: in <dir>, <reason>`, and exits 3 where nothing
else is a finding. With no finding, `check` names the three settings it read
(REQ-2432).

### Generated files

The solution and project files, `global.json`, `Directory.Build.props` and
`.config/dotnet-tools.json` are project state to commit. `bin/` and `obj/`,
which `dotnet build` and `dotnet restore` write beside each project when no
artifacts path is passed, are cache to ignore (REQ-2450). The README states
both.

### What the skill carries

The skill forbids running `dotnet format` where the repository configured
CSharpier or CSharpier where it didn't, turning on `-warnaserror`, an analysis
level or a nullable context the repository didn't set, reporting NU1900 or
NU1905 as a vulnerability, and reporting `dotnet list package --vulnerable`
without `--include-transitive`.

`reviewing.md` carries what a C# reviewer checks that no command reports:
nullable warnings left as suggestions, `async` and `ConfigureAwait` at a
library boundary, the scope of each `using`, what `==` means on a record,
where package versions live, the test framework's conventions, a preview
opt-in, and a solution not yet migrated to `.slnx`.

## Failure paths

SPC-1190 lists the failures every pack shares.

| State                                  | Reported as                                                                | Exit                                 |
| -------------------------------------- | -------------------------------------------------------------------------- | ------------------------------------ |
| No installed SDK meets the pin         | `unresolved: dotnet <pin> pinned, <installed> installed`                   | 3, or 1 from a `check` with findings |
| Two candidate targets in one directory | each stage that builds `# <stage>: unbound, <a> and <b> both qualify, ...` | 0                                    |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Detects C# on .NET, compares the pinned SDK with the installed ones, binds its stages and checks its configuration.

### What it depends on

`meow-csharp` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-csharp` in its `requires.toml`.

### Where its data lives

It holds none of its own: it reads the files git tracks, the profile and the SDK directories, and writes no file. The stages it binds write under `packs/meow-csharp/` in the harness's state directory, one directory for each work tree.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-csharp` installs as a plugin from the marketplace, `plugins/meow-csharp/`, and ships as the Pi package `packages/meow-csharp/`.
