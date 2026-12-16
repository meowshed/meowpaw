// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Regression tests for BUG-1840: core `paw` path traversal, record parsing,
//! frozen-record rename bypass, rules, profile, interface, verbs, ledger, and
//! dash defects.

#![cfg(all(
    feature = "record",
    feature = "verbs",
    feature = "interface",
    feature = "dash"
))]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::SeqCst);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "meow-bug1840-{name}-{}-{stamp}-{n}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).unwrap();
        Dir(path)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, text).unwrap();
}

fn layout() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/meow-flow/lib/layout.toml")
}

fn paw(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_paw"))
        .args(args)
        .current_dir(dir)
        .env("MEOW_LAYOUT", layout())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap()
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?} failed: {out:?}");
}

fn said(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn base_repo(name: &str, profile: &str) -> Dir {
    let dir = Dir::new(name);
    git(&dir.0, &["init", "-q", "--template="]);
    write(
        &dir.0,
        ".meowpaw/profile.toml",
        &format!("[record]\nroot = \"project\"\n\n{profile}"),
    );
    let root = dir.0.join("project");
    write(
        &root,
        "vision.md",
        "---\nid: vision\nartifact: vision\nstatus: live\nrevised: 2026-01-01\n---\n\n# Vision\n\n## Who it is for\n\nUsers.\n\n## Quality goals\n\nFast.\n\n## What it will not do\n\nNothing.\n\n## Risks\n\nNone.\n",
    );
    write(
        &root,
        "README.md",
        "---\nid: index\nartifact: index\nstatus: live\nrevised: 2026-01-01\n---\n\n# Index\n\n- SPC-0001\n",
    );
    write(
        &root,
        "specs/SPC-0001-part.md",
        "---\nid: SPC-0001\nartifact: spec\nstatus: live\nrevised: 2026-01-01\nstates: [REQ-0001]\n---\n\n# Part\n\n## Scope\n\nS.\n\n## Boundary\n\nB.\n\n## Behaviour\n\nB.\n\n## Failure paths\n\nF.\n",
    );
    write(
        &root,
        "research/README.md",
        "---\nid: index\nartifact: index\nstatus: live\nrevised: 2026-01-01\n---\n\n# Research\n\n- RES-0001\n",
    );
    write(
        &root,
        "research/RES-0001-study.md",
        "---\nid: RES-0001\nartifact: research\nstatus: approved\nrevised: 2026-01-01\n---\n\n# Study\n\n## Summary\n\nSummary.\n\n## Method\n\nM.\n\n## Conclusions\n\nC.\n\n## Sources\n\n- Source, read 2026-01-01.\n",
    );
    write(
        &root,
        "requirements/README.md",
        "---\nid: index\nartifact: index\nstatus: live\nrevised: 2026-01-01\n---\n\n# Requirements\n\n- REQ-0001\n",
    );
    write(
        &root,
        "requirements/topic.md",
        "---\nid: topic\nartifact: requirements\nstatus: live\nrevised: 2026-01-01\n---\n\n# Topic\n\n## REQ-0001\n\n- status: approved\n- revised: 2026-01-01\n- topic: topic\n- class: functional\n- verification: static\n- elaborates: RES-0001\n\nThe system MUST work.\n",
    );
    write(
        &root,
        "adrs/README.md",
        "---\nid: index\nartifact: index\nstatus: live\nrevised: 2026-01-01\n---\n\n# Decisions\n\n- ADR-0010\n",
    );
    write(
        &root,
        "adrs/ADR-0010-choice.md",
        "---\nid: ADR-0010\nartifact: adr\nstatus: approved\nrevised: 2026-01-01\naddresses: [REQ-0001]\n---\n\n# 10. Choice\n\n## Decision\n\nDecided.\n\n## Why\n\nWhy.\n\n## Alternatives\n\n| Option | Why it lost |\n| --- | --- |\n| None | Lost. |\n\n## What it costs\n\nCost.\n\n## What would reverse it\n\nRev.\n\n## Consequences\n\nCons.\n\n## Plan\n\n1. Step.\n",
    );
    dir
}

/// BUG-1840, REQ-1556: `onboarding remove` refuses paths escaping the repository.
#[test]
fn onboarding_remove_refuses_path_traversal_outside_repo() {
    let parent = Dir::new("onboard-parent");
    let victim = parent.0.join("victim.md");
    std::fs::write(&victim, "keep me\n").unwrap();
    let repo = parent.0.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "--template="]);
    write(
        &repo,
        ".meowpaw/profile.toml",
        "[record]\nroot = \"project\"\n",
    );
    write(
        &repo,
        "project/onboarding.md",
        "---\nid: onboarding\nartifact: onboarding\nstatus: approved\nrevised: 2026-01-01\n---\n\n# Onboarding\n\n## Verbs\n\nNone.\n\n## Conventions\n\nNone.\n\n## Documents\n\n| Document | Outcome | Destination |\n| --- | --- | --- |\n| `../victim.md` | discarded | duplicate |\n\n## Gaps\n\nNone.\n\n## Adoption\n\n1. Done.\n",
    );
    let done = paw(&repo, &["record", "onboarding", "remove"]);
    assert_ne!(done.status.code(), Some(0), "{}", said(&done));
    assert!(
        victim.exists(),
        "onboarding remove deleted a file outside the repository"
    );
}

