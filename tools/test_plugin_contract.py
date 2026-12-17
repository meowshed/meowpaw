# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Fixtures for the parts of SPC-1080's "Each unit is a plugin" the tree
already holds: the install through the platform (REQ-1480), the major
version (REQ-2994), the install root nothing writes at run time (REQ-3000,
REQ-1484), the one configuration format (REQ-1494) and the secrets rule
(REQ-1488)."""

import concurrent.futures
import json
import os
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONFIG_SUFFIXES = (".toml",)
EXEMPT = (".claude-plugin", "hooks")


def units():
    return sorted(p for p in (ROOT / "plugins").iterdir() if p.is_dir())


class Versions(unittest.TestCase):
    def test_every_version_is_major_zero(self):
        """REQ-2994: every version's major number stays zero while the public interface still moves."""
        for manifest in sorted(ROOT.glob("plugins/*/.claude-plugin/plugin.json")):
            major = int(json.loads(manifest.read_text(encoding="utf-8"))["version"].split(".")[0])
            self.assertEqual(major, 0, f"{manifest.parent.parent.name} is at major {major}")


class InstallRoot(unittest.TestCase):
    def test_no_unit_program_or_hook_writes_under_its_install_root(self):
        """REQ-3000, REQ-1484: every unit launcher, hook and check runs against a read-only copy of `plugins/` and exits 0."""
        with tempfile.TemporaryDirectory() as tmp:
            plugins_copy = Path(tmp) / "plugins"
            shutil.copytree(
                ROOT / "plugins",
                plugins_copy,
                ignore=shutil.ignore_patterns("evals", "tests", "__pycache__", "*.pyc"),
            )
            work = Path(tmp) / "work"
            work.mkdir()
            try:
                for path in plugins_copy.rglob("*"):
                    if path.is_symlink():
                        continue
                    if path.is_file():
                        path.chmod(stat.S_IRUSR | stat.S_IXUSR)
                    elif path.is_dir():
                        path.chmod(stat.S_IXUSR | stat.S_IRUSR)
                plugins_copy.chmod(stat.S_IXUSR | stat.S_IRUSR)

                launchers = [
                    p for p in sorted(plugins_copy.glob("*/bin/*"))
                    if p.is_file()
                ]
                self.assertGreaterEqual(len(launchers), 20, "too few unit launchers were found")

                def run_cmd(label, cmd, cwd, extra_env=None):
                    env = {
                        **os.environ,
                        "PYTHONDONTWRITEBYTECODE": "1",
                        "CLAUDE_PLUGIN_DATA": f"{tmp}/data/{label}",
                    }
                    if extra_env:
                        env.update(extra_env)
                    done = subprocess.run(
                        cmd, stdin=subprocess.DEVNULL, capture_output=True, text=True, env=env, cwd=cwd,
                    )
                    return label, done.returncode, done.stdout + done.stderr

                tasks = [
                    (f"help-{p.parent.parent.name}-{p.name}", [str(p), "--help"], work, None)
                    for p in launchers
                ]
                # Exercise stateful/read-heavy unit commands and hooks against the read-only install tree.
                core_root = str(plugins_copy / "meow-core")
                tasks.extend([
                    ("hook-reply-shape", [str(plugins_copy / "meow-core/hooks/reply-shape")], work,
                     {"CLAUDE_PLUGIN_ROOT": core_root}),
                    ("hook-write-root", [str(plugins_copy / "meow-core/hooks/write-root")], work,
                     {"CLAUDE_PLUGIN_ROOT": core_root}),
                    ("run-paw-check", [str(plugins_copy / "meow-flow/bin/paw"), "check"], ROOT, None),
                    ("run-author-check", [str(plugins_copy / "meow-author/bin/meow-author"), "check"], ROOT, None),
                    ("run-checks-status", [str(plugins_copy / "meow-checks/bin/meow-checks"), "status"], ROOT, None),
                    ("run-scm-convention", [str(plugins_copy / "meow-scm/bin/meow-scm"), "convention"], ROOT, None),
                ])

                with concurrent.futures.ThreadPoolExecutor() as pool:
                    futures = [pool.submit(run_cmd, *t) for t in tasks]
                    results = [f.result() for f in futures]

                for label, rc, output in results:
                    self.assertEqual(rc, 0, f"{label} failed against a read-only install root:\n{output}")
                    for marker in ("PermissionError", "Permission denied", "Read-only file system", "no paw executable was found"):
                        self.assertNotIn(marker, output, f"{label} hit {marker} against a read-only install root:\n{output}")
            finally:
                plugins_copy.chmod(stat.S_IRWXU)
                for path in plugins_copy.rglob("*"):
                    if path.is_symlink():
                        continue
                    if path.is_dir():
                        path.chmod(stat.S_IRWXU)
                    elif path.is_file():
                        path.chmod(stat.S_IRUSR | stat.S_IWUSR | stat.S_IXUSR)


