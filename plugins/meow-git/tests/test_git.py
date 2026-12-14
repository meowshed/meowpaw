# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Fixtures for every failure path SPC-1060 states, and ADR-1090's checks.

Each fixture builds a scratch repository with a bare remote, so the push guard
has published commits to compare against, and runs a guard with the hook's
input on standard input. `MEOW_GIT_BIN` names the launcher to test, so the same
fixtures can first run against a program that returns nothing and be seen
failing (REQ-2072). The signature cases sign with throwaway keys.
"""

import json
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

UNIT = Path(__file__).resolve().parent.parent
BIN = Path(os.environ.get("MEOW_GIT_BIN", UNIT / "bin" / "meow-git"))
SCM = UNIT.parent / "meow-scm" / "bin" / "meow-scm"
SIGNED_OFF = "Signed-off-by: A Person <a@example.org>"
CONVENTION = '[commits]\nsubject_limit = 72\ntrailers = ["Signed-off-by"]\n[commits.types]\nfix = "patch"\n'

# A verdict must depend on the fixture alone: a machine-wide allowed signers
# file turns the orphan key's "unverifiable" into "untrusted" (BUG-1190).
os.environ["GIT_CONFIG_GLOBAL"] = os.devnull
os.environ["GIT_CONFIG_NOSYSTEM"] = "1"


def run(cwd, *args, **kwargs):
    return subprocess.run(list(args), cwd=cwd, capture_output=True, text=True, check=True, **kwargs)


class Repository:
    def __init__(self, profile=None):
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.keys = base / "keys"
        self.keys.mkdir()
        run(base, "git", "init", "-q", "--bare", "-b", "main", "origin.git")
        self.root = base / "work"
        run(base, "git", "clone", "-q", str(base / "origin.git"), "work")
        for key, value in (("user.name", "A Person"), ("user.email", "a@example.org"),
                           ("commit.gpgsign", "false"), ("gpg.format", "ssh")):
            run(self.root, "git", "config", key, value)
        if profile is not None:
            (self.root / ".meowpaw").mkdir()
            (self.root / ".meowpaw" / "profile.toml").write_text(profile, encoding="utf-8")
        self.commit(f"fix: start\n\n{SIGNED_OFF}")
        run(self.root, "git", "push", "-q", "-u", "origin", "HEAD:main")
        run(self.root, "git", "checkout", "-q", "-b", "work")

    def commit(self, message, sign_with=None):
        args = ["git", "commit", "-q", "--allow-empty", "-m", message]
        if sign_with:
            args = ["git", "-c", f"user.signingkey={sign_with}", "commit", "-q", "-S",
                    "--allow-empty", "-m", message]
        run(self.root, *args)

    def key(self, name, trusted):
        path = self.keys / name
        run(self.keys, "ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-f", str(path))
        if trusted:
            with open(self.keys / "allowed", "a", encoding="utf-8") as allowed:
                allowed.write(f"a@example.org {path.with_suffix('.pub').read_text()}")
        return path

    def trust(self):
        run(self.root, "git", "config", "gpg.ssh.allowedSignersFile", str(self.keys / "allowed"))

    def guard(self, name, scm=SCM, env=None, command=None):
        environment = {**os.environ, "MEOW_SCM": str(scm)} if env is None else env
        event = {"cwd": str(self.root)}
        if command is not None:
            event["tool_input"] = {"command": command}
        return subprocess.run([str(BIN), name], input=json.dumps(event),
                              capture_output=True, text=True, env=environment)


@unittest.skipUnless(shutil.which("ssh-keygen"), "the signature cases need ssh-keygen")
class GitPack(unittest.TestCase):
    def repo(self, profile='[git]\ntrunk = "main"\n' + CONVENTION):
        repository = Repository(profile)
        self.addCleanup(repository.tmp.cleanup)
        return repository

    def test_a_commit_on_the_trunk_is_refused(self):
        repo = self.repo()
        run(repo.root, "git", "checkout", "-q", "main")
        done = repo.guard("commit-guard")
        self.assertEqual(done.returncode, 2)
        self.assertIn("refused a commit on `main`", done.stderr)

    def test_a_command_that_does_not_commit_runs_on_the_trunk(self):
        # Claude Code runs the hook whenever it can't parse the command, so the
        # guard reads the command itself.
        repo = self.repo()
        run(repo.root, "git", "checkout", "-q", "main")
        for command in ('echo "$(git log --oneline -1)"', "git status && ls $HOME", "gh pr list | tr a b"):
            done = repo.guard("commit-guard", command=command)
            self.assertEqual(done.returncode, 0, command + done.stderr)
            self.assertEqual(done.stderr, "", command)
            self.assertIn("doesn't commit", done.stdout, command)

    def test_every_form_of_a_commit_is_refused_on_the_trunk(self):
        repo = self.repo()
        run(repo.root, "git", "checkout", "-q", "main")
        for command in ("git commit -m x", "cd a && git commit -am x", "git -C /tmp/r commit -m x",
                        'x=$(git commit -m "y")', "git -c user.name=a commit"):
            done = repo.guard("commit-guard", command=command)
            self.assertEqual(done.returncode, 2, command)
            self.assertIn("refused a commit on `main`", done.stderr, command)

    def test_a_commit_in_another_directory_is_judged_there(self):
        # The session sits on the trunk; the command commits in a worktree on a branch.
        repo = self.repo()
        other = repo.root.parent / "elsewhere"
        run(repo.root, "git", "checkout", "-q", "main")
        run(repo.root, "git", "worktree", "add", "-q", str(other), "work")
        # A real repository commits its profile; the fixture's is only on disk.
        (other / ".meowpaw").mkdir(exist_ok=True)
        (other / ".meowpaw" / "profile.toml").write_text(
            (repo.root / ".meowpaw" / "profile.toml").read_text(encoding="utf-8"), encoding="utf-8")
        for command in (f"cd {other} && git commit -m x", f"git -C {other} commit -m x"):
            done = repo.guard("commit-guard", command=command)
            self.assertEqual(done.returncode, 0, command + done.stderr)
            self.assertIn("`work` isn't the trunk `main`", done.stdout, command)

    def test_a_command_that_does_not_push_checks_nothing(self):
        repo = self.repo()
        repo.commit("not a conventional subject")
        done = repo.guard("push-guard", command='echo "$(git log -1)"')
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("doesn't push", done.stdout)

    def test_a_commit_on_a_branch_runs(self):
        done = self.repo().guard("commit-guard")
        self.assertEqual(done.returncode, 0)
        self.assertEqual(done.stderr, "")
        self.assertIn("`work` isn't the trunk `main`", done.stdout)

    def test_a_push_with_a_failing_message_is_refused(self):
        repo = self.repo()
        repo.commit(f"fix: {'x' * 80}\n\n{SIGNED_OFF}")
        done = repo.guard("push-guard")
        self.assertEqual(done.returncode, 2)
        self.assertIn("refused the push", done.stderr)
        self.assertIn("subject length", done.stderr)

    def test_a_push_of_good_commits_goes_through(self):
        repo = self.repo()
        repo.commit(f"fix: read the trunk from the profile\n\n{SIGNED_OFF}")
        done = repo.guard("push-guard")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("1 commit checked", done.stdout)

    def test_a_branch_named_for_a_date_or_its_author_is_refused(self):
        for name, says in (("fix/2026-09-26-links", "it carries a date"), ("fix/20260926", "it carries a date"),
                           ("a-person/links", "it carries the author's name, A Person")):
            repo = self.repo()
            run(repo.root, "git", "checkout", "-q", "-b", name)
            repo.commit(f"fix: read the trunk from the profile\n\n{SIGNED_OFF}")
            done = repo.guard("push-guard")
            self.assertEqual(done.returncode, 2, name + done.stdout + done.stderr)
            self.assertIn(f"the branch `{name}`", done.stderr)
            self.assertIn(says, done.stderr)

    def test_a_branch_named_for_its_change_goes_through(self):
        repo = self.repo()
        run(repo.root, "git", "checkout", "-q", "-b", "fix/1234-12-factor-names")
        repo.commit(f"fix: read the trunk from the profile\n\n{SIGNED_OFF}")
        done = repo.guard("push-guard")
        self.assertEqual(done.returncode, 0, done.stderr)

    def test_without_meow_scm_the_message_check_is_unrun(self):
        repo = self.repo()
        repo.commit("anything at all")
        done = repo.guard("push-guard", scm="/nowhere/meow-scm")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("message check is unrun", done.stdout)

    def test_signatures_required_refuses_an_unsigned_commit(self):
        repo = self.repo('[git]\ntrunk = "main"\nrequire_signatures = true\n')
        repo.commit("fix: unsigned")
        done = repo.guard("push-guard")
        self.assertEqual(done.returncode, 2)
        self.assertIn("is unsigned", done.stderr)

    def test_a_signature_nobody_can_verify_is_unverifiable(self):
        repo = self.repo('[git]\ntrunk = "main"\nrequire_signatures = true\n')
        repo.commit("fix: signed", sign_with=repo.key("orphan", trusted=False))
        done = repo.guard("push-guard")
        self.assertEqual(done.returncode, 2)
        self.assertIn("unverifiable", done.stderr)
        self.assertNotIn("is unsigned", done.stderr)

    def test_an_untrusted_key_is_refused(self):
        repo = self.repo('[git]\ntrunk = "main"\nrequire_signatures = true\n')
        repo.key("trusted", trusted=True)
        repo.trust()
        repo.commit("fix: signed", sign_with=repo.key("stranger", trusted=False))
        done = repo.guard("push-guard")
        self.assertEqual(done.returncode, 2)
        self.assertIn("doesn't trust", done.stderr)

    def test_a_good_signature_from_a_trusted_key_passes(self):
        repo = self.repo('[git]\ntrunk = "main"\nrequire_signatures = true\n')
        key = repo.key("trusted", trusted=True)
        repo.trust()
        repo.commit("fix: signed", sign_with=key)
        done = repo.guard("push-guard")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("1 commit checked", done.stdout)

    def test_no_git_table_refuses_nothing_and_says_so(self):
        repo = self.repo(profile=CONVENTION)
        run(repo.root, "git", "checkout", "-q", "main")
        self.assertEqual(repo.guard("commit-guard").returncode, 0)
        run(repo.root, "git", "checkout", "-q", "work")
        repo.commit(f"fix: a change\n\n{SIGNED_OFF}")
        done = repo.guard("push-guard")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("undeclared", done.stdout)

    def test_nothing_to_publish_checks_nothing(self):
        done = self.repo().guard("push-guard")
        self.assertEqual(done.returncode, 0)
        self.assertIn("checked nothing", done.stdout)

    def test_no_program_denies_the_commit_and_says_how_to_install(self):
        """TSK-5165, REQ-1426, ADR-2710: a launcher that finds no program on a bare PATH denies, with the install
        command."""
        repo = self.repo()
        run(repo.root, "git", "checkout", "-q", "main")
        bare = Path(repo.tmp.name) / "bin"
        bare.mkdir()
        done = repo.guard("commit-guard", env={"PATH": str(bare), "HOME": repo.tmp.name})
        self.assertEqual(done.returncode, 2)
        self.assertIn("denied commit-guard", done.stderr)
        self.assertIn("claude plugin install meow-core@meowpaw", done.stderr)

    def test_subshell_cd_and_path_qualified_git_cannot_bypass_commit_guard(self):
        """BUG-1810, REQ-1292: a subshell cd to /tmp or a path-qualified git still refuses a trunk commit."""
        repo = self.repo()
        run(repo.root, "git", "checkout", "-q", "main")
        for command in ("(cd /tmp && true) && git commit -m x", "/usr/bin/git commit -m x"):
            done = repo.guard("commit-guard", command=command)
            self.assertEqual(done.returncode, 2, command + done.stdout + done.stderr)
            self.assertIn("refused a commit on `main`", done.stderr, command)

    def test_push_guard_checks_explicit_refspec_not_only_head(self):
        """BUG-1810, REQ-1314, REQ-2710: pushing a dirty branch or --all while HEAD is clean still refuses."""
        repo = self.repo()
        run(repo.root, "git", "checkout", "-q", "-b", "dirty")
        repo.commit("not a conventional subject")
        run(repo.root, "git", "checkout", "-q", "work")
        for command in ("git push origin dirty", "git push --all origin"):
            done = repo.guard("push-guard", command=command)
            self.assertEqual(done.returncode, 2, command + done.stdout + done.stderr)
            self.assertIn("refused the push", done.stderr, command)

    def test_unparseable_profile_refuses_commit_and_push(self):
        """BUG-1810, REQ-1292: a broken profile never fails open on commit-guard or push-guard."""
        repo = self.repo(profile="[git\ntrunk = \"main\"\n")
        for guard, command in (("commit-guard", "git commit -m x"), ("push-guard", "git push origin work")):
            done = repo.guard(guard, command=command)
            self.assertEqual(done.returncode, 2, guard + done.stdout + done.stderr)
            self.assertIn("doesn't parse", done.stderr, guard)

    def test_unexpected_meow_scm_exit_fails_closed(self):
        """BUG-1810, REQ-1314: an unexpected meow-scm exit code refuses the push instead of passing."""
        repo = self.repo()
        repo.commit(f"fix: good message\n\n{SIGNED_OFF}")
        broken = Path(repo.tmp.name) / "broken-scm"
        broken.write_text("#!/bin/sh\nexit 2\n", encoding="utf-8")
        broken.chmod(0o755)
        done = repo.guard("push-guard", scm=broken)
        self.assertEqual(done.returncode, 2, done.stdout + done.stderr)
        self.assertIn("exited 2", done.stderr)

    def test_hooks_do_not_gate_git_guards_behind_narrow_if_filters(self):
        """BUG-1810, REQ-1292, REQ-2710: commit-guard and push-guard run on git -C and git -c too."""
        hooks = json.loads((UNIT / "hooks" / "hooks.json").read_text(encoding="utf-8"))
        entries = hooks["hooks"]["PreToolUse"][0]["hooks"]
        for guard in ("commit-guard", "push-guard"):
            matching = [h for h in entries if guard in h["command"]]
            self.assertTrue(matching, f"{guard} missing from hooks.json")
            self.assertTrue(
                any("if" not in h for h in matching),
                f"{guard} is gated behind narrow `if` filters that skip `git -C`/`git -c`",
            )



class Launcher(unittest.TestCase):
    """ADR-1270: a launcher with no binary for the machine names the machine and the fix."""

    def test_a_missing_binary_names_the_machine_and_the_reinstall(self):
        with tempfile.TemporaryDirectory() as tmp:
            launcher = Path(tmp) / "bin" / "meow-git"
            launcher.parent.mkdir()
            launcher.write_text((UNIT / "bin" / "meow-git").read_text(encoding="utf-8"), encoding="utf-8")
            launcher.chmod(0o755)
            machine = subprocess.run(["uname", "-s"], capture_output=True, text=True).stdout.strip()
            for guard in ("commit-guard", "push-guard"):
                done = subprocess.run(["sh", str(launcher), guard], cwd=tmp, env={"PATH": os.environ["PATH"], "HOME": tmp, "CLAUDE_PLUGIN_DATA": f"{tmp}/data/unit"}, capture_output=True, text=True, input="{}")
                self.assertEqual(done.returncode, 2, done.stdout + done.stderr)
                self.assertEqual(done.stdout, "")
                self.assertIn("meow-git", done.stderr)
                self.assertIn(machine, done.stderr)
                self.assertIn("claude plugin install meow-core@meowpaw", done.stderr)


if __name__ == "__main__":
    unittest.main()
