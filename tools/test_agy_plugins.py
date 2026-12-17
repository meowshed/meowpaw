# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Tests for Google Antigravity CLI plugins and tools/sync_agy.py (ADR-5030, REQ-5800..REQ-5810)."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "tools" / "sync_agy.py"
AGY = ROOT / "agy"
PLUGINS = ROOT / "plugins"

HOOK_UNITS = {
    "meow-core",
    "meow-checks",
    "meow-flow",
    "meow-git",
    "meow-github",
    "meow-loop",
    "meow-prose-gate",
    "meow-unattended",
}


class AgyPlugins(unittest.TestCase):
    def test_sync_agy_check_passes_on_repository(self):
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

    def test_all_units_registered_with_valid_manifests_and_hooks(self):
        units = sorted(p.name for p in PLUGINS.iterdir() if p.is_dir())
        self.assertTrue(units)

        registry = json.loads((AGY / "plugins.json").read_text(encoding="utf-8"))
        paths = [entry["path"] for entry in registry.get("entries", [])]
        self.assertEqual([f"./{u}" for u in units], paths)

        for unit in units:
            src_manifest = json.loads((PLUGINS / unit / ".claude-plugin" / "plugin.json").read_text(encoding="utf-8"))
            dst_manifest = json.loads((AGY / unit / "plugin.json").read_text(encoding="utf-8"))
            self.assertEqual(src_manifest["name"], dst_manifest["name"])
            self.assertEqual(src_manifest["version"], dst_manifest["version"])
            self.assertNotIn("Claude Code", dst_manifest["description"])

            hooks_file = AGY / unit / "hooks.json"
            if unit in HOOK_UNITS:
                self.assertTrue(hooks_file.is_file(), f"missing {hooks_file}")
                hooks_data = json.loads(hooks_file.read_text(encoding="utf-8"))
                self.assertIn(unit, hooks_data)
                spec = hooks_data[unit]
                for flat_event in ("SessionStart", "PreInvocation", "Stop"):
                    if flat_event in spec:
                        self.assertIsInstance(spec[flat_event], list)
                        for h in spec[flat_event]:
                            self.assertIn("command", h)
                            self.assertTrue(h["command"].startswith("./"), h["command"])
                for grouped_event in ("PreToolUse", "PostToolUse"):
                    if grouped_event in spec:
                        self.assertIsInstance(spec[grouped_event], list)
                        for group in spec[grouped_event]:
                            self.assertIn("matcher", group)
                            self.assertIsInstance(group.get("hooks"), list)
                            for h in group["hooks"]:
                                self.assertTrue(h["command"].startswith("./"), h["command"])
            else:
                self.assertFalse(hooks_file.exists(), f"unexpected {hooks_file}")

    def test_core_rule_and_write_root_hook(self):
        rule = AGY / "meow-core" / "rules" / "AGENTS.md"
        self.assertTrue(rule.is_file())
        text = rule.read_text(encoding="utf-8")
        self.assertLess(len(text.encode("utf-8")), 24 * 1024)
        self.assertIn('<rules name="the reply shape">', text)
        self.assertNotIn("${CLAUDE_PLUGIN_ROOT}", text)

        write_root = AGY / "meow-core" / "hooks" / "write-root"
        self.assertTrue(write_root.is_file())
        with tempfile.TemporaryDirectory() as tmp:
            plugin_data = Path(tmp) / "data"
            plugin_root = Path(tmp) / "root"
            env = {
                **os.environ,
                "PLUGIN_ROOT": str(plugin_root),
                "PLUGIN_DATA": str(plugin_data),
            }
            done = subprocess.run(
                [str(write_root)],
                env=env,
                capture_output=True,
                text=True,
            )
            self.assertEqual(0, done.returncode, done.stderr)
            self.assertEqual({}, json.loads(done.stdout.strip()))
            self.assertEqual(str(plugin_root), (plugin_data / "meow-root").read_text(encoding="utf-8").strip())

    def test_detects_and_repairs_drift_orphans_and_symlinks(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "repo"
            root.mkdir()
            for unit in ("meow-core", "meow-flow", "meow-git"):
                shutil.copytree(PLUGINS / unit, root / "plugins" / unit)
                shutil.copytree(AGY / unit, root / "agy" / unit)
            (root / "agy" / "plugins.json").write_text('{"entries": []}\n', encoding="utf-8")

            # Drift manifest, rule, skill, hooks.json
            (root / "agy" / "meow-core" / "rules" / "AGENTS.md").write_text("# drifted\n", encoding="utf-8")
            (root / "agy" / "meow-flow" / "hooks.json").write_text("{}\n", encoding="utf-8")
            orphan = root / "agy" / "meow-flow" / "skills" / "obsolete" / "SKILL.md"
            orphan.parent.mkdir(parents=True, exist_ok=True)
            orphan.write_text("# orphan\n", encoding="utf-8")

            outside = Path(tmp) / "outside.txt"
            outside.write_text("do not touch\n", encoding="utf-8")
            sym = root / "agy" / "meow-flow" / "templates" / "adr.md"
            sym.unlink()
            os.symlink(outside, sym)

            check1 = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--check"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(1, check1.returncode, check1.stdout + check1.stderr)
            self.assertIn("agy/plugins.json", check1.stdout)
            self.assertIn("agy/meow-core/rules/AGENTS.md", check1.stdout)
            self.assertIn("agy/meow-flow/hooks.json", check1.stdout)
            self.assertIn("agy/meow-flow/skills/obsolete/SKILL.md", check1.stdout)
            self.assertIn("agy/meow-flow/templates/adr.md", check1.stdout)

            write = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--write"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(0, write.returncode, write.stdout + write.stderr)
            self.assertEqual("do not touch\n", outside.read_text(encoding="utf-8"))
            self.assertFalse(sym.is_symlink())
            self.assertFalse(orphan.exists())

            check2 = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--check"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(0, check2.returncode, check2.stdout + check2.stderr)


if __name__ == "__main__":
    unittest.main()
