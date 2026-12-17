// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Integration tests for requirement `tests:` links (ADR-5040, REQ-4304..REQ-4314).

#![cfg(feature = "record")]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("meow-req-tests-{tag}-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create temp dir");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_paw")
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn layout_path() -> PathBuf {
    repo_root().join("plugins/meow-flow/lib/layout.toml")
}

fn paw(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(bin())
        .arg("record")
        .args(args)
        .current_dir(dir)
        .env("MEOW_LAYOUT", layout_path())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .expect("run paw");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .status()
        .expect("run git");
    assert!(status.success(), "git {args:?} failed");
}

fn scaffold_repo(dir: &Path, reqs_md: &str, spec_states: &str) {
    std::fs::create_dir_all(dir.join(".meowpaw")).unwrap();
    std::fs::write(
        dir.join(".meowpaw/profile.toml"),
        "[record]\nroot = \"project\"\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("project/requirements")).unwrap();
    std::fs::create_dir_all(dir.join("project/specs")).unwrap();
    std::fs::create_dir_all(dir.join("tests/fixtures")).unwrap();
    std::fs::write(
        dir.join("tests/suite.txt"),
        "case_alpha verifies requirement one\ncase_beta verifies requirement two\ncase_it's_ok handles apostrophes\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("tests/a - b.txt"),
        "case_spaced verifies spacing\n",
    )
    .unwrap();
    std::fs::write(dir.join("tests/binary.bin"), [0xff_u8, 0xfe, 0x00, 0x80]).unwrap();
    std::fs::write(dir.join("tests/fixtures/sample.txt"), "fixture\n").unwrap();
    std::fs::write(dir.join("project/requirements/core.md"), reqs_md).unwrap();
    std::fs::write(
        dir.join("project/specs/SPC-0001-core.md"),
        format!(
            "---\nid: SPC-0001\nartifact: spec\nstatus: live\nrevised: 2026-12-17\nstates: [{spec_states}]\n---\n\n# Core\n\n## Scope\n\nCore.\n\n## Boundary\n\nBoundary.\n\n## Behaviour\n\nBehaviour.\n\n## Failure paths\n\nFailures.\n"
        ),
    )
    .unwrap();
}

#[test]
fn valid_tests_links_pass_check_relations_and_stands_alone() {
    // REQ-4304, REQ-4306
    let tmp = TempDir::new("valid");
    let reqs = "\
---
artifact: requirements
topic: core
revised: 2026-12-17
---

# Core

## REQ-0001

- class: functional
- status: draft
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-0001
- tests: [tests/suite.txt#case_alpha, tests/fixtures, tests/suite.txt]

The parser MUST accept valid inputs.

## REQ-0002

- class: functional
- status: approved
- revised: 2026-12-17
- verification: static
- elaborates: SPC-0001
- tests: tests/suite.txt#case_beta

The checker MUST report missing inputs.

## REQ-0003

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-0001
- tests: # block list with inline comments and quoted dash path
  - tests/suite.txt#case_it's_ok # proves apostrophe handling
  - \"tests/a - b.txt#case_spaced\" # preserves space-dash-space inside quotes

The parser MUST support block lists with comments and quoted paths.

## REQ-0004

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-0001
- tests: [
    tests/suite.txt#case_alpha, # trailing comment on flow line
    tests/fixtures,
  ]

The parser MUST support wrapped flow lists with trailing commas.
";
    scaffold_repo(tmp.path(), reqs, "REQ-0002, REQ-0003, REQ-0004");
    let (code, stdout, stderr) = paw(tmp.path(), &["check"]);
    assert_eq!(
        code, 0,
        "expected clean paw check;\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(stdout.contains("relations: 0 findings"), "{stdout}");
    assert!(stdout.contains("rules: 0 findings"), "{stdout}");
}

#[test]
fn invalid_tests_links_fail_check() {
    // REQ-4306
    let cases = [
        ("empty-list", "behavioural", "[]", "empty"),
        (
            "judgement-with-tests",
            "judgement",
            "[tests/suite.txt]",
            "judgement",
        ),
        (
            "missing-path",
            "behavioural",
            "[tests/does-not-exist.txt]",
            "does not exist",
        ),
        (
            "missing-symbol",
            "behavioural",
            "[tests/suite.txt#nonexistent_case]",
            "nonexistent_case",
        ),
        (
            "symbol-on-dir",
            "behavioural",
            "[tests/fixtures#case_alpha]",
            "not a file",
        ),
        (
            "empty-symbol",
            "behavioural",
            "[tests/suite.txt#]",
            "invalid test name",
        ),
        (
            "double-hash-symbol",
            "behavioural",
            "[tests/suite.txt##]",
            "invalid test name",
        ),
        (
            "extra-hash-symbol",
            "behavioural",
            "[tests/suite.txt#case_alpha#extra]",
            "invalid test name",
        ),
        (
            "curdir-interior",
            "behavioural",
            "[tests/./suite.txt]",
            "relative",
        ),
        ("curdir-dot", "behavioural", "[.]", "relative"),
        ("curdir-dot-slash", "behavioural", "[./]", "relative"),
        (
            "curdir-prefix",
            "behavioural",
            "[./tests/suite.txt]",
            "relative",
        ),
        (
            "backslash-path",
            "behavioural",
            r"[tests\suite.txt]",
            "relative",
        ),
        (
            "windows-drive",
            "behavioural",
            "[C:/tests/suite.txt]",
            "relative",
        ),
        (
            "path-traversal",
            "behavioural",
            "[../outside.txt]",
            "relative",
        ),
        ("absolute-path", "behavioural", "[/etc/hosts]", "relative"),
        (
            "non-utf8-target",
            "behavioural",
            "[tests/binary.bin#case_alpha]",
            "utf-8",
        ),
        ("leading-comment-only", "behavioural", "# todo", "empty"),
        (
            "block-comment-drops-nothing",
            "behavioural",
            "\n  - tests/suite.txt#case_alpha # proves alpha\n  - tests/does-not-exist.txt",
            "does not exist",
        ),
        (
            "unterminated-quote-scalar",
            "behavioural",
            "\"tests/suite.txt",
            "unterminated quote",
        ),
        (
            "missing-comma-in-flow",
            "behavioural",
            "[\"tests/suite.txt\" \"tests/fixtures\"]",
            "expected `,` or `]`",
        ),
        (
            "trailing-tokens-after-flow",
            "behavioural",
            "[tests/suite.txt], [tests/fixtures]",
            "unexpected text after `]`",
        ),
        (
            "empty-slot-in-flow",
            "behavioural",
            "[tests/suite.txt, , tests/fixtures]",
            "empty entry",
        ),
        (
            "leading-comma-in-flow",
            "behavioural",
            "[, tests/suite.txt]",
            "empty entry",
        ),
    ];

    for (name, verification, tests_val, needle) in cases {
        let tmp = TempDir::new(name);
        let verifier_line = if verification == "judgement" {
            "- verifier: person\n"
        } else {
            ""
        };
        let reqs = format!(
            "\
---
artifact: requirements
topic: core
revised: 2026-12-17
---

# Core

## REQ-0001

- class: functional
- status: approved
- revised: 2026-12-17
- verification: {verification}
{verifier_line}- elaborates: SPC-0001
- tests: {tests_val}

The tool MUST reject broken test references.
"
        );
        scaffold_repo(tmp.path(), &reqs, "REQ-0001");
        let (code, stdout, stderr) = paw(tmp.path(), &["check", "rules"]);
        assert_eq!(
            code, 1,
            "case {name}: expected finding;\nstdout:\n{stdout}\nstderr:\n{stderr}"
        );
        assert!(
            stdout.to_ascii_lowercase().contains(needle),
            "case {name}: expected {needle:?} in:\n{stdout}"
        );
    }

    #[cfg(unix)]
    {
        let tmp = TempDir::new("symlink-escape");
        let outside = TempDir::new("outside-target");
        let secret = outside.path().join("outside.txt");
        std::fs::write(&secret, "case_escape\n").unwrap();
        let reqs = "\
---
artifact: requirements
topic: core
revised: 2026-12-17
---

# Core

## REQ-0001

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-0001
- tests: [tests/escape.txt#case_escape]

The tool MUST reject symlinks escaping the repository root.
";
        scaffold_repo(tmp.path(), reqs, "REQ-0001");
        std::os::unix::fs::symlink(&secret, tmp.path().join("tests/escape.txt")).unwrap();
        let (code, stdout, _) = paw(tmp.path(), &["check", "rules"]);
        assert_eq!(code, 1, "symlink escape must fail:\n{stdout}");
        assert!(stdout.contains("escapes the repository root"), "{stdout}");
    }
}

#[test]
fn frozen_allows_only_tests_and_revised_changes_on_approved_req() {
    // REQ-4308
    let tmp = TempDir::new("frozen");
    let initial = "\
---
artifact: requirements
topic: core
revised: 2026-12-16
---

# Core

## REQ-0001

- class: functional
- status: approved
- revised: 2026-12-16
- verification: behavioural
- elaborates: SPC-0001

The tool MUST preserve approved obligations.
";
    scaffold_repo(tmp.path(), initial, "REQ-0001");
    git(tmp.path(), &["init", "-b", "main"]);
    git(tmp.path(), &["config", "user.name", "Test User"]);
    git(tmp.path(), &["config", "user.email", "test@example.com"]);
    git(tmp.path(), &["add", "."]);
    git(tmp.path(), &["commit", "-m", "chore: init"]);

    // 1. Adding tests + bumping revised passes frozen.
    let added = "\
---
artifact: requirements
topic: core
revised: 2026-12-17
---

# Core

## REQ-0001

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-0001
- tests: [tests/suite.txt#case_alpha]

The tool MUST preserve approved obligations.
";
    std::fs::write(tmp.path().join("project/requirements/core.md"), added).unwrap();
    let (code, stdout, stderr) = paw(tmp.path(), &["check", "frozen", "--base", "HEAD"]);
    assert_eq!(
        code, 0,
        "adding tests + revised should pass frozen;\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );

    // 2. Updating tests to another valid value (including multi-line wrap) passes frozen.
    let updated = added.replace(
        "- tests: [tests/suite.txt#case_alpha]",
        "- tests: [\n    tests/suite.txt#case_beta,\n  ]",
    );
    std::fs::write(tmp.path().join("project/requirements/core.md"), &updated).unwrap();
    let (code, stdout, stderr) = paw(tmp.path(), &["check", "frozen", "--base", "HEAD"]);
    assert_eq!(
        code, 0,
        "updating and wrapping tests should pass frozen;\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );

    // 3. Removing tests from an approved requirement that carried tests passes frozen.
    git(tmp.path(), &["add", "project/requirements/core.md"]);
    git(tmp.path(), &["commit", "-m", "spec: link tests"]);
    std::fs::write(tmp.path().join("project/requirements/core.md"), initial).unwrap();
    let (code, stdout, stderr) = paw(tmp.path(), &["check", "frozen", "--base", "HEAD"]);
    assert_eq!(
        code, 0,
        "removing tests should pass frozen;\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );

    // 4. Changing revised ALONE without changing tests MUST fail frozen.
    let revised_only = updated.replace("revised: 2026-12-17", "revised: 2026-12-18");
    std::fs::write(
        tmp.path().join("project/requirements/core.md"),
        revised_only,
    )
    .unwrap();
    let (code, stdout, _) = paw(tmp.path(), &["check", "frozen", "--base", "HEAD"]);
    assert_eq!(
        code, 1,
        "changing revised alone must fail frozen;\nstdout:\n{stdout}"
    );

    // 5. Tampering with statement or another field alongside a tests edit MUST fail frozen.
    let tampered = updated.replace("case_beta", "case_alpha").replace(
        "The tool MUST preserve approved obligations.",
        "The tool MUST change approved obligations.",
    );
    std::fs::write(tmp.path().join("project/requirements/core.md"), tampered).unwrap();
    let (code, stdout, _) = paw(tmp.path(), &["check", "frozen", "--base", "HEAD"]);
    assert_eq!(
        code, 1,
        "tampering with statement alongside tests must still fail frozen;\nstdout:\n{stdout}"
    );
    assert!(stdout.contains("REQ-0001"), "{stdout}");

    let tampered_field = updated
        .replace("case_beta", "case_alpha")
        .replace("- verification: behavioural", "- verification: static");
    std::fs::write(
        tmp.path().join("project/requirements/core.md"),
        tampered_field,
    )
    .unwrap();
    let (code, stdout, _) = paw(tmp.path(), &["check", "frozen", "--base", "HEAD"]);
    assert_eq!(
        code, 1,
        "tampering with verification alongside tests must fail frozen;\nstdout:\n{stdout}"
    );

    // 6. Changing tests on an approved non-requirement (a done ADR) MUST fail frozen.
    std::fs::write(tmp.path().join("project/requirements/core.md"), &updated).unwrap();
    std::fs::create_dir_all(tmp.path().join("project/adrs")).unwrap();
    let adr = "\
---
id: ADR-0001
artifact: adr
status: done
revised: 2026-12-17
addresses: [REQ-0001]
---

# Decision

## Context

Context.

## Decision

Decision.

## Consequences

Consequences.
";
    std::fs::write(tmp.path().join("project/adrs/ADR-0001-decision.md"), adr).unwrap();
    git(tmp.path(), &["add", "."]);
    git(tmp.path(), &["commit", "-m", "spec: add done adr"]);
    let adr_with_tests = adr.replace(
        "addresses: [REQ-0001]",
        "addresses: [REQ-0001]\ntests: [tests/suite.txt]",
    );
    std::fs::write(
        tmp.path().join("project/adrs/ADR-0001-decision.md"),
        adr_with_tests,
    )
    .unwrap();
    let (code, stdout, _) = paw(tmp.path(), &["check", "frozen", "--base", "HEAD"]);
    assert_eq!(
        code, 1,
        "adding tests to a done ADR must fail frozen;\nstdout:\n{stdout}"
    );
    assert!(stdout.contains("ADR-0001"), "{stdout}");
}

#[test]
fn show_and_status_display_linked_tests_and_counts() {
    // REQ-4310
    let tmp = TempDir::new("display");
    let reqs = "\
---
artifact: requirements
topic: core
revised: 2026-12-17
---

# Core

## REQ-0001

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-0001
- tests: [tests/suite.txt#case_alpha, tests/fixtures]

The first behaviour MUST hold.

## REQ-0002

- class: functional
- status: approved
- revised: 2026-12-17
- verification: static
- elaborates: SPC-0001

The second behaviour MUST hold.

## REQ-0003

- class: functional
- status: approved
- revised: 2026-12-17
- verification: judgement
- verifier: person
- elaborates: SPC-0001

The third behaviour MUST remain clear to a reviewer.
";
    scaffold_repo(tmp.path(), reqs, "REQ-0001, REQ-0002, REQ-0003");

    let (code, stdout, stderr) = paw(tmp.path(), &["show", "REQ-0001"]);
    assert_eq!(code, 0, "stderr={stderr}");
    assert!(
        stdout.contains("Tests\n  tests/suite.txt#case_alpha\n  tests/fixtures\n"),
        "expected Tests section in paw show:\n{stdout}"
    );

    let (code, stdout, stderr) = paw(tmp.path(), &["show", "REQ-0002"]);
    assert_eq!(code, 0, "stderr={stderr}");
    assert!(
        !stdout.contains("\nTests\n"),
        "expected no Tests section when tests is absent:\n{stdout}"
    );

    let (code, stdout, stderr) = paw(tmp.path(), &["status"]);
    assert_eq!(code, 0, "stderr={stderr}");
    assert!(
        stdout.contains("tests linked: 1 of 2 closed requirements (1 without linked tests)"),
        "expected linked test counts in paw status:\n{stdout}"
    );
}

#[test]
fn layout_template_and_skills_declare_tests_field_neutrally() {
    // REQ-4304, REQ-4314
    let root = repo_root();
    let layout = std::fs::read_to_string(root.join("plugins/meow-flow/lib/layout.toml")).unwrap();
    assert!(
        layout.contains("tests-exist"),
        "layout.toml missing tests-exist rule"
    );
    assert!(
        layout.contains("\"tests\""),
        "layout.toml missing tests in optional_fields"
    );
    assert!(
        layout.contains("checked-at ="),
        "layout.toml must keep checked-at retired"
    );

    let tpl =
        std::fs::read_to_string(root.join("plugins/meow-flow/templates/requirement.md")).unwrap();
    assert!(
        tpl.contains("tests:"),
        "requirement template should document tests:"
    );

    let impl_skill =
        std::fs::read_to_string(root.join("plugins/meow-flow/skills/method/steps/implement.md"))
            .unwrap();
    assert!(
        impl_skill.contains("tests"),
        "implement skill should instruct recording tests links"
    );

    let rev_skill =
        std::fs::read_to_string(root.join("plugins/meow-flow/skills/method/steps/review.md"))
            .unwrap();
    assert!(
        rev_skill.contains("`tests`"),
        "review skill should instruct verifying requirement `tests` links"
    );
}