/// BUG-1840, REQ-5726: `[record.<kind>] dir` escaping the record root is refused.
#[test]
fn declared_dir_traversal_is_refused() {
    let dir = base_repo("dir-escape", "[record.decision]\ndir = \"../../etc\"\n");
    for args in [&["record", "record"][..], &["record", "check"]] {
        let done = paw(&dir.0, args);
        let text = said(&done);
        assert_eq!(done.status.code(), Some(1), "{args:?}: {text}");
        assert!(
            text.contains("refused") && text.contains("record.decision.dir"),
            "{args:?}: {text}"
        );
    }
}

/// BUG-1840, REQ-0668: `[record.kinds.<name>]` rejects traversing names.
#[test]
fn custom_kind_traversing_name_is_refused() {
    let dir = base_repo(
        "kind-escape",
        "[record.kinds.\"../../evil\"]\nprefix = \"EVL\"\nlifetime = \"record\"\ntemplate = \".meowpaw/templates/evil.md\"\n",
    );
    write(
        &dir.0,
        ".meowpaw/templates/evil.md",
        "---\nid: EVL-0000\nartifact: evil\nstatus: draft\nrevised: 2026-01-01\n---\n",
    );
    let done = paw(&dir.0, &["record", "check", "front-matter"]);
    let text = said(&done);
    assert_eq!(done.status.code(), Some(1), "{text}");
    assert!(text.contains("front-matter:"), "{text}");
}

/// BUG-1840, ADR-4950: CRLF front matter and wrapped grouped-requirement fields
/// parse cleanly without leaking fields into body.
#[test]
fn crlf_front_matter_and_wrapped_grouped_fields_parse_cleanly() {
    let dir = base_repo("crlf-wrap", "");
    let root = dir.0.join("project");
    let adr = std::fs::read_to_string(root.join("adrs/ADR-0010-choice.md"))
        .unwrap()
        .replace('\n', "\r\n");
    std::fs::write(root.join("adrs/ADR-0010-choice.md"), adr).unwrap();
    write(
        &root,
        "requirements/topic.md",
        "---\r\nid: topic\r\nartifact: requirements\r\nstatus: live\r\nrevised: 2026-01-01\r\n---\r\n\r\n# Topic\r\n\r\n## REQ-0001\r\n\r\n- imposed: owner instruction wrapped onto\r\n  the next line by Prettier on 2026-01-01\r\n- status: approved\r\n- revised: 2026-01-01\r\n- topic: topic\r\n- class: functional\r\n- verification: static\r\n\r\nThe system MUST work.\r\n",
    );
    let done = paw(&dir.0, &["record", "check"]);
    assert_eq!(done.status.code(), Some(0), "{}", said(&done));
}

