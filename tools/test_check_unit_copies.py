# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""A unit's description and its package page agree with the unit's (TSK-5683, REQ-3196, REQ-4622)."""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_unit_copies as copies  # noqa: E402

DESCRIPTION = "Does a thing for Claude Code, writing no file."
PAGE = """---
reader: someone
answers: what it does
kind: reference
describes: [meow-demo@0.1.0]
description: "Does a thing for Claude Code, writing no file."
---

# meow-demo

Intro.

## Install it

Install the plugin.

## Bind your stages

Bind them.

## Hooks

<!-- host-specific: claude -->

Claude Code runs a hook.
"""
PACKAGE_PAGE = """---
reader: someone
answers: what it does
kind: reference
describes: [@meowshed/meow-demo@0.1.0]
---

# @meowshed/meow-demo

Does a thing for Pi, writing no file. Distributed as a Pi package.

## Install it

Install the package.

## Bind your stages

Bind them.
"""
PI_DESCRIPTION = "Does a thing for Pi, writing no file. Distributed as a Pi package."
SKILL = """---
name: demo
description: The demo standard. It MUST be loaded before a demo is run.
user-invocable: false
---

<steps>
1. Run `${CLAUDE_SKILL_DIR}/../../bin/meow-demo status`, read
   `${CLAUDE_SKILL_DIR}/notes.md`, and stop.
</steps>
"""
PI_SKILL = """---
name: demo
description: The demo standard. It MUST be loaded before a demo is run.
---

<steps>
1. Run `meow-demo status`, read
   `notes.md`, and stop.
</steps>
"""


def fixture():
    tmp = tempfile.TemporaryDirectory()
    root = Path(tmp.name)
    plugin = root / "plugins" / "meow-demo"
    (plugin / ".claude-plugin").mkdir(parents=True)
    (plugin / ".claude-plugin" / "plugin.json").write_text(json.dumps({"name": "meow-demo", "description": DESCRIPTION}))
    (plugin / "README.md").write_text(PAGE)
    package = root / "packages" / "meow-demo"
    package.mkdir(parents=True)
    (package / "package.json").write_text(json.dumps({"name": "@meowshed/meow-demo", "description": PI_DESCRIPTION}))
    (package / "README.md").write_text(PACKAGE_PAGE)
    for host, text in ((plugin, SKILL), (package, PI_SKILL)):
        (host / "skills" / "demo").mkdir(parents=True)
        (host / "skills" / "demo" / "SKILL.md").write_text(text)
        (host / "skills" / "demo" / "notes.md").write_text("Notes.\n")
    return tmp, root


