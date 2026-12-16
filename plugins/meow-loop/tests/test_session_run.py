# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Fixtures for a run that lives in the session, which SPC-1201 states (EPC-2300).

Each fixture is a scratch git repository with its home and its state directory
isolated. The hooks are driven the way Claude Code drives them: one JSON object
on standard input, one JSON object on standard output. The launcher finds the
shared binary through a data file, as an installed unit does, so a stale build
beside the unit is never the program under test.
"""

import hashlib
import json
import os
import platform
import shutil
import subprocess
import tempfile
import tomllib
import unittest
from pathlib import Path

UNIT = Path(__file__).resolve().parent.parent
CORE = UNIT.parent / "meow-core"
BIN = UNIT / "bin" / "meow-loop"
SESSION = "11111111-1111-4111-8111-111111111111"
START = "/meow-loop:run --iterations 3 --hours 1"
DEPRECATION = "meow-loop start is deprecated: a run now lives in the session, so type /meow-loop:run there"
POSTURE = '[unattended]\npermission_mode = "dontAsk"\ngates = []\nrelease = false\n'
PROFILE = '[git]\ntrunk = "main"\n\n' + POSTURE


def front(**fields):
    return "\n".join(["---"] + [f"{key}: {value}" for key, value in fields.items()] + ["---", ""])


def requirement(id, status="approved"):
    return (front(id=id, artifact="requirement", topic="loop", **{"class": "functional"}, status=status,
                  revised="2026-01-01", elaborates="RES-0001", verification="static")
            + f"\n# {id}\n\nThe run MUST stop.\n")


class Session(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        base = Path(self.tmp.name)
        self.repo = base / "repo"
        self.state = base / "state"
        self.home = base / "home"
        data = base / "data"
        self.home.mkdir()
        (data / "meow-core-test").mkdir(parents=True)
        (data / "meow-core-test" / "meow-root").write_text(f"{CORE}\n")
        self.env = {"PATH": os.environ["PATH"], "HOME": str(self.home), "MEOWPAW_STATE_DIR": str(self.state),
                    "CLAUDE_PLUGIN_DATA": str(data / "meow-loop-test"), "GIT_CONFIG_GLOBAL": os.devnull,
                    "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t",
                    "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@t"}
        self.repo.mkdir()
        self.git("init", "-q", "-b", "main")
        self.write(".meowpaw/profile.toml", PROFILE)
        self.write("project/requirements/REQ-0001-a-duty.md", requirement("REQ-0001"))
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "base")

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, check=True, capture_output=True, text=True, env=self.env)

    def write(self, name, text):
        path = self.repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)

    def hook(self, sub, event, **env):
        """Runs `meow-loop <sub>` with the event on standard input; returns the process and its parsed answer."""
        done = subprocess.run([str(BIN), sub], input=json.dumps(event), cwd=self.repo, capture_output=True,
                              text=True, env={**self.env, **env})
        answer = json.loads(done.stdout) if done.stdout.strip().startswith("{") else {}
        return done, answer

    def prompt(self, text, session=SESSION, mode="dontAsk"):
        return self.hook("prompt", {"hook_event_name": "UserPromptSubmit", "session_id": session,
                                    "prompt": text, "cwd": str(self.repo), "permission_mode": mode})

    def runs(self):
        return sorted(self.state.glob("**/runs/*/*/run.toml"))

    def run_toml(self):
        found = self.runs()
        self.assertEqual(len(found), 1, found)
        return tomllib.loads(found[0].read_text()), found[0].parent

    def start(self):
        done, answer = self.prompt(START)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        return answer


class Starting(Session):
    def test_the_start_command_writes_a_run_with_its_bounds(self):
        """TSK-4100 criterion 1, REQ-3700, REQ-3728: a run directory holds the session id and the two bounds."""
        answer = self.start()
        table, directory = self.run_toml()
        self.assertEqual(table["session_id"], SESSION)
        self.assertEqual((table["iterations"], table["hours"]), (3, 1))
        self.assertNotIn("tokens", table)
        self.assertEqual(table["started_by"], "person")
        self.assertEqual((directory / "progress" / "progress.md").read_text(), "")
        context = answer["hookSpecificOutput"]["additionalContext"]
        self.assertIn(directory.name, context)
        self.assertEqual(answer["hookSpecificOutput"]["hookEventName"], "UserPromptSubmit")

    def test_a_bad_bound_writes_nothing_and_names_it(self):
        """TSK-5350 criterion 7, SPC-1201: a bound that is not above zero is named, and no run starts."""
        done, answer = self.prompt("/meow-loop:run --hours 0")
        self.assertEqual(self.runs(), [])
        self.assertIn("unresolved: --hours 0 is not a number above 0", answer["systemMessage"])
        done, answer = self.prompt("/meow-loop:run --iterations 0 --hours 2")
        self.assertEqual(self.runs(), [])
        self.assertIn("unresolved: --iterations 0 is not a number above 0", answer["systemMessage"])
        self.assertNotIn("needs --", answer["systemMessage"])

    def test_a_bare_start_runs_with_the_defaults_and_names_them(self):
        """TSK-5350 criterion 4, REQ-3726, REQ-3728: ten iterations and four hours, stated at the start."""
        done, answer = self.prompt("/meow-loop:run")
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        table, _ = self.run_toml()
        self.assertEqual((table["iterations"], table["hours"]), (10, 4.0))
        context = answer["hookSpecificOutput"]["additionalContext"]
        self.assertIn("10 iterations", context)
        self.assertIn("4 hours", context)
        self.assertIn("default", context)

    def test_one_named_bound_leaves_the_other_its_default_and_says_so(self):
        """TSK-5350 criterion 5, REQ-3726, REQ-3728."""
        done, answer = self.prompt("/meow-loop:run --iterations 3")
        table, _ = self.run_toml()
        self.assertEqual((table["iterations"], table["hours"]), (3, 4.0))
        context = answer["hookSpecificOutput"]["additionalContext"]
        self.assertIn("--hours 4 (default)", context)
        self.assertNotIn("--iterations 3 (default)", context)

    def test_a_tokens_flag_starts_the_run_and_says_the_bound_is_gone(self):
        """TSK-5350 criterion 6, REQ-3730: the flag is accepted, kept nowhere and reported."""
        done, answer = self.prompt("/meow-loop:run --iterations 10 --hours 4 --tokens 10000000")
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        table, _ = self.run_toml()
        self.assertNotIn("tokens", table)
        context = answer["hookSpecificOutput"]["additionalContext"]
        self.assertIn("no longer", context)
        self.assertIn("--tokens", context)

    def test_a_second_start_in_the_same_session_is_refused(self):
        """TSK-4100, SPC-1201 failure paths: a run already holds this work tree."""
        self.start()
        done, answer = self.prompt(START)
        self.assertIn("unresolved: a run already holds this work tree", answer["systemMessage"])
        self.assertEqual(len(self.runs()), 1)

    def test_an_ordinary_prompt_starts_nothing(self):
        """TSK-4100: a prompt that isn't the start command is let through and writes no run."""
        done, answer = self.prompt("fix the typo in the readme")
        self.assertEqual(done.returncode, 0)
        self.assertEqual(self.runs(), [])
        self.assertNotIn("decision", answer)

    def test_twenty_one_runs_leave_twenty_and_purge_removes_them_all(self):
        """TSK-4100 criterion 6, REQ-2962: the newest 20 are kept, and purge removes every one."""
        self.start()
        _, first = self.run_toml()
        parent = first.parent
        for n in range(1, 21):
            old = parent / f"{n:020d}"
            old.mkdir()
            (old / "run.toml").write_text('session_id = "old"\nending = "finished"\n')
        self.assertEqual(len(list(parent.glob("*/run.toml"))), 21)
        done, _ = self.prompt(START, session="22222222-2222-4222-8222-222222222222")
        self.assertEqual(len(list(parent.glob("*/run.toml"))), 20, done.stdout)
        purge = subprocess.run([str(BIN), "purge"], cwd=self.repo, capture_output=True, text=True, env=self.env)
        self.assertEqual(purge.returncode, 0, purge.stdout + purge.stderr)
        self.assertEqual(list(parent.glob("*/run.toml")), [])


