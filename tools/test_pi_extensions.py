# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""The Pi extensions load a command's skill, start a loop run from the session, run the readers as cheap nested calls, and carry the style the plugin ships (BUG-1600, BUG-1610, BUG-1630, REQ-4618, REQ-3526)."""

import json
import os
import re
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FLOW = ROOT / "packages" / "meow-flow"
LOOP = ROOT / "packages" / "meow-loop"
PROSE = ROOT / "packages" / "meow-prose"
STYLE = ROOT / "plugins" / "meow-core" / "output-styles" / "meow.md"

FLOW_COMMANDS = [
    ("meow-flow:research", "method"),
    ("meow-flow:requirements", "method"),
    ("meow-flow:design", "method"),
    ("meow-flow:spec", "method"),
    ("meow-flow:implement", "method"),
    ("meow-flow:review", "method"),
    ("meow-flow:run", "run"),
    ("meow-flow:init", "init"),
    ("meow-flow:onboard", "onboard"),
    ("meow-flow:upgrade", "upgrade"),
    ("meow-flow:reset", "reset"),
]

NODE_CHECK = """
import { pickModels, responseText, answerWith } from "<file>";

const assert = (ok, why) => {
  if (!ok) {
    console.error("FAIL: " + why);
    process.exit(1);
  }
};

const openrouterClaude = { provider: "openrouter", id: "anthropic/claude-sonnet-5.5" };
const glm = { provider: "openrouter", id: "z-ai/glm-5.3-flash" };
const xiaomi = { provider: "xiaomi-token-plan-ams", id: "mimo-v2.5-pro" };

const preferred = pickModels([xiaomi, openrouterClaude, glm], xiaomi, "glm-5.3-flash");
assert(preferred[0] === glm, "the model MEOW_NESTED_MODEL names is not picked first: " + JSON.stringify(preferred));

const unpref = pickModels([xiaomi, openrouterClaude, glm], xiaomi);
assert(unpref[0] === openrouterClaude, "a Claude model is not picked first without a preference: " + JSON.stringify(unpref));

assert(responseText({ content: " route " }).ok && responseText({ content: " route " }).text === "route", "a string content yields its text");
assert(responseText({ content: [{ type: "text", text: "route" }] }).text === "route", "a block list yields its text");
assert(!responseText({ stopReason: "error", errorMessage: "boom" }).ok, "an error message fails the model");
assert(!responseText(undefined).ok, "a missing message fails");

const calls = [];
const result = await answerWith([xiaomi, glm], async (m) => {
  calls.push(m.id);
  if (m === xiaomi) throw new Error("content.some is not a function");
  return "findings follow";
});
assert(result.ok && result.text === "findings follow", "a failing model is skipped and the next answers");
assert(calls.join() === "mimo-v2.5-pro,z-ai/glm-5.3-flash", "the candidates run in the picked order: " + calls.join());

const none = await answerWith([xiaomi], async () => {
  throw new Error("content.some is not a function");
});
assert(!none.ok, "a catalogue where every model throws answers not ok");
assert(!none.reason.includes("meow-router:"), "stale meow-router prefix remains: " + none.reason);
assert(none.reason.includes("xiaomi-token-plan-ams/mimo-v2.5-pro"), "the failure names its provider and model: " + none.reason);
assert(none.reason.includes("content.some is not a function"), "the failure names the reason: " + none.reason);

// BUG-1830: regex metacharacters in preferred model must not throw, blank strings must fail, and fallbacks are capped.
const special = { provider: "openrouter", id: "vendor/model+v1(fast)" };
const pickedSpecial = pickModels([xiaomi, special], xiaomi, "model+v1(fast)");
assert(pickedSpecial[0] === special, "metacharacters in preferred must match literally");
assert(!responseText({ content: "   \\n  " }).ok, "whitespace-only string must fail");
const many = Array.from({ length: 20 }, (_, i) => ({ provider: "p", id: `m-${i}` }));
let tried = 0;
const capped = await answerWith(many, async () => {
  tried += 1;
  throw new Error("fail");
});
assert(!capped.ok && tried <= 6, "fallback attempts should be capped, tried " + tried);

console.log("NODE OK");
"""


