# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""No task the gate runs skips silently when its tool is missing (TSK-4925 criterion 5, REQ-1426).

A shell command that names a missing tool exits 127 and says its name. A task skips silently only where it
goes on past that: `|| true`, `|| :`, `|| echo`, `; true`, a `command -v`, `hash`, `which` or `test -x` guard that
falls through, or a `-` prefix that ignores the exit status. The check reads `mise.toml` and runs nothing.
"""

import re
import shutil
import subprocess
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

SWALLOW = [
    (re.compile(r"\|\|\s*(?:true\b|:(?:\s|$)|exit\s+0\b|echo\b)"), "ends with `|| true` or another way of going on"),
    (re.compile(r";\s*(?:true|exit\s+0)\s*$"), "ends with `; true`"),
    (re.compile(r"\bcommand\s+-v\b|\bhash\s+\w+|\btype\s+-p\b|\bwhich\s+\w+|\btest\s+-x\b|\[\s+-x\b"),
     "tests whether a tool exists and may skip"),
    (re.compile(r"2>\s*/dev/null\s*\|\|"), "hides a failure and falls through"),
    (re.compile(r"^\s*-\s*\w"), "has a `-` prefix that ignores the exit status"),
]


def gate_tasks():
    mise = tomllib.loads((ROOT / "mise.toml").read_text(encoding="utf-8"))["tasks"]
    return {name: task for name, task in mise.items() if "run" in task}


def swallowed(command):
    return [why for pattern, why in SWALLOW if pattern.search(command)]


class GateTasks(unittest.TestCase):
    def test_a_command_that_swallows_a_missing_tool_is_found(self):
        """TSK-4925 criterion 5: the check can fail."""
        self.assertEqual(swallowed("prettier --check . || true"), ["ends with `|| true` or another way of going on"])
        self.assertTrue(swallowed("lychee . || :"))
        self.assertTrue(swallowed("lychee . || echo skipped"))
        self.assertTrue(swallowed("hash lychee && lychee ."))
        self.assertTrue(swallowed("- lychee ."))
        self.assertTrue(swallowed("command -v lychee && lychee ."))
        self.assertEqual(swallowed("prettier --check ."), [])

    def test_no_gate_task_swallows_a_missing_tool(self):
        found = {}
        tasks = gate_tasks()
        self.assertGreater(len(tasks), 10, "the check read no gate task")
        for name, task in tasks.items():
            run = task["run"]
            for line in (run if isinstance(run, list) else str(run).splitlines()):
                reasons = swallowed(line)
                if reasons:
                    found[name] = reasons
        self.assertEqual(found, {}, "a gate task skips silently where its tool is missing")

    def test_all_tool_test_suites_are_discovered(self):
        """BUG-1860, REQ-1754: `test-tools` discovers every `tools/test_*.py` suite rather than listing a subset."""
        run = gate_tasks()["test-tools"]["run"]
        self.assertIn("unittest discover -s tools", run)

    def test_prompts_reuses_the_built_binary(self):
        """BUG-1860, REQ-4500: `prompts` depends on `build` and runs `meow-author check` instead of compiling again."""
        prompts = gate_tasks()["prompts"]
        self.assertIn("build", prompts.get("depends", []))
        self.assertEqual(prompts["run"], "plugins/meow-author/bin/meow-author check")

    def test_no_tool_in_mise_toml_floats_at_latest(self):
        """BUG-1860, REQ-1426: every tool declared in `mise.toml` is pinned to a version, never `latest`."""
        tools = tomllib.loads((ROOT / "mise.toml").read_text(encoding="utf-8"))["tools"]
        floating = [name for name, spec in tools.items() if spec == "latest" or (isinstance(spec, dict) and spec.get("version") == "latest")]
        self.assertEqual(floating, [], f"tools floating at latest: {floating}")

    def test_pi_check_task_is_wired_into_all_and_catches_syntax_errors(self):
        """BUG-1860, REQ-1754, REQ-1492: `pi-check` is in `all.depends` and `tools/check_pi_scripts.mjs` fails on invalid JS/TS."""
        mise = tomllib.loads((ROOT / "mise.toml").read_text(encoding="utf-8"))["tasks"]
        self.assertIn("pi-check", mise)
        self.assertIn("pi-check", mise["all"]["depends"])
        script = ROOT / "tools" / "check_pi_scripts.mjs"
        self.assertTrue(script.is_file(), "tools/check_pi_scripts.mjs is missing")
        node = shutil.which("node")
        self.assertIsNotNone(node, "node is required on PATH to verify tools/check_pi_scripts.mjs")
        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "packages" / "meow-bad" / "extensions" / "bad.ts"
            bad.parent.mkdir(parents=True)
            bad.write_text("export function broken( { return 1;\n", encoding="utf-8")
            done = subprocess.run([node, "--no-warnings", str(script), tmp], capture_output=True, text=True)
            self.assertEqual(done.returncode, 1, done.stdout + done.stderr)

    def test_gitignore_ignores_local_claude_settings_and_worktrees(self):
        """BUG-1860, REQ-1488: local Claude settings and worktrees are ignored so machine state never enters git."""
        lines = {line.strip() for line in (ROOT / ".gitignore").read_text(encoding="utf-8").splitlines()}
        self.assertIn(".claude/settings.local.json", lines)
        self.assertIn(".claude/worktrees/", lines)


if __name__ == "__main__":
    unittest.main()
