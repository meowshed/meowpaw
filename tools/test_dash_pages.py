# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Checks that both pages of meow-flow document the method's views, and that
neither the pages nor the views name a terminal multiplexer (ADR-4980,
REQ-5660, REQ-5662)."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = [ROOT / "plugins" / "meow-flow" / "README.md", ROOT / "packages" / "meow-flow" / "README.md"]
VIEWS = ROOT / "crates" / "meow" / "src" / "record" / "dash.rs"
MULTIPLEXER = re.compile(r"\b(?:tmux|zellij|byobu|screen -|wezterm|kitty|iterm)\b", re.IGNORECASE)


class DashPages(unittest.TestCase):
    def test_each_page_documents_every_view(self):
        """ADR-4980 consequences: the unit's page and the Pi package's page document the views."""
        for page in PAGES:
            text = page.read_text(encoding="utf-8")
            for view in ("attention", "chain", "requirements"):
                self.assertIn(f"paw dash {view}", text, f"{page.relative_to(ROOT)} doesn't document {view}")

    def test_no_page_or_view_names_a_multiplexer(self):
        """REQ-5662: the harness doesn't place or link its views through a multiplexer."""
        for path in PAGES + [VIEWS]:
            found = MULTIPLEXER.findall(path.read_text(encoding="utf-8"))
            self.assertEqual(found, [], str(path.relative_to(ROOT)))


if __name__ == "__main__":
    unittest.main()
