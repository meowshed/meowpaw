#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Synchronise derived Pi package assets from `plugins/` and check for drift (ADR-5020, REQ-4630).

Managed files per package:
- `skills/**` (transformed with `check_unit_copies.host_skill`, excluding skills replaced by `registerCommand`)
- `templates/**`, `fragments/**`, `lib/layout.toml` (byte-for-byte mirrors of `plugins/<unit>/`)
- `prompts/reply-shape.md` (derived from `plugins/meow-core/output-styles/meow.md` for packages whose extensions load it)
- `lib/models.mjs` (mirrored from `packages/meow-flow/lib/models.mjs` to packages whose extensions import it)
- `package.json` (`version` and `description` synced from `plugins/<unit>/.claude-plugin/plugin.json`)

Stale or orphan files and symlinks inside managed directories (`skills/`, `templates/`,
`fragments/`, and `lib/layout.toml` when absent from `plugins/<unit>/`) are reported on
`--check` and removed on `--write`. Hand-written Pi adapters (`extensions/*.ts`,
`install-meow.mjs`, host-specific `README.md` sections, and Pi-specific `package.json`
keys) are preserved untouched.
"""

import argparse
import json
import os
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_unit_copies  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
REPLY_SHAPE_FROM = "block, from\n  `${CLAUDE_PLUGIN_ROOT}/output-styles/meow.md`, as it stands"
REPLY_SHAPE_TO = "block, as it stands"
PI_DESCRIPTION_SUFFIX = " Distributed as a Pi package."


def extension_text(pkg_dir: Path) -> str:
    ext_dir = pkg_dir / "extensions"
    if not ext_dir.is_dir():
        return ""
    return "".join(p.read_text(encoding="utf-8") for p in sorted(ext_dir.glob("*.ts")))


def replaced_commands(ext_source: str, unit: str) -> set[str]:
    return {
        m.group(2)
        for m in re.finditer(
            rf"""registerCommand\(\s*(["'`]){re.escape(unit)}:([a-z0-9-]+)\1""",
            ext_source,
        )
    }


def collect_plan(root: Path) -> tuple[dict[Path, bytes], list[Path]]:
    """Return `(expected_files, orphan_files)` across all synced units."""
    plugins = root / "plugins"
    packages = root / "packages"
    if not plugins.is_dir():
        raise RuntimeError(f"missing plugins directory under {root}")
    if not packages.is_dir():
        raise RuntimeError(f"missing packages directory under {root}")

    units = sorted(
        p.name for p in plugins.iterdir()
        if p.is_dir() and (packages / p.name).is_dir()
    )
    if not units:
        raise RuntimeError(f"no matching unit directories under {plugins} and {packages}")

    style_src = plugins / "meow-core" / "output-styles" / "meow.md"
    reply_shape: bytes | None = None
    if style_src.is_file():
        style_text = style_src.read_text(encoding="utf-8")
        if REPLY_SHAPE_FROM not in style_text:
            raise RuntimeError(f"{style_src}: expected reply-shape anchor not found; refusing untransformed copy")
        reply_shape = style_text.replace(REPLY_SHAPE_FROM, REPLY_SHAPE_TO).encode("utf-8")

    canonical_models = packages / "meow-flow" / "lib" / "models.mjs"
    models_bytes = canonical_models.read_bytes() if canonical_models.is_file() else None

    expected: dict[Path, bytes] = {}
    orphans: list[Path] = []

    for unit in units:
        src = plugins / unit
        dst = packages / unit
        ext_src = extension_text(dst)

        # 1. Skills (excluding skills replaced by registerCommand)
        src_skills = src / "skills"
        if src_skills.is_dir():
            replaced = replaced_commands(ext_src, unit)
            for path in sorted(src_skills.rglob("*")):
                if not path.is_file():
                    continue
                rel = path.relative_to(src_skills)
                if rel.parts[0] in replaced:
                    continue
                transformed = check_unit_copies.host_skill(path.read_text(encoding="utf-8"))
                expected[dst / "skills" / rel] = transformed.encode("utf-8")

        # 2. Byte-for-byte mirrored directories and files
        for folder in ("templates", "fragments"):
            src_dir = src / folder
            if src_dir.is_dir():
                for path in sorted(src_dir.rglob("*")):
                    if path.is_file():
                        expected[dst / folder / path.relative_to(src_dir)] = path.read_bytes()

        src_layout = src / "lib" / "layout.toml"
        dst_layout = dst / "lib" / "layout.toml"
        if src_layout.is_file():
            expected[dst_layout] = src_layout.read_bytes()
        elif dst_layout.exists() or dst_layout.is_symlink():
            orphans.append(dst_layout)

        # 3. Derived prompts/reply-shape.md (determined from extension references)
        dst_reply = dst / "prompts" / "reply-shape.md"
        if "reply-shape.md" in ext_src:
            if reply_shape is None:
                raise RuntimeError(f"packages/{unit}: extension references reply-shape.md but {style_src} is missing")
            expected[dst_reply] = reply_shape
        elif dst_reply.exists() or dst_reply.is_symlink():
            orphans.append(dst_reply)

        # 4. Shared lib/models.mjs (determined from extension imports)
        dst_models = dst / "lib" / "models.mjs"
        if dst_models != canonical_models:
            if "models.mjs" in ext_src:
                if models_bytes is None:
                    raise RuntimeError(f"packages/{unit}: extension imports models.mjs but {canonical_models} is missing")
                expected[dst_models] = models_bytes
            elif dst_models.exists() or dst_models.is_symlink():
                orphans.append(dst_models)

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
            expected[pkg_manifest] = (
                (json.dumps(pkg_data, indent=2, ensure_ascii=False) + "\n").encode("utf-8")
                if changed
                else pkg_text.encode("utf-8")
            )

        # 6. Detect orphan/stale files and symlinks inside managed directories
        for folder in ("skills", "templates", "fragments"):
            dst_dir = dst / folder
            if dst_dir.is_symlink():
                if not any(dst_dir in p.parents for p in expected):
                    orphans.append(dst_dir)
                continue
            if not dst_dir.is_dir():
                continue
            for dirpath, dirnames, filenames in os.walk(dst_dir, followlinks=False):
                base = Path(dirpath)
                kept_dirs: list[str] = []
                for name in sorted(dirnames):
                    entry = base / name
                    if entry.is_symlink():
                        if not any(entry in p.parents for p in expected):
                            orphans.append(entry)
                    else:
                        kept_dirs.append(name)
                dirnames[:] = kept_dirs
                for name in sorted(filenames):
                    entry = base / name
                    if entry not in expected:
                        orphans.append(entry)

    if not expected:
        raise RuntimeError(f"no derived package files discovered under {root}")

    return expected, sorted(set(orphans))


def first_symlink_under(root: Path, path: Path) -> Path | None:
    cur = root
    for part in path.relative_to(root).parts:
        cur = cur / part
        if cur.is_symlink():
            return cur
    return None


def prune_empty_dirs(path: Path, stop_at: Path) -> None:
    cur = path.parent
    while cur != stop_at and stop_at in cur.parents:
        try:
            cur.rmdir()
        except OSError:
            break
        cur = cur.parent


def sync(root: Path, write: bool) -> tuple[int, list[Path], list[Path]]:
    expected, orphans = collect_plan(root)
    drifted: list[Path] = []
    for path, want in sorted(expected.items()):
        sym = first_symlink_under(root, path)
        current = None if (sym is not None or not path.is_file()) else path.read_bytes()
        if current != want:
            drifted.append(path)
            if write:
                sym = first_symlink_under(root, path)
                if sym is not None:
                    sym.unlink()
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(want)
    if write:
        for orphan in orphans:
            if orphan.is_symlink() or orphan.is_file():
                orphan.unlink()
                rel = orphan.relative_to(root)
                if (
                    len(rel.parts) >= 4
                    and rel.parts[0] == "packages"
                    and rel.parts[2] in ("skills", "templates", "fragments")
                ):
                    prune_empty_dirs(orphan, root / "packages" / rel.parts[1] / rel.parts[2])
    return len(expected), drifted, orphans


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Synchronise derived Pi package assets from plugins/.")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true", help="Exit 1 if any derived file drifted or is orphaned.")
    group.add_argument("--write", action="store_true", help="Write drifted derived files and remove orphans.")
    parser.add_argument("--root", type=Path, default=ROOT, help="Repository root.")
    args = parser.parse_args(argv)

    root = args.root.resolve()
    try:
        total, drifted, orphans = sync(root, write=args.write)
    except RuntimeError as err:
        print(f"sync_packages: {err}", file=sys.stderr)
        return 1

    if args.write:
        print(f"{total} derived package files, {len(drifted)} updated, {len(orphans)} removed")
        return 0
    for path in drifted:
        print(f"{path.relative_to(root)}: drifted from source; run python3 tools/sync_packages.py --write")
    for path in orphans:
        print(f"{path.relative_to(root)}: stale orphan in managed directory; run python3 tools/sync_packages.py --write")
    issues = len(drifted) + len(orphans)
    print(f"{total} derived package files, {issues} drifted")
    return 1 if issues else 0


if __name__ == "__main__":
    raise SystemExit(main())
