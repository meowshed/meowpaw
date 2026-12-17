# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Checks that no skill of meow-flow names a record kind's directory, so every
step learns where a kind's files sit from `paw record` (REQ-5730, ADR-4970),
and that the Claude Code and the Pi copies agree (REQ-5740)."""

import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_unit_copies  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
TREES = [ROOT / "plugins" / "meow-flow" / "skills", ROOT / "packages" / "meow-flow" / "skills"]
# The layout's default directory of each kind the profile can move.
DIRECTORY = re.compile(r"`(?:research|requirements|adrs|bugs|specs)/")


class RecordThroughPaw(unittest.TestCase):
    def test_no_skill_names_a_kinds_directory(self):
        """REQ-5730: a skill that says where a kind's files sit asks `paw record`."""
        found, read = [], 0
        for tree in TREES:
            for path in sorted(tree.rglob("*.md")):
                if "evals" in path.parts:
                    continue
                read += 1
                for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
                    if DIRECTORY.search(line):
                        found.append(f"{path.relative_to(ROOT)}:{number}")
        self.assertEqual(found, [])
        self.assertGreater(read, 10, "the skills weren't read")

    def test_the_step_files_are_the_same_on_both_platforms(self):
        """REQ-5740: a change to a step that reads the record lands on both sides."""
        steps = [Path("method") / "steps" / name for name in
                 ("research.md", "requirements.md", "design.md", "spec.md", "implement.md")]
        for step in steps:
            self.assertEqual(check_unit_copies.host_skill((TREES[0] / step).read_text(encoding="utf-8")),
                             (TREES[1] / step).read_text(encoding="utf-8"), str(step))


if __name__ == "__main__":
    unittest.main()
