// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! `meow-go` on fixture repositories (SPC-1340).

#![cfg(feature = "go")]

mod langpack_fixture;

use langpack_fixture::{PROFILE, Repo};

const MODULE: &str = "module example.com/x\n\ngo 1.26\n";

#[test]
fn bind_names_every_spelling_of_a_task_runner_configuration() {
    // SPC-1340: bind names `.mise.toml` and `Taskfile.yaml` as it names
    // `mise.toml` and `Taskfile.yml`, as the Rust pack does.
    let repo = Repo::new(
        "go-runners",
        &[
            PROFILE,
            ("go.mod", MODULE),
            (".mise.toml", "[tasks.x]\nrun = \"true\"\n"),
            ("Taskfile.yaml", "version: '3'\n"),
        ],
    );
    let run = repo.run(&["go", "bind"], &[]);
    assert_eq!(run.code(), 0, "{}", run.out());
    for (file, runner) in [(".mise.toml", "mise"), ("Taskfile.yaml", "Task")] {
        assert!(
            run.out()
                .contains(&format!("# {file} configures {runner}; ")),
            "{file}: {}",
            run.out()
        );
    }
}
