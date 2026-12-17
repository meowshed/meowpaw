#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Generate and verify native Google Antigravity CLI plugins under `agy/` (ADR-5030, REQ-5800, REQ-5808, REQ-5810).

Derived files managed across every unit in `plugins/`:
- `agy/plugins.json`: plugin collection registry listing every shipped `agy/<unit>` directory
- `agy/<unit>/plugin.json`: root manifest mirroring version/metadata with Antigravity description
- `agy/<unit>/hooks.json`: root lifecycle hook manifest for the hook-bearing units
- `agy/meow-core/rules/AGENTS.md`: always-on reply-shape rule derived from `plugins/meow-core/output-styles/meow.md`
- `agy/meow-core/hooks/write-root`: `SessionStart` hook recording `PLUGIN_ROOT` into `PLUGIN_DATA/meow-root`
- `agy/<unit>/skills/**`: adapted skills from `plugins/<unit>/skills/**`
- `agy/<unit>/templates/**`, `fragments/**`, `lib/layout.toml`: byte-for-byte mirrors of `plugins/<unit>/`

Launchers under `agy/<unit>/bin/` are generated separately by `tools/generate_launchers.py`
and are preserved untouched here.
"""

import argparse
import json
import os
import shutil
import stat
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

REPLY_SHAPE_FROM = "block, from\n  `${CLAUDE_PLUGIN_ROOT}/output-styles/meow.md`, as it stands"
REPLY_SHAPE_TO = "block, as it stands"

MUTATING_MATCHER = "run_command|write_file|write_to_file|edit_file|replace_file_content|multi_replace_file_content"

SKILL_HOST = [
    ("\nuser-invocable: false\n", "\n"),
    (
        "reach it through `${CLAUDE_SKILL_DIR}` or\n  `${CLAUDE_PLUGIN_ROOT}`, because",
        "reach it through its relative path from this file, because",
    ),
    ("${CLAUDE_SKILL_DIR}/../../bin/", "../../bin/"),
    ("${CLAUDE_SKILL_DIR}/", ""),
]

MARKDOWNLINT_YAML = """# This file replaces the root configuration for everything under agy/,
# so it repeats the root's three settings, and holds the same exceptions
# plugins/.markdownlint.yaml states, because an Antigravity plugin ships the
# same prompts as its Claude Code plugin: a shipped prompt is marked with XML
# tags from its first line and carries no Markdown heading (REQ-1130), so
# MD041 has nothing to find there. MD013 is off because prettier owns wrapping,
# and MD033 is off because a shipped prompt is XML tags.
MD013: false
MD024:
  siblings_only: true
MD033: false
MD041: false
"""

WRITE_ROOT_SCRIPT = """#!/bin/sh
# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

# Writes where this Antigravity plugin is installed into its data directory at
# session start, so other units find the shared paw binary (ADR-5030, REQ-5808).
# Always emits valid JSON on stdout and exits 0.

if [ -n "${PLUGIN_DATA:-}" ] && [ -n "${PLUGIN_ROOT:-}" ]; then
  if mkdir -p "$PLUGIN_DATA" 2>/dev/null; then
    tmp="$PLUGIN_DATA/meow-root.tmp.$$"
    if printf '%s\\n' "$PLUGIN_ROOT" >"$tmp" 2>/dev/null &&
      mv -f "$tmp" "$PLUGIN_DATA/meow-root" 2>/dev/null; then
      :
    else
      rm -f "$tmp" 2>/dev/null
    fi
  fi
