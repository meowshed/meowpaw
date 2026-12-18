---
id: SPC-1340
artifact: spec
status: live
revised: 2026-12-18
states:
  [
    REQ-2334,
    REQ-0133,
    REQ-0078,
    REQ-2412,
    REQ-2414,
    REQ-2420,
    REQ-2428,
    REQ-2432,
    REQ-2434,
    REQ-2436,
    REQ-2450,
  ]
---

# The Go pack

## Scope

This covers `meow-go`, the language pack for Go: `status`, `bind`, `check` and
`toolchain`. SPC-1190 states what every language pack keeps, and this document
states only what is Go's. The pack leaves the evidence recipe with `gotestsum`
and `-artifacts`, the `go fix` modernisers and the vulnerability scan unbound,
because none of them is one of the five stages.

## Boundary

| Surface                              | What it is                                                           |
| ------------------------------------ | -------------------------------------------------------------------- |
| `plugins/meow-go/bin/meow-go`        | The program: `status`, `bind`, `check` and `toolchain`               |
| Each tracked `go.mod`                | The marker, the `go` and `toolchain` lines and the `tool` directives |
| `go.work` at the root                | Reported by `status`                                                 |
| `.golangci.yml` and its siblings     | The linter's configuration, read by `bind` and `check`               |
| `staticcheck.conf`                   | What shows the repository configured staticcheck                     |
| `.meowpaw/profile.toml`, `[go] race` | `false` turns the race detector off in `test`; absent means on       |

`toolchain` runs `go version` with `GOTOOLCHAIN=local`, and no other command of
the pack starts a Go tool. Its README and skill say it was observed against Go
1.26 and the golangci-lint v2 configuration shape.

## Behaviour

### Detection

A work tree holds Go where git tracks a `go.mod`, wherever it lies (REQ-2334,
REQ-0133). `status` reports once for each module, opening it with its scope
line (REQ-0078).

`bind` and `toolchain` work on one module. Where git tracks two or more
`go.mod` files, no `./...` reaches across them, so `bind` prints every stage `#
<stage>: unresolved, several Go modules and no single command reaching them:
<files>` and exits 0, and `toolchain` prints that reason as `unresolved:` and
exits 3. A single module below the root is reached with `cd <directory> &&` in
front of each command.

`status`, `bind`, `check` and `toolchain` all need the profile, and each
prints `unresolved: no profile at .meowpaw/profile.toml` and exits 3 where
there is none.

### What `status` reports

For each module, in this order:

1. The scope line and `marker: <file>`.
2. `go: <version> minimum`, from the `go` line, or `go: no go line`.
3. `toolchain: <name> pinned in <file>` where a `toolchain` line names one.
4. `tool: <package>` for each `tool` directive.
5. `golangci-lint: <file>, version <n>`, `golangci-lint: <file>, declares no
version`, or `golangci-lint: no configuration tracked`, for the linter
   configuration nearest the module.

Then, once: `workspace: go.work tracked` where git tracks a `go.work` at the
root, and `race detector: on` or `race detector: off, as [go] race = false
records` (REQ-2414).

### What `bind` prints

Each stage takes the first row that applies:

| Stage    | Printed as                                           | When                                                                                  |
| -------- | ---------------------------------------------------- | ------------------------------------------------------------------------------------- |
| `format` | `test -z "$(gofmt -l .)"`                            | No golangci-lint configuration with a `formatters` section                            |
| `format` | `# format: unresolved, <file> configures formatters` | A `formatters` section, because `golangci-lint fmt --diff` states no exit status      |
| `lint`   | `golangci-lint run`                                  | A `.golangci.yml`, `.yaml`, `.toml` or `.json` file                                   |
| `lint`   | `staticcheck ./...`                                  | A `staticcheck.conf` and no golangci-lint configuration                               |
| `lint`   | `# lint: unbound, looked for <files>`                | Neither                                                                               |
| `check`  | `go vet ./...`                                       | Always, because the compiler is `build` and `vet` has the findings with no other home |
| `test`   | `go test -race ./...`                                | `[go] race` isn't `false`                                                             |
| `test`   | `go test ./...`                                      | `[go] race = false`, with a comment recording it                                      |
| `build`  | `mkdir -p "<out>" && go build -o "<out>/" ./...`     | Always                                                                                |

`gofmt`, `go vet`, `go build` and `go test` ship with Go and are configured by
the module, so they bind from `go.mod` alone. The pack reads the golangci-lint
configuration and `staticcheck.conf` nearest the module, in its directory or
above it. `lint` binds the linter the repository configured, golangci-lint
before staticcheck where both are, naming the other under the stage
(REQ-2420). Under a golangci-lint `lint`, a comment says `golangci-lint
linters` lists the linters the configuration enables.

