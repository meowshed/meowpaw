---
id: SPC-1330
artifact: spec
status: live
revised: 2026-12-06
states:
  [
    REQ-0078,
    REQ-0083,
    REQ-0085,
    REQ-0133,
    REQ-2336,
    REQ-2412,
    REQ-2420,
    REQ-2422,
    REQ-2424,
    REQ-2426,
    REQ-2428,
    REQ-2430,
    REQ-2432,
    REQ-2434,
    REQ-2442,
    REQ-2450,
  ]
---

# The Python pack

## Scope

This covers `meow-python`, the language pack for Python: `status`, `bind
[<directory>]`, `check [<directory>]` and `toolchain [<directory>]`. SPC-1190 states what every language
pack keeps, and this document states only what is Python's. The pack leaves
the matrix runners, coverage and the supply-chain check unbound, because none
of them is one of the five stages, and binds no `build` and no type checker
the repository never configured.

## Boundary

| Surface                                                              | What it is                                                                                       |
| -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| `plugins/meow-python/bin/meow-python`                                | The program: `status`, `bind`, `check` and `toolchain`, each but `status` taking a `<directory>` |
| Each tracked `pyproject.toml`                                        | The marker, its `[tool.*]` tables and its build backend                                          |
| `uv.lock`, `poetry.lock`, `pdm.lock`                                 | The lockfiles, each declaring its environment tool                                               |
| Ruff, mypy, pyright, pyrefly, ty and pytest configurations           | The tool configurations `bind` binds from and `check` reads                                      |
| `.python-version`                                                    | The interpreter version a project pins                                                           |
| `setup.py`, `setup.cfg`, `requirements.txt`, `noxfile.py`, `tox.ini` | Files `status` names and binds nothing from                                                      |

The pack declares no table of its own in the profile. Its README and skill
name the versions it is current as of: Ruff 0.17.0, mypy 2.4.0, pyright
1.1.414, pyrefly 1.3.2, ty 0.0.86 and pytest 9.1.1, and the README adds uv
0.13.0, Poetry 2.5.1 and PDM 2.29.2 (REQ-0085).

## Behaviour

### Detection

Each `pyproject.toml` git tracks outside `.venv/` marks its directory as a
project, and the pack reports for each such directory (REQ-2336, REQ-0133,
REQ-0078). A `setup.py`, `setup.cfg` or `requirements.txt` marks no project.
A tool's configuration and an environment's lockfile count for a project only
where they sit in the project's own directory.

### The environment

Each project runs its tools through one environment tool, read from what the
repository commits (REQ-2426):

| Tool     | Declared by                                                                            |
| -------- | -------------------------------------------------------------------------------------- |
| `uv`     | A `uv.lock` in the project's directory, or a `[tool.uv]` table in its `pyproject.toml` |
| `poetry` | A `poetry.lock` in the project's directory, or a `[tool.poetry]` table                 |
| `pdm`    | A `pdm.lock` in the project's directory, or a `[tool.pdm]` table                       |

A tool runs through the environment tool as `uv run <tool>`, `poetry run
<tool>` or `pdm run <tool>`. A project that declares none of them has no
environment tool, and `bind` prints every stage it binds with the comment `no
environment declared: the interpreter that runs <tool> is whatever the shell
finds`, because a result attributable to no interpreter can't be told from
another machine's. A project that declares two or more leaves the environment
unresolved, and `bind` prints every stage unresolved with `<file> and <file>
both declare an environment`.

### What `status` reports

For each project, in the order of its directory:

1. The `scope:` line (REQ-0078).
2. `marker: <path>`, naming its `pyproject.toml`, and `older layout: <file>`
   for each `setup.py`, `setup.cfg` or `requirements.txt` beside it.
3. `environment: <tool>, declared by <file>`, or `environment: none declared`,
   or `environment: unresolved, <reason>`.
4. `pinned: python <version> in <file>` where a `.python-version` is tracked
   beside it. `status` compares it with no installed interpreter, because it
   runs none.
5. `configured: <file>: <tool>` for each configuration it recognises: Ruff
   (`.ruff.toml`, `ruff.toml`, `[tool.ruff]`), mypy (`mypy.ini`, `.mypy.ini`,
   `[tool.mypy]`, a `[mypy]` section of `setup.cfg`), pyright
   (`pyrightconfig.json`, `[tool.pyright]`), pyrefly (`pyrefly.toml`,
   `[tool.pyrefly]`), ty (`ty.toml`, `[tool.ty]`), pytest (`pytest.toml`,
   `.pytest.toml`, `pytest.ini`, `.pytest.ini`, `[tool.pytest]`,
   `[tool.pytest.ini_options]`, a `[pytest]` section of `tox.ini`, a
   `[tool:pytest]` section of `setup.cfg`), `noxfile.py` and `tox.ini`. A
   section counts where its header stands on a line of its own, and never
   where its name appears in a comment or a value, because the pack reads an
   INI file by its sections (REQ-2424).