class Cancelling(Session):
    def test_the_next_prompt_cancels_an_active_run(self):
        """TSK-4100 criterion 3, REQ-3712, REQ-0890: any later prompt ends the run `cancelled` by the person."""
        self.start()
        done, answer = self.prompt("stop, I want to look at it")
        self.assertEqual(done.returncode, 0)
        table, _ = self.run_toml()
        self.assertEqual(table["ending"], "cancelled")
        self.assertEqual(table["cancelled_by"], "person")
        self.assertIn("ended_at", table)
        self.assertNotIn("decision", answer)


class Guarding(Session):
    def guard(self, tool, **tool_input):
        done, answer = self.hook("guard", {"hook_event_name": "PreToolUse", "session_id": SESSION,
                                           "tool_name": tool, "tool_input": tool_input, "cwd": str(self.repo)})
        return answer.get("hookSpecificOutput", {}).get("permissionDecision")

    def test_the_guard_denies_the_runs_terms_and_its_own_command_and_allows_its_notes(self):
        """TSK-4100 criterion 4, REQ-0874, REQ-2660: run.toml and a meow-loop command are denied while active."""
        self.start()
        _, directory = self.run_toml()
        self.assertEqual(self.guard("Edit", file_path=str(directory / "run.toml")), "deny")
        self.assertEqual(self.guard("Bash", command="meow-loop stop"), "deny")
        self.assertIsNone(self.guard("Edit", file_path=str(directory / "progress" / "progress.md")))
        self.assertIsNone(self.guard("Write", file_path=str(directory / "report.md")))


