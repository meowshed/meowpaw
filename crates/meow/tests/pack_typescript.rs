// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! `meow-typescript toolchain` on fixture repositories (SPC-1320). A
//! stand-in for each tool sits first on `PATH`, so no real one runs.

#![cfg(feature = "typescript")]

mod langpack_fixture;

use langpack_fixture::{PROFILE, Repo};

/// A directory of stand-in tools, each printing its version, and the `PATH`
/// that puts it first.
fn tools(repo: &Repo, tools: &[(&str, &str)]) -> String {
    let bin = repo.0.join(".git/bin");
    let _ = std::fs::remove_dir_all(&bin);
    std::fs::create_dir_all(&bin).unwrap();
    for (name, version) in tools {
        let path = bin.join(name);
        std::fs::write(&path, format!("#!/bin/sh\necho '{version}'\n")).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    format!("{}:/usr/bin:/bin", bin.display())
}

fn package(name: &str) -> Repo {
    Repo::new(
        name,
        &[
            PROFILE,
            (
                "package.json",
                "{ \"name\": \"shop\", \"packageManager\": \"pnpm@9.1.0+sha512.abc\" }\n",
            ),
            ("pnpm-lock.yaml", "lockfileVersion: '9.0'\n"),
            (".nvmrc", "22\n"),
        ],
    )
}

#[test]
fn toolchain_compares_each_pin_with_what_is_installed() {
    // REQ-2428: the Node version .nvmrc pins and the manager packageManager
    // pins are each compared with the installed one, and a difference is
    // unresolved, naming both.
    let repo = package("ts-toolchain");
    let path = tools(&repo, &[("node", "v20.11.1"), ("pnpm", "9.1.0")]);
    let run = repo.run(&["typescript", "toolchain"], &[("PATH", &path)]);
    assert_eq!(run.code(), 3, "{}", run.out());
    let lines = run.lines();
    assert!(
        lines
            .iter()
            .any(|l| l == "unresolved: node 22 pinned, 20 installed"),
        "{}",
        run.out()
    );
    assert!(
        lines
            .iter()
            .any(|l| l == "toolchain: pnpm 9.1.0, pinned in package.json and installed"),
        "{}",
        run.out()
    );
    let path = tools(&repo, &[("node", "v22.3.0"), ("pnpm", "9.1.0")]);
    let run = repo.run(&["typescript", "toolchain"], &[("PATH", &path)]);
    assert_eq!(run.code(), 0, "{}", run.out());
    assert!(
        run.lines()
            .iter()
            .any(|l| l == "toolchain: node 22, pinned in .nvmrc and installed"),
        "{}",
        run.out()
    );
}

#[test]
fn toolchain_with_nothing_pinned_runs_nothing() {
    // REQ-2428: with no pin there is nothing to compare, and no tool starts.
    let repo = Repo::new(
        "ts-unpinned",
        &[
            PROFILE,
            ("package.json", "{ \"name\": \"shop\" }\n"),
            ("package-lock.json", "{}\n"),
        ],
    );
    let path = tools(&repo, &[]);
    let run = repo.run(&["typescript", "toolchain"], &[("PATH", &path)]);
    assert_eq!(run.code(), 0, "{}", run.out());
    assert!(
        run.lines().iter().any(|l| l == "toolchain: nothing pinned"),
        "{}",
        run.out()
    );
}
