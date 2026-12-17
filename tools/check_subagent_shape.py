#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""A prompt that dispatches a subordinate agent carries the reply shape.

An output style reaches a fork and never a subordinate agent, which runs its
own system prompt, so a unit that dispatches one includes the style's rules
block in the prompt it sends (REQ-0954). This check reads every unit the harness ships
across both `plugins/` and `packages/`, finds the ones that dispatch, and fails on any
that does not name the style whose rules block it carries (ADR-1040, REQ-1492).

It cannot see what a prompt does at run time. What it can see is whether the
material that writes the prompt names the file, which is the difference between
a unit that forgot and a unit that did not.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FRAGMENT = "output-styles/meow.md"
PI_FRAGMENT = "prompts/reply-shape.md"
SKIPPED = {"node_modules", ".git", "__pycache__"}

# A unit dispatches when it names the platform's mechanism for doing so. A
# mention of the word "agent" is not a dispatch, or every document here would
# be one.
DISPATCHES = re.compile(
    r"\bTask tool\b|\bsubagent_type\b|\bdispatch(?:es|ing)? (?:a|the) "
    r"(?:subordinate|sub)[- ]agent\b",
    re.I,
)


def main(root: Path = ROOT) -> int:
    root = Path(root).resolve()
    plugins = root / "plugins"
    packages = root / "packages"
    if not plugins.is_dir():
        print("no plugins directory found, so nothing was checked")
        return 1

    failures = []
    dispatchers = 0
    checked = 0

    for dist_dir, fragment in ((plugins, FRAGMENT), (packages, PI_FRAGMENT)):
        if not dist_dir.is_dir():
            continue
        for path in sorted(dist_dir.rglob("*.md")):
            relative = path.relative_to(root)
            if any(part in SKIPPED for part in relative.parts):
                continue
            checked += 1
            unit_rel = Path(*path.relative_to(dist_dir).parts[1:]).as_posix()
            if unit_rel == fragment:
                continue
            try:
                text = path.read_text(encoding="utf-8")
            except UnicodeDecodeError:
                failures.append(f"{relative}: isn't UTF-8")
                continue
            if not DISPATCHES.search(text):
                continue
            dispatchers += 1
            if fragment not in text:
                failures.append(f"dispatches without the shape: {relative}")

        core_fragment = dist_dir / "meow-core" / fragment
        if not core_fragment.is_file():
            failures.append(
                f"the style whose rules block a subordinate agent carries is missing: {core_fragment.relative_to(root)}"
            )

    if checked == 0:
        print("no markdown files found under plugins/ or packages/, so nothing was checked")
        return 1

    verb = "dispatches" if dispatchers == 1 else "dispatch"
    print(f"{dispatchers} {verb} a subordinate agent, "
          f"{len(failures)} without the shape")
    for line in failures:
        print(line)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
