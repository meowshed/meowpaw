# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""The `SessionStart` hook puts a pending gate in front of the model (TSK-4915, SPC-1240 "A pending gate").

The test reads the hook's command from `hooks.json` and runs it against a fixture record, so a change to the
declaration breaks it.
"""

import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

from test_record import Repository

UNIT = Path(__file__).resolve().parent.parent


def hook_commands(event):
    hooks = json.loads((UNIT / "hooks" / "hooks.json").read_text(encoding="utf-8"))["hooks"]
    return [
        (group.get("matcher"), h["command"].replace("${CLAUDE_PLUGIN_ROOT}", str(UNIT)))
        for group in hooks[event]
        for h in group["hooks"]
    ]


def session_start_command():
    commands = [cmd for _, cmd in hook_commands("SessionStart")]
    assert len(commands) == 1, commands
    return commands[0]


class SessionStart(unittest.TestCase):
    def run_hook(self, repository):
        return subprocess.run(session_start_command(), shell=True, cwd=repository.path, capture_output=True, text=True)

    def test_a_pending_gate_reaches_the_model_through_the_hooks_output(self):
        """TSK-4915 criterion 1, REQ-2730: the output names the decision and the gate it waits at."""
        repository = Repository()
        self.addCleanup(repository.tmp.cleanup)
        repository.edit("adrs/ADR-0001-a-choice.md", "status: approved", "status: draft")
        done = self.run_hook(repository)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn("ADR-0001 decision, at the design gate", done.stdout)

    def test_nothing_waiting_prints_nothing(self):
        """TSK-4915 criterion 2, REQ-2730: silence and exit 0."""
        repository = Repository()
        self.addCleanup(repository.tmp.cleanup)
        done = self.run_hook(repository)
        self.assertEqual((done.returncode, done.stdout), (0, ""), done.stderr)


class RouteGuard(unittest.TestCase):
    """BUG-1360, ADR-5010: UserPromptSubmit and PreToolUse enforce the route report."""

    def test_hooks_json_wires_route_prompt_and_route_guard(self):
        prompt_hooks = hook_commands("UserPromptSubmit")
        self.assertTrue(any("bin/paw route-prompt" in cmd for _, cmd in prompt_hooks), prompt_hooks)
        pre_hooks = hook_commands("PreToolUse")
        self.assertTrue(
            any(
                matcher == "Bash|Edit|Write|NotebookEdit" and "bin/paw route-guard" in cmd
                for matcher, cmd in pre_hooks
            ),
            pre_hooks,
        )

    def test_route_guard_denies_without_report_and_allows_after_report(self):
        prompt_cmd = [cmd for _, cmd in hook_commands("UserPromptSubmit") if "route-prompt" in cmd][0]
        guard_cmd = [cmd for _, cmd in hook_commands("PreToolUse") if "route-guard" in cmd][0]
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            transcript = root / "transcript.jsonl"
            transcript.write_text(
                json.dumps({"type": "user", "message": {"role": "user", "content": "fix a typo"}}) + "\n",
                encoding="utf-8",
            )
            env = {
                **os.environ,
                "MEOWPAW_STATE_DIR": str(root / "state"),
                "CLAUDE_PLUGIN_DATA": str(root / "data"),
            }
            env.pop("MEOW_LOOP_RUN", None)
            p = subprocess.run(
                prompt_cmd,
                shell=True,
                cwd=root,
                env=env,
                input=json.dumps({
                    "session_id": "s-hook",
                    "transcript_path": str(transcript),
                    "prompt": "fix a typo",
                    "cwd": str(root),
                }),
                capture_output=True,
                text=True,
            )
            self.assertEqual((p.returncode, p.stdout), (0, ""), p.stderr)

            g1 = subprocess.run(
                guard_cmd,
                shell=True,
                cwd=root,
                env=env,
                input=json.dumps({
                    "session_id": "s-hook",
                    "transcript_path": str(transcript),
                    "tool_name": "Edit",
                    "cwd": str(root),
                }),
                capture_output=True,
                text=True,
            )
            self.assertEqual(g1.returncode, 0, g1.stderr)
            decision = json.loads(g1.stdout)["hookSpecificOutput"]
            self.assertEqual(decision["permissionDecision"], "deny")

            with transcript.open("a", encoding="utf-8") as fh:
                fh.write(
                    json.dumps({
                        "type": "assistant",
                        "message": {
                            "role": "assistant",
                            "content": [{
                                "type": "text",
                                "text": (
                                    "size: none\nshape: new work\nreason: typo in README.md\n"
                                    "ambiguous: no\noverride words: route none, route reduced, route full\n"
                                ),
                            }],
                        },
                    })
                    + "\n"
                )
            g2 = subprocess.run(
                guard_cmd,
                shell=True,
                cwd=root,
                env=env,
                input=json.dumps({
                    "session_id": "s-hook",
                    "transcript_path": str(transcript),
                    "tool_name": "Edit",
                    "cwd": str(root),
                }),
                capture_output=True,
                text=True,
            )
            self.assertEqual((g2.returncode, g2.stdout), (0, ""), g2.stderr)


if __name__ == "__main__":
    unittest.main()