fi
printf '{}\\n'
exit 0
"""

AGY_HOOKS: dict[str, dict] = {
    "meow-core": {
        "meow-core": {
            "SessionStart": [
                {
                    "type": "command",
                    "command": "./hooks/write-root",
                    "timeout": 10,
                }
            ]
        }
    },
    "meow-checks": {
        "meow-checks": {
            "PostToolUse": [
                {
                    "matcher": MUTATING_MATCHER,
                    "hooks": [
                        {
                            "type": "command",
                            "command": "./bin/meow-checks revision",
                            "timeout": 10,
                        }
                    ],
                }
            ]
        }
    },
    "meow-flow": {
        "meow-flow": {
            "SessionStart": [
                {
                    "type": "command",
                    "command": "./bin/paw status --waiting --agy-hook",
                    "timeout": 30,
                }
            ],
            "PreInvocation": [
                {
                    "type": "command",
                    "command": "./bin/paw route-prompt",
                    "timeout": 10,
                }
            ],
            "PreToolUse": [
                {
                    "matcher": MUTATING_MATCHER,
                    "hooks": [
                        {
                            "type": "command",
                            "command": "./bin/paw route-guard",
                            "timeout": 10,
                        }
                    ],
                }
            ],
        }
    },
    "meow-git": {
        "meow-git": {
            "PreToolUse": [
                {
                    "matcher": "run_command",
                    "hooks": [
                        {
                            "type": "command",
                            "command": "./bin/meow-git commit-guard",
                            "timeout": 30,
                        },
                        {
                            "type": "command",
                            "command": "./bin/meow-git push-guard",
                            "timeout": 120,
                        },
                        {
                            "type": "command",
                            "command": "./bin/meow-git irreversible-guard",
                            "timeout": 10,
                        },
                    ],
                }
            ]
        }
    },
    "meow-github": {
        "meow-github": {
            "PreToolUse": [
                {
                    "matcher": "run_command",
                    "hooks": [
                        {
                            "type": "command",
                            "command": "./bin/meow-github governance-guard",
                            "timeout": 10,
                        },
                        {
                            "type": "command",
                            "command": "./bin/meow-github irreversible-guard",
                            "timeout": 10,
                        },
                    ],
                }
            ]
        }
    },
    "meow-loop": {
        "meow-loop": {
            "PreInvocation": [
                {
                    "type": "command",
                    "command": "./bin/meow-loop prompt",
                    "timeout": 30,
                }
            ],
            "Stop": [
                {
                    "type": "command",
                    "command": "./bin/meow-loop stop",
                    "timeout": 60,
                }
            ],
            "PreToolUse": [
                {
                    "matcher": MUTATING_MATCHER,
                    "hooks": [
                        {
                            "type": "command",
                            "command": "./bin/meow-loop guard",
                            "timeout": 10,
                        }
                    ],
                }
            ],
        }
    },
    "meow-prose-gate": {
        "meow-prose-gate": {
            "PreToolUse": [
                {
                    "matcher": "run_command",
                    "hooks": [
                        {
                            "type": "command",
                            "command": "./bin/meow-prose-gate check",
                            "timeout": 120,
                        }
                    ],
                }
            ]
        }
    },
    "meow-unattended": {
        "meow-unattended": {
            "PreToolUse": [
                {
                    "matcher": "ask_question",
                    "hooks": [
                        {
                            "type": "command",
                            "command": "./bin/meow-unattended guard",
                            "timeout": 10,
                        }
                    ],
                }
            ]
        }
    },
}


def agy_description(text: str) -> str:
    return text.replace("Claude Code's", "Antigravity's").replace("Claude Code", "Antigravity")


def agy_skill(text: str) -> str:
    for before, after in SKILL_HOST:
        text = text.replace(before, after)
    return text


def agy_manifest(src_manifest: dict) -> dict:
    out: dict = {}
    for key in ("name", "version", "description", "author", "homepage", "repository", "license", "keywords"):
        if key in src_manifest:
            val = src_manifest[key]
            if key == "description" and isinstance(val, str):
                val = agy_description(val)
            out[key] = val
    return out


def encode_json(data: dict) -> bytes:
    return (json.dumps(data, indent=2, ensure_ascii=False) + "\n").encode("utf-8")


def collect_plan(root: Path) -> tuple[dict[Path, tuple[bytes, bool]], list[Path]]:
    """Return `(expected_files, orphan_files)` where each expected entry is `(bytes, executable)`."""
    plugins = root / "plugins"
    agy = root / "agy"
    if not plugins.is_dir():
        raise RuntimeError(f"missing plugins directory under {root}")

    units = sorted(p.name for p in plugins.iterdir() if p.is_dir())
    if not units:
        raise RuntimeError(f"no unit directories found under {plugins}")

    style_src = plugins / "meow-core" / "output-styles" / "meow.md"
    reply_shape: bytes | None = None
    if style_src.is_file():
        style_text = style_src.read_text(encoding="utf-8")
        if REPLY_SHAPE_FROM not in style_text:
            raise RuntimeError(f"{style_src}: expected reply-shape anchor not found; refusing untransformed copy")
        reply_shape = style_text.replace(REPLY_SHAPE_FROM, REPLY_SHAPE_TO).encode("utf-8")

    expected: dict[Path, tuple[bytes, bool]] = {}
    orphans: list[Path] = []

    expected[agy / "plugins.json"] = (
        encode_json({"entries": [{"path": f"./{unit}"} for unit in units]}),
        False,
    )
    expected[agy / ".markdownlint.yaml"] = (MARKDOWNLINT_YAML.encode("utf-8"), False)

    for unit in units:
        src = plugins / unit
        dst = agy / unit

        # 1. Root plugin.json
        src_manifest_path = src / ".claude-plugin" / "plugin.json"
        if not src_manifest_path.is_file():
            raise RuntimeError(f"missing plugin manifest: {src_manifest_path}")
        src_manifest = json.loads(src_manifest_path.read_text(encoding="utf-8"))
        expected[dst / "plugin.json"] = (encode_json(agy_manifest(src_manifest)), False)

        # 2. Root hooks.json (hook-bearing units only)
        dst_hooks = dst / "hooks.json"
        if unit in AGY_HOOKS:
            expected[dst_hooks] = (encode_json(AGY_HOOKS[unit]), False)
        elif dst_hooks.exists() or dst_hooks.is_symlink():
            orphans.append(dst_hooks)

        # 3. Core always-on rule & SessionStart write-root hook
        if unit == "meow-core":
            if reply_shape is None:
                raise RuntimeError(f"missing core output style: {style_src}")
            expected[dst / "rules" / "AGENTS.md"] = (reply_shape, False)
            expected[dst / "hooks" / "write-root"] = (WRITE_ROOT_SCRIPT.encode("utf-8"), True)

        # 4. Skills (adapted)
        src_skills = src / "skills"
        if src_skills.is_dir():
            for path in sorted(src_skills.rglob("*")):
                if path.is_file():
                    rel = path.relative_to(src_skills)
                    expected[dst / "skills" / rel] = (
                        agy_skill(path.read_text(encoding="utf-8")).encode("utf-8"),
                        False,
                    )

        # 5. Byte-for-byte mirrored directories and layout.toml
        for folder in ("templates", "fragments"):
            src_dir = src / folder
            if src_dir.is_dir():
                for path in sorted(src_dir.rglob("*")):
                    if path.is_file():
                        expected[dst / folder / path.relative_to(src_dir)] = (path.read_bytes(), False)

        src_layout = src / "lib" / "layout.toml"
        dst_layout = dst / "lib" / "layout.toml"
        if src_layout.is_file():
            expected[dst_layout] = (src_layout.read_bytes(), False)

        # 6. Detect stale orphans inside managed unit folders and unit root (never touching bin/)
        if agy.is_symlink() or dst.is_symlink():
            continue
        if dst.is_dir():
            for child in sorted(dst.iterdir()):
                if child.name == "bin":
                    continue
                if child.is_symlink() or child.is_file():
                    if child not in expected and not any(child in p.parents for p in expected):
                        orphans.append(child)
                elif child.is_dir() and child.name not in ("skills", "templates", "fragments", "rules", "hooks", "lib"):
                    orphans.append(child)
        for folder in ("skills", "templates", "fragments", "rules", "hooks", "lib"):
            dst_dir = dst / folder
            if dst_dir.is_symlink():
                if not any(dst_dir in p.parents for p in expected):
                    orphans.append(dst_dir)
                continue
            if not dst_dir.is_dir():
                continue
            has_expected_under = any(dst_dir in p.parents for p in expected)
            found_any = False
            for dirpath, dirnames, filenames in os.walk(dst_dir, followlinks=False):
                base = Path(dirpath)
                kept_dirs: list[str] = []
                for name in sorted(dirnames):
                    entry = base / name
                    if entry.is_symlink():
                        found_any = True
                        if not any(entry in p.parents for p in expected):
                            orphans.append(entry)
                    else:
                        kept_dirs.append(name)
                dirnames[:] = kept_dirs
                for name in sorted(filenames):
                    found_any = True
                    entry = base / name
                    if entry not in expected:
                        orphans.append(entry)
            if not found_any and not has_expected_under:
                orphans.append(dst_dir)

    # Detect stale unit directories or stray files in agy/ that no longer exist in plugins/
    if agy.is_dir() and not agy.is_symlink():
        unit_set = set(units)
        for child in sorted(agy.iterdir()):
            if child.name in ("plugins.json", ".markdownlint.yaml"):
                continue
            if child.name not in unit_set:
                orphans.append(child)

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


def is_exec_clean(path: Path) -> bool:
    if os.name == "nt":
        return True
    try:
        mode = stat.S_IMODE(path.stat().st_mode)
    except OSError:
        return False
    return bool(mode & stat.S_IXUSR) and (mode & 0o002) == 0


def sync(root: Path, write: bool) -> tuple[int, list[Path], list[Path]]:
    expected, orphans = collect_plan(root)
    drifted: list[Path] = []
    for path, (want, executable) in sorted(expected.items()):
        sym = first_symlink_under(root, path)
        current = None if (sym is not None or not path.is_file()) else path.read_bytes()
        mode_ok = (not executable) or (sym is None and is_exec_clean(path))
        if current != want or not mode_ok:
            drifted.append(path)
            if write:
                sym = first_symlink_under(root, path)
                if sym is not None:
                    sym.unlink()
                elif path.is_dir():
                    shutil.rmtree(path)
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(want)
                if executable and os.name != "nt":
                    path.chmod(0o755)
    if write:
        for orphan in orphans:
            sym = first_symlink_under(root, orphan)
            if sym is not None and sym != orphan:
                continue
            if orphan.is_symlink() or orphan.is_file():
                orphan.unlink()
            elif orphan.is_dir():
                shutil.rmtree(orphan)
            else:
                continue
            rel = orphan.relative_to(root)
            if len(rel.parts) >= 3 and rel.parts[0] == "agy":
                prune_empty_dirs(orphan, root / "agy")
    return len(expected), drifted, orphans


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Generate and check native Antigravity CLI plugins under agy/.")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true", help="Exit 1 if any derived file drifted or is orphaned.")
    group.add_argument("--write", action="store_true", help="Write drifted files and remove orphans.")
    parser.add_argument("--root", type=Path, default=ROOT, help="Repository root.")
    args = parser.parse_args(argv)

    root = args.root.resolve()
    try:
        total, drifted, orphans = sync(root, write=args.write)
    except RuntimeError as err:
        print(f"sync_agy: {err}", file=sys.stderr)
        return 1

    if args.write:
        print(f"{total} derived Antigravity files, {len(drifted)} updated, {len(orphans)} removed")
        return 0
    for path in drifted:
        print(f"{path.relative_to(root)}: drifted from source; run python3 tools/sync_agy.py --write")
    for path in orphans:
        print(f"{path.relative_to(root)}: stale orphan in managed directory; run python3 tools/sync_agy.py --write")
    issues = len(drifted) + len(orphans)
    print(f"{total} derived Antigravity files, {issues} drifted")
    return 1 if issues else 0


if __name__ == "__main__":
    raise SystemExit(main())
