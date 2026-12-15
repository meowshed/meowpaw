// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! The record a repository declares kind by kind, and how `paw` resolves,
//! refuses and reports it (ADR-4970, SPC-1410 "Declaring the record").

#![cfg(feature = "record")]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A scratch directory of its own, removed when the test ends.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "meow-declaration-{name}-{}-{stamp}",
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
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn record(kind: &str, id: &str, fields: &[(&str, &str)], sections: &[&str]) -> String {
    let mut status = "approved";
    let mut rest = String::new();
    for (key, value) in fields {
        if *key == "status" {
            status = value;
        } else {
            rest.push_str(&format!("{key}: {value}\n"));
        }
    }
    let mut out = format!(
        "---\nid: {id}\nartifact: {kind}\nstatus: {status}\nrevised: 2026-01-01\n{rest}---\n\n# {id}\n\n"
    );
    for section in sections {
        out.push_str(&format!("## {section}\n\nText.\n\n"));
    }
    out
}

fn index(names: &[&str]) -> String {
    let mut out =
        "---\nid: index\nartifact: index\nstatus: live\nrevised: 2026-01-01\n---\n\n# Index\n\n"
            .to_string();
    for name in names {
        out.push_str(&format!("- {name}\n"));
    }
    out
}

const DECISION_SECTIONS: [&str; 7] = [
    "Decision",
    "Why",
    "Alternatives",
    "What it costs",
    "What would reverse it",
    "Consequences",
    "Plan",
];

fn decision(id: &str, addresses: &str) -> String {
    record("adr", id, &[("addresses", addresses)], &DECISION_SECTIONS).replace(
        "## Alternatives\n\nText.",
        "## Alternatives\n\n| Option | Why it lost |\n| ------ | ----------- |\n| Nothing | It costs more |",
    )
}

/// A small record of every kind the method writes, with `profile` after
/// `[record] root`, in a git repository of its own.
fn fixture(name: &str, profile: &str) -> Dir {
    let dir = Dir::new(name);
    let root = dir.0.join("project");
    let done = Command::new("git")
        .args(["init", "-q", "--template="])
        .current_dir(&dir.0)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(done.status.success(), "git init failed: {done:?}");
    write(
        &dir.0,
        ".meowpaw/profile.toml",
        &format!("[record]\nroot = \"project\"\n\n{profile}"),
    );
    write(
        &root,
        "vision.md",
        &record(
            "vision",
            "vision",
            &[("status", "live")],
            &[
                "Who it is for",
                "Quality goals",
                "What it will not do",
                "Risks",
            ],
        ),
    );
    write(&root, "README.md", &index(&["SPC-0001", "BUG-0001"]));
    write(
        &root,
        "specs/SPC-0001-a-part.md",
        &record(
            "spec",
            "SPC-0001",
            &[("status", "live"), ("states", "[REQ-0001, REQ-0002]")],
            &["Scope", "Boundary", "Behaviour", "Failure paths"],
        ),
    );
    write(
        &root,
        "research/RES-0001-synthesis.md",
        &record(
            "research",
            "RES-0001",
            &[],
            &["Summary", "Method", "Conclusions", "Sources"],
        ),
    );
    write(&root, "research/README.md", &index(&["RES-0001"]));
    write(
        &root,
        "requirements/README.md",
        &index(&["REQ-0001", "REQ-0002"]),
    );
    for id in ["REQ-0001", "REQ-0002"] {
        write(
            &root,
            &format!("requirements/{id}-an-obligation.md"),
            &record(
                "requirement",
                id,
                &[
                    ("topic", "a"),
                    ("class", "functional"),
                    ("verification", "static"),
                    ("elaborates", "RES-0001"),
                ],
                &[],
            ),
        );
    }
    write(&root, "adrs/README.md", &index(&["ADR-0010"]));
    write(
        &root,
        "adrs/ADR-0010-a-choice.md",
        &decision("ADR-0010", "[REQ-0001]"),
    );
    write(
        &root,
        "bugs/BUG-0001-a-defect.md",
        &record(
            "bug",
            "BUG-0001",
            &[
                ("status", "done"),
                ("violates", "REQ-0001"),
                ("severity", "minor"),
                ("found", "2026-01-01"),
            ],
            &[
                "Reproduction",
                "What the system does",
                "What it should do, and why",
                "Triage",
                "Closed by",
            ],
        ),
    );
    dir
}

