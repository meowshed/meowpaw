---
id: SPC-1320
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-0078,
    REQ-0083,
    REQ-0085,
    REQ-0133,
    REQ-2338,
    REQ-2420,
    REQ-2426,
    REQ-2428,
    REQ-2432,
    REQ-2434,
    REQ-2442,
    REQ-2450,
  ]
---

# The TypeScript and JavaScript pack

## Scope

This covers `meow-typescript`, the language pack for TypeScript and
JavaScript: `status`, `bind [<directory>]`, `check [<directory>]` and
`toolchain [<directory>]`. SPC-1190
states what every language pack keeps, and this document states only what is
TypeScript's and JavaScript's. The pack leaves the publishing checks, the
monorepo orchestrators' tasks, coverage and the browser test runners unbound,
because none of them is one of the five stages.

## Boundary

| Surface                                                                          | What it is                                                                                       |
| -------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| `plugins/meow-typescript/bin/meow-typescript`                                    | The program: `status`, `bind`, `check` and `toolchain`, each but `status` taking a `<directory>` |
| Each tracked `package.json`                                                      | The marker, and its `packageManager` field, scripts and dependencies                             |
| `package-lock.json`, `pnpm-lock.yaml`, `yarn.lock`, `bun.lock`, `bun.lockb`      | The lockfiles, each naming its package manager                                                   |
| Prettier, Biome, oxlint, ESLint, Vitest and Jest configurations, `tsconfig.json` | The tool configurations `bind` binds from and `check` reads                                      |
| `.nvmrc`, `.node-version`                                                        | The Node version a package pins                                                                  |
| `turbo.json`, `nx.json` at the root                                              | The monorepo orchestrator, named and never bound                                                 |

The pack declares no table of its own in the profile. Its README and skill
name the versions it is current as of: TypeScript 7.0.2, ESLint 10.12.0,
Prettier 3.9.10, Biome 2.5.15, oxlint 1.88.0, Vitest 5.0.4 and Jest 30.5.2, and
the README adds pnpm 12.11.2, npm 12.2.0 and yarn 1.22.22 (REQ-0085).

## Behaviour

### Detection

Each `package.json` git tracks outside `node_modules/` marks its directory as
a package, and the pack reports for each such directory (REQ-2338, REQ-0133,
REQ-0078). A tool's configuration counts for a package where it sits in the
package's directory or in a directory above it, up to the root, because
ESLint, Prettier and Biome search upwards for theirs; `tsconfig.json`, `.nvmrc`
and `.node-version` count only in the package's own directory.

### The package manager

Each package runs its tools through one package manager, read from what the
repository commits (REQ-2426):

1. The `packageManager` field of the package's `package.json`, or of the
   nearest `package.json` above it that has one, names it as
   `<name>@<version>`, where the name is `npm`, `pnpm`, `yarn` or `bun`.
2. The lockfiles in the package's directory, or in the nearest directory above
   it holding any, name it: `package-lock.json` npm, `pnpm-lock.yaml` pnpm,
   `yarn.lock` yarn, and `bun.lock` or `bun.lockb` bun.

The field decides where no lockfile applies or where one of the lockfiles
locks the manager it names, and a single lockfile decides where the field is
absent. Every other case leaves the manager unresolved, and `bind` then prints
every stage unresolved with the reason:

| Case                                 | Reason                                                                     |
| ------------------------------------ | -------------------------------------------------------------------------- |
| Neither a field nor a lockfile       | `no package manager declared: commit a lockfile or set packageManager`     |
| The field names another tool         | `packageManager names <name>, which this pack doesn't know`                |
| The field and the lockfiles disagree | `<file> declares <name>, and <lockfile> locks <name>`                      |
| Two or more lockfiles and no field   | `<lockfile> and <lockfile> both lock this package; declare packageManager` |

A tool runs through the manager as `npm exec -- <tool>`, `pnpm exec <tool>`,
`yarn run <tool>` or `bun x <tool>`, and a script as `<manager> run <script>`.

### What `status` reports

For each package, in the order of its directory:

1. The `scope:` line (REQ-0078).
2. `marker: <path>`, naming its `package.json`.
3. `package manager: <name>, declared by <file>`, or `package manager:
unresolved, <reason>`.
4. `pinned: <name> <version> in <file>` for the version the `packageManager`
   field pins, and `pinned: node <version> in <file>` for a `.nvmrc` or
   `.node-version`.
5. `configured: <file>: <tool>` for each configuration it recognises:
   Prettier, Biome, oxlint, ESLint, an `.eslintrc*` named as read by ESLint 9
   alone, `tsconfig.json`, Vitest, Jest, `turbo.json` and `nx.json`.

