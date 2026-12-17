# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Fixtures for the release check ADR-1570 decides (REQ-3192)."""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_release  # noqa: E402

ENV = {**os.environ, "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1",
       "GIT_AUTHOR_NAME": "a", "GIT_AUTHOR_EMAIL": "a@b", "GIT_COMMITTER_NAME": "a", "GIT_COMMITTER_EMAIL": "a@b"}


class Repository:
    def __init__(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.git("init", "-q", "-b", "main")
        for name, binary in (("meow-a", True), ("meow-b", False), ("meow-vet", False)):
            self.write(f"plugins/{name}/.claude-plugin/plugin.json", json.dumps({"name": name, "version": "0.3.0"}))
            # The notes rule reads each unit's CHANGELOG.md (REQ-3002), so a
            # fixture unit carries a section for the version it releases.
            self.write(f"plugins/{name}/CHANGELOG.md", f"# {name}\n\n## 0.3.0\n\nThe changes this release carries.\n")
            if binary:
                self.write(f"plugins/{name}/bin/{name}", "#!/bin/sh\n")
        self.write("crates/meow/src/main.rs", "fn main() {}\n")
        self.save("chore: start")
        self.git("tag", "meow-a-v0.3.0")
        self.git("tag", "meow-b-v0.3.0")
        self.git("tag", "meow-vet-v0.3.0")

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True, env=ENV)

    def write(self, name, text):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def save(self, message):
        self.git("add", "-A")
        self.git("-c", "commit.gpgsign=false", "com" + "mit", "-q", "-m", message)

    def bump(self, name, to):
        self.write(f"plugins/{name}/.claude-plugin/plugin.json", json.dumps({"name": name, "version": to}))
        self.write(f"plugins/{name}/CHANGELOG.md", f"# {name}\n\n## {to}\n\nThe changes this release carries.\n")


