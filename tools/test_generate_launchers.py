# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""A unit's launcher and Pi extension equal what its generator writes (TSK-5683, REQ-4624)."""

import json
import os
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import generate_launchers as gen  # noqa: E402

ROOT = gen.ROOT


class Generated(unittest.TestCase):
    def scratch(self):
        """A scratch root holding what the generator writes."""
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        for path, text in gen.expected(root).items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
            if path.parent.name == "bin":
                path.chmod(0o755)
        return root

    def test_committed_files_equal_the_generator(self):
        """TSK-5683 criterion 1, REQ-4624: no committed launcher or extension differs from what is written."""
        self.assertEqual([], [str(p.relative_to(ROOT)) for p in gen.differing()])

    def test_an_edited_launcher_is_named(self):
        """TSK-5683 criterion 1, REQ-4624: the check names the unit whose launcher was edited and no other."""
        root = self.scratch()
        edited = root / "plugins" / "meow-go" / "bin" / "meow-go"
        edited.write_text(edited.read_text(encoding="utf-8") + "# hand-written\n", encoding="utf-8")
        self.assertEqual([edited], gen.differing(root))

    def test_an_edited_extension_is_named(self):
        """TSK-5683 criterion 1, REQ-4624: the check names a Pi extension that was edited."""
        root = self.scratch()
        edited = root / "packages" / "meow-lua" / "extensions" / "bin.ts"
        edited.write_text("// edited\n", encoding="utf-8")
        self.assertEqual([edited], gen.differing(root))

    def test_a_missing_file_is_named(self):
        """TSK-5683 criterion 1, REQ-4624: a launcher that was deleted differs."""
        root = self.scratch()
        gone = root / "packages" / "meow-scm" / "bin" / "meow-scm"
        gone.unlink()
        self.assertEqual([gone], gen.differing(root))

    def test_every_launcher_and_launcher_only_extension_is_declared(self):
        """TSK-5683 criterion 1, REQ-4624: a hand-written launcher no fact table declares cannot hide."""
        written = set(gen.expected())
        found = set()
        for tree in ("plugins", "packages", "agy"):
            for launcher in (ROOT / tree).glob("*/bin/*"):
                if launcher.is_file():
                    found.add(launcher)
        found |= set((ROOT / "packages").glob("*/extensions/bin.ts"))
        self.assertEqual([], sorted(str(p.relative_to(ROOT)) for p in found - written))

    def test_the_launcher_of_one_unit_is_unchanged_by_the_template(self):
        """TSK-5683 criterion 4, REQ-4624: the generated launcher of meow-go keeps the guard a missing binary hits."""
        text = gen.expected()[ROOT / "plugins" / "meow-go" / "bin" / "meow-go"]
        self.assertIn('exec "$binary" go "$@"', text)
        self.assertIn("status | bind | check | toolchain)", text)


class CheckoutBuild(unittest.TestCase):
    """BUG-1700: a launcher in a checkout runs that checkout's build, so nothing has to pin the data directory."""

    def fake_paw(self, directory, says):
        target = subprocess.run(["uname", "-m"], capture_output=True, text=True).stdout.strip().replace("arm64", "aarch64")
        system = {"Darwin": "apple-darwin", "Linux": "unknown-linux-musl"}[os.uname().sysname]
        binary = directory / "bin" / f"{target}-{system}" / "paw"
        binary.parent.mkdir(parents=True)
        binary.write_text(f"#!/bin/sh\necho {says}\n", encoding="utf-8")
        binary.chmod(0o755)

    def test_the_build_beside_the_launcher_wins_over_an_installed_core(self):
        """REQ-2928: with a release installed, a launcher in a checkout still measures the checkout."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            launcher = root / "plugins" / "meow-git" / "bin" / "meow-git"
            launcher.parent.mkdir(parents=True)
            launcher.write_text(gen.expected()[ROOT / "plugins" / "meow-git" / "bin" / "meow-git"], encoding="utf-8")
            self.fake_paw(root / "plugins" / "meow-core", "checkout")
            self.fake_paw(root / "installed", "installed")
            core_data = root / "data" / "meow-core-meowpaw"
            core_data.mkdir(parents=True)
            (core_data / "meow-root").write_text(str(root / "installed"), encoding="utf-8")
            env = {**os.environ, "CLAUDE_PLUGIN_DATA": str(root / "data" / "meow-git-meowpaw"), "HOME": tmp}
            done = subprocess.run(["sh", str(launcher), "commit-guard"], capture_output=True, text=True, env=env, cwd=root)
        self.assertEqual("checkout\n", done.stdout, done.stderr)

    def test_the_repository_sets_no_data_directory_for_every_process(self):
        """REQ-4504: a pin under `[env]` reaches a mise-activated shell and hides the installed core's data directory."""
        config = tomllib.loads((ROOT / "mise.toml").read_text(encoding="utf-8"))
        self.assertNotIn("CLAUDE_PLUGIN_DATA", config.get("env", {}))