class Configuration(unittest.TestCase):
    def test_every_configuration_file_is_toml(self):
        """REQ-1494: a file of configuration the harness owns is TOML, apart from the platform's JSON manifests and hooks and the record's YAML front matter."""
        for unit in units():
            for path in unit.rglob("*"):
                if not path.is_file() or "bin" in path.relative_to(unit).parts:
                    continue
                if "__pycache__" in path.parts or path.suffix == ".pyc":
                    continue
                name = path.name
                if name in ("hooks.json", "plugin.json", "settings.json"):
                    continue
                if path.suffix in (".md", ".py", ".sh", ".json", ".txt", ".html", ".yml", ".yaml", ".svg", ".png", ".zip"):
                    continue
                if path.suffix == ".toml":
                    continue
                text = path.read_text(encoding="utf-8")
                # A program starts with a shebang, and a record document's
                # front matter is YAML the platform reads; every other file a
                # unit ships as configuration is TOML.
                if text.startswith("#!"):
                    continue
                self.assertTrue(
                    text.lstrip().startswith("---") or name in ("LICENSE", "LICENCE"),
                    f"{path} ships configuration in no format the harness declares (REQ-1494)",
                )


class PinnedSuites(unittest.TestCase):
    EXEMPT = {
        # Their subject is how a launcher finds its binary, so the preference
        # itself is what they measure.
        "tools/test_launchers.py",
        "tools/test_shared_binary.py",
        "plugins/meow-unattended/tests/test_posture.py",
        # It never executes a launcher; the paths it holds are fixture text.
        "tools/test_check_standalone.py",
        # It runs node against check_pi_scripts.mjs, never a launcher; the bin/ path is an assertion on mise.toml.
        "tools/test_gate_tasks.py",
    }

    def test_every_launcher_running_suite_pins_the_data_directory(self):
        """REQ-2928: a suite that runs a launcher pins the launcher's data directory, so it measures the checkout's build."""
        for path in sorted((ROOT / "plugins").glob("*/tests/test_*.py")) + sorted((ROOT / "tools").glob("test_*.py")):
            rel = str(path.relative_to(ROOT))
            text = path.read_text(encoding="utf-8")
            if "subprocess" not in text or not re.search(r"bin/meow-|bin/paw|MEOW_[A-Z]+_BIN", text):
                continue
            if rel in self.EXEMPT:
                continue
            self.assertIn("CLAUDE_PLUGIN_DATA", text, f"{rel} runs a launcher and pins no data directory (REQ-2928)")


class Secrets(unittest.TestCase):
    def test_no_shipped_file_holds_a_home_path_or_a_credential(self):
        """REQ-1488: machine-specific or secret configuration lives in the user's own settings, never in a unit's files."""
        import re

        home = re.compile(r"(?<![\w$])(/Users/\w+|/home/\w+|C:\\Users\\\w+)")
        credential = re.compile(r"(ghp_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|sk-[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16})")
        for unit in units():
            for path in unit.rglob("*"):
                if not path.is_file() or "bin" in path.relative_to(unit).parts:
                    continue
                if "__pycache__" in path.parts or path.suffix == ".pyc":
                    continue
                if path.suffix in (".png", ".zip"):
                    continue
                raw = path.read_bytes()
                if b"\x00" in raw[:8192]:
                    continue
                text = raw.decode("utf-8", errors="replace")
                for found in credential.finditer(text):
                    self.fail(f"{path} holds what reads as a credential: {found.group(0)[:8]}...")
                for found in home.finditer(text):
                    self.fail(f"{path} holds the absolute home path {found.group(0)} (REQ-1488)")


if __name__ == "__main__":
    unittest.main()
