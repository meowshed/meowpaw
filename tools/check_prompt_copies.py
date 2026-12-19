#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0
"""Fail a skill step that restates a rule of its own file, and a rule copied
into another unit's skill (ADR-5060, REQ-4910, REQ-4912)."""

import re
import sys
from pathlib import Path

RUN = 10
# A step and a rule of one file that share this many words say the same
# thing, while units share shorter phrases that mean different things.
STEP_RUN = 7

# SPC-1190 requires every pack's skill to carry the same rules, so a copy
# between two of them is the specification, not drift.
PACKS = {
    "meow-csharp",
    "meow-go",
    "meow-godot",
    "meow-gotask",
    "meow-lua",
    "meow-markdown",
    "meow-mise",
    "meow-python",
    "meow-rust",
    "meow-scheme",
    "meow-starlark",
    "meow-typescript",
}

ITEM = re.compile(r"\n(?=\s*(?:\d+\.|-) )")
WORD = re.compile(r"[a-z0-9`'_-]+")


def items(text, tag):
    found = []
    # A tag counts only at the start of a line, because a step may name one in
    # code font.
    for block in re.findall(rf"^<{tag}\b[^>]*>(.*?)^</{tag}>", text, re.S | re.M):
        for item in ITEM.split(block):
            words = WORD.findall(item.lower().replace("`", ""))
            if len(words) >= STEP_RUN:
                found.append(words)
    return found


def runs(words, n=RUN):
    return {tuple(words[i : i + n]) for i in range(len(words) - n + 1)}


def findings(root):
    root = Path(root)
    files = sorted(root.glob("plugins/*/skills/**/*.md"))
    found = []
    owners = {}
    for path in files:
        rel = path.relative_to(root).as_posix()
        unit = path.relative_to(root).parts[1]
        text = path.read_text(encoding="utf-8")
        own = [runs(r, STEP_RUN) for r in items(text, "rules")]
        rules = [runs(r) for r in items(text, "rules")]
        for step in items(text, "steps"):
            shared = next((s for r in own for s in runs(step, STEP_RUN) & r), None)
            if shared:
                found.append(f"{rel}: a step restates a rule of this file: {' '.join(shared)}")
        for rule in rules:
            for run in rule:
                owners.setdefault(run, {}).setdefault(unit, rel)
    reported = set()
    for run, by_unit in owners.items():
        units = sorted(by_unit)
        if len(units) < 2 or all(u in PACKS for u in units):
            continue
        paths = tuple(sorted(by_unit.values()))
        if paths in reported:
            continue
        reported.add(paths)
        found.append(f"{' and '.join(paths)}: a rule is copied between units: {' '.join(run)}")
    return found


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    root = Path(argv[0]) if argv else Path(__file__).resolve().parent.parent
    found = findings(root)
    for line in found:
        print(line)
    print(f"check_prompt_copies: {len(found)} findings in {len(list(root.glob('plugins/*/skills/**/*.md')))} skill files")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
