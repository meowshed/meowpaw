// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! `meow-markdown` on fixture repositories (SPC-1195).

#![cfg(feature = "markdown")]

mod langpack_fixture;

use langpack_fixture::{PROFILE, Repo};

#[test]
fn diagrams_names_an_absent_mmdc_beside_its_findings() {
    // SPC-1195, REQ-2304: an image finding doesn't hide that no mermaid
    // block was parsed because mmdc is absent.
    let repo = Repo::new(
        "markdown-diagrams",
        &[
            PROFILE,
            ("project/a.md", "# A\n\n![flow](flow.png)\n"),
            ("README.md", "# B\n\n```mermaid\ngraph TD\n  A --> B\n```\n"),
        ],
    );
    let state = repo.0.join(".git/state");
    let run = repo.run(
        &["markdown", "diagrams"],
        &[
            ("PATH", "/usr/bin:/bin"),
            ("MEOWPAW_STATE_DIR", &state.display().to_string()),
        ],
    );
    assert_eq!(run.code(), 1, "{}", run.out());
    let lines = run.lines();
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("project/a.md:3: image flow.png embedded")),
        "{}",
        run.out()
    );
    assert!(
        lines.iter().any(|l| l == "tool absent: mmdc"),
        "{}",
        run.out()
    );
}