A `pyproject.toml` that doesn't parse makes its directory `unresolved: <file>
doesn't parse as TOML: <message>`, and `status` goes on to the next directory
and exits 3. `status` needs no profile, and reports one that doesn't parse
without stopping.

### What `toolchain` reports

`toolchain [<directory>]` compares the version the project's `.python-version`
names on its first line with the interpreter installed, and is the one command
of the pack that starts one (REQ-2428). It runs `python3 --version` in the
project's directory, where a version manager such as pyenv or uv reads the
pin, and compares the installed version cut to as many numbers as the pin
names, so `3.12` is met by `3.12.4`. It prints `toolchain: python <pin>,
pinned in <file> and installed` or `unresolved: python <pin> pinned,
<installed> installed`, or `tool absent: python3` where no interpreter is on
`PATH`, and exits 3 where the pin isn't met. A pin that names no version, such
as `pypy3.10`, prints `toolchain: <file> pins python <text>, no version`, and
with no `.python-version` it prints `toolchain: nothing pinned` and runs
nothing.

### What `bind` prints

`bind [<directory>]` binds the project in `<directory>`, the root where none
is given. Its first line names the profile to paste into: the root's
`.meowpaw/profile.toml`, or the profile of the declared part that holds the
directory. A missing profile is read as empty, and one that doesn't parse
makes `bind` print `unresolved: the profile doesn't parse: <message>` and
exit 3.

Each stage takes the first row that applies, and each tool's command runs
through the environment tool (REQ-2336, REQ-2420, REQ-2426):

| Stage    | Printed as                                       | When                                                                     |
| -------- | ------------------------------------------------ | ------------------------------------------------------------------------ |
| `format` | `ruff format --check --cache-dir "<out>/ruff" .` | A Ruff configuration                                                     |
| `lint`   | `ruff check --cache-dir "<out>/ruff" .`          | A Ruff configuration                                                     |
| `check`  | `mypy --cache-dir=/dev/null`                     | A mypy configuration                                                     |
| `check`  | `pyright`                                        | A pyright configuration                                                  |
| `check`  | `pyrefly check`                                  | A pyrefly configuration                                                  |
| `check`  | `ty check`                                       | A ty configuration                                                       |
| `test`   | `python -B -m pytest -p no:cacheprovider`        | A pytest configuration                                                   |
| `build`  | `# build: unbound, ...`                          | Always, naming the build backend `pyproject.toml` declares, or that none |
| any      | `# <stage>: unbound, looked for <files>`         | No row above applies                                                     |

Where two type checkers are configured, the first in this table binds and a
comment names the other, as SPC-1190 states (REQ-2420). A project with none
configured gets `# check: unbound, looked for mypy.ini, .mypy.ini,
pyrightconfig.json, pyrefly.toml, ty.toml and the tool tables of
pyproject.toml`, which is an outcome and not a failure. `ruff check` binds
with no `--select`, so the rules are the ones the repository's configuration
names, and a comment under `lint` says Ruff's security rules, the `S` group,
run only where the configuration selects them (REQ-2422). Ruff's `--fix` and
`--unsafe-fixes` never appear in a binding.

Each binding keeps its tool's cache out of the tree, whether or not the
repository's ignore files cover it, because the binding must not depend on a
file the checkout may lack (REQ-2442). Ruff's `--cache-dir` points outside the
tree, to `<out>/ruff`, where `<out>` is
`${MEOWPAW_STATE_DIR:-${XDG_STATE_HOME:-$HOME/.local/state}/meowpaw}/packs/meow-python/$(git rev-parse --show-toplevel)/<dir>` with the root
written `root`: the shell expands it when the stage runs, one for each work
tree, because a profile names no path that holds on one machine alone; mypy's `--cache-dir=/dev/null` writes no cache, and pytest's `-p
no:cacheprovider` with the interpreter's `-B` stops the cache plugin and the
bytecode.

Where pytest is configured and the `addopts` of the configuration that applies,
read from its TOML table or its INI section with the continuation lines,
holds neither `--doctest-modules` nor `--doctest-glob`, a comment under `test`
says the stage doesn't run the examples in the documentation and names
`--doctest-modules` as the option that runs them; where it holds one, the
stage runs them, and `bind` prints no comment (REQ-2412). `check` reports no
finding for this, because a project without doctests is not at fault and the
pack reads no source file to tell.

The table carries these comments too:

- Where the environment is `uv` and a stage binds, a comment under `[stages]`
  says `uv run` brings the project environment up to date before it runs, so
  a stage may write into `.venv`, which a repository ignores.
