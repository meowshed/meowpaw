# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Tests for tools/sync_packages.py (ADR-5020, REQ-4630)."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "tools" / "sync_packages.py"


class SyncPackages(unittest.TestCase):
    def test_check_passes_on_repository(self):
        done = subprocess.run(
            [sys.executable, str(SCRIPT), "--check"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(0, done.returncode, done.stdout + done.stderr)
        self.assertIn("0 drifted", done.stdout)

    def test_cli_flag_validation_exits_2(self):
        for args in ([], ["--bogus"], ["--check", "--write"]):
            done = subprocess.run(
                [sys.executable, str(SCRIPT), *args],
                cwd=ROOT,
                capture_output=True,
                text=True,
            )
            self.assertEqual(2, done.returncode, f"{args}: {done.stdout}{done.stderr}")

    def test_missing_or_empty_root_fails_cleanly(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            done = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--check"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(1, done.returncode, done.stdout + done.stderr)
            (root / "plugins").mkdir()
            (root / "packages").mkdir()
            done2 = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--check"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(1, done2.returncode, done2.stdout + done2.stderr)

    def test_detects_and_repairs_drift_orphans_deletions_and_symlinks(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for unit in ("meow-core", "meow-flow", "meow-prose", "meow-prose-gate", "meow-loop"):
                shutil.copytree(ROOT / "plugins" / unit, root / "plugins" / unit)
                shutil.copytree(ROOT / "packages" / unit, root / "packages" / unit)

            # 1. Drift in skill, template, fragment, layout, package.json
            skill = root / "packages" / "meow-flow" / "skills" / "route" / "SKILL.md"
            skill.write_text("# drifted\n", encoding="utf-8")
            tpl = root / "packages" / "meow-flow" / "templates" / "adr.md"
            tpl.write_text("# drifted template\n", encoding="utf-8")
            frag = root / "packages" / "meow-prose-gate" / "fragments" / "judge.md"
            frag.write_text("# drifted fragment\n", encoding="utf-8")
            layout = root / "packages" / "meow-loop" / "lib" / "layout.toml"
            layout.write_text("# drifted\n", encoding="utf-8")
            pkg_json = root / "packages" / "meow-flow" / "package.json"
            data = json.loads(pkg_json.read_text(encoding="utf-8"))
            orig_pi = data["pi"]
            data["version"] = "0.0.1"
            data["description"] = "drifted"
            pkg_json.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")

            # 2. Deleted derived files (reply-shape.md and models.mjs) must still be caught & recreated
            reply = root / "packages" / "meow-core" / "prompts" / "reply-shape.md"
            reply.unlink()
            models = root / "packages" / "meow-prose" / "lib" / "models.mjs"
            models.unlink()

            # 3. Orphan stale files in skills/ and templates/ must be caught & removed
            orphan_skill = root / "packages" / "meow-flow" / "skills" / "obsolete" / "SKILL.md"
            orphan_skill.parent.mkdir(parents=True, exist_ok=True)
            orphan_skill.write_text("# orphan\n", encoding="utf-8")
            orphan_tpl = root / "packages" / "meow-flow" / "templates" / "stale.md"
            orphan_tpl.write_text("# stale\n", encoding="utf-8")
            # Replaced command skill (`meow-loop:run`) placed under packages must also be flagged as orphan
            replaced_skill = root / "packages" / "meow-loop" / "skills" / "run" / "SKILL.md"
            replaced_skill.parent.mkdir(parents=True, exist_ok=True)
            replaced_skill.write_text("# replaced\n", encoding="utf-8")

            # 4. Symlink at destination must be replaced rather than written through
            outside = root / "outside-target.txt"
            outside.write_text("do not touch\n", encoding="utf-8")
            sym_dest = root / "packages" / "meow-flow" / "templates" / "bug.md"
            sym_dest.unlink()
            os.symlink(outside, sym_dest)

            # Pi-only extension must stay untouched
            ext = root / "packages" / "meow-flow" / "extensions" / "flow.ts"
            ext_before = ext.read_text(encoding="utf-8")

            check1 = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--check"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(1, check1.returncode, check1.stdout + check1.stderr)
            for rel in (
                "packages/meow-flow/skills/route/SKILL.md",
                "packages/meow-flow/templates/adr.md",
                "packages/meow-prose-gate/fragments/judge.md",
                "packages/meow-loop/lib/layout.toml",
                "packages/meow-core/prompts/reply-shape.md",
                "packages/meow-prose/lib/models.mjs",
                "packages/meow-flow/package.json",
                "packages/meow-flow/skills/obsolete/SKILL.md",
                "packages/meow-flow/templates/stale.md",
                "packages/meow-loop/skills/run/SKILL.md",
                "packages/meow-flow/templates/bug.md",
            ):
                self.assertIn(rel, check1.stdout)

            write = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--write"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(0, write.returncode, write.stdout + write.stderr)

            check2 = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--check"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(0, check2.returncode, check2.stdout + check2.stderr)
            self.assertEqual(ext_before, ext.read_text(encoding="utf-8"))
            self.assertEqual("do not touch\n", outside.read_text(encoding="utf-8"))
            self.assertFalse(sym_dest.is_symlink())
            self.assertTrue(reply.is_file())
            self.assertTrue(models.is_file())
            self.assertFalse(orphan_skill.exists())
            self.assertFalse(orphan_tpl.exists())
            self.assertFalse(replaced_skill.exists())
            repaired = json.loads(pkg_json.read_text(encoding="utf-8"))
            self.assertEqual(orig_pi, repaired["pi"])


if __name__ == "__main__":
    unittest.main()