/// BUG-1840, REQ-0398: renaming an approved record and editing its body fails
/// `paw check frozen`.
#[test]
fn check_frozen_catches_renamed_approved_record_edit() {
    let dir = base_repo("frozen-rename", "");
    git(&dir.0, &["add", "-A"]);
    git(
        &dir.0,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "base",
        ],
    );
    let old = dir.0.join("project/adrs/ADR-0010-choice.md");
    let new = dir.0.join("project/adrs/ADR-0010-renamed.md");
    let edited = std::fs::read_to_string(&old)
        .unwrap()
        .replace("Decided.", "Tampered after rename.");
    std::fs::remove_file(&old).unwrap();
    std::fs::write(&new, edited).unwrap();
    let done = paw(&dir.0, &["record", "check", "frozen", "--base", "HEAD"]);
    assert_eq!(done.status.code(), Some(1), "{}", said(&done));
    assert!(said(&done).contains("approved at HEAD"), "{}", said(&done));
}

/// BUG-1840, SPC-1230: `vision-no-date` and `cites-no-requirement` ignore
/// fenced code blocks.
#[test]
fn vision_date_and_research_req_in_fences_pass_rules() {
    let dir = base_repo("fences", "");
    let root = dir.0.join("project");
    let vision = std::fs::read_to_string(root.join("vision.md")).unwrap();
    std::fs::write(
        root.join("vision.md"),
        format!("{vision}\n```text\n2026-01-01 example date\n```\n"),
    )
    .unwrap();
    write(
        &root,
        "research/RES-0002-draft.md",
        "---\nid: RES-0002\nartifact: research\nstatus: draft\nrevised: 2026-01-01\n---\n\n# Draft\n\n## Summary\n\n```text\nREQ-0001\n```\n\n## Method\n\nM.\n\n## Conclusions\n\nC.\n\n## Sources\n\n- Source, read 2026-01-01.\n",
    );
    let done = paw(&dir.0, &["record", "check", "rules"]);
    assert_eq!(done.status.code(), Some(0), "{}", said(&done));
}

/// BUG-1840, REQ-3176: `hash_citations` strips `#ID` on grouped requirements
/// so unchanged pre-existing lines are not flagged as newly added.
#[test]
fn hash_citations_on_grouped_requirement_ignores_unchanged_lines() {
    let dir = base_repo("grouped-hash", "");
    let path = dir.0.join("project/requirements/topic.md");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "The system MUST work.",
        "The system MUST work at `9f3c2e1`.",
    );
    std::fs::write(&path, text).unwrap();
    git(&dir.0, &["add", "-A"]);
    git(
        &dir.0,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "base",
        ],
    );
    let done = paw(&dir.0, &["record", "check", "frozen", "--base", "HEAD"]);
    assert_eq!(done.status.code(), Some(0), "{}", said(&done));
}

/// BUG-1840, REQ-5708: `paw approve` reports unavailability (exit 3) when a
/// target's kind is disabled or sourced elsewhere, rather than claiming it
/// names no record or silently running checks against empty sets.
#[test]
fn approve_reports_unavailability_for_disabled_kind() {
    let dir = base_repo("approve-disabled", "[record.research]\nenabled = false\n");
    let root = dir.0.join("project");
    std::fs::remove_dir_all(root.join("research")).unwrap();
    let done = paw(&dir.0, &["record", "approve", "RES-0001"]);
    let text = said(&done);
    assert_eq!(done.status.code(), Some(3), "{text}");
    assert!(
        text.contains("unavailable:") && text.contains("record.research.enabled"),
        "approve did not report unavailable disabled kind: {text}"
    );
}

/// BUG-1840: empty research index has valid English grammar and no trailing `: .`.
#[test]
fn empty_research_index_has_clean_grammar() {
    let dir = base_repo("empty-research", "");
    std::fs::remove_file(dir.0.join("project/research/RES-0001-study.md")).unwrap();
    let done = paw(&dir.0, &["record", "index", "research"]);
    let text = String::from_utf8_lossy(&done.stdout).into_owned();
    assert_eq!(done.status.code(), Some(0), "{}", said(&done));
    assert!(!text.contains("researchs"), "{text}");
    assert!(!text.contains(": ."), "{text}");
}