class FlowCommands(unittest.TestCase):
    def setUp(self):
        self.text = (FLOW / "extensions" / "flow.ts").read_text(encoding="utf-8")

    def test_each_command_maps_to_a_skill_that_exists(self):
        """TSK-5440 criterion 2: the skill file each command names exists."""
        for name, skill in FLOW_COMMANDS:
            with self.subTest(command=name):
                self.assertIn(
                    f'"{name}"', self.text,
                    f"/{name} is not registered",
                )
                self.assertTrue(
                    (FLOW / "skills" / skill / "SKILL.md").is_file(),
                    f"/{name} maps to skills/{skill}/SKILL.md, which is missing",
                )

    def test_each_command_sends_its_skill_into_the_session(self):
        """TSK-5440 criterion 1, REQ-4122: no handler ends at a notification."""
        handler = re.search(
            r"handler: async \(args, ctx\) => \{(.*?)\n      \},",
            self.text,
            re.S,
        )
        self.assertIsNotNone(handler, "the commands share no handler")
        body = handler.group(1)
        self.assertIn("pi.sendUserMessage(", body, "the handler sends nothing into the session")
        self.assertIn("SKILL.md", body, "the handler names no skill file")
        self.assertNotIn("Load the skill /", body, "the handler still tells the person to load a skill")

    def test_no_router_remains(self):
        """ADR-2930: the route is the session's act, and no dispatch is registered."""
        self.assertNotIn("meow-router", self.text, "the router tool is still registered")
        self.assertNotIn("route a request", self.text, "the router's description remains")

    def test_the_researcher_drafts_from_passed_material(self):
        """TSK-5480 criterion 3, REQ-3526: the nested call prefers the cheap tier."""
        self.assertIn('name: "meow-research"', self.text, "no researcher tool is registered")
        self.assertIn("MEOW_NESTED_MODEL", self.text, "the nested call reads no preference")
        self.assertIn('"glm-5.3-flash"', self.text, "the cheap tier is not the default")
        self.assertIn("templates/research.md", self.text, "the call carries no record template")


class LoopRun(unittest.TestCase):
    def setUp(self):
        self.text = (LOOP / "extensions" / "loop.ts").read_text(encoding="utf-8")

    def test_the_start_command_is_registered_and_reaches_the_runner(self):
        """TSK-5450 criterion 1: /meow-loop:run starts a run through `prompt`."""
        self.assertIn('pi.registerCommand("meow-loop:run"', self.text, "no run command is registered")
        block = self.text[self.text.index('pi.registerCommand("meow-loop:run"'):]
        self.assertIn('["prompt"]', block, "the command runs no prompt subcommand")
        self.assertIn('"UserPromptSubmit"', block, "the command names no hook event")
        self.assertIn("session_id: sessionId(ctx)", block, "the command names no session id")
        self.assertIn("cwd: ctx.cwd", block, "the command names no working directory")
        self.assertIn("pi.sendUserMessage(answer.additionalContext)", block, "the start context reaches no session")

    def test_other_input_reaches_the_runner(self):
        """TSK-5450 criterion 2: the person's next prompt ends a run `cancelled`."""
        block = self.text[self.text.index('pi.on("input"'):]
        self.assertIn('["prompt"]', block, "other input reaches no subcommand")
        self.assertIn('event.source === "extension"', block, "the extension's own messages are not excluded")
        self.assertIn('{ action: "continue" }', block, "the input is not let through")

    def test_the_settle_boundary_carries_the_frozen_prompt(self):
        """TSK-5450 criterion 3: `stop` decides, and a block continues once."""
        block = self.text[self.text.index('pi.on("agent_before_settle"'):]
        self.assertIn('["stop"]', block, "the boundary runs no stop subcommand")
        self.assertIn('event.outcome === "aborted"', block, "an escaped turn is not left alone")
        self.assertIn('answer.decision === "block"', block, "the boundary reads no block decision")
        self.assertIn('"custom_message"', block, "the frozen prompt enters as no message")
        self.assertIn("continue: true", block, "the boundary continues nothing")


    def test_the_guard_names_the_session_so_a_denial_reaches_the_run(self):
        """REQ-2386: the guard's events carry the session and the directory, as the Claude Code hook's do."""
        block = self.text[self.text.index('pi.on("tool_call"'):self.text.index('pi.on("user_bash"')]
        self.assertEqual(block.count("session_id: sessionId(ctx)"), 2, block)
        self.assertEqual(block.count("cwd: ctx.cwd"), 2, block)