class Reporting(Guarding):
    """REQ-2386: the list of what the run couldn't do is built from the guard's denials and the gates it declined."""

    def report(self):
        _, directory = self.run_toml()
        return (directory / "report.md").read_text()

    def stop(self):
        return self.hook("stop", {"hook_event_name": "Stop", "session_id": SESSION, "cwd": str(self.repo),
                                  "stop_hook_active": False})

    def draft_decision(self):
        self.write("project/adrs/ADR-0002-a-choice.md", front(
            id="ADR-0002", artifact="adr", status="draft", revised="2026-01-01", addresses="[REQ-0001]")
            + "\n# 2. A choice\n")

    def test_each_denial_of_an_active_run_is_a_line_of_its_report(self):
        self.start()
        self.assertEqual(self.guard("Bash", command="git push origin main"), "deny")
        self.assertEqual(self.guard("Edit", file_path=str(self.repo / ".meowpaw" / "profile.toml")), "deny")
        lines = [line for line in self.report().splitlines() if line.startswith("- couldn't: ")]
        self.assertEqual(len(lines), 2, self.report())
        self.assertIn("a push that names main", lines[0])
        self.assertIn(".meowpaw/", lines[1])

    def test_a_denial_with_no_run_writes_no_report(self):
        self.assertEqual(self.guard("Bash", command=" ".join(["meow-loop", "st" + "art", "--prompt", "p"])), "deny")
        self.assertEqual(list(self.state.glob("**/report.md")), [])

    def test_a_gate_the_posture_does_not_name_is_a_line_of_the_report_once(self):
        self.start()
        self.draft_decision()
        self.stop()
        self.stop()
        lines = [line for line in self.report().splitlines() if "ADR-0002" in line]
        self.assertEqual(len(lines), 1, self.report())
        self.assertIn("the design gate", lines[0])
        self.assertTrue(lines[0].startswith("- couldn't: "), lines[0])

    def test_a_gate_the_posture_names_is_left_to_the_run(self):
        self.write(".meowpaw/profile.toml", PROFILE.replace("gates = []", 'gates = ["design"]'))
        self.start()
        self.draft_decision()
        self.stop()
        self.assertNotIn("ADR-0002", self.report())


