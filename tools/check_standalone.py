#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Each unit stands alone (REQ-0012, REQ-0014, ADR-1270).

A unit comes to depend on another by running its files, so the check reads
every file a unit ships and fails on a path that leaves the unit's directory,
through `${CLAUDE_PLUGIN_ROOT}`, `${CLAUDE_SKILL_DIR}` or a climb into a
sibling, and on a path into another unit's directory. A unit that lists
`meow-core` under `dependencies` may reach the core unit and no other (REQ-4502). Naming another unit in
prose, as something to install, is allowed. Measurement cases and fixtures
aren't shipped behaviour, so they are skipped.
"""

import json
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKIPPED = ("evals", "tests", "__pycache__", "node_modules")
VARIABLE = re.compile(r"\$\{?(CLAUDE_PLUGIN_ROOT|CLAUDE_SKILL_DIR|PLUGIN_ROOT)\}?((?:/[^\s\"'`)\]}]*)?)")
SIBLING = re.compile(r"(?:plugins|packages|agy)/(meow-[a-z-]+)|\.\./(meow-[a-z-]+)(?![A-Za-z0-9_-])")
# An address is a link a reader follows, and runs no file of the unit it names.
ADDRESS = re.compile(r"https?://\S+")


CORE = "meow-core"


def declared_dependencies(unit: Path) -> list[str]:
    """The names a unit lists under `dependencies` in its manifest, or none where it has no manifest."""
    plugin_manifest = unit / ".claude-plugin" / "plugin.json"
    if plugin_manifest.is_file():
        try:
            manifest = json.loads(plugin_manifest.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return []
        return [e if isinstance(e, str) else str(e.get("name")) for e in manifest.get("dependencies", [])]
    deps: list[str] = []
    package_manifest = unit / "package.json"
    if package_manifest.is_file() or (unit / "plugin.json").is_file():
        if package_manifest.is_file():
            try:
                manifest = json.loads(package_manifest.read_text(encoding="utf-8"))
            except (OSError, ValueError):
                manifest = {}
            for key in ("dependencies", "peerDependencies"):
                section = manifest.get(key, {})
                if isinstance(section, dict):
                    deps.extend(name.removeprefix("@meowshed/") for name in section)
        companion = unit.parent.parent / "plugins" / unit.name / ".claude-plugin" / "plugin.json"
        if companion.is_file():
            try:
                c_manifest = json.loads(companion.read_text(encoding="utf-8"))
                deps.extend(e if isinstance(e, str) else str(e.get("name")) for e in c_manifest.get("dependencies", []))
            except (OSError, ValueError):
                pass
    return deps


def findings(plugins: Path) -> tuple[list[str], int]:
    out, checked = [], 0
    for unit in sorted(p for p in plugins.iterdir() if p.is_dir()):
        declared = declared_dependencies(unit)
        for path in sorted(unit.rglob("*")):
            parts = path.relative_to(unit).parts
            if not path.is_file() or any(part in SKIPPED for part in parts):
                continue
            try:
                with path.open("rb") as handle:
                    if b"\x00" in handle.read(8192):
                        continue
                text = path.read_text(encoding="utf-8")
            except (OSError, UnicodeDecodeError):
                continue
            checked += 1
            shown = path.relative_to(plugins.parent)
            for number, line in enumerate(text.splitlines(), start=1):
                for match in VARIABLE.finditer(line):
                    if match.group(1) in ("CLAUDE_PLUGIN_ROOT", "PLUGIN_ROOT"):
                        base = unit
                    elif parts[0] == "skills" and len(parts) > 2:
                        base = unit / parts[0] / parts[1]
                    else:
                        out.append(f"{shown}:{number}: uses CLAUDE_SKILL_DIR outside a skill")
                        continue
                    target = Path(os.path.normpath(base / match.group(2).lstrip("/")))
                    if target != unit and unit not in target.parents:
                        out.append(f"{shown}:{number}: reaches outside {unit.name}: {match.group(0)}")
                for match in SIBLING.finditer(ADDRESS.sub("", line)):
                    other = match.group(1) or match.group(2)
                    if other == unit.name:
                        continue
                    if other == CORE and CORE in declared:
                        continue
                    if other == CORE:
                        out.append(f"{shown}:{number}: runs a file of {other} without declaring it under dependencies")
                    else:
                        out.append(f"{shown}:{number}: runs a file of {other}, another unit")
    return out, checked


def main() -> int:
    out, checked = findings(ROOT / "plugins")
    if (ROOT / "packages").is_dir():
        pkg_out, pkg_checked = findings(ROOT / "packages")
        out.extend(pkg_out)
        checked += pkg_checked
    if (ROOT / "agy").is_dir():
        agy_out, agy_checked = findings(ROOT / "agy")
        out.extend(agy_out)
        checked += agy_checked
    for line in out:
        print(line)
    print(f"{checked} unit files, {len(out)} paths leaving their unit")
    if checked == 0:
        print("no unit file was read, so nothing was checked")
        return 1
    return 1 if out else 0


if __name__ == "__main__":
    sys.exit(main())
