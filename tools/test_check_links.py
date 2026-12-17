# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Fixtures for `check_links.py` (BUG-1860, REQ-3144)."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_links  # noqa: E402


class Links(unittest.TestCase):
    def tree(self, files):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        for name, text in files.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        return root

    def test_links_inside_fences_and_code_spans_are_ignored(self):
        """BUG-1860, REQ-3144: links inside fenced blocks and inline code spans are examples, not live links."""
        root = self.tree({
            "docs/page.md": (
                "Example `[gone](missing.md)` inline.\n\n"
                "````markdown\n"
                "```text\n"
                "inner\n"
                "```\n"
                "[also gone](missing-2.md)\n"
                "````\n\n"
                "~~~markdown\n"
                "[tilde gone](missing-3.md)\n"
                "~~~\n"
            ),
        })
        self.assertEqual(check_links.check(root), [])

    def test_links_with_query_percent_encoding_and_root_slash_resolve(self):
        """BUG-1860, REQ-3144: query strings, percent-encoded spaces and repo-root links resolve accurately."""
        root = self.tree({
            "docs/guide.md": "# Guide\n",
            "docs/sub/my file.md": "# File\n",
            "README.md": (
                "See [file](docs/sub/my%20file.md?plain=1#top) and [guide](/docs/guide.md).\n"
                "Broken [absent](/docs/absent.md).\n"
            ),
        })
        bad = check_links.check(root)
        self.assertEqual(len(bad), 1, bad)
        self.assertIn("/docs/absent.md", bad[0])

    def test_inline_triple_backtick_and_multi_backtick_spans_do_not_hide_broken_links(self):
        """BUG-1860, REQ-3144: inline ```foo``` is not a fence, and multi-backtick spans or unclosed runs do not mask broken links."""
        root = self.tree({
            "docs/page.md": "```inline```\n``a ` b`` [broken](missing.md) `c`\n``unclosed [broken2](missing2.md) `x`\n",
        })
        bad = check_links.check(root)
        self.assertEqual(len(bad), 2, bad)
        self.assertIn("missing.md", bad[0])
        self.assertIn("missing2.md", bad[1])


if __name__ == "__main__":
    unittest.main()