fn layout() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/meow-flow/lib/layout.toml")
}

/// `paw record <args>` in `dir`, against this repository's own layout.
fn paw(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_paw"))
        .arg("record")
        .args(args)
        .current_dir(dir)
        .env("MEOW_LAYOUT", layout())
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Standard output and standard error, in that order.
fn said(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// The lines of the block `paw record` prints for `kind`, without its heading.
fn block(text: &str, kind: &str) -> Vec<String> {
    text.lines()
        .skip_while(|line| *line != format!("{kind}:"))
        .skip(1)
        .take_while(|line| line.starts_with("  "))
        .map(|line| line.trim().to_string())
        .collect()
}

/// ADR-4970 outcome 2, REQ-5700, REQ-5702, REQ-5704: a profile that declares
/// nothing resolves every kind to in use, sourced from files, in the layout's
/// directory, and marks every value a default.
#[test]
fn a_profile_declaring_nothing_resolves_every_kind_to_its_default() {
    let dir = fixture("defaults", "");
    let done = paw(&dir.0, &["record"]);
    let text = stdout(&done);
    assert_eq!(done.status.code(), Some(0), "{}", said(&done));
    for (kind, directory) in [
        ("research", "research"),
        ("requirement", "requirements"),
        ("decision", "adrs"),
        ("defect", "bugs"),
        ("specification", "specs"),
    ] {
        assert_eq!(
            block(&text, kind),
            [
                "enabled: true (default)".to_string(),
                "source: files (default)".to_string(),
                format!("dir: {directory} (default)"),
                "areas: none (default)".to_string(),
                "mirrors: none (default)".to_string(),
            ],
            "{text}"
        );
    }
}

const DECLARED: &str = "[sources.jira]\nkind = \"jira\"\nsite = \"acme.atlassian.net\"\n\n\
[sources.github]\nkind = \"github\"\nrepository = \"acme/app\"\n\n\
[record.decision]\ndir = \"docs/adr\"\nareas = [\"payments\", \"auth\"]\n\n\
[record.decision.mirror.github]\ntype = \"Decision\"\n\n\
[record.requirement]\nsource = \"jira\"\n\n\
[record.requirement.select]\nproject = \"PAY\"\ntype = \"Requirement\"\ntopic = \"component\"\n";

/// REQ-5702, REQ-5754: each kind's source, folders and mirror are declared on
/// their own, and `paw record` marks each declared value as declared and
/// leaves every other kind at its default.
#[test]
fn each_kinds_declaration_stands_apart_from_every_other_kinds() {
    let dir = fixture("declared", DECLARED);
    let done = paw(&dir.0, &["record"]);
    let text = stdout(&done);
    assert_eq!(done.status.code(), Some(0), "{}", said(&done));
    assert_eq!(
        block(&text, "decision"),
        [
            "enabled: true (default)",
            "source: files (default)",
            "dir: docs/adr (declared)",
            "areas: payments, auth (declared)",
            "mirrors: github (declared)",
        ],
        "{text}"
    );
    let requirement = block(&text, "requirement");
    assert!(
        requirement.contains(&"source: jira (declared)".to_string())
            && requirement.contains(
                &"select: project = PAY, type = Requirement, topic = component (declared)"
                    .to_string()
            ),
        "{text}"
    );
    assert_eq!(
        block(&text, "research")[1..3],
        ["source: files (default)", "dir: research (default)"],
        "{text}"
    );
    assert!(text.contains("connection: jira (jira)"), "{text}");
}

/// ADR-4970 outcome 1, REQ-5704: declaring every kind at its default changes
/// nothing `paw check`, `paw status` or `paw index` prints, so a repository
/// that declares nothing has today's record.
#[test]
fn declaring_the_defaults_changes_no_output() {
    let plain = fixture("plain", "");
    let explicit = fixture(
        "explicit",
        "[record.research]\nenabled = true\nsource = \"files\"\ndir = \"research\"\n\n\
[record.requirement]\ndir = \"requirements\"\n\n[record.decision]\ndir = \"adrs\"\n\n\
[record.defect]\ndir = \"bugs\"\n\n[record.specification]\ndir = \"specs\"\n",
    );
    for args in [
        &["check"][..],
        &["status"],
        &["index", "decision"],
        &["index", "requirement"],
    ] {
        let before = paw(&plain.0, args);
        let after = paw(&explicit.0, args);
        assert_eq!(before.status.code(), after.status.code(), "{args:?}");
        assert_eq!(stdout(&before), stdout(&after), "{args:?}");
    }
    let check = paw(&plain.0, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", said(&check));
}

/// Runs `paw record` and `paw check` on a fixture declaring `profile`, and
/// asserts each exits 1 naming `key`.
fn refused(name: &str, profile: &str, key: &str) {
    let dir = fixture(name, profile);
    for args in [&["record"][..], &["check"]] {
        let done = paw(&dir.0, args);
        let text = said(&done);
        assert_eq!(done.status.code(), Some(1), "{args:?}: {text}");
        assert!(
            text.lines()
                .any(|l| l.contains("refused") && l.contains(key)),
            "{args:?} named no refusal of {key}: {text}"
        );
    }
}

/// ADR-4970 outcome 4, REQ-5710: taking decisions out of use while design and
/// the steps after it are in use is refused, naming the key.
#[test]
fn decisions_out_of_use_are_refused() {
    refused(
        "no-decisions",
        "[record.decision]\nenabled = false\n",
        "record.decision.enabled",
    );
}

/// REQ-5734: a kind the method writes can't sit on a source that can't keep
/// it, and a connection of no kind the harness knows can't.
#[test]
fn a_written_kind_on_a_source_that_cant_keep_it_is_refused() {
    refused(
        "odd-source",
        "[sources.sheet]\nkind = \"spreadsheet\"\n\n[record.decision]\nsource = \"sheet\"\n",
        "record.decision.source",
    );
}

/// SPC-1410 "What `paw` refuses": an area outside its kind's directory.
#[test]
fn an_area_outside_its_kinds_directory_is_refused() {
    refused(
        "outside-area",
        "[record.decision]\nareas = [\"payments\", \"../elsewhere\"]\n",
        "record.decision.areas",
    );
}

/// SPC-1410 "What `paw` refuses": a source or a mirror naming no connection.
#[test]
fn a_source_or_a_mirror_naming_no_connection_is_refused() {
    refused(
        "no-source",
        "[record.requirement]\nsource = \"jira\"\n",
        "record.requirement.source",
    );
    refused(
        "no-mirror",
        "[record.decision.mirror.github]\ntype = \"Decision\"\n",
        "record.decision.mirror.github",
    );
}

/// The fixture with its decisions moved out of `adrs/` into `folders`, under
/// the declared `dir`, with the index at the top of `dir`.
fn moved(name: &str, profile: &str, dir_name: &str, folders: [&str; 2]) -> Dir {
    let dir = fixture(name, profile);
    let root = dir.0.join("project");
    std::fs::remove_dir_all(root.join("adrs")).unwrap();
    write(
        &root,
        &format!("{dir_name}/README.md"),
        &index(&["ADR-0010", "ADR-0020"]),
    );
    write(
        &root,
        &format!("{}/ADR-0010-a-choice.md", folders[0]),
        &decision("ADR-0010", "[REQ-0001]"),
    );
    write(
        &root,
        &format!("{}/ADR-0020-another-choice.md", folders[1]),
        &decision("ADR-0020", "[REQ-0002]"),
    );
    dir
}

/// ADR-4970 outcome 5, REQ-5724, REQ-5726: decisions in two area folders
/// under a declared directory pass the check, share one index and take
/// identifiers unique across the areas.
#[test]
fn decisions_in_area_folders_are_found_indexed_and_numbered_together() {
    let dir = moved(
        "areas",
        "[record.decision]\ndir = \"docs/adr\"\nareas = [\"payments\", \"auth\"]\n",
        "docs/adr",
        ["docs/adr/payments", "docs/adr/auth"],
    );
    let check = paw(&dir.0, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", said(&check));
    let index = paw(&dir.0, &["index", "decision"]);
    let text = stdout(&index);
    assert_eq!(index.status.code(), Some(0), "{}", said(&index));
    assert!(
        text.contains("payments/ADR-0010-a-choice.md")
            && text.contains("auth/ADR-0020-another-choice.md"),
        "{text}"
    );
    let new = paw(&dir.0, &["new", "decision"]);
    assert_eq!(stdout(&new).trim(), "ADR-0030", "{}", said(&new));
}

/// REQ-5726: a kind's files sit in the directory the profile declares, and
/// files in the layout's directory are no longer the kind's.
#[test]
fn a_declared_directory_holds_the_kinds_files() {
    let dir = moved(
        "directory",
        "[record.decision]\ndir = \"decisions\"\n",
        "decisions",
        ["decisions", "decisions"],
    );
    let check = paw(&dir.0, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", said(&check));
    let show = paw(&dir.0, &["show", "ADR-0020"]);
    assert!(
        stdout(&show).contains("project/decisions/ADR-0020-another-choice.md"),
        "{}",
        said(&show)
    );
}

/// The fixture declaring `profile`, with the files under `gone` removed.
fn without(name: &str, profile: &str, gone: &str) -> Dir {
    let dir = fixture(name, profile);
    std::fs::remove_dir_all(dir.0.join("project").join(gone)).unwrap();
    dir
}

/// ADR-4970 outcome 3, REQ-5708: with specifications out of use, the
/// implement gate's specification check and the coverage check report
/// themselves as unavailable, naming the key, and neither passes.
#[test]
fn checks_a_disabled_kind_prevents_are_unavailable_and_not_passed() {
    let dir = without(
        "no-specs",
        "[record.specification]\nenabled = false\n",
        "specs",
    );
    let ready = paw(&dir.0, &["ready", "implement", "ADR-0010"]);
    let text = said(&ready);
    assert_ne!(ready.status.code(), Some(0), "{text}");
    assert!(
        text.lines()
            .any(|l| l.contains("unavailable") && l.contains("record.specification.enabled")),
        "{text}"
    );
    let check = paw(&dir.0, &["check"]);
    let text = said(&check);
    assert_ne!(check.status.code(), Some(0), "{text}");
    assert!(
        text.lines().any(|l| l.starts_with("coverage: unavailable")
            && l.contains("record.specification.enabled")),
        "{text}"
    );
    assert!(!text.contains("coverage: 0 findings"), "{text}");
    let status = paw(&dir.0, &["status"]);
    let text = said(&status);
    assert_ne!(status.status.code(), Some(0), "{text}");
    assert!(
        text.lines()
            .any(|l| l.contains("unavailable") && l.contains("record.specification.enabled")),
        "{text}"
    );
}

/// REQ-5706: a step whose input kind is out of use refuses, naming the key
/// that would make it run.
#[test]
fn a_step_whose_input_kind_is_out_of_use_refuses() {
    let dir = without(
        "no-research",
        "[record.research]\nenabled = false\n",
        "research",
    );
    let ready = paw(&dir.0, &["ready", "requirements", "RES-0001"]);
    let text = said(&ready);
    assert_ne!(ready.status.code(), Some(0), "{text}");
    assert!(text.contains("record.research.enabled"), "{text}");
}

/// REQ-5708: a requirement sourced from a tracker is reported as not built
/// yet, naming the specification that says so, and never as found or missing.
#[test]
fn an_artifact_from_a_tracker_is_reported_as_not_built_yet() {
    let dir = without(
        "from-jira",
        "[sources.jira]\nkind = \"jira\"\nsite = \"acme.atlassian.net\"\n\n[record.requirement]\nsource = \"jira\"\n",
        "requirements",
    );
    let show = paw(&dir.0, &["show", "REQ-0001"]);
    let text = said(&show);
    assert_ne!(show.status.code(), Some(0), "{text}");
    assert!(
        text.contains("not built yet") && text.contains("SPC-1410") && !text.contains("ADR-4970"),
        "{text}"
    );
    assert!(!text.contains("resolves to nothing"), "{text}");
}

/// ADR-5000, REQ-5418, REQ-5420: a declared directory without any README.md
/// passes `paw check`, and `paw index` computes every non-archived kind on demand.
#[test]
fn declared_directory_needs_no_readme_index_and_paw_index_computes_it() {
    let dir = moved(
        "no-readme-index",
        "[record.decision]\ndir = \"docs/adr\"\nareas = [\"payments\", \"auth\"]\n",
        "docs/adr",
        ["docs/adr/payments", "docs/adr/auth"],
    );
    let root = dir.0.join("project");
    for rel in [
        "README.md",
        "research/README.md",
        "requirements/README.md",
        "docs/adr/README.md",
    ] {
        std::fs::remove_file(root.join(rel)).unwrap();
    }
    let check = paw(&dir.0, &["check"]);
    assert_eq!(check.status.code(), Some(0), "{}", said(&check));
    let index = paw(&dir.0, &["index", "decision"]);
    let text = stdout(&index);
    assert_eq!(index.status.code(), Some(0), "{}", said(&index));
    assert!(
        text.contains("[ADR-0010](docs/adr/payments/ADR-0010-a-choice.md)")
            && text.contains("[ADR-0020](docs/adr/auth/ADR-0020-another-choice.md)"),
        "{text}"
    );
}

/// REQ-5708, SPC-1410: `paw index` exits 3 and prints `unavailable:` when a kind
/// is disabled (`enabled = false`) or sourced from an external tracker.
#[test]
fn paw_index_exits_3_for_disabled_and_external_kinds() {
    let disabled = without(
        "index-disabled",
        "[record.research]\nenabled = false\n",
        "research",
    );
    for args in [&["index", "research"][..], &["index"]] {
        let done = paw(&disabled.0, args);
        let text = stdout(&done);
        assert_eq!(done.status.code(), Some(3), "{args:?}: {}", said(&done));
        assert!(
            text.contains("unavailable:") && text.contains("record.research.enabled"),
            "{args:?}: {text}"
        );
        if args == ["index"] {
            assert!(
                text.contains("# specification")
                    && text.contains("# decision")
                    && text.contains("ADR-0010"),
                "{args:?} omitted available kinds after unavailable kind: {text}"
            );
        }
    }
    let external = without(
        "index-external",
        "[sources.jira]\nkind = \"jira\"\nsite = \"acme.atlassian.net\"\n\n[record.requirement]\nsource = \"jira\"\n",
        "requirements",
    );
    for args in [&["index", "requirement"][..], &["index"]] {
        let done = paw(&external.0, args);
        let text = stdout(&done);
        assert_eq!(done.status.code(), Some(3), "{args:?}: {}", said(&done));
        assert!(
            text.contains("unavailable:") && text.contains("record.requirement.source"),
            "{args:?}: {text}"
        );
        if args == ["index"] {
            assert!(
                text.contains("# specification")
                    && text.contains("# decision")
                    && text.contains("ADR-0010"),
                "{args:?} omitted available kinds after unavailable kind: {text}"
            );
        }
    }
}