/// BUG-1840, REQ-2950, REQ-3040: `lua.runtime` is known, a part profile with
/// no `[stages]` inherits root's stages, and scalar-leaf tables / prefix-as-scalar
/// are reported.
#[test]
fn profile_lua_runtime_part_inheritance_and_structural_checks() {
    let dir = Dir::new("profile-checks");
    git(&dir.0, &["init", "-q", "--template="]);
    write(
        &dir.0,
        ".meowpaw/profile.toml",
        "[stages]\nlint = \"true\"\n\n[lua]\nruntime = \"luajit\"\n\n[parts]\ndocs = \"docs\"\n",
    );
    write(
        &dir.0,
        "docs/.meowpaw/profile.toml",
        "[markdown]\ntarget = \"hugo\"\n",
    );
    let done = paw(&dir.0, &["verbs", "status", "--part", "docs"]);
    let text = said(&done);
    assert!(!text.contains("unknown key: lua"), "{text}");
    assert!(
        text.contains("lint       resolved    true"),
        "part with no [stages] lost root stages: {text}"
    );

    let bad = Dir::new("profile-bad-shape");
    git(&bad.0, &["init", "-q", "--template="]);
    write(&bad.0, ".meowpaw/profile.toml", "[git.trunk]\nfoo = 1\n");
    let bad_out = paw(&bad.0, &["verbs", "status"]);
    assert!(
        said(&bad_out).contains("unknown key: git.trunk.foo"),
        "{}",
        said(&bad_out)
    );

    let scalar_prefix = Dir::new("profile-scalar-prefix");
    git(&scalar_prefix.0, &["init", "-q", "--template="]);
    write(
        &scalar_prefix.0,
        ".meowpaw/profile.toml",
        "git = \"main\"\n",
    );
    let scalar_out = paw(&scalar_prefix.0, &["verbs", "status"]);
    assert!(
        said(&scalar_out).contains("unknown key: git"),
        "{}",
        said(&scalar_out)
    );
}

/// BUG-1840, REQ-2992: `paw interface` emits valid Markdown, `### meow-prose-gate`,
/// and accurate `EVIDENCE` keys (`tree_before`, `tree`).
#[test]
fn interface_markdown_prose_gate_heading_and_evidence_keys() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let done = paw(&repo, &["interface"]);
    let text = String::from_utf8_lossy(&done.stdout).into_owned();
    assert_eq!(done.status.code(), Some(0), "{}", said(&done));
    assert!(!text.contains("`vision.md/`"), "appended slash to file");
    assert!(!text.contains("``"), "glued backticks in kind listing");
    assert!(
        !text.contains("\n### meow-prose\n"),
        "wrong meow-prose heading"
    );
    assert!(
        text.contains("\n### meow-prose-gate\n"),
        "missing meow-prose-gate heading"
    );
    assert!(
        text.contains("tree_before") && !text.contains("before, after, output"),
        "stale EVIDENCE keys"
    );
}

/// BUG-1840, REQ-2969, REQ-2946: `/bin/sh` exit 130 is classified as
/// `interrupted`, and `machine_path` catches `VAR=val /abs/path`.
#[test]
fn verbs_signal_exit_130_and_machine_path_env_prefix() {
    let dir = Dir::new("verbs-sig-path");
    let state = Dir::new("verbs-state");
    git(&dir.0, &["init", "-q", "--template="]);
    write(
        &dir.0,
        ".meowpaw/profile.toml",
        "[stages]\nlint = \"exit 130\"\n",
    );
    let done = Command::new(env!("CARGO_BIN_EXE_paw"))
        .args(["verbs", "run", "lint"])
        .current_dir(&dir.0)
        .env("XDG_STATE_HOME", &state.0)
        .env("XDG_RUNTIME_DIR", &state.0)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    let text = said(&done);
    assert!(
        text.contains("interrupted"),
        "exit 130 was not classified as interrupted: {text}"
    );

    let dir2 = Dir::new("verbs-machine-path");
    git(&dir2.0, &["init", "-q", "--template="]);
    write(
        &dir2.0,
        ".meowpaw/profile.toml",
        "[stages]\nlint = \"true\"\n",
    );
    write(
        &dir2.0,
        ".meowpaw/profile.local.toml",
        "[stages]\nlint = \"FOO=1 /opt/private/tool\"\n",
    );
    let out2 = paw(&dir2.0, &["verbs", "status"]);
    let text2 = said(&out2);
    assert!(
        text2.contains("machine path") && text2.contains("/opt/private/tool"),
        "VAR=val /abs/path bypassed machine_path check: {text2}"
    );
}

