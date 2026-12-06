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