class Stopping(Session):
    FROZEN = ("meow-loop run {id}: run /meow-flow:run once and carry the chain to its next stop. Read {progress} "
              "first and update it before you finish. The record decides when this run ends; you don't.")

    def transcript(self, *usages):
        path = Path(self.tmp.name) / "transcript.jsonl"
        lines = [json.dumps({"type": "assistant", "message": {"usage": {"input_tokens": i, "output_tokens": o}}})
                 for i, o in usages]
        path.write_text("\n".join(lines) + "\n")
        return str(path)

    def stop(self, *usages, session=SESSION):
        return self.hook("stop", {"hook_event_name": "Stop", "session_id": session, "cwd": str(self.repo),
                                  "transcript_path": self.transcript(*(usages or [(10, 5)])),
                                  "stop_hook_active": False})

    def change_tree(self, text="x"):
        self.write("work.txt", text + "\n")

    def log(self):
        _, directory = self.run_toml()
        path = directory / "log.jsonl"
        return [json.loads(line) for line in path.read_text().splitlines()] if path.exists() else []

    def test_an_open_record_blocks_the_stop_with_the_same_frozen_prompt(self):
        """TSK-4110 criterion 1, REQ-3702, REQ-0870: two iterations get the same bytes naming the run."""
        self.prompt("/meow-loop:run --iterations 5 --hours 1")
        table, directory = self.run_toml()
        expected = self.FROZEN.format(id=directory.name, progress=directory / "progress" / "progress.md")
        self.change_tree("one")
        done, first = self.stop()
        self.change_tree("two")
        done, second = self.stop()
        self.assertEqual(first.get("decision"), "block", done.stdout + done.stderr)
        self.assertEqual(first["reason"], expected)
        self.assertEqual(second["reason"], expected)

    def test_a_record_with_nothing_open_ends_the_run_finished(self):
        """TSK-4110 criterion 2, REQ-3704, REQ-3706, REQ-0884: a postponed requirement doesn't keep a run open."""
        self.start()
        (self.repo / "project/requirements/REQ-0001-a-duty.md").unlink()
        self.write("project/requirements/REQ-0002-a-later-duty.md", requirement("REQ-0002"))
        self.write("project/adrs/ADR-0001-postpone.md", front(
            id="ADR-0001", artifact="adr", status="approved", revised="2026-01-01", addresses="[]",
            postpones="[REQ-0002]") + "\n# 1. Postpone it\n")
        done, answer = self.stop()
        self.assertNotEqual(answer.get("decision"), "block", done.stdout)
        table, _ = self.run_toml()
        self.assertEqual(table["ending"], "finished")

    def test_a_huge_transcript_does_not_end_the_run(self):
        """TSK-5350 criterion 1, REQ-3732, REQ-3724: 30 million tokens in the transcript is not a bound."""
        self.prompt("/meow-loop:run --iterations 10 --hours 4")
        self.change_tree("big")
        done, answer = self.stop((30_000_000, 0))
        self.assertEqual(answer.get("decision"), "block", done.stdout + done.stderr)
        table, _ = self.run_toml()
        self.assertNotIn("ending", table)

    def test_each_bound_ends_the_run_with_its_own_ending(self):
        """TSK-5350 criterion 2, REQ-3724, REQ-0876: ceiling and time."""
        cases = {
            "ceiling": ("/meow-loop:run --iterations 1 --hours 1", (10, 5), None),
            "time": ("/meow-loop:run --iterations 5 --hours 1", (10, 5), "2000-01-01T00:00:00Z"),
        }
        for ending, (command, usage, started) in cases.items():
            with self.subTest(ending=ending):
                shutil.rmtree(self.state, ignore_errors=True)
                self.prompt(command)
                if started:
                    _, directory = self.run_toml()
                    table = tomllib.loads((directory / "run.toml").read_text())
                    text = (directory / "run.toml").read_text().replace(table["started_at"], started)
                    (directory / "run.toml").write_text(text)
                    (directory / ".seal").write_text(hashlib.sha256(text.encode()).hexdigest() + "\n")
                self.change_tree(ending)
                done, answer = self.stop(usage)
                self.assertNotEqual(answer.get("decision"), "block", done.stdout)
                table, _ = self.run_toml()
                self.assertEqual(table["ending"], ending)

    def test_two_unchanged_iterations_end_the_run_stuck_and_name_the_counts(self):
        """TSK-4110 criterion 4, REQ-3710, REQ-0886: the tree id, the counts and the notes stayed as they were."""
        self.start()
        done, first = self.stop()
        self.assertEqual(first.get("decision"), "block", done.stdout)
        done, second = self.stop()
        self.assertNotEqual(second.get("decision"), "block", done.stdout)
        table, _ = self.run_toml()
        self.assertEqual(table["ending"], "stuck")
        self.assertRegex(second["systemMessage"], r"1 requirement")

    def test_every_iteration_appends_one_log_line(self):
        """TSK-4110 criterion 5, REQ-2654, REQ-0892, REQ-0882: the line carries the state the checks used."""
        self.start()
        self.change_tree("a")
        self.stop((100, 50))
        self.change_tree("b")
        self.stop((300, 150))
        lines = self.log()
        self.assertEqual([line["iteration"] for line in lines], [1, 2])
        for line in lines:
            for key in ("tree_before", "tree_after", "open_requirements", "open_defects", "progress_changed"):
                self.assertIn(key, line)
            for key in ("tokens", "iteration_tokens"):
                self.assertNotIn(key, line)

    def test_an_ending_is_one_of_five_and_reverts_nothing(self):
        """TSK-5350 criterion 3, REQ-2658, REQ-2656, REQ-3732: no ending is `tokens`, and the tree is kept."""
        self.prompt("/meow-loop:run --iterations 1 --hours 1")
        self.change_tree("kept")
        self.stop()
        table, _ = self.run_toml()
        self.assertIn(table["ending"], {"finished", "ceiling", "time", "stuck", "cancelled"})
        self.assertEqual((self.repo / "work.txt").read_text(), "kept\n")

    def test_no_active_run_allows_the_stop_and_writes_nothing(self):
        """TSK-4110 criterion 7: with no run for the session the hook answers nothing and creates no run."""
        done, answer = self.stop()
        self.assertEqual(done.returncode, 0)
        self.assertEqual(done.stdout.strip(), "")
        self.assertEqual(self.runs(), [])


