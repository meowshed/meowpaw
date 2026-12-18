---
id: SPC-1310
artifact: spec
status: live
revised: 2026-12-18
states:
  [
    REQ-2332,
    REQ-0133,
    REQ-0078,
    REQ-2410,
    REQ-2412,
    REQ-2420,
    REQ-2428,
    REQ-2432,
    REQ-2434,
    REQ-2442,
    REQ-2450,
    REQ-2514,
  ]
---

# The Rust pack

## Scope

This covers `meow-rust`, the language pack for Rust: `status`, `bind`, `check`
and `toolchain`. SPC-1190 states what every language pack keeps, and this
document states only what is Rust's. The pack leaves supply-chain checks,
coverage, unused dependencies, API compatibility and the slow correctness tools
unbound, because none of them is one of the five stages.

## Boundary

| Surface                                 | What it is                                                     |
| --------------------------------------- | -------------------------------------------------------------- |
| `plugins/meow-rust/bin/meow-rust`       | The program: `status`, `bind`, `check` and `toolchain`         |
| Each tracked `Cargo.toml`               | The marker, and where `bind` and `check` read the lint policy  |
| `rust-toolchain`, `rust-toolchain.toml` | The pinned toolchain                                           |
| `.config/nextest.toml`                  | What shows the repository runs its tests through cargo-nextest |

`toolchain` runs `rustc --version`, and no other command of the pack starts a
Rust tool. The pack declares no table of its own in the profile. Its README
and skill say it was observed against Rust 1.99, Cargo 1.99 and clippy's lint
groups as the rust-clippy README listed them.

## Behaviour

### Detection

A work tree holds Rust where git tracks a `Cargo.toml`, wherever it lies
(REQ-2332, REQ-0133). `status` reports once for each directory holding one,
opening it with its scope line (REQ-0078).

The workspace is the set of manifests under one top manifest: a tracked
`Cargo.toml` with no other tracked `Cargo.toml` in a directory above it.
`bind` and `toolchain` work on one workspace. Where git tracks two or more top
manifests, no one cargo command reaches them all, so `bind` prints every stage
`# <stage>: unresolved, several Cargo manifests outside one workspace:
<files>` and exits 0, `status` prints that reason as its `workspace:` line,
and `toolchain` prints it as `unresolved:` and exits 3.

`status`, `bind`, `check` and `toolchain` all need the profile, and each
prints `unresolved: no profile at .meowpaw/profile.toml` and exits 3 where
there is none.

### What `status` reports

In this order:

1. For each directory holding a `Cargo.toml`, the scope line, `marker:
<file>`, and, for a manifest with a `[package]` table, `edition:
<edition>`, `edition: inherited from the workspace`, or `edition: none
declared, so cargo compiles it as the 2015 edition`. A manifest with a
   `[workspace]` table adds `workspace: <file> declares one`.
2. `lockfile: Cargo.lock tracked`, or `lockfile: none tracked`.
3. `toolchain: <file> pins <channel>`, `toolchain: <file> pins no channel`, or
   `toolchain: nothing pinned`.
4. `clippy groups: <groups>`, the groups the top manifest's lint policy
   enables, as the clippy groups section below names them (REQ-2432).
5. `nextest: <directory>/.config/nextest.toml` where git tracks that file
   beside the top manifest.

### What `bind` prints

The top manifest decides each stage's words. Where it isn't at the root, each
command names it with `--manifest-path <file>`. Where it holds a `[workspace]`
table, each command but `format` takes `--workspace`, and `format` takes
`--all`. Where any manifest in the workspace declares a non-empty
`[features]` table, `lint`, `check`, `test` and `build` take
`--all-features`, so code behind a feature that is off by default compiles in
some stage. No stage checks a combination of features short of all of them.

| Stage    | Printed as                                              | When                             |
| -------- | ------------------------------------------------------- | -------------------------------- |
| `format` | `cargo fmt --check`                                     | Always                           |
| `lint`   | `cargo clippy --all-targets -- -D warnings`             | Always                           |
| `check`  | `cargo check --all-targets`                             | Always                           |
| `test`   | `cargo nextest run`, then `cargo test --doc` with a lib | A tracked `.config/nextest.toml` |
| `test`   | `cargo test`                                            | No nextest configuration         |
| `build`  | `cargo build`                                           | Always                           |

rustfmt, clippy and cargo ship with rustup, and the manifest is the
configuration that names them, so `format`, `lint`, `check` and `build` bind
from the manifest alone. `-D warnings` turns on no lint: it fails the stage on
the warnings the configured groups already report. `--all-targets` puts tests,
examples and benchmarks under the lint policy. A comment under `lint` names the
clippy groups the stage runs (REQ-2432).

`test` binds cargo-nextest only where `.config/nextest.toml` beside the top
manifest shows the repository configured it, and `cargo test` otherwise
(REQ-2420). cargo-nextest runs no doctests, so where the workspace has a
library target, a tracked `src/lib.rs` or a `[lib]` table, the stage runs
`cargo test --doc` after it with the same manifest, workspace and feature words
(REQ-2412). A workspace with no library target has no doctests, and its `test`
stays `cargo nextest run`. Where the bound runner checks less than `cargo
test`, a comment names what nothing checks now (REQ-2410).

