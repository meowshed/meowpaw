# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""A skill states each rule once, and no unit copies another's rules (ADR-5060, REQ-4910, REQ-4912)."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_prompt_copies as copies  # noqa: E402

RULE = "Never guess a command for a stage the program printed as unresolved, because a guess turns nothing into a pass."


def skill(steps, rules):
    return (
        "---\nname: demo\ndescription: d\n---\n\n<steps name=\"do it\">\n"
        + "".join(f"{i}. {s}\n" for i, s in enumerate(steps, 1))
        + "</steps>\n\n<rules name=\"the rules\">\n"
        + "".join(f"- R{i}. {r}\n" for i, r in enumerate(rules, 1))
        + "</rules>\n"
    )


class CheckPromptCopies(unittest.TestCase):
    def tree(self, files):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        for rel, text in files.items():
            path = root / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        return root

    def test_a_step_that_restates_its_rule_fails(self):
        root = self.tree({"plugins/meow-a/skills/a/SKILL.md": skill([RULE], [RULE])})
        found = copies.findings(root)
        self.assertEqual(1, len(found), found)
        self.assertIn("plugins/meow-a/skills/a/SKILL.md", found[0])

    def test_a_step_citing_its_rule_passes(self):
        root = self.tree({"plugins/meow-a/skills/a/SKILL.md": skill(["Run the program, as R1 says."], [RULE])})
        self.assertEqual([], copies.findings(root))

    def test_a_tag_named_in_code_font_opens_no_block(self):
        step = "Put every obligation under `<rules>`, as R1 says, and " + RULE
        text = "<steps name=\"s\">\n1. " + step + "\n</steps>\n\n<rules name=\"r\">\n- R1. Keep it short.\n</rules>\n"
        root = self.tree({"plugins/meow-a/skills/a/SKILL.md": text})
        self.assertEqual([], copies.findings(root))

    def test_a_step_sharing_seven_words_with_its_rule_fails(self):
        step = "Never guess a command for a stage the program left open."
        root = self.tree({"plugins/meow-a/skills/a/SKILL.md": skill([step], [RULE])})
        self.assertEqual(1, len(copies.findings(root)))

    def test_nine_words_shared_between_units_pass(self):
        rule = "Never guess a command for a stage the program left open, because it hides a gap."
        root = self.tree(
            {
                "plugins/meow-a/skills/a/SKILL.md": skill(["Run it, as R1 says."], [RULE]),
                "plugins/meow-b/skills/b/SKILL.md": skill(["Run it, as R2 says."], ["Keep it short.", rule]),
            }
        )
        self.assertEqual([], copies.findings(root))

    def test_a_rewrapped_copy_still_fails(self):
        wrapped = RULE.replace(" for a stage", "\n   for a stage").replace(", because", " because")
        root = self.tree({"plugins/meow-a/skills/a/SKILL.md": skill([wrapped], [RULE])})
        self.assertEqual(1, len(copies.findings(root)))

    def test_a_rule_copied_into_another_unit_fails(self):
        root = self.tree(
            {
                "plugins/meow-a/skills/a/SKILL.md": skill([], [RULE]),
                "plugins/meow-b/skills/b/SKILL.md": skill([], [RULE]),
            }
        )
        found = copies.findings(root)
        self.assertEqual(1, len(found), found)
        self.assertIn("plugins/meow-a/skills/a/SKILL.md", found[0])
        self.assertIn("plugins/meow-b/skills/b/SKILL.md", found[0])

    def test_a_rule_two_packs_share_passes(self):
        root = self.tree(
            {
                "plugins/meow-go/skills/go/SKILL.md": skill([], [RULE]),
                "plugins/meow-rust/skills/rust/SKILL.md": skill([], [RULE]),
            }
        )
        self.assertEqual([], copies.findings(root))

    def test_main_exits_1_on_a_finding_and_0_without(self):
        bad = self.tree({"plugins/meow-a/skills/a/SKILL.md": skill([RULE], [RULE])})
        good = self.tree({"plugins/meow-a/skills/a/SKILL.md": skill(["As R1 says."], [RULE])})
        self.assertEqual(1, copies.main([str(bad)]))
        self.assertEqual(0, copies.main([str(good)]))


if __name__ == "__main__":
    unittest.main()
