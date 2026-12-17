#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Every relative Markdown link resolves to a file that exists."""
import os
import re
import sys
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parent.parent
SKIP = {"_archive", ".claude", ".git", "node_modules", "target"}
FENCE = re.compile(r"^\s*(`{3,}|~{3,})(.*)$")
CODE_SPAN = re.compile(r"(?<!`)(`+)(?!`)(.*?)(?<!`)\1(?!`)")
LINK = re.compile(r"\]\((?:<([^>]+)>|([^)\s]+))")


def check(root: Path = ROOT) -> list[str]:
    root = Path(root).resolve()
    bad: list[str] = []
    for dirpath, dirs, files in os.walk(root):
        dirs[:] = sorted(d for d in dirs if d not in SKIP)
        for name in sorted(files):
            if not name.endswith(".md"):
                continue
            path = Path(dirpath) / name
            text = path.read_text(encoding="utf-8")
            fence = None
            for lineno, line in enumerate(text.splitlines(), start=1):
                marker = FENCE.match(line)
                if fence is None and marker and not (marker.group(1)[0] == "`" and "`" in marker.group(2)):
                    fence = (marker.group(1)[0], len(marker.group(1)))
                    continue
                if fence is not None:
                    if (
                        marker
                        and marker.group(1)[0] == fence[0]
                        and len(marker.group(1)) >= fence[1]
                        and not marker.group(2).strip()
                    ):
                        fence = None
                    continue
                prose = CODE_SPAN.sub("", line)
                for bracketed, bare in LINK.findall(prose):
                    link = bracketed or bare
                    if link.startswith(("http://", "https://", "#", "mailto:", "tel:")):
                        continue
                    clean = unquote(link.split("#", 1)[0].split("?", 1)[0])
                    if not clean:
                        continue
                    target = (root / clean.lstrip("/")) if clean.startswith("/") else (path.parent / clean)
                    if not target.exists():
                        bad.append(f"{path.relative_to(root).as_posix()}:{lineno} -> {link}")
    return bad


def main(root: Path = ROOT) -> int:
    bad = check(root)
    for entry in bad:
        print(f"dangling link: {entry}")
    print(f"{len(bad)} dangling links")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