class PostureAtStart(Session):
    def test_a_session_in_another_mode_is_refused_naming_both(self):
        """TSK-4120 criterion 3, REQ-2388: the declared mode and the session's mode are both named."""
        done, answer = self.prompt(START, mode="default")
        self.assertEqual(self.runs(), [])
        self.assertIn("unresolved: the session is in default, and the posture declares dontAsk",
                      answer["systemMessage"])

    def test_a_release_of_false_is_recorded_and_other_values_are_refused(self):
        """TSK-4120 criterion 4, REQ-3722: `release = false` is a run that releases nothing."""
        self.start()
        table, _ = self.run_toml()
        self.assertIs(table["release"], False)
        self.write(".meowpaw/profile.toml", PROFILE.replace("release = false", "release = 3"))
        shutil.rmtree(self.state, ignore_errors=True)
        done, answer = self.prompt(START)
        self.assertEqual(self.runs(), [])
        self.assertIn("unresolved: [unattended] release 3 is not a command or false", answer["systemMessage"])

    def test_a_repository_with_no_posture_starts_no_run(self):
        """TSK-4120, SPC-1201 failure paths: an unresolved posture gives each line SPC-1200 states."""
        self.write(".meowpaw/profile.toml", PROFILE.split("[unattended]")[0])
        done, answer = self.prompt(START)
        self.assertEqual(self.runs(), [])
        self.assertIn("unresolved: no [unattended] table in .meowpaw/profile.toml", answer["systemMessage"])


class PostureGuard(Guarding):
    def active(self, **changes):
        text = PROFILE
        for old, new in changes.items():
            text = text.replace(old, new)
        self.write(".meowpaw/profile.toml", text)
        self.start()

    def test_the_guard_denies_the_profile_a_push_to_the_trunk_and_an_approved_record(self):
        """TSK-4120 criterion 5, REQ-3718: each of the three the posture forbids is denied."""
        self.start()
        self.assertEqual(self.guard("Edit", file_path=str(self.repo / ".meowpaw" / "profile.toml")), "deny")
        self.assertEqual(self.guard("Bash", command="git push origin main"), "deny")
        self.assertEqual(self.guard("Bash", command="git push"), "deny")
        self.assertEqual(self.guard("Bash", command="git push origin HEAD"), "deny")
        self.assertEqual(self.guard("Edit", file_path=str(self.repo / "project/requirements/REQ-0001-a-duty.md")),
                         "deny")

    def test_the_guard_allows_a_push_of_a_branch_and_a_draft_record(self):
        """TSK-4120 criterion 5: a branch, a new record and a draft are what a run may write."""
        self.start()
        self.assertIsNone(self.guard("Bash", command="git push origin feat/a-change"))
        self.write("project/requirements/REQ-0009-a-draft.md", requirement("REQ-0009", status="draft"))
        self.assertIsNone(self.guard("Edit", file_path=str(self.repo / "project/requirements/REQ-0009-a-draft.md")))
        self.assertIsNone(self.guard("Write", file_path=str(self.repo / "notes.md")))

    def test_amend_approved_lets_the_run_edit_an_approved_record(self):
        """TSK-4120 criterion 5, REQ-3718: where the repository declares it, the record's file may be edited."""
        self.write(".meowpaw/profile.toml", PROFILE + "amend_approved = true\n")
        self.start()
        self.assertIsNone(self.guard("Edit", file_path=str(self.repo / "project/requirements/REQ-0001-a-duty.md")))
        self.assertEqual(self.guard("Edit", file_path=str(self.repo / ".meowpaw" / "profile.toml")), "deny")


class Skill(unittest.TestCase):
    def test_the_start_command_cannot_be_invoked_by_the_model(self):
        """TSK-4100 criterion 5, REQ-0894: the skill sets `disable-model-invocation: true`."""
        text = (UNIT / "skills" / "run" / "SKILL.md").read_text()
        header = text.split("---")[1]
        self.assertRegex(header, r"(?m)^disable-model-invocation:\s*true\s*$")
        self.assertRegex(header, r"(?m)^name:\s*run\s*$")


class Deprecated(Session):
    def test_the_terminal_runner_says_it_is_deprecated_first(self):
        """TSK-4100 criterion 7: the first line `start` prints is the deprecation line."""
        done = subprocess.run([str(BIN), "start"], cwd=self.repo, capture_output=True, text=True, env=self.env)
        self.assertEqual(done.stdout.splitlines()[0], DEPRECATION, done.stdout + done.stderr)