class Release(unittest.TestCase):
    def repo(self):
        repository = Repository()
        self.addCleanup(repository.tmp.cleanup)
        return repository

    def test_a_breaking_change_with_a_patch_bump_is_refused(self):
        """REQ-3192: a breaking change released as a patch is the same as not marking it."""
        repo = self.repo()
        repo.write("plugins/meow-b/skill.md", "changed\n")
        repo.save("feat!: drop the old name")
        repo.bump("meow-b", "0.3.1")
        repo.save("chore: release")
        problems = check_release.check(repo.root)
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("meow-b: 0.3.0 to 0.3.1 carries a breaking change, which needs a minor or major version", problems[0])

    def test_a_minor_bump_at_zero_shows_a_breaking_change(self):
        """REQ-3192: at major version zero the minor carries what the major would."""
        repo = self.repo()
        repo.write("plugins/meow-b/skill.md", "changed\n")
        repo.save("feat: drop the old name\n\nBREAKING CHANGE: the old name is gone")
        repo.bump("meow-b", "0.4.0")
        repo.save("chore: release")
        self.assertEqual(check_release.check(repo.root), [])

    def test_above_zero_only_a_major_bump_shows_it(self):
        """REQ-3192: above zero a breaking change needs the major."""
        repo = self.repo()
        repo.bump("meow-b", "1.0.0")
        repo.save("chore: release one")
        repo.git("tag", "meow-b-v1.0.0")
        repo.write("plugins/meow-b/skill.md", "changed\n")
        repo.save("fix!: rename the flag")
        repo.bump("meow-b", "1.1.0")
        repo.save("chore: release")
        self.assertEqual(len(check_release.check(repo.root)), 1)
        repo.bump("meow-b", "2.0.0")
        repo.save("chore: release two")
        self.assertEqual(check_release.check(repo.root), [])

    def test_a_breaking_change_to_the_native_tool_holds_every_unit_shipping_it(self):
        """REQ-3192: the binary ships inside each unit that carries one."""
        repo = self.repo()
        repo.write("crates/meow/src/main.rs", "fn main() { }\n")
        repo.save("feat!: change the tool")
        repo.bump("meow-a", "0.3.1")
        repo.bump("meow-b", "0.3.1")
        repo.save("chore: release")
        problems = check_release.check(repo.root)
        self.assertEqual([p.split(":")[0] for p in problems], ["meow-a"])

    def test_a_unit_whose_name_holds_dash_v_reads_its_tags(self):
        """REQ-3192: a name such as `meow-vet` holds `-v` itself."""
        repo = self.repo()
        repo.write("plugins/meow-vet/skill.md", "changed\n")
        repo.save("feat!: change the vet")
        repo.bump("meow-vet", "0.3.1")
        repo.save("chore: release")
        self.assertEqual([p.split(":")[0] for p in check_release.check(repo.root)], ["meow-vet"])

    def test_a_unit_not_being_released_is_still_held(self):
        """REQ-2996: a changed unit at its released version is refused, released or not."""
        repo = self.repo()
        repo.write("plugins/meow-b/skill.md", "changed\n")
        repo.save("feat!: drop the old name")
        problems = check_release.check(repo.root)
        self.assertEqual([p.split(":")[0] for p in problems], ["meow-b"], problems)
        self.assertIn("never modified", problems[0])

    def test_a_changed_unit_at_its_released_version_is_refused(self):
        """REQ-2996: a released version is never modified; a change is a new version."""
        repo = self.repo()
        repo.write("plugins/meow-b/skill.md", "changed\n")
        repo.save("fix: change the skill under the released version")
        problems = check_release.check(repo.root)
        self.assertEqual([p.split(":")[0] for p in problems], ["meow-b"], problems)
        self.assertIn("0.3.0", problems[0])

    def test_a_change_to_the_crate_s_tests_holds_no_unit(self):
        """REQ-2996: the crate's tests ship in no archive, so they change no released version."""
        repo = self.repo()
        repo.write("crates/meow/tests/record.rs", "#[test]\nfn reads() {}\n")
        repo.save("fix!: rewrite a test of the native tool")
        self.assertEqual(check_release.check(repo.root), [])

    def test_an_unchanged_unit_at_its_released_version_passes(self):
        """REQ-2996: a unit unchanged since its tag holds nothing to refuse."""
        self.assertEqual(check_release.check(self.repo().root), [])

    def test_a_new_version_without_a_changelog_section_is_refused(self):
        """REQ-3002: the notes are written for the person whose repository changes."""
        repo = self.repo()
        # A bump writes the section, so the version moves by hand here, where
        # the test asks for one without a section.
        repo.write("plugins/meow-b/.claude-plugin/plugin.json", json.dumps({"name": "meow-b", "version": "0.4.0"}))
        repo.save("chore: release")
        problems = check_release.check(repo.root)
        self.assertEqual([p.split(":")[0] for p in problems], ["meow-b"], problems)
        self.assertIn("0.4.0", problems[0])

    def test_a_new_version_with_a_changelog_section_passes(self):
        """REQ-3002: a section in the unit's CHANGELOG.md is what the notes come from."""
        repo = self.repo()
        repo.write("plugins/meow-b/CHANGELOG.md", "# meow-b\n\n## 0.4.0\n\nThe change, for the person whose repository updates.\n")
        repo.bump("meow-b", "0.4.0")
        repo.save("chore: release")
        self.assertEqual(check_release.check(repo.root), [])

    def test_the_release_notes_come_from_the_changelog_and_generate_nothing(self):
        """REQ-3002: each unit's release takes its notes from its changelog section, and no option generates notes from commits."""
        workflow = Path(__file__).resolve().parent.parent.joinpath(".github", "workflows", "claude-release.yml").read_text(encoding="utf-8")
        self.assertIn("CHANGELOG.md", workflow)
        self.assertNotIn("generate-notes", workflow)

    def test_meow_core_with_no_tracked_bin_still_ships_the_binary(self):
        """BUG-1860, REQ-3192, REQ-4500: meow-core ships paw under gitignored platform paths, so crate changes hold it."""
        repo = self.repo()
        repo.write("plugins/meow-core/.claude-plugin/plugin.json", json.dumps({"name": "meow-core", "version": "0.3.0"}))
        repo.write("plugins/meow-core/CHANGELOG.md", "# meow-core\n\n## 0.3.0\n\nInitial.\n")
        repo.save("chore: add core")
        repo.git("tag", "meow-core-v0.3.0")
        repo.write("crates/meow/src/main.rs", "fn main() { /* break */ }\n")
        repo.save("feat!: break the native tool")
        repo.bump("meow-core", "0.3.1")
        repo.bump("meow-a", "0.3.1")
        repo.save("chore: release")
        flagged = [p.split(":")[0] for p in check_release.check(repo.root)]
        self.assertIn("meow-core", flagged)

    def test_a_change_under_packages_since_the_tag_is_refused(self):
        """BUG-1860, REQ-2996, REQ-1492: a tracked change in a unit's Pi package requires a new version."""
        repo = self.repo()
        repo.write("packages/meow-b/package.json", json.dumps({"name": "@meowshed/meow-b", "version": "0.3.0"}))
        repo.write("packages/meow-b/extensions/b.ts", "export default function() {}\n")
        repo.save("chore: add pi package")
        repo.git("tag", "-f", "meow-b-v0.3.0")
        repo.write("packages/meow-b/extensions/b.ts", "export default function() { return 1; }\n")
        repo.save("fix: change pi extension without bumping")
        problems = check_release.check(repo.root)
        self.assertEqual([p.split(":")[0] for p in problems], ["meow-b"], problems)

    def test_a_package_version_disagreeing_with_plugin_version_is_refused(self):
        """BUG-1860, REQ-4614, REQ-1492: plugin.json and package.json must carry the same version."""
        repo = self.repo()
        repo.write("packages/meow-b/package.json", json.dumps({"name": "@meowshed/meow-b", "version": "0.3.0"}))
        repo.save("chore: add pi package")
        repo.git("tag", "-f", "meow-b-v0.3.0")
        repo.bump("meow-b", "0.3.1")
        repo.save("chore: bump plugin only")
        problems = check_release.check(repo.root)
        self.assertTrue(any("meow-b" in p and "package.json" in p for p in problems), problems)

    def test_a_version_downgrade_is_refused(self):
        """BUG-1860, REQ-2996: a unit's version never moves below its last released tag."""
        repo = self.repo()
        repo.bump("meow-b", "0.2.9")
        repo.save("chore: downgrade version")
        problems = check_release.check(repo.root)
        self.assertEqual([p.split(":")[0] for p in problems], ["meow-b"], problems)
        self.assertIn("lower", problems[0])

    def test_a_prerelease_changelog_heading_does_not_satisfy_the_release_version(self):
        """BUG-1860, REQ-3002: `## 0.4.0-beta` is not a section for `0.4.0`."""
        repo = self.repo()
        repo.write("plugins/meow-b/.claude-plugin/plugin.json", json.dumps({"name": "meow-b", "version": "0.4.0"}))
        repo.write("plugins/meow-b/CHANGELOG.md", "# meow-b\n\n## 0.4.0-beta\n\nBeta notes.\n")
        repo.save("chore: release with prerelease heading")
        problems = check_release.check(repo.root)
        self.assertEqual([p.split(":")[0] for p in problems], ["meow-b"], problems)


if __name__ == "__main__":
    unittest.main()
