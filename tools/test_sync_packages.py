# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Tests for tools/sync_packages.py (ADR-5020, REQ-4630)."""

import json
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

    def test_unknown_flag_exits_2(self):
        done = subprocess.run(
            [sys.executable, str(SCRIPT), "--bogus"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        self.assertEqual(2, done.returncode, done.stdout + done.stderr)

    def test_detects_and_repairs_drift_without_touching_pi_only_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for unit in ("meow-core", "meow-flow", "meow-prose", "meow-prose-gate", "meow-loop"):
                shutil.copytree(ROOT / "plugins" / unit, root / "plugins" / unit)
                shutil.copytree(ROOT / "packages" / unit, root / "packages" / unit)

            # Introduce drift in a skill, layout, template, reply-shape, models.mjs and package.json.
            skill = root / "packages" / "meow-flow" / "skills" / "route" / "SKILL.md"
            skill.write_text("# drifted\n", encoding="utf-8")
            layout = root / "packages" / "meow-loop" / "lib" / "layout.toml"
            layout.write_text("# drifted\n", encoding="utf-8")
            reply = root / "packages" / "meow-core" / "prompts" / "reply-shape.md"
            reply.write_text("# drifted\n", encoding="utf-8")
            models = root / "packages" / "meow-prose" / "lib" / "models.mjs"
            models.write_text("// drifted\n", encoding="utf-8")
            pkg_json = root / "packages" / "meow-flow" / "package.json"
            data = json.loads(pkg_json.read_text(encoding="utf-8"))
            orig_pi = data["pi"]
            data["version"] = "0.0.1"
            data["description"] = "drifted"
            pkg_json.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")

            # Mark a Pi-only file to confirm --write leaves it untouched.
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
                "packages/meow-loop/lib/layout.toml",
                "packages/meow-core/prompts/reply-shape.md",
                "packages/meow-prose/lib/models.mjs",
                "packages/meow-flow/package.json",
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
            repaired = json.loads(pkg_json.read_text(encoding="utf-8"))
            self.assertEqual(orig_pi, repaired["pi"])


if __name__ == "__main__":
    unittest.main()
