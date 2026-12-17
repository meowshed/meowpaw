#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""A unit's four copies of its description agree, and its package mirrors its page and its skills (REQ-3196, REQ-4622, REQ-1492).

The plugin manifest's `description` is the source. The plugin page carries it
verbatim as `description` in its front matter. The package manifest and the
first paragraph of the package page carry it with the host's substitutions
(Claude Code becomes Pi) and the sentence "Distributed as a Pi package." at the
end. The check fails naming each copy that differs.

A package page also has every `##` section of its unit's page, matched by
heading after the same substitutions, apart from a section whose heading is
followed by the line `<!-- host-specific: claude -->`: that marks a section
about a mechanism only Claude Code has, which the package page doesn't mirror.
The check fails naming each section a package page lacks.

A package's skills are its unit's skills, file for file, apart from the
differences `SKILL_HOST` declares: Pi has no `${CLAUDE_SKILL_DIR}`, so a path
through it becomes a bare command or a path relative to the skill, and Pi's
front matter has no `user-invocable`. A skill the package's extension registers
as a command, `registerCommand("<unit>:<skill>"`, is replaced and needs no
copy. The check fails naming each file that differs otherwise, that the package
lacks, or that it has with no source. A run that reads no unit fails, because a
check over nothing is no pass.
"""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = "<!-- host-specific: claude -->"
SUFFIX = " Distributed as a Pi package."


def host(text: str) -> str:
    """The text as the Pi host says it: the agent is Pi and a plugin is a package."""
    text = re.sub(r"(Neovim|Vim)(\s+)plugin", r"\1\2PLUGINWORD", text)
    text = re.sub(r"\bplugins\b", "packages", text)
    text = re.sub(r"\bplugin\b", "package", text)
    text = re.sub(r"\bPlugin\b", "Package", text)
    text = text.replace("PLUGINWORD", "plugin")
    return text.replace("Claude Code's", "Pi's").replace("Claude Code", "Pi").replace("Claude", "Pi")


# Each difference a Pi skill may have from its unit's, as the Claude Code text
# and the Pi text that replaces it, applied in order.
SKILL_HOST = [
    ("\nuser-invocable: false\n", "\n"),
    ("reach it through `${CLAUDE_SKILL_DIR}` or\n  `${CLAUDE_PLUGIN_ROOT}`, because", "reach it through its relative path from this file, because"),
    (
        "2. Dispatch the `meow-flow:researcher` agent with the question and the sources\n   the person named (REQ-3526). The researcher reads the primary sources,\n   returns the draft and writes nothing.",
        "2. Gather the template `paw template research` prints, the record searches and\n   the text of every source the person named, then call the `meow-research`\n   tool with the question and that material, because a nested call reads\n   nothing (REQ-3526). The researcher returns the draft and writes nothing.",
    ),
    ("${CLAUDE_SKILL_DIR}/../../bin/", ""),
    ("${CLAUDE_SKILL_DIR}/", ""),
]


def host_skill(text: str) -> str:
    """A skill file as the Pi package carries it."""
    for claude, pi in SKILL_HOST:
        text = text.replace(claude, pi)
    return text


def skill_copies(root: Path, unit: str) -> list[str]:
    """Each skill file of a package that isn't its unit's with the declared host differences (REQ-1492)."""
    source = root / "plugins" / unit / "skills"
    copy = root / "packages" / unit / "skills"
    commands = "".join(p.read_text(encoding="utf-8") for p in sorted((root / "packages" / unit / "extensions").glob("*.ts")))
    replaced = {m.group(2) for m in re.finditer(rf"""registerCommand\(\s*(["'`]){re.escape(unit)}:([a-z0-9-]+)\1""", commands)}
    ours = {p.relative_to(source) for p in source.rglob("*") if p.is_file()} if source.is_dir() else set()
    ours = {p for p in ours if p.parts[0] not in replaced}
    theirs = {p.relative_to(copy) for p in copy.rglob("*") if p.is_file()} if copy.is_dir() else set()
    problems = []
    for path in sorted(ours | theirs):
        shown = f"packages/{unit}/skills/{path.as_posix()}"
        if path not in theirs:
            problems.append(f"{shown}: missing, where plugins/{unit}/skills/{path.as_posix()} has it (REQ-1492)")
        elif path not in ours:
            problems.append(f"{shown}: has no source in plugins/{unit}/skills/ (REQ-1492)")
        elif host_skill((source / path).read_text(encoding="utf-8")) != (copy / path).read_text(encoding="utf-8"):
            problems.append(f"{shown}: differs from plugins/{unit}/skills/{path.as_posix()} beyond the host differences (REQ-1492)")
    return problems


def host_description(text: str) -> str:
    """A description as the Pi host says it: Claude Code becomes Pi, and nothing else changes."""
    return text.replace("Claude Code's", "Pi's").replace("Claude Code", "Pi")


FENCE = re.compile(r"^\s*(`{3,}|~{3,})(.*)$")


def front_matter(text: str) -> dict[str, str]:
    """The page's front matter as a dict; a wrapped value is joined with single spaces."""
    lines = text.splitlines()
    if not lines or lines[0] != "---":
        return {}
    end = None
    for index in range(1, len(lines)):
        if lines[index] == "---":
            end = index
            break
    if end is None:
        return {}
    fields: dict[str, str] = {}
    last = None
    for line in lines[1:end]:
        if line[:1] in (" ", "\t") and last:
            fields[last] = f"{fields[last]} {line.strip()}".strip()
            continue
        key, sep, value = line.partition(":")
        if sep:
            last = key.strip()
            fields[last] = value.strip()
    return fields


def sections(text: str) -> list[list[str]]:
    """The `##` sections of a page, each as its lines, outside fenced code."""
    out: list[list[str]] = []
    fence = None
    for line in text.split("\n"):
        marker = FENCE.match(line)
        if fence is None and marker and not (marker.group(1)[0] == "`" and "`" in marker.group(2)):
            fence = (marker.group(1)[0], len(marker.group(1)))
            if out:
                out[-1].append(line)
            continue
        if fence is not None:
            if out:
                out[-1].append(line)
            if (
                marker
                and marker.group(1)[0] == fence[0]
                and len(marker.group(1)) >= fence[1]
                and not marker.group(2).strip()
            ):
                fence = None
            continue
        if line.startswith("## "):
            out.append([line])
        elif out:
            out[-1].append(line)
    return out


def lead(text: str) -> str:
    """The first paragraph after the page's title, with wrapped lines joined by spaces."""
    lines = text.split("\n")
    for n, line in enumerate(lines):
        if line.startswith("# "):
            paragraph: list[str] = []
            for rest in lines[n + 1:]:
                stripped = rest.strip()
                if not stripped:
                    if paragraph:
                        break
                    continue
                if stripped.startswith("#") or FENCE.match(rest):
                    break
                paragraph.append(stripped)
            return " ".join(paragraph)
    return ""


def check(root: Path = ROOT) -> list[str]:
    """Every copy of a description that differs and every section a package page lacks."""
    problems: list[str] = []
    manifests = sorted((root / "plugins").glob("*/.claude-plugin/plugin.json"))
    if not manifests:
        return ["no unit was read: plugins/*/.claude-plugin/plugin.json matched nothing"]
    plugin_units = {manifest.parent.parent.name for manifest in manifests}
    packages_dir = root / "packages"
    if packages_dir.is_dir():
        for pkg_dir in sorted(p for p in packages_dir.iterdir() if p.is_dir()):
            if pkg_dir.name not in plugin_units:
                problems.append(f"packages/{pkg_dir.name}: has no matching unit under plugins/{pkg_dir.name} (REQ-1492)")
    for manifest in manifests:
        unit = manifest.parent.parent.name
        plugin_data = json.loads(manifest.read_text(encoding="utf-8"))
        source = plugin_data.get("description", "")
        plugin_version = plugin_data.get("version", "")
        want = host_description(source) + SUFFIX
        page = root / "plugins" / unit / "README.md"
        package = root / "packages" / unit
        try:
            raw = front_matter(page.read_text(encoding="utf-8")).get("description", "")
            if json.loads(raw) != source if raw else True:
                problems.append(f"plugins/{unit}/README.md: front matter description differs from plugins/{unit}/.claude-plugin/plugin.json (REQ-3196)")
        except (OSError, ValueError):
            problems.append(f"plugins/{unit}/README.md: front matter description is missing or isn't a quoted string (REQ-3196)")
        try:
            pkg_data = json.loads((package / "package.json").read_text(encoding="utf-8"))
            described = pkg_data.get("description", "")
            if described != want:
                problems.append(f"packages/{unit}/package.json: description differs from plugins/{unit}/.claude-plugin/plugin.json (REQ-3196)")
            pkg_version = pkg_data.get("version", "")
            if (plugin_version or pkg_version) and plugin_version != pkg_version:
                problems.append(f"packages/{unit}/package.json: version {pkg_version or '(missing)'} differs from plugins/{unit}/.claude-plugin/plugin.json version {plugin_version or '(missing)'} (REQ-4614)")
        except (OSError, ValueError):
            problems.append(f"packages/{unit}/package.json: missing or unreadable (REQ-3196)")
        problems.extend(skill_copies(root, unit))
        try:
            package_page = (package / "README.md").read_text(encoding="utf-8")
        except OSError:
            problems.append(f"packages/{unit}/README.md: missing (REQ-3196, REQ-4622)")
            continue
        if lead(package_page) != want:
            problems.append(f"packages/{unit}/README.md: first paragraph differs from plugins/{unit}/.claude-plugin/plugin.json (REQ-3196)")
        have = {s[0] for s in sections(package_page)}
        try:
            unit_sections = sections(page.read_text(encoding="utf-8"))
        except OSError:
            continue
        for section in unit_sections:
            if MARK in section[1:4]:
                continue
            if host(section[0]) not in have:
                problems.append(f"packages/{unit}/README.md: lacks the section '{section[0][3:]}' of plugins/{unit}/README.md, and the unit page doesn't mark it host-specific (REQ-4622)")
    return problems


def main() -> int:
    problems = check()
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("every unit's description and page agree with its package's")
    return 0


if __name__ == "__main__":
    sys.exit(main())