/// BUG-1840: grouped requirement files with fenced code blocks close their
/// fences cleanly so subsequent `## REQ-NNNN` parts remain visible and approvable.
#[test]
fn grouped_requirements_with_fenced_code_blocks_close_fences() {
    let dir = base_repo("grouped-fenced", "");
    write(
        &dir.0,
        "project/requirements/topic.md",
        "---\nid: topic\nartifact: requirements\nstatus: live\nrevised: 2026-01-01\n---\n\n\
         # Topic\n\n\
         ## REQ-0001\n\n\
         - status: approved\n\
         - revised: 2026-01-01\n\
         - topic: topic\n\
         - class: functional\n\
         - verification: static\n\
         - elaborates: RES-0001\n\n\
         The tool MUST handle fenced examples.\n\n\
         ```toml\n\
         ## REQ-9999\n\
         key = \"value\"\n\
         ```\n\n\
         ## REQ-0002\n\n\
         - status: draft\n\
         - revised: 2026-01-01\n\
         - topic: topic\n\
         - class: functional\n\
         - verification: static\n\
         - elaborates: RES-0001\n\n\
         The tool MUST parse the next requirement after a fenced block.\n",
    );
    let shown = paw(&dir.0, &["record", "show", "REQ-0002"]);
    assert_eq!(shown.status.code(), Some(0), "{}", said(&shown));
    assert!(said(&shown).contains("REQ-0002"), "{}", said(&shown));
    let approved = paw(&dir.0, &["record", "approve", "REQ-0002"]);
    assert_eq!(approved.status.code(), Some(0), "{}", said(&approved));
    let updated = std::fs::read_to_string(dir.0.join("project/requirements/topic.md")).unwrap();
    assert_eq!(
        updated.matches("- status: approved").count(),
        2,
        "{updated}"
    );
}

/// BUG-1840, REQ-5708: `paw approve` reports unavailable checks and refuses to
/// mutate a draft when a required kind (such as specification) is disabled.
#[test]
fn approve_reports_unavailable_checks_when_specification_disabled() {
    let dir = base_repo(
        "approve-spec-disabled",
        "[record.specification]\nenabled = false\n",
    );
    write(
        &dir.0,
        "project/adrs/ADR-0020-choice.md",
        "---\nid: ADR-0020\nartifact: adr\nstatus: draft\nrevised: 2026-01-01\naddresses: [REQ-0001]\n---\n\n\
         # 20. Choice\n\n## Decision\n\nKeep it.\n\n## Why\n\nSimple.\n\n## Alternatives\n\n\
         | Option | Why it lost |\n| --- | --- |\n| Other | Slower. |\n\n\
         ## What it costs\n\nLow.\n\n## What would reverse it\n\n\
         New evidence.\n\n## Consequences\n\nNone.\n\n## How I will know it was realised\n\n\
         Test passes.\n\n## What this does not settle\n\nNothing.\n\n## Plan\n\n1. Step.\n",
    );
    let done = paw(&dir.0, &["record", "approve", "ADR-0020"]);
    let text = said(&done);
    assert_eq!(done.status.code(), Some(3), "{text}");
    assert!(text.contains("unavailable:"), "{text}");
    let body = std::fs::read_to_string(dir.0.join("project/adrs/ADR-0020-choice.md")).unwrap();
    assert!(body.contains("status: draft"), "draft was mutated: {body}");
}

