---
id: SPC-1195
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-0083,
    REQ-2290,
    REQ-2292,
    REQ-2294,
    REQ-2296,
    REQ-2300,
    REQ-2302,
    REQ-2304,
    REQ-2352,
    REQ-2416,
    REQ-2420,
    REQ-2424,
    REQ-2432,
    REQ-2434,
    REQ-2438,
    REQ-2442,
    REQ-2450,
    REQ-2452,
    REQ-2454,
  ]
---

# The Markdown pack

## Scope

This covers `meow-markdown`, the language pack for Markdown: `status`, `bind`,
`check`, `links`, which runs a link check, and `diagrams`, which parses the
diagrams. SPC-1190 states what every language pack keeps, and this document
states only what is Markdown's. It leaves spelling, prose linting and site
builds unbound. The writing standard the documents are held to is SPC-1010's.

## Boundary

| Surface                                       | What it is                                                     |
| --------------------------------------------- | -------------------------------------------------------------- |
| `plugins/meow-markdown/bin/meow-markdown`     | The program: `status`, `bind`, `check`, `links` and `diagrams` |
| Each tracked `.markdownlint*` file, or `*.md` | The marker                                                     |
| `.meowpaw/profile.toml`, `[markdown] target`  | The render target the repository's documents are written for   |
| `.meowpaw/profile.toml`, `[docs] diagrams`    | The diagram notation the repository declares                   |
| `.meowpaw/profile.toml`, `[record] root`      | The record's directory, `project` where unset                  |
| `lychee.toml` at the root                     | A link check's settings, which `bind` and `check` read         |

`links` runs `lychee` from the root, and lychee writes `.lycheecache` at the
root where its cache is on. `diagrams` runs `mmdc`, the Mermaid command-line
tool, and writes each block and its rendering under
`packs/meow-markdown/<work tree>/diagrams/` in the harness's state directory.
The skill and the README name the versions the pack was observed against:
lychee 0.24.2, markdownlint-cli2 0.23.2 and markdownlint-cli 0.49.1.

## Behaviour

### Detection

A work tree holds a Markdown corpus where git tracks two or more `*.md` files,
or any `.markdownlint*` file (REQ-2352). Each directory holding a
`.markdownlint*` file is a marker's directory; where git tracks none, the root
is, named as `*.md, <count> tracked`.

### What `status` reports

`status` needs the profile, as `bind`, `check`, `links` and `diagrams` do. It
prints, in this order:

1. `markdown files: <count> tracked`.
2. `render target: <target>, known to the skill` for `github`, `gitlab`,
   `mkdocs`, `docusaurus`, `hugo`, `mdbook` or `obsidian`, `declared and
unknown to the skill` for another string, or `not declared in [markdown]
target`.
3. `markdownlint configuration: none tracked`, where git tracks none.
4. For each marker's directory, its scope line and a `marker:` line for each
   file, with the front ends that read it: a `.markdownlint-cli2.*` file is
   read by markdownlint-cli2 alone, a `.markdownlint.*` file by
   markdownlint-cli2 and markdownlint-cli, and a `.markdownlintrc` by
   markdownlint-cli alone, run in that file's directory.
5. `other tools configured:`, with each prettier, mdformat, remark-lint or
   textlint configuration, a root `lychee.toml`, and a site generator's
   configuration, or `none recognised`.
6. Where `lychee.toml` sets `cache = true`, a line saying lychee writes
   `.lycheecache` at the root.

### What `bind` prints

`bind` prints one table for the whole corpus, whichever directories hold a
marker, because every command it binds runs from the root over `**/*.md` or
`.`. Each stage takes the first row that applies, in this order (REQ-2352,
REQ-2420):

