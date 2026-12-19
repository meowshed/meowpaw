# meow-python

## 0.3.0

- Review guides cite the official style guides of their language or tool.
- Rules forbid the writes the skill's description forbids, where they allowed them when a person asked.

## 0.2.3

- Fixes pack checks and refreshes launchers, cache resolution, Pi packaging and the shared executable.

## 0.2.2

- Its launcher runs the shared executable, which now reads grouped requirements and runs `paw reset`; the unit itself is unchanged.

## 0.2.1

- Its launcher runs the build beside it in a checkout. An installed unit resolves its binary as before.

## 0.2.0

- Its launcher runs the shared executable, which now reads the record ADR-3090 describes; the unit itself is unchanged. This release retires epics and tasks. Before using it, run `paw upgrade` to preview and `paw upgrade --write` on a branch: `paw` refuses a record holding `tasks/` or `epics/` until then.

## 0.1.1

- Its launcher runs the shared executable, which now carries `serde_json` 1.0.154 and `sha2` 0.11.1; the unit itself is unchanged.

## 0.1.0

- First release: `status`, `bind` and `check` for Python projects, detected from `pyproject.toml`, with every tool run through the environment tool the project declares and each tool's cache kept out of the working tree.