class Denial(unittest.TestCase):
    """TSK-5700, REQ-5200, ADR-3080: the unresolved-binary message names the cause."""

    def scratch_launcher(self, unit="meow-git"):
        """A scratch copy of `unit`'s generated launcher, with a sibling meow-core whose
        `bin/` the caller populates, and a `meow-root` pointer to it."""
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        launcher = root / "plugins" / unit / "bin" / unit
        launcher.parent.mkdir(parents=True)
        launcher.write_text(gen.expected()[ROOT / "plugins" / unit / "bin" / unit], encoding="utf-8")
        launcher.chmod(0o755)
        core_root = root / "plugins" / "meow-core"
        core_root.mkdir(parents=True)
        core_data = root / "data" / "meow-core-meowpaw"
        core_data.mkdir(parents=True)
        (core_data / "meow-root").write_text(str(core_root), encoding="utf-8")
        return root, launcher, core_root

    def run_launcher(self, root, launcher, *args):
        data = root / "data" / f"{launcher.parent.parent.name}-meowpaw"
        env = {**os.environ, "CLAUDE_PLUGIN_DATA": str(data), "HOME": str(root)}
        return subprocess.run(["sh", str(launcher), *args], capture_output=True, text=True, env=env, cwd=root)

    def test_meow_core_with_no_target_at_all_names_the_github_cause_and_the_address(self):
        """TSK-5700 criterion 1: meow-core's own bin/ carries no <cpu>-<system>/ directory for any platform."""
        root, launcher, core_root = self.scratch_launcher()
        done = self.run_launcher(root, launcher, "commit-guard")
        self.assertEqual(done.returncode, 2, done.stdout + done.stderr)
        self.assertIn("a marketplace added with source github ships none", done.stderr)
        self.assertIn("meow.retran.me", done.stderr)
        self.assertNotIn("claude plugin install meow-core@meowpaw", done.stderr)

    def test_meow_core_with_another_target_names_the_install_command_unchanged(self):
        """TSK-5700 criterion 2: meow-core's bin/ carries another platform's target, not this machine's."""
        root, launcher, core_root = self.scratch_launcher()
        (core_root / "bin" / "x86_64-pc-windows-msvc").mkdir(parents=True)
        done = self.run_launcher(root, launcher, "commit-guard")
        self.assertEqual(done.returncode, 2, done.stdout + done.stderr)
        self.assertIn("claude plugin install meow-core@meowpaw", done.stderr)
        self.assertNotIn("meow.retran.me", done.stderr)

    def test_no_meow_core_installed_at_all_names_the_install_command_unchanged(self):
        """TSK-5700 criterion 2: no meow-root pointer at all reads as meow-core simply not installed."""
        root, launcher, core_root = self.scratch_launcher()
        (root / "data" / "meow-core-meowpaw" / "meow-root").unlink()
        done = self.run_launcher(root, launcher, "commit-guard")
        self.assertEqual(done.returncode, 2, done.stdout + done.stderr)
        self.assertIn("claude plugin install meow-core@meowpaw", done.stderr)
        self.assertNotIn("meow.retran.me", done.stderr)


class Unresolved(unittest.TestCase):
    """BUG-1710, REQ-4506: with no binary, a meow-github command reports itself unresolved and not as misused."""

    def test_each_command_exits_3_naming_the_core_unit(self):
        for tree, reason in (("plugins", "install meow-core"), ("packages", "install @meowshed/meow-core")):
            for command in ("project", "sync", "upgrade", "retire", "protections"):
                with self.subTest(tree=tree, command=command), tempfile.TemporaryDirectory() as tmp:
                    launcher = Path(tmp) / "meow-github"
                    launcher.write_text(gen.expected()[ROOT / tree / "meow-github" / "bin" / "meow-github"], encoding="utf-8")
                    env = {**os.environ, "CLAUDE_PLUGIN_DATA": f"{tmp}/data/unit", "HOME": tmp}
                    env.pop("MEOWPAW_BINARY", None)
                    done = subprocess.run(["sh", str(launcher), command, "--check"], capture_output=True, text=True, env=env)
                    self.assertEqual(3, done.returncode, done.stdout + done.stderr)
                    self.assertIn(f"meow-github {command}: unresolved", done.stdout)
                    self.assertIn(reason, done.stdout)


