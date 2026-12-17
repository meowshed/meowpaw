#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Synchronise derived Pi package assets from `plugins/` and check for drift (ADR-5020, REQ-4630).

Managed files per package:
- `skills/**` (transformed with `check_unit_copies.host_skill`, excluding skills replaced by `registerCommand`)
- `templates/**`, `fragments/**`, `lib/layout.toml` (byte-for-byte mirrors of `plugins/<unit>/`)
- `prompts/reply-shape.md` (derived from `plugins/meow-core/output-styles/meow.md`)
- `lib/models.mjs` (mirrored from `packages/meow-flow/lib/models.mjs` to sibling packages shipping it)
- `package.json` (`version` and `description` synced from `plugins/<unit>/.claude-plugin/plugin.json`)

Hand-written Pi adapters (`extensions/*.ts`, `install-meow.mjs`, host-specific `README.md`
sections, and Pi-specific `package.json` keys) are preserved untouched.
"""

import argparse
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_unit_copies  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
REPLY_SHAPE_FROM = "block, from\n  `${CLAUDE_PLUGIN_ROOT}/output-styles/meow.md`, as it stands"
REPLY_SHAPE_TO = "block, as it stands"
PI_DESCRIPTION_SUFFIX = " Distributed as a Pi package."


def replaced_commands(pkg_dir: Path, unit: str) -> set[str]:
    ext_dir = pkg_dir / "extensions"
    if not ext_dir.is_dir():
        return set()
    text = "".join(p.read_text(encoding="utf-8") for p in sorted(ext_dir.glob("*.ts")))
    return {
        m.group(2)
        for m in re.finditer(
            rf"""registerCommand\(\s*(["'`]){re.escape(unit)}:([a-z0-9-]+)\1""",
            text,
        )
    }


def expected_files(root: Path) -> dict[Path, bytes]:
    """Return every derived file path mapped to its expected exact bytes."""
    out: dict[Path, bytes] = {}
    plugins = root / "plugins"
    packages = root / "packages"
    units = sorted(
        p.name for p in plugins.iterdir()
        if p.is_dir() and (packages / p.name).is_dir()
    )

    style_src = plugins / "meow-core" / "output-styles" / "meow.md"
    reply_shape = (
        style_src.read_text(encoding="utf-8").replace(REPLY_SHAPE_FROM, REPLY_SHAPE_TO).encode("utf-8")
        if style_src.is_file()
        else None
    )
    canonical_models = packages / "meow-flow" / "lib" / "models.mjs"
    models_bytes = canonical_models.read_bytes() if canonical_models.is_file() else None

    for unit in units:
        src = plugins / unit
        dst = packages / unit

        # 1. Skills (excluding skills replaced by registerCommand)
        src_skills = src / "skills"
        if src_skills.is_dir():
            replaced = replaced_commands(dst, unit)
            for path in sorted(src_skills.rglob("*")):
                if not path.is_file():
                    continue
                rel = path.relative_to(src_skills)
                if rel.parts[0] in replaced:
                    continue
                transformed = check_unit_copies.host_skill(path.read_text(encoding="utf-8"))
                out[dst / "skills" / rel] = transformed.encode("utf-8")

        # 2. Byte-for-byte mirrored directories and files
        for folder in ("templates", "fragments"):
            src_dir = src / folder
            if src_dir.is_dir():
                for path in sorted(src_dir.rglob("*")):
                    if path.is_file():
                        out[dst / folder / path.relative_to(src_dir)] = path.read_bytes()

        src_layout = src / "lib" / "layout.toml"
        if src_layout.is_file():
            out[dst / "lib" / "layout.toml"] = src_layout.read_bytes()

        # 3. Derived prompts/reply-shape.md
        dst_reply = dst / "prompts" / "reply-shape.md"
        if reply_shape is not None and dst_reply.is_file():
            out[dst_reply] = reply_shape

        # 4. Shared lib/models.mjs
        dst_models = dst / "lib" / "models.mjs"
        if models_bytes is not None and dst_models.is_file() and dst_models != canonical_models:
            out[dst_models] = models_bytes

        # 5. package.json version & description
        plugin_manifest = src / ".claude-plugin" / "plugin.json"
        pkg_manifest = dst / "package.json"
        if plugin_manifest.is_file() and pkg_manifest.is_file():
            pdata = json.loads(plugin_manifest.read_text(encoding="utf-8"))
            pkg_text = pkg_manifest.read_text(encoding="utf-8")
            pkg_data = json.loads(pkg_text)
            changed = False
            if "version" in pdata and pkg_data.get("version") != pdata["version"]:
                pkg_data["version"] = pdata["version"]
                changed = True
            if "description" in pdata:
                want_desc = check_unit_copies.host_description(pdata["description"]) + PI_DESCRIPTION_SUFFIX
                if pkg_data.get("description") != want_desc:
                    pkg_data["description"] = want_desc
                    changed = True
            out[pkg_manifest] = (
                (json.dumps(pkg_data, indent=2, ensure_ascii=False) + "\n").encode("utf-8")
                if changed
                else pkg_text.encode("utf-8")
            )

    return out


def sync(root: Path, write: bool) -> list[Path]:
    drifted: list[Path] = []
    for path, want in sorted(expected_files(root).items()):
        current = path.read_bytes() if path.is_file() else None
        if current != want:
            drifted.append(path)
            if write:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(want)
    return drifted


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Synchronise derived Pi package assets from plugins/.")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true", help="Exit 1 if any derived file drifted.")
    group.add_argument("--write", action="store_true", help="Write every drifted derived file.")
    parser.add_argument("--root", type=Path, default=ROOT, help="Repository root.")
    args = parser.parse_args(argv)

    drifted = sync(args.root.resolve(), write=args.write)
    total = len(expected_files(args.root.resolve()))
    if args.write:
        print(f"{total} derived package files, {len(drifted)} updated")
        return 0
    for path in drifted:
        print(f"{path.relative_to(args.root.resolve())}: drifted from source; run python3 tools/sync_packages.py --write")
    print(f"{total} derived package files, {len(drifted)} drifted")
    return 1 if drifted else 0


if __name__ == "__main__":
    raise SystemExit(main())