| Stage    | Printed as                                         | When                                                                                         |
| -------- | -------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| `format` | `format = "prettier --check '**/*.md'"`            | A `.prettierrc*` or `prettier.config.*` file, or a root `package.json` with a `prettier` key |
| `format` | `format = "mdformat --check ."`                    | A `.mdformat.toml` at the root                                                               |
| `lint`   | `lint = "markdownlint-cli2 '**/*.md'"`             | A `.markdownlint-cli2.*` or `.markdownlint.*` file                                           |
| `lint`   | `lint = "markdownlint '**/*.md'"`                  | A `.markdownlintrc` at the root                                                              |
| `lint`   | `# lint: unbound, looked for ...`                  | Only a `.remarkrc*` or `.textlintrc*`                                                        |
| `lint`   | `lint = "meow-markdown check"`                     | No linter configuration of any kind                                                          |
| `check`  | `check = "meow-markdown diagrams"`                 | A tracked document holds a `mermaid` block                                                   |
| `check`  | `# check: unresolved, Markdown has no types`       | No `mermaid` block                                                                           |
| `test`   | `test = "meow-markdown links"`                     | A `lychee.toml` at the root                                                                  |
| `build`  | `# build: unbound, <file> configures a site build` | A `mkdocs.yml`, `book.toml`, `hugo.toml` or `docusaurus.config.*` at the root                |
| any      | `# <stage>: unbound, looked for <files>`           | No row above applies                                                                         |

`lint` binds `meow-markdown check` where no linter is configured, because the
settings checks are then the only lint the repository has. A root
`.markdownlintrc` binds markdownlint-cli, because markdownlint-cli2 ignores
that file. Where `lint` binds either front end, a comment under it says that
`meow-markdown check` runs the settings checks and the lint command doesn't.
`bind` never prints a chain such as `markdownlint-cli2 '**/*.md' &&
meow-markdown check`, because the shell stops at the linter's first failure,
so the settings checks would go unreported on the run where lint fails, and
the stage's one exit status couldn't say which of the two failed. A
repository that accepts that loss writes the chain itself.

A `.remarkrc*` or `.textlintrc*` is named in a comment as a configured linter
the pack binds no command for. A tracked mise or Task configuration is named
in a comment pointing to `meow-mise bind` or `meow-gotask bind`, because this
pack doesn't read a runner's tasks. `bind` exits 0 once it prints the table.

### What `check` finds

`check` reports each finding on a line of its own, naming the file or the
setting:

| Finding                                                                    | When                                                                                                                                                                                                                  |
| -------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `no render target: declare [markdown] target`                              | `[markdown] target` is missing or empty (REQ-2452)                                                                                                                                                                    |
| `markdownlint-cli2 runs its defaults: no configuration file`               | The `lint` command runs `markdownlint-cli2`, has no `--config` word followed by a path, and git tracks no `.markdownlint-cli2.*` or `.markdownlint.*` file (REQ-2434)                                                 |
| `markdownlint runs its defaults: no configuration file`                    | The `lint` command runs `markdownlint` or `markdownlint-cli`, names no file with `-c <path>`, `--config <path>` or `--config=<path>`, and git tracks no `.markdownlint.*` or `.markdownlintrc` at the root (REQ-2434) |
| `markdownlint ignores <file>`                                              | The `lint` command runs `markdownlint` or `markdownlint-cli`, and git tracks the `.markdownlint-cli2.*` file (REQ-2434)                                                                                               |
| `<dir>: <a> and <b> both configure rules; markdownlint-cli2 applies <a>`   | One directory holds a `.markdownlint.*` file and a `.markdownlint-cli2.*` file whose `config` sets rules (REQ-2434)                                                                                                   |
| `link check declares no <setting>`                                         | A stage runs `lychee` or `meow-markdown links`, and neither its settings file nor its flags set `offline`, `max_retries` or `cache` (REQ-2454)                                                                        |
| `<file> doesn't parse as TOML: <message>`                                  | The link check's settings file doesn't parse                                                                                                                                                                          |
| `.lycheecache isn't ignored`                                               | The link check's cache is on, and no ignore file the repository tracks covers the path                                                                                                                                |
| `[docs] diagrams = <notation> needs a build step; the record can't use it` | `[docs] diagrams` names `plantuml`, `graphviz`, `dot`, `d2`, `structurizr`, `tikz`, `latex` or `drawio` (REQ-2294)                                                                                                    |

With no finding, `check` prints `no findings; rule groups enabled: the render
target, the markdownlint settings, the link check's settings, the diagram
notation` (REQ-2432).