/// BUG-1840, REQ-2946: `verbs doctor` does not treat `2>&1` redirection as a
/// missing `1` binary, and catches symlink-directory `machine_path` escapes.
#[test]
fn verbs_doctor_ignores_fd_redirection_and_catches_symlink_machine_path() {
    let dir = Dir::new("verbs-redir");
    git(&dir.0, &["init", "-q", "--template="]);
    write(
        &dir.0,
        ".meowpaw/profile.toml",
        "[stages]\nformat = \"true\"\nlint = \"true\"\ncheck = \"true\"\ntest = \"true 2>&1\"\nbuild = \"true\"\n",
    );
    let out = paw(&dir.0, &["verbs", "doctor"]);
    let text = said(&out);
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(!text.contains("runs 1"), "{text}");

    #[cfg(unix)]
    {
        let outside = Dir::new("verbs-outside");
        write(&outside.0, "tool", "#!/bin/sh\n");
        let repo = Dir::new("verbs-symlink-dir");
        git(&repo.0, &["init", "-q", "--template="]);
        std::os::unix::fs::symlink(&outside.0, repo.0.join("ext")).unwrap();
        write(
            &repo.0,
            ".meowpaw/profile.toml",
            "[stages]\nlint = \"true\"\n",
        );
        write(
            &repo.0,
            ".meowpaw/profile.local.toml",
            "[stages]\nlint = \"./ext/tool\"\n",
        );
        let status = paw(&repo.0, &["verbs", "status"]);
        let status_text = said(&status);
        assert!(
            status_text.contains("machine path") && status_text.contains("./ext/tool"),
            "symlink dir escaped machine_path: {status_text}"
        );
    }
}

/// BUG-1840, REQ-1556: `onboarding remove` allows `./`-prefixed in-repo files
/// while refusing symlinks pointing outside the repository.
#[test]
fn onboarding_remove_allows_dot_slash_and_blocks_symlink_escape() {
    let dir = base_repo("onboard-dotslash", "");
    write(&dir.0, "docs/old.md", "legacy\n");
    write(
        &dir.0,
        "project/onboarding.md",
        "---\nid: onboarding\nartifact: onboarding\nstatus: approved\nrevised: 2026-01-01\n---\n\n\
         # Onboarding\n\n## Verbs\n\nNone.\n\n## Conventions\n\nNone.\n\n\
         ## Documents\n\n\
         | Document | Outcome | Destination |\n\
         | --- | --- | --- |\n\
         | ./docs/old.md | discarded | none |\n\n\
         ## Gaps\n\nNone.\n\n## Adoption\n\n1. Done.\n",
    );
    let done = paw(&dir.0, &["record", "onboarding", "remove"]);
    assert_eq!(done.status.code(), Some(0), "{}", said(&done));
    assert!(!dir.0.join("docs/old.md").exists());
}

/// BUG-1840, REQ-3176: `paw check frozen` catches an approved standalone
/// requirement moved into a grouped topic file and modified.
#[test]
fn frozen_catches_standalone_to_grouped_move() {
    let dir = base_repo("frozen-standalone-to-grouped", "");
    write(
        &dir.0,
        "project/requirements/REQ-0002-solo.md",
        "---\nid: REQ-0002\nartifact: requirement\nstatus: approved\nrevised: 2026-01-01\n\
         topic: topic\nclass: functional\nverification: static\nelaborates: RES-0001\n---\n\n\
         # REQ-0002\n\nThe tool MUST keep original wording.\n",
    );
    git(&dir.0, &["add", "."]);
    git(
        &dir.0,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "commit",
            "-q",
            "-m",
            "seed",
        ],
    );
    std::fs::remove_file(dir.0.join("project/requirements/REQ-0002-solo.md")).unwrap();
    write(
        &dir.0,
        "project/requirements/topic.md",
        "---\nid: topic\nartifact: requirements\nstatus: live\nrevised: 2026-01-01\n---\n\n\
         # Topic\n\n\
         ## REQ-0001\n\n\
         - status: approved\n\
         - revised: 2026-01-01\n\
         - topic: topic\n\
         - class: functional\n\
         - verification: static\n\
         - elaborates: RES-0001\n\n\
         The system MUST work.\n\n\
         ## REQ-0002\n\n\
         - status: approved\n\
         - revised: 2026-01-01\n\
         - topic: topic\n\
         - class: functional\n\
         - verification: static\n\
         - elaborates: RES-0001\n\n\
         The tool MUST silently change its approved wording.\n",
    );
    let done = paw(&dir.0, &["record", "check", "frozen", "--base", "HEAD"]);
    let text = said(&done);
    assert_ne!(
        done.status.code(),
        Some(0),
        "missed standalone->grouped edit: {text}"
    );
    assert!(text.contains("REQ-0002"), "{text}");
}
