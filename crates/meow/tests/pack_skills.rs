// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! A language pack's skill is knowledge the model loads, so a person never
//! invokes it (REQ-4902).

use std::path::Path;

const UNITS: [&str; 10] = [
    "csharp",
    "go",
    "godot",
    "lua",
    "markdown",
    "python",
    "rust",
    "scheme",
    "starlark",
    "typescript",
];

#[test]
fn every_pack_skill_is_hidden_from_the_person() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for unit in UNITS {
        let path = root.join(format!("plugins/meow-{unit}/skills/{unit}/SKILL.md"));
        let text = std::fs::read_to_string(&path).unwrap();
        let front = text
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---\n"))
            .map(|(front, _)| front)
            .unwrap_or_else(|| panic!("{unit}: no front matter"));
        assert!(
            front.lines().any(|line| line == "user-invocable: false"),
            "{unit}: the skill doesn't declare user-invocable: false"
        );
    }
}