Any string in `[markdown] target` is a declaration. A command runs a tool
where one of its words, split at white space and the shell's `;`, `&`, `|`,
`(` and `)`, has the tool's name as its last path component with any
`@<version>` suffix removed, so `npx markdownlint-cli2@0.23.2` and
`node_modules/.bin/markdownlint` both count. The words `mise exec` or `mise x`
takes before `--`, `-c` or `--command` name tools mise loads and runs none of,
so `mise exec lychee@0.24.2 -- python3` runs no lychee. A command that runs a
linter or a link checker through a runner's task isn't read.

markdownlint-cli2 takes its configuration from a `--config` word followed by
a path, and reads a `--config=<path>` word as a glob. markdownlint-cli takes
its configuration from `-c <path>`, `--config <path>` or `--config=<path>`,
and run from the root it reads no `.markdownlint.*` or `.markdownlintrc`
below the root, so those count only at the root. The finding for two
configurations in one directory is read from the files, whatever the stage
runs. A `.markdownlint-cli2.jsonc`, `.json`, `.yaml` or `.yml` file sets rules
where its `config` key holds a value other than null or an empty object, and
one that doesn't parse sets none, because markdownlint-cli2 then fails on it
itself. A `.markdownlint-cli2.cjs` or `.mjs` file is code `check` doesn't run
and never reads as text (REQ-2424), so beside a `.markdownlint.*` file it
prints `unresolved: <dir>: <file> is code that check doesn't run, so whether it
configures rules beside <a> isn't known`, after any finding, and exits 3 where
nothing else is a finding.

For a stage running `lychee`, the settings file is the one `--config` or `-c`
names, or `lychee.toml` at the root, and its `--offline`, `--max-retries` and
`--cache` flags count. For a stage running `meow-markdown links`, the settings
file is `lychee.toml` alone. A global excludes file and `.git/info/exclude`
protect one clone only, so neither counts as ignoring `.lycheecache`.

### What `links` reports

`meow-markdown links [<input>...]` runs `lychee --format json --no-progress --`
at the repository's root, with the inputs given, or `**/*.md` where none is,
and forwards no other flag. It prints `evidence: lychee's JSON report, read
from lychee's standard output` (REQ-2416), and `left in the working tree:
<path>` for each file the run left there, such as `.lycheecache` (REQ-2442).
An exit status other than 0 or 2 is `tool broken`, even where lychee printed
valid JSON. On exit 0 or 2, `links` classifies each result from lychee's JSON
and never from the exit status, because lychee exits 2 for a timeout as for a
broken link. Each result names the file, the line, the address and lychee's
own words (REQ-2438):

| lychee reports                                                                     | Printed as    |
| ---------------------------------------------------------------------------------- | ------------- |
| An entry in `timeout_map`                                                          | `unreachable` |
| An error with no status code on an `http://` or `https://` address                 | `unreachable` |
| A 5xx, 429, 408, 401 or 403 response                                               | `unreachable` |
| An error with no status code on a `file://` address, starting `File not found`     | `finding`     |
| Any other 4xx response                                                             | `finding`     |
| An entry in `excluded_map`                                                         | `skipped`     |
| Any other entry in `error_map`, such as a rejected 3xx                             | `unresolved`  |
| lychee exits with a status other than 0 or 2, or prints output that isn't JSON     | `tool broken` |
| JSON missing `error_map`, `timeout_map` or `excluded_map`, or carrying another map | `tool broken` |

An entry in `success_map`, `redirect_map` or `suggestion_map` prints nothing:
the first two resolved, and a suggestion names an address `error_map` already
holds. Those six are the maps `links` knows.

`links` prints the findings first, then the unreachable and the unresolved
results under a heading each, then `skipped, never checked: <count>` with each
skipped address, which counts towards no exit status. Where every checked link
resolved, it prints `every checked link resolved`.

### What `diagrams` reports

A diagram is text in a fenced block in the document that carries it, and
never an embedded image (REQ-2290). A repository declares its notation in
`[docs] diagrams`, and `mermaid` is the default where it declares none,
because GitHub renders a `mermaid` block in Markdown with no build step, no
plugin and no generated file (REQ-2292, REQ-2296). `check` refuses a notation
that needs a build step for the record, as its table states. Outside the
record, a document using such a notation states its cost in that document;
the README tells the author so, and no command checks it (REQ-2294).

