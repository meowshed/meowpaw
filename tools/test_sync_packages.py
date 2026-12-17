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

    def test_symlinked_managed_dirs_nested_orphans_and_stale_derived_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            # Nest repo inside a directory named "templates" to verify pruning never escapes root.
            root = Path(tmp) / "templates" / "repo"
            root.mkdir(parents=True)
            for unit in ("meow-core", "meow-flow", "meow-prose", "meow-git"):
                shutil.copytree(ROOT / "plugins" / unit, root / "plugins" / unit)
                shutil.copytree(ROOT / "packages" / unit, root / "packages" / unit)

            # 1. Symlinked managed directory must not touch or delete external files.
            ext_dir = Path(tmp) / "external-dir"
            ext_dir.mkdir()
            ext_file = ext_dir / "keep.txt"
            ext_file.write_text("external content\n", encoding="utf-8")
            tpl_dir = root / "packages" / "meow-flow" / "templates"
            shutil.rmtree(tpl_dir)
            os.symlink(ext_dir, tpl_dir)

            # 2. Stale prompts/reply-shape.md and non-canonical lib/models.mjs in packages whose
            #    extensions do not reference them.
            stale_reply = root / "packages" / "meow-git" / "prompts" / "reply-shape.md"
            stale_reply.parent.mkdir(parents=True, exist_ok=True)
            stale_reply.write_text("# stale reply\n", encoding="utf-8")
            stale_models = root / "packages" / "meow-core" / "lib" / "models.mjs"
            stale_models.parent.mkdir(parents=True, exist_ok=True)
            stale_models.write_text("// stale models\n", encoding="utf-8")

            # 3. Nested orphan whose subdirectory shares the name "templates" under skills/
            nested_orphan = root / "packages" / "meow-flow" / "skills" / "obsolete" / "templates" / "foo.md"
            nested_orphan.parent.mkdir(parents=True, exist_ok=True)
            nested_orphan.write_text("# nested orphan\n", encoding="utf-8")

            # 4. Stale lib/layout.toml under meow-core
            stale_layout = root / "packages" / "meow-core" / "lib" / "layout.toml"
            stale_layout.write_text("stale = true\n", encoding="utf-8")

            check1 = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--check"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(1, check1.returncode, check1.stdout + check1.stderr)
            self.assertIn("packages/meow-git/prompts/reply-shape.md", check1.stdout)
            self.assertIn("packages/meow-core/lib/models.mjs", check1.stdout)
            self.assertIn("packages/meow-core/lib/layout.toml", check1.stdout)
            self.assertIn("packages/meow-flow/skills/obsolete/templates/foo.md", check1.stdout)

            write = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--write"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(0, write.returncode, write.stdout + write.stderr)
            self.assertEqual("external content\n", ext_file.read_text(encoding="utf-8"))
            self.assertFalse(tpl_dir.is_symlink())
            self.assertTrue(tpl_dir.is_dir())
            self.assertFalse(stale_reply.exists())
            self.assertFalse(stale_models.exists())
            self.assertFalse(stale_layout.exists())
            self.assertFalse((root / "packages" / "meow-flow" / "skills" / "obsolete").exists())
            self.assertTrue((root / "packages" / "meow-core" / "lib").is_dir())

            check2 = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--check"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(0, check2.returncode, check2.stdout + check2.stderr)


if __name__ == "__main__":
    unittest.main()