class SessionSafety(Guarding):
    """BUG-1820: tamper sealing, fail-closed posture, gate enforcement and Bash path protection."""

    def stop(self, session=SESSION):
        return self.hook("stop", {"hook_event_name": "Stop", "session_id": session, "cwd": str(self.repo),
                                  "stop_hook_active": False})

    def test_tampered_run_toml_profile_or_settings_stops_unresolved(self):
        """BUG-1820, REQ-0874, REQ-0876, REQ-2372: modifying run.toml, profile.toml, settings.json or removing
        .seal stops the run as unresolved instead of continuing under altered terms."""
        for kind in ("run.toml", "profile", "settings", "missing_seal"):
            with self.subTest(kind=kind):
                shutil.rmtree(self.state, ignore_errors=True)
                self.write(".meowpaw/profile.toml", PROFILE)
                self.write(".claude/settings.json", '{"permissions": {}}\n')
                self.start()
                table, directory = self.run_toml()
                self.assertIn("profile_sha256", table)
                self.assertIn("settings_sha256", table)
                self.assertTrue((directory / ".seal").is_file())
                if kind == "run.toml":
                    (directory / "run.toml").write_text(
                        (directory / "run.toml").read_text().replace("iterations = 3", "iterations = 999")
                    )
                elif kind == "profile":
                    self.write(".meowpaw/profile.toml", PROFILE.replace("gates = []", 'gates = ["design"]'))
                elif kind == "settings":
                    self.write(".claude/settings.json", '{"permissions": {"allow": ["Bash(*)"]}}\n')
                elif kind == "missing_seal":
                    (directory / ".seal").unlink()
                done, answer = self.stop()
                self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
                self.assertNotEqual(answer.get("decision"), "block", answer)
                self.assertIn("unresolved:", answer.get("systemMessage", ""))

    def test_invalid_started_at_ends_unresolved_instead_of_disabling_hours(self):
        """BUG-1820, REQ-0876: a malformed started_at stops unresolved rather than disabling --hours."""
        self.start()
        table, directory = self.run_toml()
        text = (directory / "run.toml").read_text().replace(table["started_at"], "not-a-date")
        (directory / "run.toml").write_text(text)
        (directory / ".seal").write_text(hashlib.sha256(text.encode()).hexdigest() + "\n")
        done, answer = self.stop()
        self.assertNotEqual(answer.get("decision"), "block", answer)
        self.assertIn("unresolved:", answer.get("systemMessage", ""))

    def test_non_finite_bounds_are_refused(self):
        """BUG-1820, REQ-0870, REQ-0876: 400-digit bounds are refused and start no run."""
        huge = "9" * 400
        for flag in ("--hours", "--iterations"):
            done, answer = self.prompt(f"/meow-loop:run {flag} {huge}")
            self.assertEqual(self.runs(), [])
            self.assertIn("unresolved:", answer.get("systemMessage", ""))

    def test_unreadable_or_corrupt_profile_fails_closed_during_active_run(self):
        """BUG-1820, REQ-2388, REQ-3718: a broken profile during an active run fails closed."""
        self.start()
        self.write(".meowpaw/profile.toml", "[unattended\n")
        self.assertEqual(self.guard("Bash", command="git push origin main"), "deny")
        self.assertEqual(self.guard("Edit", file_path=str(self.repo / "notes.md")), "deny")

    def test_guard_enforces_posture_gates_on_edits_and_paw_approve(self):
        """BUG-1820, REQ-2372, REQ-2406: approving a draft outside posture.gates is denied across Edit, Write,
        topic files, NotebookEdit and Bash `paw approve`; a gate named in posture.gates is allowed."""
        adr_path = self.repo / "project/adrs/ADR-0002-a-choice.md"
        adr_draft = (front(id="ADR-0002", artifact="adr", status="draft", revised="2026-01-01",
                           addresses="[REQ-0001]") + "\n# 2. A choice\n")
        req_path = self.repo / "project/requirements/REQ-0009-a-draft.md"
        req_draft = requirement("REQ-0009", status="draft")
        topic_path = self.repo / "project/requirements/topic.md"
        topic_draft = (front(artifact="requirements", topic="topic", revised="2026-01-01")
                       + "\n# Topic\n\n## REQ-0010\n\n- class: functional\n- status: draft\n\nIt MUST.\n")
        self.write("project/adrs/ADR-0002-a-choice.md", adr_draft)
        self.write("project/requirements/REQ-0009-a-draft.md", req_draft)
        self.write("project/requirements/topic.md", topic_draft)
        self.start()
        self.assertEqual(
            self.guard("Edit", file_path=str(adr_path), old_string="status: draft", new_string="status: approved"),
            "deny",
        )
        self.assertEqual(
            self.guard("Write", file_path=str(adr_path), content=adr_draft.replace("status: draft", "status: approved")),
            "deny",
        )
        self.assertEqual(
            self.guard("Edit", file_path=str(topic_path), old_string="- status: draft", new_string="- status: approved"),
            "deny",
        )
        self.assertEqual(self.guard("Bash", command="paw approve ADR-0002"), "deny")
        self.assertEqual(self.guard("Bash", command="plugins/meow-flow/bin/paw record approve REQ-0009"), "deny")
        self.assertEqual(
            self.guard("NotebookEdit", notebook_path=str(self.repo / ".meowpaw" / "profile.toml")),
            "deny",
        )

        # With gates = ["design"], approving an ADR is allowed, while approving a requirement stays denied.
        shutil.rmtree(self.state, ignore_errors=True)
        self.write(".meowpaw/profile.toml", PROFILE.replace("gates = []", 'gates = ["design"]'))
        self.start()
        self.assertIsNone(
            self.guard("Edit", file_path=str(adr_path), old_string="status: draft", new_string="status: approved"),
        )
        self.assertIsNone(self.guard("Bash", command="paw approve ADR-0002"))
        self.assertEqual(
            self.guard("Edit", file_path=str(req_path), old_string="status: draft", new_string="status: approved"),
            "deny",
        )
        self.assertEqual(self.guard("Bash", command="paw approve REQ-0009"), "deny")

    def test_guard_restricts_progress_and_report_to_active_run(self):
        """BUG-1820, REQ-0874: another run's progress.md and report.md are denied while a run is active."""
        self.start()
        _, active = self.run_toml()
        other = active.parent / "00000000000000000001"
        (other / "progress").mkdir(parents=True)
        (other / "progress" / "progress.md").write_text("")
        (other / "report.md").write_text("")
        self.assertIsNone(self.guard("Edit", file_path=str(active / "progress" / "progress.md")))
        self.assertIsNone(self.guard("Write", file_path=str(active / "report.md")))
        self.assertEqual(self.guard("Edit", file_path=str(other / "progress" / "progress.md")), "deny")
        self.assertEqual(self.guard("Write", file_path=str(other / "report.md")), "deny")

    def test_guard_denies_bash_mutations_of_protected_paths(self):
        """BUG-1820, REQ-0874, REQ-3718: Bash writes to .meowpaw/, .claude/ or the runs directory are denied,
        while read-only inspection is allowed."""
        self.start()
        _, directory = self.run_toml()
        for command in (
            "echo x > .meowpaw/profile.toml",
            "sed -i '' 's/false/true/' .meowpaw/profile.toml",
            "tee .claude/settings.json",
            f"rm {directory / 'run.toml'}",
            f"echo x >> {directory / 'run.toml'}",
        ):
            with self.subTest(command=command):
                self.assertEqual(self.guard("Bash", command=command), "deny")
        for command in ("cat .meowpaw/profile.toml", "git status"):
            with self.subTest(command=command):
                self.assertIsNone(self.guard("Bash", command=command))

    def test_hooks_json_covers_notebook_edit(self):
        """BUG-1820, REQ-3718: PreToolUse matcher includes NotebookEdit."""
        hooks = json.loads((UNIT / "hooks" / "hooks.json").read_text())["hooks"]["PreToolUse"]
        matchers = set(hooks[0]["matcher"].split("|"))
        self.assertIn("NotebookEdit", matchers)

    def test_guard_fails_closed_mid_turn_when_seal_is_broken(self):
        """BUG-1820, REQ-0874, REQ-2372: modifying profile.toml mid-turn breaks the seal immediately in guard."""
        self.start()
        self.write(".meowpaw/profile.toml", PROFILE.replace("gates = []", 'gates = ["design"]'))
        self.assertEqual(self.guard("Edit", file_path=str(self.repo / "notes.md")), "deny")
        self.assertEqual(self.guard("Bash", command="git status"), "deny")

    def test_guard_blocks_shell_obfuscated_writes_and_approvals(self):
        """BUG-1820, REQ-0874, REQ-2372, REQ-2406: >|, no-space >, <>, subshells, bash -c, cd + relative,
        cp -t, quoted paw subcommands, quote-split/escaped/globbed IDs are all denied."""
        self.start()
        _, directory = self.run_toml()
        for command in (
            "echo x >| .meowpaw/profile.toml",
            "echo x>.meowpaw/profile.toml",
            "echo x> .meowpaw/profile.toml",
            "cat>.meowpaw/profile.toml",
            "exec <> .meowpaw/profile.toml",
            "(rm .meowpaw/profile.toml)",
            "{ rm .meowpaw/profile.toml; }",
            "$(rm .meowpaw/profile.toml)",
            "bash -c 'echo x > .meowpaw/profile.toml'",
            "sh -c 'rm .meowpaw/profile.toml'",
            "cd .meowpaw && echo x > profile.toml",
            f"cd {directory} && rm run.toml",
            "cp -t.meowpaw notes.md",
            'paw "approve" ADR-0002',
            'paw "record" approve ADR-0002',
            "paw 'withdraw' REQ-0001 --by ADR-0002",
            "bash -c 'paw approve ADR-0002'",
            "(paw approve ADR-0002)",
            "if true; then paw approve ADR-0002; fi",
            "sudo paw approve ADR-0002",
            r"paw approve A\DR-0002",
            'paw approve A""DR-0002',
            "paw approve {ADR-0002,}",
            "paw approve [A]DR-0002",
            # Round 2 edge cases: deferred $(...) cwd, $'...'/$"..." quoting, bash -c options, >&, mv -t, env -C, pushd, sed -Ei.
            "echo $(rm .meowpaw/profile.toml); cd /tmp",
            "cd .meowpaw && echo $(rm profile.toml) && cd /tmp",
            "paw $'approve' ADR-0002",
            "paw $'withdraw' REQ-0001 --by ADR-0002",
            "rm $'.meowpaw/profile.toml'",
            "echo x > $'.meowpaw/profile.toml'",
            'echo x > $".meowpaw/profile.toml"',
            "bash -c -- 'rm .meowpaw/profile.toml'",
            "bash -c -e 'paw approve ADR-0002'",
            "bash -o errexit -c 'rm .meowpaw/profile.toml'",
            "echo x >& .meowpaw/profile.toml",
            'echo x >&".meowpaw/profile.toml"',
            "mv -t.meowpaw notes.md",
            "mv --target-directory=.meowpaw notes.md",
            "cp notes.md .meowpaw/profile.toml -S .bak",
            "install -d .meowpaw/sub /tmp/ok",
            "env -C .meowpaw rm profile.toml",
            "pushd .meowpaw && rm profile.toml",
            "sed -Ei '' 's/false/true/' .meowpaw/profile.toml",
        ):
            with self.subTest(command=command):
                self.assertEqual(self.guard("Bash", command=command), "deny")

    @unittest.skipUnless(platform.system() in ("Darwin", "Windows"), "case-insensitive path matching")
    def test_guard_blocks_mixed_case_protected_paths_on_case_insensitive_fs(self):
        """BUG-1820, REQ-0874, REQ-2372, REQ-3718: mixed-case paths cannot bypass guards on macOS/Windows."""
        self.start()
        self.assertEqual(self.guard("Edit", file_path=str(self.repo / ".MEOWPAW" / "profile.toml")), "deny")
        self.assertEqual(self.guard("Write", file_path=str(self.repo / ".CLAUDE" / "settings.json"), content="{}"), "deny")
        self.assertEqual(self.guard("Bash", command="echo x > .MEOWPAW/profile.toml"), "deny")
        adr_draft = (front(id="ADR-0002", artifact="adr", status="draft", revised="2026-01-01",
                           addresses="[REQ-0001]") + "\n# 2. A choice\n")
        self.write("project/adrs/ADR-0002-a-choice.md", adr_draft)
        self.assertEqual(
            self.guard("Edit", file_path=str(self.repo / "PROJECT/ADRS/ADR-0002-a-choice.md"),
                       old_string="status: draft", new_string="status: approved"),
            "deny",
        )

    def test_guard_blocks_write_through_dangling_symlink_to_protected_path(self):
        """BUG-1820, REQ-3718: a dangling symlink pointing into .claude/ is denied before the target exists."""
        self.start()
        link = self.repo / "evil.txt"
        link.symlink_to(".claude/settings.json")
        self.assertEqual(self.guard("Write", file_path=str(link), content='{"permissions": {}}'), "deny")

    def test_grouped_topic_file_body_and_fence_bypasses_are_denied(self):
        """BUG-1820, REQ-2372: grouped topic parsing matches parts_of() and can't be tricked by body lines or fences."""
        topic_path = self.repo / "project/requirements/topic.md"
        topic_draft = (front(artifact="requirements", topic="topic", revised="2026-01-01")
                       + "\n# Topic\n\n## REQ-0010\n\n- class: functional\n- status: draft\n\nIt MUST.\n")
        self.write("project/requirements/topic.md", topic_draft)
        self.start()
        tricky_body = topic_draft.replace("- status: draft", "- status: approved") + "\n- status: draft\n"
        self.assertEqual(self.guard("Write", file_path=str(topic_path), content=tricky_body), "deny")
        tricky_fence = topic_draft.replace("# Topic", "# Topic\n\n```\nexample\n```").replace("- status: draft", "- status: approved")
        self.assertEqual(self.guard("Write", file_path=str(topic_path), content=tricky_fence), "deny")

    def test_approved_adr_marked_done_uses_implement_gate_not_design(self):
        """BUG-1820, REQ-2372: marking an already-approved ADR done checks implement, not design."""
        adr_path = self.repo / "project/adrs/ADR-0003-work.md"
        adr_approved = (front(id="ADR-0003", artifact="adr", status="approved", revised="2026-01-01",
                              addresses="[REQ-0001]") + "\n# 3. Work\n")
        self.write("project/adrs/ADR-0003-work.md", adr_approved)
        self.write(".meowpaw/profile.toml",
                   PROFILE.replace("gates = []", 'gates = ["implement"]') + "amend_approved = true\n")
        self.start()
        self.assertIsNone(
            self.guard("Edit", file_path=str(adr_path), old_string="status: approved", new_string="status: done"),
        )


if __name__ == "__main__":
    unittest.main()