`status` names each pinned version and compares none with an installed one,
because it runs no tool; corepack, where it is enabled, runs the version the
`packageManager` field pins (REQ-2428).

### What `toolchain` reports

`toolchain [<directory>]` compares each version the package pins with the one
installed, and is the one command of the pack that starts a tool (REQ-2428).
It reads Node's version from the first of `.nvmrc` and `.node-version` in the
package's directory, without a leading `v`, and runs `node --version`, and it
reads the manager's from the `packageManager` field and runs `<manager>
--version`, each in the package's directory. It compares the installed version
cut to as many numbers as the pin names, so `22` is met by `22.3.0`, and
prints for each pin `toolchain: <tool> <pin>, pinned in <file> and installed`
or `unresolved: <tool> <pin> pinned, <installed> installed`, or `tool absent:
<tool>` where the tool isn't on `PATH`. A pin that names no version, such as
`lts/*`, prints `toolchain: <file> pins node <text>, no version`, and with no
pin it prints `toolchain: nothing pinned` and runs nothing. It exits 3 where a
pin isn't met, and 0 otherwise. A `package.json` that doesn't parse
makes its directory `unresolved: <file> doesn't parse as JSON: <message>`, and
`status` goes on to the next directory and exits 3. `status` needs no profile,
and reports one that doesn't parse without stopping.

### What `bind` prints

`bind [<directory>]` binds the package in `<directory>`, the root where none
is given. Its first line names the profile to paste into: the root's
`.meowpaw/profile.toml`, or the profile of the declared part that holds the
directory. A missing profile is read as empty, and one that doesn't parse
makes `bind` print `unresolved: the profile doesn't parse: <message>` and
exit 3.

Each stage takes the first row that applies, and each tool's command runs
through the package manager, except `node --test`, because `node` is the
runtime and no package, and `build`, which is the manager's own `run`
(REQ-2338, REQ-2420, REQ-2426):

| Stage    | Printed as                                                                                 | When                                                                                         |
| -------- | ------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------- |
| `format` | `prettier --check .`                                                                       | A `.prettierrc*`, a `prettier.config.*`, or a `prettier` key or dependency in `package.json` |
| `format` | `# format: unbound, <file> configures Biome, whose biome ci in lint checks the formatting` | A `biome.json` or `biome.jsonc`                                                              |
| `lint`   | `biome ci --error-on-warnings .`                                                           | A `biome.json` or `biome.jsonc`                                                              |
| `lint`   | `oxlint --deny-warnings && eslint --max-warnings 0 .`                                      | An oxlint configuration and an `eslint.config.*` file                                        |
| `lint`   | `oxlint --deny-warnings`                                                                   | A `.oxlintrc.json`, `.oxlintrc.jsonc`, `oxlint.config.ts` or `oxlint.config.mts`             |
| `lint`   | `eslint --max-warnings 0 .`                                                                | An `eslint.config.js`, `.mjs`, `.cjs`, `.ts`, `.mts` or `.cts`                               |
| `check`  | `tsc --noEmit`                                                                             | A `tsconfig.json` in the package's directory                                                 |
| `test`   | `vitest run`                                                                               | A `vitest.config.*` file or a `vitest` dependency                                            |
| `test`   | `jest`                                                                                     | A `jest.config.*` file, a `jest` key or a `jest` dependency                                  |
| `test`   | `node --test`                                                                              | A `test` script that runs `node --test`                                                      |
| `build`  | `<manager> run build`                                                                      | A `build` script in `package.json`                                                           |
| any      | `# <stage>: unbound, looked for <files>`                                                   | No row above applies                                                                         |

A dependency is a key of `dependencies` or `devDependencies`. oxlint and
ESLint bind together where both are configured, because oxlint is meant to run
beside ESLint; any other two configured for one stage follow SPC-1190's rule
for the first the table lists. An `.eslintrc*` binds nothing, and a comment
under `lint` says ESLint 9 alone reads it. The table carries these comments
too:

- Where the manager is npm or bun, a comment under `[stages]` says the manager
  fetches a tool the project never installed, so a tool missing from its
  dependencies runs a version nobody pinned.
- Where the root holds a `turbo.json` or an `nx.json`, a comment under `build`
  names it as the orchestrator that runs a task across the workspace's
  packages, which the pack doesn't bind.
- A `mise.toml`, `.mise.toml`, `Taskfile.yml` or `Taskfile.yaml` at the root
  is named with the runner's pack, `meow-mise` or `meow-gotask`.

`bind` exits 0 once it prints the table, unresolved stages included.

### What `check` finds

`check [<directory>]` reads the stages of the profile that governs the package
in `<directory>`, the root where none is given, and prints each finding on a
line of its own:

| Finding                                                            | When                                                                                                                                       |
| ------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `<stage> runs <tool> outside <manager>: write <prefix> <tool>`     | The manager resolves, and a stage's command runs Prettier, ESLint, oxlint, Biome, `tsc`, Vitest or Jest by its bare name (REQ-2426)        |
| `<stage> runs <runner>, and <file> declares <manager>`             | The manager resolves, and a stage's command runs `npm`, `npx`, `pnpm`, `yarn`, `bun` or `bunx` of another manager (REQ-2426)               |
| `<lockfile> and <lockfile> both lock this package`                 | Two or more lockfiles apply to the package (REQ-2426)                                                                                      |
| `eslint reads no configuration: ESLint 10 ignores <file>`          | A stage runs ESLint, an `.eslintrc*` applies and no `eslint.config.*` does (REQ-2434)                                                      |
| `eslint ignores <file>: ESLint 10 reads <config> alone`            | A stage runs ESLint, and both an `.eslintrc*` and an `eslint.config.*` apply (REQ-2434)                                                    |
| `eslint exits 0 on warnings: pass --max-warnings 0`                | A stage runs ESLint with no `--max-warnings` (REQ-2434)                                                                                    |
| `oxlint exits 0 on warnings: pass --deny-warnings`                 | A stage runs oxlint with neither `--deny-warnings` nor `--max-warnings` (REQ-2434)                                                         |
| `tsc writes JavaScript into the tree: pass --noEmit`               | The `format`, `lint`, `check` or `test` stage runs `tsc` with no `--noEmit`, and the package's `tsconfig.json` sets no `noEmit` (REQ-2442) |
| `<stage> runs tsgo, the TypeScript 7 preview; the compiler is tsc` | A stage's command runs `tsgo`                                                                                                              |

A command runs a tool where the first word of a simple command, split at `&&`,
`||`, `;`, `|` and parentheses, names it, with any directory and `@<version>` taken off. A
word after npm's or pnpm's `exec`, yarn's `run` or bun's `x`, or after `npx` or
`bunx`, runs that tool through the manager, and a tool named by a path, such as
`./node_modules/.bin/eslint`, isn't run by its bare name. A command that runs a
tool through a runner's task isn't read. `build` stays out of the `tsc`
finding, because its output is the point of the stage.

Where the manager is unresolved for a reason other than two lockfiles, `check`
prints the reason as `unresolved: <reason>` after any finding. With no finding
and nothing unresolved, it prints `no findings; rule groups enabled: the
package manager, the linter's settings, the compiler's output` (REQ-2432).

### Generated files

The README's `Generated files` section names the lockfile the package manager
writes as project state to commit, and `node_modules/`, a build's output
directory, `coverage/`, `*.tsbuildinfo` and `.eslintcache` as cache to ignore
(REQ-2450).

### What the skill carries

The skill tells the model to read the lockfile first, to run every tool
through the declared manager, to read the orchestrator `status` names before
resolving a task in a monorepo, and never to prefer one linter. It forbids
running a package manager the project doesn't declare, resolving `check` to
`tsgo`, writing or translating an `.eslintrc` file, turning on a strictness
flag unasked, and reporting provenance as a guarantee about the code.

`reviewing.md` carries what a reviewer of TypeScript checks that no command
reports (REQ-0083): the strictness flags left off, `noUncheckedIndexedAccess`
first; `any`, `as` casts and `@ts-ignore`; the `exports` map and the module
format; floating promises; the targeted runtime; the coverage provider; the
publishing checks `publint`, `arethetypeswrong` and `knip`; and whether an
architecture check such as `dependency-cruiser` or `madge` is configured.

## Failure paths

SPC-1190 lists the failures every pack shares.

| State                                         | Reported as                                                       | Exit                   |
| --------------------------------------------- | ----------------------------------------------------------------- | ---------------------- |
| `<directory>` holds no tracked `package.json` | `unresolved: <directory> holds no package.json; one is in <dirs>` | 3                      |
| A `package.json` that doesn't parse           | `unresolved: <file> doesn't parse as JSON: <message>`             | 3                      |
| `check`: the package manager is unresolved    | `unresolved: <reason>`, after any finding                         | 3, or 1 with a finding |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Detects TypeScript and JavaScript, binds its stages and checks its configuration, naming the package manager each package runs its tools through.

### What it depends on

`meow-typescript` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-typescript` in its `requires.toml`.

### Where its data lives

It holds none of its own: it reads the files git tracks and the profile, and SPC-1190 states that `status`, `bind` and `check` write no file. `toolchain` writes none either.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-typescript` installs as a plugin from the marketplace, `plugins/meow-typescript/`, and ships as the Pi package `packages/meow-typescript/`.
