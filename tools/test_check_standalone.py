# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Fixtures for check_standalone: each unit stands alone (ADR-1270)."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_standalone import findings  # noqa: E402


class Standalone(unittest.TestCase):
    def plugins(self, files):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name) / "plugins"
        for name, text in files.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        return root

    def test_a_path_inside_the_unit_passes(self):
        root = self.plugins({
            "meow-a/hooks/hooks.json": '{"command": "${CLAUDE_PLUGIN_ROOT}/bin/meow-a"}',
            "meow-a/skills/run/SKILL.md": "Run `${CLAUDE_SKILL_DIR}/../../bin/meow-a status`. Install meow-b for more.",
        })
        self.assertEqual(findings(root), ([], 2))

    def test_a_path_climbing_out_of_the_unit_is_reported(self):
        root = self.plugins({"meow-a/skills/run/SKILL.md": "Run `${CLAUDE_SKILL_DIR}/../../../meow-b/bin/meow-b`."})
        out, _ = findings(root)
        self.assertIn("plugins/meow-a/skills/run/SKILL.md:1: reaches outside meow-a: ${CLAUDE_SKILL_DIR}/../../../meow-b/bin/meow-b", out)

    def test_a_path_into_another_unit_is_reported(self):
        root = self.plugins({"meow-a/bin/meow-a": "exec plugins/meow-b/bin/meow-b\n"})
        out, _ = findings(root)
        self.assertEqual(out, ["plugins/meow-a/bin/meow-a:1: runs a file of meow-b, another unit"])

    def test_the_core_unit_beside_a_unit_that_declares_it_passes(self):
        """TSK-5303 criterion 1, REQ-4502: a unit that names meow-core under dependencies may climb to it."""
        root = self.plugins({
            "meow-a/.claude-plugin/plugin.json": '{"name": "meow-a", "dependencies": ["meow-core"]}',
            "meow-a/bin/meow-a": 'beside="$here/../../meow-core/bin/x/paw"\n',
        })
        self.assertEqual(findings(root), ([], 2))

    def test_the_core_unit_without_the_declaration_is_reported(self):
        """TSK-5303 criterion 2, REQ-4502: climbing to meow-core without declaring it is a path leaving the unit."""
        root = self.plugins({
            "meow-a/.claude-plugin/plugin.json": '{"name": "meow-a"}',
            "meow-a/bin/meow-a": 'beside="$here/../../meow-core/bin/x/paw"\n',
        })
        out, _ = findings(root)
        self.assertEqual(out, ["plugins/meow-a/bin/meow-a:1: runs a file of meow-core without declaring it under dependencies"])

    def test_another_unit_is_reported_even_where_the_core_unit_is_declared(self):
        """TSK-5303 criterion 2, REQ-4502: the dependency lets a unit reach meow-core and no other unit."""
        root = self.plugins({
            "meow-a/.claude-plugin/plugin.json": '{"name": "meow-a", "dependencies": ["meow-core"]}',
            "meow-a/bin/meow-a": 'beside="$here/../../meow-b/bin/x/paw"\n',
        })
        out, _ = findings(root)
        self.assertEqual(out, ["plugins/meow-a/bin/meow-a:1: runs a file of meow-b, another unit"])

    def test_a_link_to_another_units_page_runs_nothing(self):
        """REQ-0012: a page linking another unit's page by address depends on nothing it runs."""
        root = self.plugins({"meow-a/README.md": "See [its page](https://example.org/blob/main/plugins/meow-b/README.md).\n"})
        self.assertEqual(findings(root), ([], 1))

    def test_fixtures_are_not_shipped_behaviour(self):
        root = self.plugins({"meow-a/tests/test_a.py": "PATH = 'plugins/meow-b/'\n",
                             "meow-a/bin/meow-a": "exec plugins/meow-b/bin/meow-b\n"})
        self.assertEqual(findings(root), (["plugins/meow-a/bin/meow-a:1: runs a file of meow-b, another unit"], 1))

    def test_a_path_into_packages_or_a_bare_sibling_climb_is_reported(self):
        """BUG-1860, REQ-0012, REQ-0014: `packages/meow-*` and `../meow-*` without a trailing slash are caught."""
        root = self.plugins({
            "meow-a/bin/meow-a": 'dir="../meow-b"\ncd ../meow-d; ./run\n',
            "meow-a/skills/run/SKILL.md": "Read `packages/meow-c/lib/run.mjs`.\n",
        })
        out, _ = findings(root)
        self.assertIn("plugins/meow-a/bin/meow-a:1: runs a file of meow-b, another unit", out)
        self.assertIn("plugins/meow-a/bin/meow-a:2: runs a file of meow-d, another unit", out)
        self.assertIn("plugins/meow-a/skills/run/SKILL.md:1: runs a file of meow-c, another unit", out)

    def test_packages_distribution_enforces_standalone_and_core_dependency(self):
        """BUG-1860, REQ-0012, REQ-1492, REQ-4502: `packages/` units stand alone and may reach only declared `meow-core`."""
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        packages = Path(tmp.name) / "packages"
        for name, text in {
            "meow-a/package.json": '{"name": "@meowshed/meow-a", "peerDependencies": {"@meowshed/meow-core": "*"}}',
            "meow-a/bin/meow-a": 'beside="$here/../../meow-core/bin/x/paw"\n',
            "meow-b/package.json": '{"name": "@meowshed/meow-b"}',
            "meow-b/bin/meow-b": 'beside="$here/../../meow-core/bin/x/paw"\n',
            "meow-c/extensions/c.ts": 'import x from "../../meow-a/lib/x.mjs";\n',
        }.items():
            path = packages / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        out, checked = findings(packages)
        self.assertEqual(checked, 5)
        self.assertEqual(out, [
            "packages/meow-b/bin/meow-b:1: runs a file of meow-core without declaring it under dependencies",
            "packages/meow-c/extensions/c.ts:1: runs a file of meow-a, another unit",
        ])

    def test_binary_files_are_skipped_without_failing(self):
        """BUG-1860, REQ-0012: binary files containing null bytes are skipped cleanly."""
        root = self.plugins({"meow-a/README.md": "Clean.\n"})
        bin_path = root / "meow-a" / "bin" / "paw"
        bin_path.parent.mkdir(parents=True, exist_ok=True)
        bin_path.write_bytes(b"\x7fELF\x00\x00plugins/meow-b/bin/meow-b\x00")
        self.assertEqual(findings(root), ([], 1))


if __name__ == "__main__":
    unittest.main()