`meow-markdown diagrams [<input>...]` parses each `mermaid` block in the
tracked Markdown, or in the inputs given, with `mmdc`, and prints
`<file>:<line>: mermaid block doesn't parse: <mmdc's words>` for each block
`mmdc` rejects, with the line its fence opens on (REQ-2304). It prints
`<file>:<line>: image <target> embedded; a diagram is a fenced block in the
document` for each image link to a `.png` or `.svg` file in a document under
the record's root, and nothing for the same link outside it (REQ-2290). A
corpus with no `mermaid` block never runs `mmdc`. Where `mmdc` is absent or
broken, it prints `tool absent: mmdc` or `tool broken: <reason>` after any
finding, and exits 1 with a finding and 3 without one. With no finding, it
prints `no findings` naming the mermaid blocks and the image links. Where the corpus
holds a `mermaid` block, `bind` binds `check` to `meow-markdown diagrams`, so
a block that fails to parse fails the `check` stage (REQ-2304).

Everything a diagram asserts is also stated in the prose beside it, because a
reader who gets the source and not the picture still needs the fact
(REQ-2300). A diagram carries no obligation, which belongs in a requirement,
and no reason, which belongs in a decision (REQ-2302). `reviewing.md` carries
both rules, because no parser tells what a diagram claims.

### Generated files

Markdown's tools generate no file that is project state, and the
configuration files `bind` reads are files the repository writes.
`.lycheecache`, which lychee writes at the root where `lychee.toml` sets
`cache = true`, is cache to ignore (REQ-2450).

### What the skill carries

The skill reads the render target first, and carries the front matter,
admonitions and diagram blocks of each known render target, which come from
the renderers' documentation and weren't observed by the pack. It places the
link check under `test` and never under `lint`, reports a clean lint as clean
structure only, and leaves the writing standard to `meow-prose`. It forbids
running markdownlint-cli against a `.markdownlint-cli2.*` file, failing a
check on an unreachable link without saying so, and running a spell check
with no project word list.

`reviewing.md` carries what a Markdown reviewer checks that no command reports
(REQ-0083): whether the heading outline is the argument, a table against a
list, the language tag on a fence, reference links for a source cited more
than twice, links that survive a move, and whether a diagram claims something
the prose doesn't or carries an obligation or a reason.

## Failure paths

SPC-1190 lists the failures every pack shares. The Markdown pack's own:

| State                                                                 | Reported as                                                                    | Exit |
| --------------------------------------------------------------------- | ------------------------------------------------------------------------------ | ---- |
| Fewer than two tracked `*.md` and no `.markdownlint*` file            | `unresolved: not a Markdown repository`                                        | 3    |
| Any command finds no profile                                          | `unresolved: no profile at .meowpaw/profile.toml`                              | 3    |
| `links`: lychee isn't on `PATH`                                       | `tool absent: lychee`                                                          | 3    |
| `links`: lychee exits other than 0 or 2                               | `tool broken: lychee ended with exit status <n>, checking nothing: <its line>` | 3    |
| `links`: lychee prints no JSON, or a map is missing or unknown        | `tool broken: lychee printed <what>`                                           | 3    |
| `links`: a result is unreachable or unresolved, and none is a finding | the results, under their headings                                              | 3    |
| `diagrams`: `mmdc` isn't on `PATH`                                    | `tool absent: mmdc`                                                            | 3    |
| `diagrams`: `mmdc` exits other than 0 or 1                            | `tool broken: mmdc ended with exit status <n>, checking nothing`               | 3    |
| `diagrams`: no state directory outside the working tree               | `unresolved: nowhere outside the working tree for mmdc's output: <reason>`     | 3    |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Detects a Markdown corpus, binds its stages, checks its configuration, its links and its diagrams, and carries what a reviewer of Markdown checks.

### What it depends on

`meow-markdown` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-markdown` in its `requires.toml`.

### Where its data lives

It reads the files git tracks and the profile. `links` leaves lychee's cache at the root where the cache is on, and `diagrams` keeps each `mermaid` block and its rendering under `packs/meow-markdown/` in the harness's state directory.

### What crosses a trust boundary

`links` reaches every remote address the documents cite, and `diagrams` hands the text of a `mermaid` block to `mmdc`, which starts a headless browser.

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-markdown` installs as a plugin from the marketplace, `plugins/meow-markdown/`, and ships as the Pi package `packages/meow-markdown/`.