class Copies(unittest.TestCase):
    def setUp(self):
        self.tmp, self.root = fixture()
        self.addCleanup(self.tmp.cleanup)

    def test_agreeing_copies_pass(self):
        """TSK-5683 criteria 2 and 3: a unit whose copies agree and whose host-specific section is marked passes."""
        self.assertEqual([], copies.check(self.root))

    def test_a_description_that_differs_in_each_copy_is_named(self):
        """TSK-5683 criterion 2, REQ-3196: each copy is named when it alone is edited."""
        cases = {
            "plugins/meow-demo/README.md": PAGE.replace("writing no file", "writing a file", 1),
            "packages/meow-demo/package.json": json.dumps({"description": "Other."}),
            "packages/meow-demo/README.md": PACKAGE_PAGE.replace("a thing", "another thing"),
        }
        for named, text in cases.items():
            with self.subTest(copy=named):
                tmp, root = fixture()
                self.addCleanup(tmp.cleanup)
                (root / named).write_text(text)
                found = copies.check(root)
                self.assertTrue(any(line.startswith(named) and "REQ-3196" in line for line in found), found)

    def test_an_edited_manifest_is_named_through_the_copies_it_leaves_behind(self):
        """TSK-5683 criterion 2, REQ-3196: the manifest is the source, so the three copies that no longer match it are named."""
        (self.root / "plugins/meow-demo/.claude-plugin/plugin.json").write_text(json.dumps({"description": "Changed."}))
        found = copies.check(self.root)
        self.assertEqual(3, len(found), found)

    def test_a_package_page_that_lacks_a_section_is_named(self):
        """TSK-5683 criterion 3, REQ-4622: a package page with a section removed fails naming it."""
        (self.root / "packages/meow-demo/README.md").write_text(PACKAGE_PAGE.replace("## Bind your stages\n\nBind them.\n", ""))
        found = copies.check(self.root)
        self.assertEqual(1, len(found), found)
        self.assertIn("Bind your stages", found[0])
        self.assertIn("REQ-4622", found[0])

    def test_a_section_marked_host_specific_may_be_absent(self):
        """TSK-5683 criterion 3, REQ-4622: the Hooks section is marked, so its absence is no finding, and unmarked it is."""
        self.assertEqual([], copies.check(self.root))
        (self.root / "plugins/meow-demo/README.md").write_text(PAGE.replace("<!-- host-specific: claude -->\n\n", ""))
        found = copies.check(self.root)
        self.assertEqual(1, len(found), found)
        self.assertIn("Hooks", found[0])

    def test_a_heading_with_the_host_substitutions_matches(self):
        """TSK-5683 criterion 3, REQ-4622: 'Have Claude Code ...' on the unit page matches 'Have Pi ...' on the package page."""
        (self.root / "plugins/meow-demo/README.md").write_text(PAGE + "\n## Have Claude Code do it\n\nText.\n")
        self.assertEqual(1, len(copies.check(self.root)))
        (self.root / "packages/meow-demo/README.md").write_text(PACKAGE_PAGE + "\n## Have Pi do it\n\nText.\n")
        self.assertEqual([], copies.check(self.root))

    def test_a_skill_copy_differing_only_by_host_passes(self):
        """REQ-1492: a Pi skill differing only by the declared host differences is no finding."""
        self.assertEqual([], copies.check(self.root))

    def test_a_skill_copy_that_differs_otherwise_is_named(self):
        """REQ-1492: a Pi skill or supporting file edited apart from its source fails naming it."""
        cases = {
            "packages/meow-demo/skills/demo/SKILL.md": PI_SKILL.replace("and stop", "then stop"),
            "packages/meow-demo/skills/demo/notes.md": "Other notes.\n",
        }
        for named, text in cases.items():
            with self.subTest(copy=named):
                tmp, root = fixture()
                self.addCleanup(tmp.cleanup)
                (root / named).write_text(text)
                found = copies.check(root)
                self.assertEqual(1, len(found), found)
                self.assertTrue(found[0].startswith(named) and "REQ-1492" in found[0], found)

    def test_a_skill_file_on_one_side_alone_is_named(self):
        """REQ-1492: a skill file the package lacks, or one it has with no source, fails naming it."""
        (self.root / "packages/meow-demo/skills/demo/notes.md").unlink()
        (self.root / "packages/meow-demo/skills/demo/extra.md").write_text("Extra.\n")
        found = copies.check(self.root)
        self.assertEqual(2, len(found), found)
        self.assertTrue(any(line.startswith("packages/meow-demo/skills/demo/notes.md") for line in found), found)
        self.assertTrue(any(line.startswith("packages/meow-demo/skills/demo/extra.md") for line in found), found)

    def test_a_skill_the_package_registers_as_a_command_may_be_absent(self):
        """REQ-1492: a skill the package's extension registers as a command in its place is no finding."""
        import shutil
        shutil.rmtree(self.root / "packages/meow-demo/skills/demo")
        self.assertEqual(1, len([line for line in copies.check(self.root) if "skills/demo/SKILL.md" in line]))
        (self.root / "packages/meow-demo/extensions").mkdir()
        (self.root / "packages/meow-demo/extensions/demo.ts").write_text('pi.registerCommand("meow-demo:demo", {});\n')
        self.assertEqual([], copies.check(self.root))

    def test_a_run_over_no_unit_fails(self):
        """TSK-5683, REQ-3196: a check that read nothing is no pass."""
        with tempfile.TemporaryDirectory() as empty:
            self.assertEqual(1, len(copies.check(Path(empty))))

    def test_the_repository_agrees(self):
        """TSK-5683 criteria 2 and 3, REQ-3196, REQ-4622: every unit of this repository passes."""
        self.assertEqual([], copies.check())

    def test_four_backtick_and_tilde_fences_do_not_create_fake_sections(self):
        """BUG-1860, REQ-4622: headings inside `~~~` or 4-backtick fences are code, not unit sections."""
        fenced = "\n````markdown\n```text\ninner\n```\n## Not a section\n````\n\n~~~markdown\n## Also not a section\n~~~\n"
        (self.root / "plugins/meow-demo/README.md").write_text(PAGE + fenced)
        self.assertEqual([], copies.check(self.root))

    def test_wrapped_lead_paragraph_in_package_readme_passes(self):
        """BUG-1860, REQ-3196: a Prettier-wrapped first paragraph in the package README is joined before comparison."""
        wrapped = PACKAGE_PAGE.replace(
            PI_DESCRIPTION,
            "Does a thing for Pi, writing no file.\nDistributed as a Pi package.",
        )
        (self.root / "packages/meow-demo/README.md").write_text(wrapped)
        self.assertEqual([], copies.check(self.root))

    def test_single_quoted_register_command_replaces_skill(self):
        """BUG-1860, REQ-1492: single-quoted `registerCommand('unit:skill', ...)` counts as a replaced skill."""
        import shutil
        shutil.rmtree(self.root / "packages/meow-demo/skills/demo")
        (self.root / "packages/meow-demo/extensions").mkdir()
        (self.root / "packages/meow-demo/extensions/demo.ts").write_text("pi.registerCommand('meow-demo:demo', {});\n")
        self.assertEqual([], copies.check(self.root))

    def test_orphaned_package_without_plugin_is_reported(self):
        """BUG-1860, REQ-1492: a directory under `packages/` with no matching `plugins/` unit is reported."""
        orphan = self.root / "packages" / "meow-orphan"
        orphan.mkdir(parents=True)
        (orphan / "package.json").write_text(json.dumps({"name": "@meowshed/meow-orphan"}))
        found = copies.check(self.root)
        self.assertTrue(any("packages/meow-orphan" in line for line in found), found)

    def test_version_mismatch_between_plugin_and_package_is_reported(self):
        """BUG-1860, REQ-4614: plugin.json and package.json versions must agree when either declares one."""
        (self.root / "plugins/meow-demo/.claude-plugin/plugin.json").write_text(
            json.dumps({"name": "meow-demo", "version": "0.2.0", "description": DESCRIPTION})
        )
        (self.root / "packages/meow-demo/package.json").write_text(
            json.dumps({"name": "@meowshed/meow-demo", "version": "0.1.0", "description": PI_DESCRIPTION})
        )
        found = copies.check(self.root)
        self.assertTrue(any("version" in line and "meow-demo" in line for line in found), found)
        # Missing version on one side alone is also caught.
        (self.root / "packages/meow-demo/package.json").write_text(
            json.dumps({"name": "@meowshed/meow-demo", "description": PI_DESCRIPTION})
        )
        found_missing = copies.check(self.root)
        self.assertTrue(any("version" in line and "meow-demo" in line for line in found_missing), found_missing)

    def test_inline_triple_backtick_code_span_does_not_swallow_following_sections(self):
        """BUG-1860, REQ-4622: CommonMark forbids backticks in a backtick fence info string, so inline ```foo``` leaves sections visible."""
        (self.root / "plugins/meow-demo/README.md").write_text(PAGE + "\n```inline```\n\n## Missing section\n\nBody.\n")
        found = copies.check(self.root)
        self.assertTrue(any("Missing section" in line for line in found), found)


if __name__ == "__main__":
    unittest.main()