Where a toolchain file pins a version, such as `1.99`, a comment says rustup
runs each stage under it and that `meow-rust toolchain` compares it with the
installed one (REQ-2428); a channel such as `stable` gets no comment. A
tracked `mise.toml`, `.mise.toml`, `Taskfile.yml` or `Taskfile.yaml` at the
root is named in a comment with the runner's pack.

### What `check` finds

Each finding names the file (REQ-2434):

| Finding                                                                            | When                                                                                                                    |
| ---------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `<file>: no edition, so cargo compiles it as the 2015 edition`                     | A `[package]` table declares no `edition`                                                                               |
| `<file> doesn't inherit the workspace's lints: set workspace = true under [lints]` | The top manifest declares `[workspace.lints]`, and a member's `[package]` manifest doesn't set `lints.workspace = true` |
| `<target> isn't ignored, and cargo writes its build output there`                  | No ignore file the repository tracks covers `target`, or `<directory>/target`, beside a top manifest (REQ-2442)         |

Cargo writes its build output to `target/` at the workspace's root unless
`CARGO_TARGET_DIR` or `build.target-dir` moves it, so in a repository that
ignores `target/`, the stages `bind` prints leave nothing in the working tree.
A global excludes file and `.git/info/exclude` protect one clone only, so
neither counts.

With no finding, `check` prints `no findings; rule groups enabled: the
editions the manifests declare, the workspace's lint inheritance, the build
output's ignore file`, and then `clippy groups: <groups>`.

### The clippy groups a stage runs

A clean `lint` is clean against `correctness`, `suspicious`, `style`,
`complexity` and `perf`, which clippy turns on by default. A group the top
manifest's `[lints.clippy]` table, or its `[workspace.lints.clippy]` table,
sets to `warn`, `deny` or `forbid` joins them, and one it sets to `allow`
leaves. A lint's level is a string or a table with a `level` key, and the
manifest's own table wins over the workspace's.

### What `toolchain` compares

`meow-rust toolchain` reads the pinned toolchain from the toolchain file
nearest the top manifest, `rust-toolchain` before `rust-toolchain.toml` in one
directory: the `channel` of its `[toolchain]` table, or the first non-empty
line of a `rust-toolchain` that isn't TOML. It runs `rustc --version` in the
top manifest's directory, where rustup's proxy runs the toolchain the file
selects, and compares its version with the pin, to the pin's precision
(REQ-2428):

| State                                                  | Printed as                                                 | Exit |
| ------------------------------------------------------ | ---------------------------------------------------------- | ---- |
| No toolchain file                                      | `toolchain: nothing pinned`                                | 0    |
| A toolchain file with no `channel`                     | `toolchain: <file> pins no channel`                        | 0    |
| A channel such as `stable` or `nightly`                | `toolchain: <file> pins the <channel> channel, no version` | 0    |
| The installed version matches                          | `toolchain: rust <pin>, pinned in <file> and installed`    | 0    |
| The installed version differs                          | `unresolved: rust <pin> pinned, <version> installed`       | 3    |
| `rustc` exits non-zero, such as on a missing toolchain | `unresolved: rust <pin> pinned, none installed: <line>`    | 3    |
| `rustc` isn't on `PATH`                                | `tool absent: rustc`                                       | 3    |
| `rustc` prints no version                              | `tool broken: rustc printed <first line>`                  | 3    |

### Generated files

`Cargo.toml`, `Cargo.lock`, the toolchain file, `.config/nextest.toml` and any
`rustfmt.toml` or `clippy.toml` are project state to commit, and `target/` is
cache to ignore (REQ-2450).

### What the skill carries

The skill binds `test` to cargo-nextest only with `cargo test --doc` after it,
and forbids enabling `pedantic` wholesale, writing `#![deny]` into source for
lint policy, reporting a licence or advisory finding as a lint, and editing a
manifest as text.

`reviewing.md` names the Rust API Guidelines, the Rust Style Guide and clippy's
lint descriptions as the standard a reviewer holds Rust to (REQ-2456). It keeps
`unwrap` and `expect` outside tests, accepting them in the startup code of
`main` and in an `expect` that follows a check establishing the invariant its
message names (REQ-2514), and feature combinations nothing builds.

## Failure paths

SPC-1190 lists the failures every pack shares.

| State                         | Reported as                                                                                | Exit |
| ----------------------------- | ------------------------------------------------------------------------------------------ | ---- |
| No profile, for any command   | `unresolved: no profile at .meowpaw/profile.toml`                                          | 3    |
| A manifest that doesn't parse | `unresolved: <file> doesn't parse as TOML: <message>`                                      | 3    |
| Two or more top manifests     | each stage `# <stage>: unresolved, several Cargo manifests outside one workspace: <files>` | 0    |
| `toolchain`'s failures        | as its table states                                                                        | 3    |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Detects Rust, binds its stages and checks its configuration, and compares the toolchain.

### What it depends on

`meow-rust` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-rust` in its `requires.toml`.

### Where its data lives

It holds none of its own: it reads the files git tracks and the profile, and SPC-1190 states that `status`, `bind` and `check` write no file.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-rust` installs as a plugin from the marketplace, `plugins/meow-rust/`, and ships as the Pi package `packages/meow-rust/`.