class UnresolvedChecks(unittest.TestCase):
    """BUG-1720, REQ-4506: with no binary, a meow-checks command reports itself unresolved and not as misused."""

    def test_each_command_exits_3_naming_the_core_unit(self):
        for tree, reason in (("plugins", "install meow-core"), ("packages", "install @meowshed/meow-core")):
            for command in ("evidence", "state", "tree", "local", "doctor"):
                with self.subTest(tree=tree, command=command), tempfile.TemporaryDirectory() as tmp:
                    launcher = Path(tmp) / "meow-checks"
                    launcher.write_text(gen.expected()[ROOT / tree / "meow-checks" / "bin" / "meow-checks"], encoding="utf-8")
                    env = {**os.environ, "CLAUDE_PLUGIN_DATA": f"{tmp}/data/unit", "HOME": tmp}
                    env.pop("MEOWPAW_BINARY", None)
                    done = subprocess.run(["sh", str(launcher), command], capture_output=True, text=True, env=env)
                    self.assertEqual(3, done.returncode, done.stdout + done.stderr)
                    self.assertIn(f"meow-checks {command}: unresolved", done.stdout)
                    self.assertIn(reason, done.stdout)


class Bug1850LaunchersAndBuildUnits(unittest.TestCase):
    """BUG-1850: generator permissions/CLI, Pi binary ordering & fallbacks, JSON escaping and build-units."""

    def test_non_executable_launcher_is_flagged_by_differing(self):
        """BUG-1850, REQ-4624, REQ-1186: --check catches launchers that lost executable permissions."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for path, text in gen.expected(root).items():
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
                if path.parent.name == "bin":
                    path.chmod(0o755)
            target = root / "plugins" / "meow-go" / "bin" / "meow-go"
            target.chmod(0o644)
            self.assertEqual([target], gen.differing(root))

    def test_unknown_cli_flag_exits_2(self):
        """BUG-1850, REQ-4624: generate_launchers.py rejects unknown flags instead of silently writing."""
        done = subprocess.run([sys.executable, str(ROOT / "tools" / "generate_launchers.py"), "--chec"], capture_output=True, text=True)
        self.assertEqual(2, done.returncode, done.stdout + done.stderr)

    def test_pi_launcher_checks_meowpaw_binary_before_uname_and_supports_sibling_core(self):
        """BUG-1850, REQ-4612, REQ-4510: Pi launchers exec MEOWPAW_BINARY before calling uname and fall back to sibling meow-core."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            launcher = root / "packages" / "meow-scm" / "bin" / "meow-scm"
            launcher.parent.mkdir(parents=True)
            launcher.write_text(gen.expected()[ROOT / "packages" / "meow-scm" / "bin" / "meow-scm"], encoding="utf-8")
            launcher.chmod(0o755)
            fake = root / "fake-paw"
            fake.write_text('#!/bin/sh\necho "ran-env:$*"\n', encoding="utf-8")
            fake.chmod(0o755)
            stubs = root / "stubs"
            stubs.mkdir()
            calls = root / "uname-calls"
            real = subprocess.run(["which", "uname"], capture_output=True, text=True).stdout.strip()
            stub = stubs / "uname"
            stub.write_text(f'#!/bin/sh\necho x >>"{calls}"\nexec {real} "$@"\n', encoding="utf-8")
            stub.chmod(0o755)
            env = {"PATH": f"{stubs}:{os.environ['PATH']}", "MEOWPAW_BINARY": str(fake)}
            done = subprocess.run([str(launcher), "convention"], capture_output=True, text=True, env=env)
            self.assertEqual(0, done.returncode, done.stderr)
            self.assertIn("ran-env:scm convention", done.stdout)
            self.assertFalse(calls.exists(), "Pi launcher ran uname before checking MEOWPAW_BINARY")

            # Without MEOWPAW_BINARY, sibling packages/meow-core/bin/<target>/paw is used.
            system = {"Darwin": "apple-darwin", "Linux": "unknown-linux-musl"}[os.uname().sysname]
            cpu = {"arm64": "aarch64", "aarch64": "aarch64", "x86_64": "x86_64"}[os.uname().machine]
            sibling = root / "packages" / "meow-core" / "bin" / f"{cpu}-{system}" / "paw"
            sibling.parent.mkdir(parents=True)
            sibling.write_text('#!/bin/sh\necho "ran-sibling:$*"\n', encoding="utf-8")
            sibling.chmod(0o755)
            env2 = {"PATH": os.environ["PATH"]}
            done2 = subprocess.run([str(launcher), "convention"], capture_output=True, text=True, env=env2)
            self.assertEqual(0, done2.returncode, done2.stderr)
            self.assertIn("ran-sibling:scm convention", done2.stdout)

    def test_pi_paw_preserves_caller_meow_layout(self):
        """BUG-1850, REQ-4612: packages/meow-flow/bin/paw preserves a caller-supplied MEOW_LAYOUT."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            launcher = root / "packages" / "meow-flow" / "bin" / "paw"
            launcher.parent.mkdir(parents=True)
            launcher.write_text(gen.expected()[ROOT / "packages" / "meow-flow" / "bin" / "paw"], encoding="utf-8")
            launcher.chmod(0o755)
            fake = root / "fake-paw"
            fake.write_text('#!/bin/sh\necho "$MEOW_LAYOUT"\n', encoding="utf-8")
            fake.chmod(0o755)
            env = {**os.environ, "MEOWPAW_BINARY": str(fake), "MEOW_LAYOUT": "/custom/layout.toml"}
            done = subprocess.run([str(launcher), "status"], capture_output=True, text=True, env=env)
            self.assertEqual(0, done.returncode, done.stderr)
            self.assertEqual("/custom/layout.toml", done.stdout.strip())

    def test_missing_fallback_arms_and_pi_reason(self):
        """BUG-1850, REQ-4506, REQ-1426: every declared subcommand has a matching fallback arm and Pi names @meowshed/meow-core."""
        cases = [
            ("plugins", "meow-godot", "meow-godot", ["toolchain"], 3, "unresolved"),
            ("packages", "meow-godot", "meow-godot", ["toolchain"], 3, "install @meowshed/meow-core"),
            ("plugins", "meow-markdown", "meow-markdown", ["diagrams"], 3, "unresolved"),
            ("packages", "meow-markdown", "meow-markdown", ["diagrams"], 3, "install @meowshed/meow-core"),
            ("plugins", "meow-python", "meow-python", ["toolchain"], 3, "unresolved"),
            ("plugins", "meow-typescript", "meow-typescript", ["toolchain"], 3, "unresolved"),
            ("packages", "meow-loop", "meow-loop", ["prompt"], 0, ""),
            ("packages", "meow-loop", "meow-loop", ["stop"], 0, ""),
            ("packages", "meow-loop", "meow-loop", ["purge"], 3, "unresolved"),
            ("plugins", "meow-git", "meow-git", ["restack"], 3, "unresolved"),
            ("packages", "meow-git", "meow-git", ["restack"], 3, "unresolved"),
            ("packages", "meow-author", "meow-author", ["cost"], 2, "usage:"),
            ("packages", "meow-flow", "paw", ["status"], 3, "install @meowshed/meow-core"),
            ("plugins", "meow-flow", "paw", ["route-guard"], 2, "claude plugin install meow-core@meowpaw"),
            ("plugins", "meow-flow", "paw", ["route-prompt"], 0, ""),
            ("packages", "meow-flow", "paw", ["route-guard"], 0, ""),
            ("packages", "meow-flow", "paw", ["route-prompt"], 0, ""),
            ("packages", "meow-git", "meow-git", ["commit-guard"], 0, "install @meowshed/meow-core"),
        ]
        for tree, unit, name, args, code, needle in cases:
            with self.subTest(tree=tree, unit=unit, args=args), tempfile.TemporaryDirectory() as tmp:
                launcher = Path(tmp) / name
                launcher.write_text(gen.expected()[ROOT / tree / unit / "bin" / name], encoding="utf-8")
                env = {**os.environ, "CLAUDE_PLUGIN_DATA": f"{tmp}/data/unit", "HOME": tmp}
                env.pop("MEOWPAW_BINARY", None)
                done = subprocess.run(["sh", str(launcher), *args], input="", capture_output=True, text=True, env=env)
                self.assertEqual(code, done.returncode, f"{tree}/{unit} {args}: {done.stdout}{done.stderr}")
                if needle:
                    self.assertIn(needle, done.stdout + done.stderr)

    def test_meow_checks_json_fallback_escapes_special_characters(self):
        """BUG-1850, REQ-4506: meow-checks status --json escapes quotes and backslashes in $reason."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            launcher = root / "meow-checks"
            launcher.write_text(gen.expected()[ROOT / "plugins" / "meow-checks" / "bin" / "meow-checks"], encoding="utf-8")
            stubs = root / "stubs"
            stubs.mkdir()
            uname = stubs / "uname"
            uname.write_text('#!/bin/sh\nprintf \'Weird "OS"\\\\Name\\n\'\n', encoding="utf-8")
            uname.chmod(0o755)
            env = {**os.environ, "PATH": f"{stubs}:{os.environ['PATH']}", "CLAUDE_PLUGIN_DATA": f"{tmp}/data/unit", "HOME": tmp}
            done = subprocess.run(["sh", str(launcher), "status", "--json"], capture_output=True, text=True, env=env)
            self.assertEqual(0, done.returncode, done.stderr)
            parsed = json.loads(done.stdout)
            self.assertIn('Weird "OS"\\Name', parsed["error"])

    def test_build_units_linux_musl_target_and_native_windows(self):
        """BUG-1850, REQ-4142, REQ-4610: build-units passes --target on Linux musl when installed, clears empty args on fallback, avoids cargo-xwin on native Windows, and removes stale meow."""
        src = (ROOT / "crates" / "meow" / "build-units").read_text(encoding="utf-8")
        for case_name, uname_s, uname_m, musl_installed, arg, want_cmd, want_rel in (
            ("linux-musl", "Linux", "x86_64", True, None, "cargo build", "x86_64-unknown-linux-musl/release/paw"),
            ("linux-fallback-empty-arg", "Linux", "x86_64", False, "", "cargo build", "release/paw"),
            ("native-windows", "MINGW64_NT-10.0", "x86_64", False, None, "cargo build", "release/paw.exe"),
        ):
            with self.subTest(case=case_name), tempfile.TemporaryDirectory() as tmp:
                repo = Path(tmp)
                script = repo / "crates" / "meow" / "build-units"
                script.parent.mkdir(parents=True)
                script.write_text(src, encoding="utf-8")
                script.chmod(0o755)
                stubs = repo / "stubs"
                stubs.mkdir()
                log = repo / "cargo.log"
                uname = stubs / "uname"
                uname.write_text(
                    f'#!/bin/sh\nif [ "$1" = "-m" ]; then echo "{uname_m}"; else echo "{uname_s}"; fi\n',
                    encoding="utf-8",
                )
                uname.chmod(0o755)
                rustup = stubs / "rustup"
                rustup.write_text(
                    '#!/bin/sh\necho "x86_64-unknown-linux-musl"\n' if musl_installed else '#!/bin/sh\nexit 0\n',
                    encoding="utf-8",
                )
                rustup.chmod(0o755)
                cargo = stubs / "cargo"
                cargo.write_text(
                    f'#!/bin/sh\nfor a in "$@"; do [ -n "$a" ] || {{ echo "empty arg" >&2; exit 99; }}; done\n'
                    f'printf "cargo %s\\n" "$*" >>"{log}"\n'
                    f'out="{repo}/target/full/{want_rel}"\n'
                    'mkdir -p "$(dirname "$out")"\n'
                    'printf "bin" >"$out"\n',
                    encoding="utf-8",
                )
                cargo.chmod(0o755)
                # Seed an obsolete meow binary to prove build-units removes it.
                exe = ".exe" if "MINGW" in uname_s else ""
                triple = f"{uname_m}-{'pc-windows-msvc' if exe else 'unknown-linux-musl'}"
                stale = repo / "plugins" / "meow-core" / "bin" / triple / f"meow{exe}"
                stale.parent.mkdir(parents=True)
                stale.write_text("old", encoding="utf-8")
                argv = ["sh", str(script)] if arg is None else ["sh", str(script), arg]
                done = subprocess.run(argv, capture_output=True, text=True, env={"PATH": f"{stubs}:{os.environ['PATH']}"})
                self.assertEqual(0, done.returncode, done.stdout + done.stderr)
                recorded = log.read_text(encoding="utf-8")
                self.assertIn(want_cmd, recorded)
                self.assertNotIn("cargo xwin", recorded)
                if musl_installed:
                    self.assertIn(f"--target {triple}", recorded)
                self.assertFalse(stale.exists(), "stale meow binary was not removed")
                self.assertTrue((stale.parent / f"paw{exe}").is_file())


if __name__ == "__main__":
    unittest.main()
