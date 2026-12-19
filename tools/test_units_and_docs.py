# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Regression tests for BUG-1880 (unit templates, skills, agents and requires)
and BUG-1890 (docs, llms.txt, vision.md and specification drift)."""

import re
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PLUGINS = ROOT / "plugins"
PACKAGES = ROOT / "packages"

PACK_SKILLS = [
    ("meow-csharp", "csharp"),
    ("meow-go", "go"),
    ("meow-godot", "godot"),
    ("meow-lua", "lua"),
    ("meow-markdown", "markdown"),
    ("meow-python", "python"),
    ("meow-rust", "rust"),
    ("meow-scheme", "scheme"),
    ("meow-starlark", "starlark"),
    ("meow-typescript", "typescript"),
    ("meow-mise", "mise"),
    ("meow-gotask", "gotask"),
]

LANG_PACKS = [
    ("meow-csharp", "csharp"),
    ("meow-go", "go"),
    ("meow-godot", "godot"),
    ("meow-lua", "lua"),
    ("meow-python", "python"),
    ("meow-rust", "rust"),
    ("meow-scheme", "scheme"),
    ("meow-starlark", "starlark"),
    ("meow-typescript", "typescript"),
]

KERNEL_PIN_UNITS = [
    "meow-csharp",
    "meow-git",
    "meow-github",
    "meow-go",
    "meow-godot",
    "meow-gotask",
    "meow-lua",
    "meow-markdown",
    "meow-mise",
    "meow-python",
    "meow-rust",
    "meow-scheme",
    "meow-starlark",
    "meow-typescript",
]


class Bug1880Units(unittest.TestCase):
    def test_layout_uses_stages_not_verbs_and_check_terms_checks_it(self):
        for rel in (
            "plugins/meow-flow/lib/layout.toml",
            "plugins/meow-loop/lib/layout.toml",
            "packages/meow-flow/lib/layout.toml",
            "packages/meow-loop/lib/layout.toml",
        ):
            text = (ROOT / rel).read_text(encoding="utf-8")
            self.assertNotIn('"Verbs"', text, rel)
            self.assertIn('"Stages"', text, rel)
        terms = (ROOT / "tools" / "check_terms.py").read_text(encoding="utf-8")
        self.assertNotIn("layout.toml", terms)

    def test_route_skill_cross_references_match_rules(self):
        for tree in (PLUGINS, PACKAGES):
            text = (tree / "meow-flow" / "skills" / "route" / "SKILL.md").read_text(encoding="utf-8")
            self.assertIn("words R6 names", text)
            self.assertIn("as R2, R3 and R4 say", text)
            self.assertIn("Proceed as R5 says", text)

    def test_pack_skills_declare_paths_and_reviewing_examples(self):
        for tree in (PLUGINS, PACKAGES):
            for unit, skill in PACK_SKILLS:
                path = tree / unit / "skills" / skill / "SKILL.md"
                front = path.read_text(encoding="utf-8").split("---", 2)[1]
                self.assertIn("paths:", front, str(path.relative_to(ROOT)))
            for unit, skill in LANG_PACKS:
                rev = tree / unit / "skills" / skill / "reviewing.md"
                text = rev.read_text(encoding="utf-8")
                self.assertIn("<example", text, str(rev.relative_to(ROOT)))
            md_skill = (tree / "meow-markdown" / "skills" / "markdown" / "SKILL.md").read_text(encoding="utf-8")
            self.assertIn("<steps", md_skill)

    def test_requires_pins_and_dead_keys(self):
        for unit in KERNEL_PIN_UNITS:
            data = tomllib.loads((PLUGINS / unit / "requires.toml").read_text(encoding="utf-8"))
            self.assertEqual("0.12", data.get("kernel"), unit)
        flow_req = (PLUGINS / "meow-flow" / "requires.toml").read_text(encoding="utf-8")
        self.assertNotIn("router_allowlist", flow_req)

    def test_host_and_repo_neutrality_in_plugins(self):
        self.assertNotIn("`sonnet`", (PLUGINS / "meow-prose" / "README.md").read_text(encoding="utf-8"))
        self.assertIn("`haiku`", (PLUGINS / "meow-prose" / "README.md").read_text(encoding="utf-8"))
        for unit in ("meow-checks", "meow-scm"):
            readme = (PLUGINS / unit / "README.md").read_text(encoding="utf-8")
            self.assertNotIn("What Pi does with", readme, unit)
        self.assertNotIn("TSK-0042", (PLUGINS / "meow-loop" / "README.md").read_text(encoding="utf-8"))
        self.assertNotIn("REQ-0190", (PLUGINS / "meow-flow" / "README.md").read_text(encoding="utf-8"))
        for tree in (PLUGINS, PACKAGES):
            gov = (tree / "meow-github" / "skills" / "governance" / "SKILL.md").read_text(encoding="utf-8")
            self.assertNotIn("mise run test-tools", gov)


class Bug1890DocsAndSpecs(unittest.TestCase):
    def test_readme_and_llms_list_all_shipped_units(self):
        units = sorted(p.name for p in PLUGINS.iterdir() if p.is_dir())
        self.assertEqual(25, len(units))
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        self.assertNotIn("## The proposed plugins", readme)
        llms = (ROOT / "llms.txt").read_text(encoding="utf-8")
        self.assertIn("docs/interface.md", llms)
        for unit in units:
            self.assertIn(unit, readme, f"README.md omits {unit}")
            self.assertIn(unit, llms, f"llms.txt omits {unit}")

    def test_no_broken_cost_headings_or_package_req_citations(self):
        for tree in (PLUGINS, PACKAGES):
            for readme in sorted(tree.glob("*/README.md")):
                text = readme.read_text(encoding="utf-8")
                for line in text.splitlines():
                    if line.startswith("## What it costs you"):
                        self.assertEqual("## What it costs you", line, str(readme.relative_to(ROOT)))
        for readme in sorted(PACKAGES.glob("*/README.md")):
            text = readme.read_text(encoding="utf-8")
            self.assertNotIn("(REQ-4612)", text, str(readme.relative_to(ROOT)))
            self.assertNotIn("(REQ-4126)", text, str(readme.relative_to(ROOT)))
        for unit in ("meow-code", "meow-prose"):
            text = (PACKAGES / unit / "README.md").read_text(encoding="utf-8")
            self.assertNotIn("carries the binary", text, unit)
        self.assertNotIn("mise run eval", (PLUGINS / "meow-core" / "README.md").read_text(encoding="utf-8"))

    def test_vision_and_specs_clean(self):
        vision = (ROOT / "project" / "vision.md").read_text(encoding="utf-8")
        for stale in ("BUG-1040", "ADR-2980", "ADR-2690", "ADR-2380", "ADR-2880", "ADR-3090"):
            self.assertNotIn(stale, vision)
        spc1300 = (ROOT / "project" / "specs" / "SPC-1300-the-pi-packages.md").read_text(encoding="utf-8")
        self.assertNotIn("### Not built yet", spc1300)
        for prefix in ("SPC-1000", "SPC-1010", "SPC-1040", "SPC-1070", "SPC-1090", "SPC-1201", "SPC-1240", "SPC-1300"):
            spec = next((ROOT / "project" / "specs").glob(f"{prefix}-*.md")).read_text(encoding="utf-8")
            m = re.search(r"### What crosses a trust boundary\n+(.*?)(?=\n### |\n## |\Z)", spec, re.S)
            self.assertIsNotNone(m, prefix)
            self.assertNotEqual("unanswered", m.group(1).strip().lower(), prefix)


class Adr5050ReviewGuidesCiteGuides(unittest.TestCase):
    """ADR-5050: each language pack's review guide names its official guides
    (REQ-2456), and meow-rust's states when `expect` is accepted (REQ-2514)."""

    GUIDES = {
        "meow-rust": ["Rust API Guidelines", "Rust Style Guide", "clippy"],
        "meow-go": ["Effective Go", "Go Code Review Comments"],
        "meow-typescript": ["TypeScript handbook", "strict-type-checked"],
        "meow-python": ["PEP 8", "PEP 484"],
        "meow-csharp": [".NET Framework Design Guidelines"],
        "meow-lua": ["reference manual", ":help lua-guide"],
        "meow-godot": ["GDScript style guide"],
        "meow-starlark": ["Starlark language specification"],
        "meow-scheme": ["R7RS"],
    }

    def test_each_guide_names_its_official_guides(self):
        for tree in (PLUGINS, PACKAGES, ROOT / "agy"):
            for unit, skill in LANG_PACKS:
                rev = tree / unit / "skills" / skill / "reviewing.md"
                text = " ".join(rev.read_text(encoding="utf-8").split())
                for name in self.GUIDES[unit]:
                    self.assertIn(name, text, str(rev.relative_to(ROOT)))

    def test_rust_guide_accepts_expect_in_main_and_after_a_check(self):
        for tree in (PLUGINS, PACKAGES, ROOT / "agy"):
            rev = tree / "meow-rust" / "skills" / "rust" / "reviewing.md"
            text = " ".join(rev.read_text(encoding="utf-8").split())
            self.assertIn("startup code of `main`", text)
            self.assertIn("follows a check establishing the invariant", text)