class ProseReview(unittest.TestCase):
    def setUp(self):
        self.text = (PROSE / "extensions" / "prose.ts").read_text(encoding="utf-8")

    def test_the_reviewer_is_registered_with_the_bundled_standard(self):
        """TSK-5470 criterion 2, REQ-4618: the nested call inlines the standard."""
        self.assertIn('name: "meow-prose-review"', self.text, "no review tool is registered")
        self.assertIn("skills/writing/SKILL.md", self.text, "the call carries no standard")
        self.assertIn("skills/writing/patterns/en.md", self.text, "the call carries no patterns")
        self.assertIn("prompts/reply-shape.md", self.text, "the call carries no reply shape")

    def test_the_reviewer_runs_on_the_cheap_tier(self):
        """TSK-5470 criterion 2: glm 5.3 flash, or what MEOW_NESTED_MODEL names."""
        self.assertIn("MEOW_NESTED_MODEL", self.text, "the nested call reads no preference")
        self.assertIn('"glm-5.3-flash"', self.text, "the cheap tier is not the default")

    def test_the_claude_agent_runs_on_the_haiku_tier(self):
        """TSK-5470 criterion 1: the agent's model names the haiku tier."""
        front = (ROOT / "plugins" / "meow-prose" / "agents" / "prose.md").read_text(encoding="utf-8")
        self.assertRegex(front, r"(?m)^model: haiku$", "the prose agent names no haiku tier")


class Researcher(unittest.TestCase):
    def test_the_claude_agent_reads_and_writes_nothing(self):
        """TSK-5480 criterion 1: haiku, and no write tool."""
        front = (ROOT / "plugins" / "meow-flow" / "agents" / "researcher.md").read_text(encoding="utf-8")
        self.assertRegex(front, r"(?m)^model: haiku$", "the researcher names no haiku tier")
        tools = re.search(r"^tools: (.+)$", front, re.M).group(1)
        for tool in ("Write", "Edit", "NotebookEdit", "Bash"):
            self.assertNotIn(tool, tools, f"the researcher holds {tool}")

    def test_the_step_dispatches_and_writes_back(self):
        """TSK-5480 criterion 2: the step states the dispatch and the write-back."""
        claude_step = (ROOT / "plugins" / "meow-flow" / "skills" / "method" / "steps" / "research.md").read_text(encoding="utf-8")
        pi_step = (ROOT / "packages" / "meow-flow" / "skills" / "method" / "steps" / "research.md").read_text(encoding="utf-8")
        self.assertIn("meow-flow:researcher", claude_step, "the Claude step dispatches no researcher")
        self.assertNotIn("meow-research", claude_step, "the Claude step leaks the Pi tool")
        self.assertIn("meow-research", pi_step, "the Pi step names no Pi tool")
        for label, step in (("Claude", claude_step), ("Pi", pi_step)):
            self.assertIn("paw template research", step, f"the {label} step writes from no template")
            self.assertIn("paw check", step, f"the {label} step runs no check")


class StyleParity(unittest.TestCase):
    def test_every_bundled_reply_shape_carries_the_style(self):
        """TSK-5490 criterion 1, REQ-4108: the copies equal the style, modulo the path phrase."""
        style = STYLE.read_text(encoding="utf-8")
        adapted = style.replace(
            "block, from\n  `${CLAUDE_PLUGIN_ROOT}/output-styles/meow.md`, as it stands",
            "block, as it stands",
        )
        self.assertIn("R11", adapted, "the style carries no secrets rule to carry")
        for copy in sorted(ROOT.glob("packages/*/prompts/reply-shape.md")):
            with self.subTest(copy=str(copy.relative_to(ROOT))):
                self.assertEqual(
                    copy.read_text(encoding="utf-8"), adapted,
                    f"{copy.name} has drifted from the style the plugin ships",
                )


