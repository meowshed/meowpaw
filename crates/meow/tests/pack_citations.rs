// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! The language packs cite only research records the record holds (SPC-1190).

use std::path::Path;

const SOURCES: [&str; 12] = [
    "pack",
    "perdir",
    "csharp",
    "python",
    "markdown",
    "starlark",
    "godot",
    "go",
    "lua",
    "typescript",
    "rust",
    "scheme",
];
const UNITS: [&str; 10] = [
    "csharp",
    "python",
    "markdown",
    "starlark",
    "godot",
    "go",
    "lua",
    "typescript",
    "rust",
    "scheme",
];

/// Each `RES-NNNN` in `text`.
fn cited(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("RES-") {
        let digits: String = rest[at + 4..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if digits.len() == 4 {
            found.push(format!("RES-{digits}"));
        }
        rest = &rest[at + 4..];
    }
    found
}

/// Every file under `dir`.
fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn every_research_record_a_pack_cites_exists() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let research = root.join("project/research");
    let held: Vec<String> = std::fs::read_dir(&research)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let mut paths: Vec<std::path::PathBuf> = SOURCES
        .iter()
        .map(|name| root.join(format!("crates/meow/src/{name}.rs")))
        .collect();
    for unit in UNITS {
        files(&root.join(format!("plugins/meow-{unit}")), &mut paths);
        files(&root.join(format!("packages/meow-{unit}")), &mut paths);
    }
    let mut missing = Vec::new();
    for path in paths {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for id in cited(&text) {
            if !held.iter().any(|name| name.starts_with(&id)) {
                missing.push(format!("{}: {id}", path.display()));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "cites a deleted record:\n{}",
        missing.join("\n")
    );
}
