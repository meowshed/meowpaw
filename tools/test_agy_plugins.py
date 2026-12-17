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

    def test_symlinked_lib_dir_is_unlinked_without_deleting_external_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "repo"
            root.mkdir()
            for unit in ("meow-core", "meow-git"):
                shutil.copytree(PLUGINS / unit, root / "plugins" / unit)
                shutil.copytree(AGY / unit, root / "agy" / unit)
            (root / "agy" / "plugins.json").write_text('{"entries": []}\n', encoding="utf-8")

            ext_dir = Path(tmp) / "external"
            ext_dir.mkdir()
            ext_file = ext_dir / "layout.toml"
            ext_file.write_text("keep = true\n", encoding="utf-8")
            lib_sym = root / "agy" / "meow-git" / "lib"
            os.symlink(ext_dir, lib_sym)

            write = subprocess.run(
                [sys.executable, str(SCRIPT), "--root", str(root), "--write"],
                capture_output=True,
                text=True,
            )
            self.assertEqual(0, write.returncode, write.stdout + write.stderr)
            self.assertFalse(lib_sym.is_symlink())
            self.assertTrue(ext_file.is_file())
            self.assertEqual("keep = true\n", ext_file.read_text(encoding="utf-8"))

    def test_launcher_plugin_data_trailing_slash_and_prose_gate_usage(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            # 1. Trailing slash in PLUGIN_DATA resolves sibling meow-core*/meow-root
            system = {"Darwin": "apple-darwin", "Linux": "unknown-linux-musl"}[os.uname().sysname]
            cpu = {"arm64": "aarch64", "aarch64": "aarch64", "x86_64": "x86_64"}[os.uname().machine]
            core_root = root / "installed-core"
            fake_paw = core_root / "bin" / f"{cpu}-{system}" / "paw"
            fake_paw.parent.mkdir(parents=True)
            fake_paw.write_text('#!/bin/sh\necho "ran-from-plugin-data:$*"\n', encoding="utf-8")
            fake_paw.chmod(0o755)
            core_data = root / "data" / "meow-core-1"
            core_data.mkdir(parents=True)
            (core_data / "meow-root").write_text(str(core_root) + "\n", encoding="utf-8")
            unit_launcher = root / "isolated" / "meow-scm" / "bin" / "meow-scm"
            unit_launcher.parent.mkdir(parents=True)
            shutil.copy2(AGY / "meow-scm" / "bin" / "meow-scm", unit_launcher)
            env = {
                "PATH": os.environ["PATH"],
                "HOME": str(root / "empty-home"),
                "PLUGIN_DATA": str(root / "data" / "meow-scm-1") + "/",
            }
            done = subprocess.run([str(unit_launcher), "convention"], capture_output=True, text=True, env=env)
            self.assertEqual(0, done.returncode, done.stderr)
            self.assertIn("ran-from-plugin-data:scm convention", done.stdout)

            # 2. meow-prose-gate missing binary prints usage/exit 2 on non-check args and valid JSON on check
            pg = root / "isolated" / "meow-prose-gate" / "bin" / "meow-prose-gate"
            pg.parent.mkdir(parents=True)
            shutil.copy2(AGY / "meow-prose-gate" / "bin" / "meow-prose-gate", pg)
            env_none = {"PATH": os.environ["PATH"], "HOME": str(root / "empty-home")}
            bad = subprocess.run([str(pg), "--help"], capture_output=True, text=True, env=env_none)
            self.assertEqual(2, bad.returncode)
            self.assertIn("usage:", bad.stderr)
            chk = subprocess.run([str(pg), "check"], input="{}", capture_output=True, text=True, env=env_none)
            self.assertEqual(0, chk.returncode)
            self.assertEqual("deny", json.loads(chk.stdout.strip())["decision"])


if __name__ == "__main__":
    unittest.main()