class Adr5070SkillsCiteGuides(unittest.TestCase):
    """ADR-5070: the writing skill, its document types and the commit skill
    name the guides they follow instead of restating them (REQ-4914)."""

    def text(self, tree, rel):
        return " ".join((tree / rel).read_text(encoding="utf-8").split())

    def test_writing_skill_names_its_guides(self):
        for tree in (PLUGINS, PACKAGES, ROOT / "agy"):
            text = self.text(tree, "meow-prose/skills/writing/SKILL.md")
            self.assertIn("plainlanguage.gov", text)
            self.assertIn("Write for a global audience", text)

    def test_document_types_name_their_guides(self):
        for tree in (PLUGINS, PACKAGES, ROOT / "agy"):
            for kind in ("tutorial", "how-to", "reference", "explanation"):
                self.assertIn("Diátaxis", self.text(tree, f"meow-prose/skills/writing/types/{kind}.md"), kind)
            self.assertIn("Keep a Changelog 1.1.0", self.text(tree, "meow-prose/skills/writing/types/changelog.md"))


class Bug1900PackRulesForbidWrites(unittest.TestCase):
    """BUG-1900: no pack rule allows a write its description and REQ-0082
    forbid."""

    FORMS = ("only when the person asks", "Write only flat ESLint", "Never edit a manifest as text")

    def test_no_pack_rule_allows_a_forbidden_write(self):
        for tree in (PLUGINS, PACKAGES, ROOT / "agy"):
            for skill in sorted(tree.glob("meow-*/skills/*/SKILL.md")):
                text = " ".join(skill.read_text(encoding="utf-8").split())
                for form in self.FORMS:
                    self.assertNotIn(form, text, skill)


class Adr5080RecordSkeletonsLeaveProse(unittest.TestCase):
    """ADR-5080: meow-prose carries no record skeleton, and meow-flow's spec
    template asks for unbuilt behaviour to be marked (REQ-4912, REQ-5516)."""

    def test_meow_prose_carries_no_record_skeleton(self):
        for tree in (PLUGINS, PACKAGES, ROOT / "agy"):
            self.assertFalse((tree / "meow-prose/skills/writing/types/record").exists(), tree)

    def test_the_spec_template_marks_what_is_not_built(self):
        for tree in (PLUGINS, PACKAGES, ROOT / "agy"):
            self.assertIn("Not built yet", (tree / "meow-flow/templates/spec.md").read_text(encoding="utf-8"), tree)


if __name__ == "__main__":
    unittest.main()