- A `mise.toml`, `.mise.toml`, `Taskfile.yml` or `Taskfile.yaml` at the root
  is named with the runner's pack, `meow-mise` or `meow-gotask`.

`bind` exits 0 once it prints the table, unresolved stages included.

### What `check` finds

`check [<directory>]` reads the stages of the profile that governs the project
in `<directory>`, the root where none is given, and prints each finding on a
line of its own:

| Finding                                                                        | When                                                                                                                                       |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `<stage> runs <tool> outside <environment>: write <prefix> <tool>`             | The environment resolves, and a stage's command runs Ruff, mypy, pyright, pyrefly, ty or pytest by its bare name (REQ-2426)                |
| `<file> and <file> both declare an environment`                                | Two environment tools apply to the project (REQ-2426)                                                                                      |
| `ruff would apply unsafe fixes: remove --unsafe-fixes`                         | A stage runs Ruff with `--unsafe-fixes` (REQ-2430)                                                                                         |
| `ruff applies fixes in a check: remove --fix`                                  | The `format` or `lint` stage runs Ruff with `--fix` (REQ-2442)                                                                             |
| `ruff format rewrites the tree: pass --check`                                  | A stage runs `ruff format` with neither `--check` nor `--diff` (REQ-2442)                                                                  |
| `<tool> writes <cache> into the tree: pass <flag>`                             | A stage runs Ruff, mypy or pytest with no flag that moves or stops its cache, and no ignore file the repository holds covers it (REQ-2442) |
| `<loser> configures <tool> and <winner> does too: <tool> reads <winner> alone` | Two files configure Ruff, mypy, ty or pytest, and the tool reads the first alone (REQ-2434)                                                |

A command runs a tool where the first word of a simple command, split at `&&`,
`||`, `;`, `|` and parentheses and after any leading `NAME=value`, names it,
or where the word after `python -m` does; `python -m <tool>` counts as the
bare name. A word after `uv run`, `poetry run` or `pdm run` runs that tool
through the environment, and a tool named by a path, such as
`.venv/bin/pytest`, isn't run by its bare name. A command that runs a tool
through a runner's task isn't read.

With no finding, `check` prints `no findings; rule groups enabled: the
environment, the fixes, the caches, the configuration files` (REQ-2432). It
names no Ruff rule group, because `check` runs no Ruff and the clean report
says what `check` covered and no more.

### Generated files

The README's `Generated files` section names `uv.lock`, `poetry.lock` and
`pdm.lock` as project state to commit, edited through the tool and never by
hand, and `.venv/`, `.ruff_cache/`, `.mypy_cache/`, `.pytest_cache/`,
`__pycache__/` and `*.egg-info/` as cache to ignore (REQ-2450).

### What the skill carries

The skill tells the model to run every tool through the declared environment
tool, to name the interpreter where none is declared, to treat a `setup.py`,
`setup.cfg` or `requirements.txt` with no `pyproject.toml` as a finding about
the repository, and to take `check` from the configuration and never guess a
type checker. It forbids passing `--unsafe-fixes` or `--fix` to Ruff in a
verification stage, running `pip-audit --fix` in a verification step, editing
a lockfile by hand, reporting a default `ruff check` as a security pass, and
reporting a `pip-audit` finding as reachability.

`reviewing.md` carries what a reviewer of Python checks that no command
reports (REQ-0083): whether the typing is checked or decorative, import-time
side effects, mutable default arguments, fixture scope and test order, whether
the package imports from a clean environment, which interpreter versions it
claims, whether an architecture check such as `import-linter` or `tach` is
configured, and whether `deptry` or `vulture` is.

## Failure paths

SPC-1190 lists the failures every pack shares.

| State                                           | Reported as                                                         | Exit |
| ----------------------------------------------- | ------------------------------------------------------------------- | ---- |
| `<directory>` holds no tracked `pyproject.toml` | `unresolved: <directory> holds no pyproject.toml; one is in <dirs>` | 3    |
| A `pyproject.toml` that doesn't parse           | `unresolved: <file> doesn't parse as TOML: <message>`               | 3    |

## Questions

Answer each question from what this document states, or leave `unanswered`,
because a gap left visible is one a reader can act on, and a gap left out
reads as covered.

### What the part is for

Detects Python, binds its stages and checks its configuration, naming the environment each project runs its tools through.

### What it depends on

`meow-python` lists `meow-core` in its `requires.toml`.

### What depends on it

No unit lists `meow-python` in its `requires.toml`.

### Where its data lives

It holds none of its own: it reads the files git tracks and the profile, and SPC-1190 states that `status`, `bind` and `check` write no file. `toolchain` writes none either.

### What crosses a trust boundary

unanswered

### How it fails

Stated under "Failure paths" in this document.

### How it is deployed

`meow-python` installs as a plugin from the marketplace, `plugins/meow-python/`, and ships as the Pi package `packages/meow-python/`.
