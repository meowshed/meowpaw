# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Fixtures for `check_subagent_shape.py` (BUG-1860, REQ-0954, REQ-1492)."""

import io
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_subagent_shape  # noqa: E402


class SubagentShape(unittest.TestCase):
    def tree(self, files):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        for name, text in files.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        return root

    def run_check(self, root):
        out = io.StringIO()
        with redirect_stdout(out):
            status = check_subagent_shape.main(root)
        return status, out.getvalue()

    def test_empty_root_fails_rather_than_passing(self):
        """BUG-1860, REQ-0954: a check over an empty tree never passes vacuously."""
        status, said = self.run_check(self.tree({}))
        self.assertEqual(status, 1, said)

    def test_a_package_prompt_dispatching_without_reply_shape_fails(self):
        """BUG-1860, REQ-0954, REQ-1492: a Pi package prompt dispatching a subagent must cite `prompts/reply-shape.md`."""
        base = {
            "plugins/meow-core/output-styles/meow.md": "<rules name=\"the reply shape\">\n</rules>\n",
            "packages/meow-core/prompts/reply-shape.md": "<rules name=\"the reply shape\">\n</rules>\n",
        }
        bad = self.tree({
            **base,
            "packages/meow-demo/skills/run/SKILL.md": "Use the Task tool to dispatch a subordinate agent.\n",
        })
        status, said = self.run_check(bad)
        self.assertEqual(status, 1, said)
        self.assertIn("packages/meow-demo/skills/run/SKILL.md", said)

        good = self.tree({
            **base,
            "packages/meow-demo/skills/run/SKILL.md": "Use the Task tool with prompts/reply-shape.md.\n",
        })
        status, said = self.run_check(good)
        self.assertEqual(status, 0, said)

    def test_missing_package_reply_shape_file_fails(self):
        """BUG-1860, REQ-0954, REQ-1492: when `packages/` exists, `packages/meow-core/prompts/reply-shape.md` must exist."""
        root = self.tree({
            "plugins/meow-core/output-styles/meow.md": "<rules name=\"the reply shape\">\n</rules>\n",
            "packages/meow-demo/README.md": "# demo\n",
        })
        status, said = self.run_check(root)
        self.assertEqual(status, 1, said)
        self.assertIn("packages/meow-core/prompts/reply-shape.md", said)

    def test_node_modules_is_skipped_and_non_utf8_fails_cleanly(self):
        """BUG-1860, REQ-0954: third-party `node_modules/` files are skipped, and non-UTF-8 Markdown reports a structured failure."""
        root = self.tree({
            "plugins/meow-core/output-styles/meow.md": "<rules name=\"the reply shape\">\n</rules>\n",
            "packages/meow-core/prompts/reply-shape.md": "<rules name=\"the reply shape\">\n</rules>\n",
            "packages/meow-core/node_modules/dep/README.md": "Uses Task tool without shape.\n",
        })
        status, said = self.run_check(root)
        self.assertEqual(status, 0, said)

        bad = root / "plugins" / "meow-core" / "broken.md"
        bad.write_bytes(b"\xff\xfeTask tool")
        status, said = self.run_check(root)
        self.assertEqual(status, 1, said)
        self.assertIn("isn't UTF-8", said)


if __name__ == "__main__":
    unittest.main()