class HookParity(unittest.TestCase):
    """REQ-4104, REQ-4130: each Claude Code hook has its Pi handler, and a package resolves nothing outside itself."""

    def extensions(self, unit):
        manifest = json.loads((ROOT / "packages" / unit / "package.json").read_text(encoding="utf-8"))
        return "".join((ROOT / "packages" / unit / path).read_text(encoding="utf-8")
                       for path in manifest["pi"]["extensions"])

    def test_the_revision_counter_advances_on_every_tool_result(self):
        """REQ-4104: `PostToolUse` and `PostToolUseFailure` map to `tool_result`, which runs `revision`."""
        text = self.extensions("meow-checks")
        self.assertIn('pi.on("tool_result"', text, "no tool_result handler is registered")
        self.assertIn('["revision"]', text, "the handler runs no revision subcommand")

    def test_the_pi_launcher_counts_nothing_and_blocks_nothing_with_no_binary(self):
        """REQ-4104: with no binary, `revision` says the revision wasn't counted and exits 0."""
        with tempfile.TemporaryDirectory() as tmp:
            launcher = Path(tmp) / "bin" / "meow-checks"
            launcher.parent.mkdir()
            launcher.write_text((ROOT / "packages" / "meow-checks" / "bin" / "meow-checks").read_text(encoding="utf-8"))
            done = subprocess.run(["sh", str(launcher), "revision"], input="{}", capture_output=True, text=True,
                                  env={"PATH": os.environ["PATH"], "HOME": tmp})
            self.assertEqual(done.returncode, 0, done.stderr)
            self.assertIn("not counted", done.stdout)

    def test_the_git_package_finds_the_scm_launcher_through_the_installed_package(self):
        """REQ-4130: no path climbs out of the package root to a sibling package."""
        text = self.extensions("meow-git")
        self.assertNotIn('"..", "..", "meow-scm"', text, "the extension climbs out of its package")
        self.assertIn('"@meowshed/meow-scm/package.json"', text, "the extension doesn't resolve the installed package")

    def test_the_governance_guard_reads_every_bash_call(self):
        """SPC-1300: the Claude Code hook hands every Bash call to the guard, so Pi skips none, `gh api` included."""
        text = self.extensions("meow-github")
        governance = text[text.index("async function governance"):text.index("async function irreversible")]
        self.assertIn('["governance-guard"]', governance)
        self.assertNotIn("return undefined;\n    }\n\n    const { stdout }", governance,
                         "the extension skips some calls before the guard reads them")
        self.assertNotRegex(governance, r"gh\\s\+\(\?:", "the extension skips some gh subcommands")


class ModelsModule(unittest.TestCase):
    def test_the_module_answers_across_providers_and_names_its_failure(self):
        """TSK-5470 criterion 3, BUG-1830: both bundled copies of models.mjs agree and pass node checks."""
        flow_models = (FLOW / "lib" / "models.mjs").read_text(encoding="utf-8")
        prose_models = (PROSE / "lib" / "models.mjs").read_text(encoding="utf-8")
        self.assertEqual(flow_models, prose_models, "flow and prose copies of models.mjs drifted")
        with tempfile.NamedTemporaryFile("w", suffix=".mjs", delete=False) as handle:
            handle.write(NODE_CHECK.replace("<file>", (PROSE / "lib" / "models.mjs").as_uri()))
            script = Path(handle.name)
        try:
            run = subprocess.run(
                ["node", "--input-type=module", "-e", f'await import({str(script.as_uri())!r})'],
                capture_output=True,
                text=True,
                timeout=60,
            )
        finally:
            script.unlink(missing_ok=True)
        self.assertEqual(run.returncode, 0, f"node reported: {run.stderr.strip() or run.stdout.strip()}")
        self.assertIn("NODE OK", run.stdout)


