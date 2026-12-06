// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! `meow-python toolchain` on fixture repositories (SPC-1330). A stand-in
//! interpreter sits first on `PATH`, so no real one runs.

#![cfg(feature = "python")]

mod langpack_fixture;

use langpack_fixture::{PROFILE, Repo};

/// A stand-in `python3` printing `said`, and the `PATH` that puts it first.
fn interpreter(repo: &Repo, said: &str) -> String {
    let bin = repo.0.join(".git/bin");
    std::fs::create_dir_all(&bin).unwrap();
    let path = bin.join("python3");
    std::fs::write(&path, format!("#!/bin/sh\necho '{said}'\n")).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    format!("{}:/usr/bin:/bin", bin.display())
}

#[test]
fn toolchain_compares_the_pinned_python_with_the_installed_one() {
    // REQ-2428: the version .python-version pins is compared with the
    // installed interpreter's, and a difference is unresolved, naming both.
    let repo = Repo::new(
        "py-toolchain",
        &[
            PROFILE,
            ("pyproject.toml", "[project]\nname = \"shop\"\n"),
            (".python-version", "3.12\n"),
        ],
    );
    let path = interpreter(&repo, "Python 3.11.9");
    let run = repo.run(&["python", "toolchain"], &[("PATH", &path)]);
    assert_eq!(run.code(), 3, "{}", run.out());
    assert!(
        run.lines()
            .iter()
            .any(|l| l == "unresolved: python 3.12 pinned, 3.11 installed"),
        "{}",
        run.out()
    );
    let path = interpreter(&repo, "Python 3.12.4");
    let run = repo.run(&["python", "toolchain"], &[("PATH", &path)]);
    assert_eq!(run.code(), 0, "{}", run.out());
    assert!(
        run.lines()
            .iter()
            .any(|l| l == "toolchain: python 3.12, pinned in .python-version and installed"),
        "{}",
        run.out()
    );
}

#[test]
fn a_setup_file_configures_mypy_only_by_a_section_of_its_own() {
    // REQ-2424: setup.cfg is read as INI, so `[mypy]` in a comment is no
    // section, and a `[mypy]` section is.
    let run = |name: &str, setup: &str| {
        let repo = Repo::new(
            name,
            &[
                PROFILE,
                ("pyproject.toml", "[project]\nname = \"shop\"\n"),
                ("setup.cfg", setup),
            ],
        );
        repo.run(&["python", "bind"], &[]).stage("check")
    };
    let comment = run(
        "py-ini-comment",
        "[metadata]\nname = shop\n# mypy reads a [mypy] section; this file has none\n",
    );
    assert!(comment[0].starts_with("# check: unbound, "), "{comment:?}");
    let section = run(
        "py-ini-section",
        "[metadata]\nname = shop\n\n  [mypy]\nstrict = true\n",
    );
    assert!(section[0].starts_with("check = "), "{section:?}");
}