`go test` runs each documentation example that states its output, so `test`
runs them (REQ-2412). The race detector is on unless the profile records
otherwise (REQ-2414). `go build ./...` writes an executable into the module's
directory when `./...` matches a single main package, so `build` passes `-o` a
directory outside the tree and makes it first (REQ-2442). `<out>` is
`${MEOWPAW_STATE_DIR:-${XDG_STATE_HOME:-$HOME/.local/state}/meowpaw}/packs/meow-go/$(git rev-parse --show-toplevel)/<dir>`,
with the root written `root`, one for each work tree, which the shell expands
when the stage runs.

Where a `toolchain` line names a version, such as `go1.26.0`, a comment says
the go command runs that toolchain and that `meow-go toolchain` compares it
with the installed one (REQ-2428). A tracked `mise.toml`, `.mise.toml`,
`Taskfile.yml` or `Taskfile.yaml` at the root is named in a comment with the runner's pack.

### What `check` finds

`check` reads the golangci-lint configuration nearest each module, and each
finding names the file (REQ-2434):

| Finding                                                           | When                                                                                                     |
| ----------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| `<file>: declares no version "2", so it is a v1 configuration`    | The configuration has no top-level `version: "2"`                                                        |
| `<file> names <linter>, which golangci-lint v2 merged or removed` | It names `stylecheck`, `gosimple`, `disable-all` or `enable-all` in `linters`, its lists or its settings |
| `<file> doesn't parse as <format>: <message>`                     | The configuration isn't valid YAML, TOML or JSON                                                         |

`check` then prints the supply-chain check, with or without findings. Where
`govulncheck` is a `tool` directive or a word of a stage's command, the line is
`supply chain: govulncheck: covers direct and transitive dependencies, and
reports a vulnerable dependency only where the code reaches it, so
reachability` (REQ-2436). Where it is neither, the line is `supply chain: none
configured`.

With no finding, `check` prints `no findings; rule groups enabled: the
golangci-lint configuration's shape, the linters it names` before the
supply-chain line (REQ-2432).

### What `toolchain` compares

`meow-go toolchain` reads the pin, the `toolchain` line of the module's
`go.mod`. A `go` line alone is a minimum and not a pin. It runs `go version` in
the module's directory with `GOTOOLCHAIN=local`, so the go command doesn't
switch to the pin and report it as installed, and compares the installed
version with the pin, to the pin's precision (REQ-2428):

| State                                       | Printed as                                                | Exit |
| ------------------------------------------- | --------------------------------------------------------- | ---- |
| No `toolchain` line                         | `toolchain: nothing pinned`                               | 0    |
| A toolchain name with no version, `default` | `toolchain: <file> pins the <name> toolchain, no version` | 0    |
| The installed version matches               | `toolchain: go <pin>, pinned in <file> and installed`     | 0    |
| The installed version differs               | `unresolved: go <pin> pinned, <version> installed`        | 3    |
| `go` exits non-zero                         | `unresolved: go <pin> pinned, none installed: <line>`     | 3    |
| `go` isn't on `PATH`                        | `tool absent: go`                                         | 3    |
| `go` prints no version                      | `tool broken: go printed <first line>`                    | 3    |

### Generated files

`go.mod`, `go.sum`, `go.work`, `go.work.sum`, the golangci-lint configuration
and a `vendor/` directory the repository vendors are project state to commit.
Test binaries (`*.test`), coverage profiles and a directory a run keeps with
`-artifacts` are cache to ignore (REQ-2450).

### What the skill carries

The skill forbids writing a v1-shaped golangci-lint configuration, running `go
fix` in place during a check, reporting a `go fix` suggestion as a defect, and
treating a scan without reachability as `govulncheck`.

`reviewing.md` names Effective Go and Go Code Review Comments as the standard a
reviewer holds Go to (REQ-2456), and keeps context and cancellation and
standard-library use beyond the declared `go` version.

## Failure paths

SPC-1190 lists the failures every pack shares.

| State                                 | Reported as                                                                                         | Exit |
| ------------------------------------- | --------------------------------------------------------------------------------------------------- | ---- |
| No profile, for any command           | `unresolved: no profile at .meowpaw/profile.toml`                                                   | 3    |
| A `go.mod` with no `module` directive | `unresolved: <file> doesn't parse: no module directive`                                             | 3    |
| Two or more modules                   | each stage `# <stage>: unresolved, several Go modules and no single command reaching them: <files>` | 0    |
| `toolchain`'s failures                | as its table states                                                                                 | 3    |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Detects Go, binds its stages and checks its configuration, and compares the toolchain.

### What it depends on

`meow-go` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-go` in its `requires.toml`.

### Where its data lives

It holds none of its own: it reads the files git tracks and the profile, and SPC-1190 states that `status`, `bind` and `check` write no file.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-go` installs as a plugin from the marketplace, `plugins/meow-go/`, and ships as the Pi package `packages/meow-go/`.