class PiSecurityAndWindows(unittest.TestCase):
    """BUG-1830: security, Claude/Pi parity and Windows compatibility across Pi packages."""

    def test_stale_core_judge_fragments_removed_and_prose_gate_exports_unit(self):
        """REQ-4130, REQ-4612: core carries no stale judge fragments and prose-gate sets MEOW_PROSE_GATE_UNIT."""
        self.assertFalse((ROOT / "packages" / "meow-core" / "fragments").exists())
        launcher = (ROOT / "packages" / "meow-prose-gate" / "bin" / "meow-prose-gate").read_text(encoding="utf-8")
        self.assertIn("MEOW_PROSE_GATE_UNIT", launcher)

    def test_loop_package_ships_layout_and_exports_unit_and_layout(self):
        """REQ-4130, REQ-4612: meow-loop carries lib/layout.toml and exports MEOW_LAYOUT and MEOW_LOOP_UNIT."""
        pi_layout = LOOP / "lib" / "layout.toml"
        claude_layout = ROOT / "plugins" / "meow-loop" / "lib" / "layout.toml"
        self.assertTrue(pi_layout.is_file(), "packages/meow-loop/lib/layout.toml is missing")
        self.assertEqual(pi_layout.read_text(encoding="utf-8"), claude_layout.read_text(encoding="utf-8"))
        launcher = (LOOP / "bin" / "meow-loop").read_text(encoding="utf-8")
        self.assertIn("MEOW_LAYOUT", launcher)
        self.assertIn("MEOW_LOOP_UNIT", launcher)

    def test_github_package_declares_skills_and_handles_deny_and_errors(self):
        """REQ-4100, REQ-4104, REQ-4106: meow-github declares pi.skills and blocks on deny or non-zero exit."""
        manifest = json.loads((ROOT / "packages" / "meow-github" / "package.json").read_text(encoding="utf-8"))
        self.assertIn("skills", manifest["pi"].get("skills", []))
        ext = (ROOT / "packages" / "meow-github" / "extensions" / "github.ts").read_text(encoding="utf-8")
        self.assertIn('=== "deny"', ext)
        self.assertIn("exitCode", ext)
        self.assertIn("JSON.parse", ext)
        self.assertIn("cwd: ctx.cwd", ext)

    def test_prose_gate_abstains_unless_exit_code_is_two_and_passes_cwd(self):
        """REQ-2714, REQ-4106: prose-gate blocks only on exitCode === 2 and passes cwd: ctx.cwd."""
        ext = (ROOT / "packages" / "meow-prose-gate" / "extensions" / "gate.ts").read_text(encoding="utf-8")
        self.assertIn("exitCode === 2", ext)
        self.assertIn("cwd: ctx.cwd", ext)

    def test_kernel_appends_path_rejects_unknown_arch_and_strips_front_matter(self):
        """REQ-4108, REQ-4112, REQ-4612: kernel appends paw dir, rejects unknown arch and strips front matter."""
        kernel = (ROOT / "packages" / "meow-core" / "extensions" / "kernel.ts").read_text(encoding="utf-8")
        self.assertIn("delimiter", kernel)
        self.assertNotIn("`${join(binDir, triple)}:${process.env.PATH", kernel)
        self.assertIn('"x64"', kernel)
        for path in (
            ROOT / "packages" / "meow-core" / "extensions" / "kernel.ts",
            FLOW / "extensions" / "flow.ts",
            PROSE / "extensions" / "prose.ts",
        ):
            text = path.read_text(encoding="utf-8")
            self.assertIn("stripFrontMatter", text, f"{path.relative_to(ROOT)} does not strip front matter")

    def test_loop_extension_normalises_edit_write_and_forwards_payload(self):
        """REQ-4104, REQ-4616: loop.ts normalises Edit/Write, translates oldText/newText/edits, uses JSON.parse and ctx.cwd."""
        ext = (LOOP / "extensions" / "loop.ts").read_text(encoding="utf-8")
        self.assertIn('"Edit"', ext)
        self.assertIn('"Write"', ext)
        self.assertIn("JSON.parse", ext)
        self.assertIn("cwd: ctx.cwd", ext)
        self.assertIn("oldText", ext)
        self.assertIn("old_string", ext)
        self.assertIn("Array.isArray(input.edits)", ext)

    def test_flow_injects_waiting_status_into_model_context(self):
        """REQ-4104: flow.ts injects waiting status into before_agent_start (including print mode) on exit 0."""
        ext = (FLOW / "extensions" / "flow.ts").read_text(encoding="utf-8")
        self.assertIn('pi.on("before_agent_start"', ext)
        self.assertIn("exitCode === 0", ext)
        self.assertIn("if (!waitingLoaded)", ext)
        self.assertIn("ctx.cwd", ext)
        self.assertIn("{ timeout, cwd, env }", ext)

    def test_flow_enforces_route_guard_on_input_and_tool_call(self):
        """BUG-1360, ADR-5010, REQ-0376: flow.ts forwards input and /meow-flow:* commands to route-prompt and tool_call to route-guard."""
        ext = (FLOW / "extensions" / "flow.ts").read_text(encoding="utf-8")
        self.assertIn('pi.on("input"', ext)
        self.assertIn('pi.on("tool_call"', ext)
        self.assertIn("route-prompt", ext)
        self.assertIn("route-guard", ext)
        self.assertIn("assistant_texts", ext)
        self.assertIn('event.source === "extension"', ext)
        cmd_section = ext.split("pi.registerCommand(", 1)[1]
        self.assertIn('["route-prompt"]', cmd_section)
        self.assertLess(cmd_section.index('["route-prompt"]'), cmd_section.index("pi.sendUserMessage("))

    def test_every_extension_uses_path_delimiter_and_supports_direct_binary(self):
        """REQ-4106, REQ-4132, REQ-4610, REQ-4612: no hardcoded ':' PATH join, Windows dedup, direct MEOWPAW_BINARY,
        Windows fail-open abstention and stdin error handling."""
        for ext_path in sorted(ROOT.glob("packages/*/extensions/*.ts")):
            text = ext_path.read_text(encoding="utf-8")
            with self.subTest(extension=str(ext_path.relative_to(ROOT))):
                self.assertNotIn(":${process.env.PATH", text, "hardcoded ':' PATH separator breaks Windows")
                if "process.env.PATH" in text:
                    self.assertIn("delimiter", text)
                    self.assertIn("toLowerCase()", text)
        for rel in (
            "packages/meow-github/extensions/github.ts",
            "packages/meow-prose-gate/extensions/gate.ts",
            "packages/meow-git/extensions/git.ts",
            "packages/meow-loop/extensions/loop.ts",
            "packages/meow-flow/extensions/flow.ts",
            "packages/meow-checks/extensions/revision.ts",
        ):
            text = (ROOT / rel).read_text(encoding="utf-8")
            with self.subTest(direct_binary=rel):
                self.assertIn("MEOWPAW_BINARY", text, f"{rel} should run MEOWPAW_BINARY directly when available")
                self.assertIn('!useNative && process.platform === "win32"', text)
                if "stdin?.end" in text:
                    self.assertIn('stdin?.on("error"', text)
        git_ext = (ROOT / "packages" / "meow-git" / "extensions" / "git.ts").read_text(encoding="utf-8")
        self.assertIn(r"/\bgit(?:\.exe)?\b/i", git_ext)
        self.assertIn('if (process.platform === "win32") return undefined;', git_ext)
        gate_ext = (ROOT / "packages" / "meow-prose-gate" / "extensions" / "gate.ts").read_text(encoding="utf-8")
        self.assertNotIn("PROSE_GATE_PATTERN", gate_ext)
        loop_ext = (LOOP / "extensions" / "loop.ts").read_text(encoding="utf-8")
        self.assertIn('code === "ENOENT"', loop_ext)
        self.assertIn("() => newNorm", loop_ext)
        self.assertIn("exitCode !== 0", loop_ext)

    def test_install_script_hardening(self):
        """REQ-4610, REQ-4612: install-meow.mjs uses fileURLToPath, env-passed PowerShell paths, HTTPS allowlist,
        redirect cap, timeout, arch validation and SHA-256 verification."""
        script = (ROOT / "packages" / "meow-core" / "install-meow.mjs").read_text(encoding="utf-8")
        self.assertIn("fileURLToPath", script)
        self.assertNotIn("new URL(import.meta.url).pathname", script)
        self.assertNotIn("-Path '${tmp}'", script)
        self.assertIn('"x64"', script)
        self.assertIn("createHash", script)
        self.assertIn("ALLOWED_HOSTS", script)
        self.assertIn("MAX_REDIRECTS", script)
        self.assertIn("timeout", script)


if __name__ == "__main__":
    unittest.main()