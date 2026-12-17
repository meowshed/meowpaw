// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! `meow-licence check`: every file a repository tracks is covered by a
//! licensing declaration, as SPC-1120 states it (ADR-1400).
//!
//! A file is covered by a header in its first lines, by a `.license` file
//! beside it, or by an annotation in `REUSE.toml`. The check reports licensing
//! alone, and never who wrote a file or where anything was built (REQ-3064).

use crate::profile::{self, Profile};
use regex::Regex;
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

const CLEAN: u8 = 0;
const FOUND: u8 = 1;
const USAGE: u8 = 2;
const UNCHECKED: u8 = 3;

/// How far into a file a header is looked for.
const HEADER_LINES: usize = 20;
/// Maximum bytes streamed from a file when inspecting its first lines (REQ-2800).
const MAX_HEADER_BYTES: u64 = 64 * 1024;
const COPYRIGHT: &str = "SPDX-FileCopyrightText:";
const IDENTIFIER: &str = "SPDX-License-Identifier:";

/// What each subcommand determines, what a person reads in its place, and its
/// kinds of line (SPC-1080).
pub(crate) const HELP: [crate::help::Entry; 1] = [crate::help::Entry {
    name: "check",
    determines: "whether every tracked file carries the licensing the repository declares",
    by_hand: "read `REUSE.toml`, then each tracked file's header, for the licence and copyright lines the declaration requires",
    lines: "meow-licence <path> <count>",
    json: "",
}];

pub fn main(args: &[String]) -> u8 {
    if let Some(code) = crate::help::answer("meow-licence", &HELP, args) {
        return code;
    }
    match args {
        [command] if command == "check" => check(&profile::repository_root()),
        _ => {
            eprintln!("usage: meow-licence check");
            USAGE
        }
    }
}

/// How an annotation in `REUSE.toml` combines with file headers and earlier
/// annotations (REUSE 3.3).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Precedence {
    Closest,
    Aggregate,
    Override,
}

/// One `[[annotations]]` table: the globs it covers and what it declares.
struct Annotation {
    paths: Vec<Regex>,
    precedence: Precedence,
    copyright: bool,
    identifiers: Vec<String>,
}

/// What a file's first lines, or its `.license` file, declare.
#[derive(Default)]
struct Header {
    copyright: bool,
    identifiers: Vec<String>,
}

fn check(root: &Path) -> u8 {
    let Some(files) = tracked(root) else {
        println!("meow-licence check: unchecked: the tracked files can't be listed");
        return UNCHECKED;
    };
    let mut out = Vec::new();
    let annotations = match annotations(root) {
        Ok(found) => found,
        Err(reason) => {
            println!("meow-licence check: unchecked: REUSE.toml can't be read ({reason})");
            return UNCHECKED;
        }
    };
    for annotation in &annotations {
        if annotation.precedence != Precedence::Aggregate
            && annotation.copyright != !annotation.identifiers.is_empty()
        {
            out.push(half("REUSE.toml: an annotation", annotation.copyright));
        }
    }
    let declared = declared_header(root, &mut out);
    let mut in_use: BTreeSet<String> = BTreeSet::new();
    let mut headed = false;
    for file in &files {
        // A licence text, the bulk declaration and a `.license` file are what
        // declares licensing, and need no declaration of their own.
        if is_licence_text(file) || file == "REUSE.toml" || file.ends_with(".license") {
            continue;
        }
        let matching: Vec<&Annotation> = annotations
            .iter()
            .filter(|a| a.paths.iter().any(|glob| glob.is_match(file)))
            .collect();
        let overridden = matching
            .iter()
            .rev()
            .find(|a| a.precedence != Precedence::Aggregate)
            .is_some_and(|a| a.precedence == Precedence::Override);
        let header = if overridden {
            Header::default()
        } else {
            header(root, file)
        };
        let header_present = header.copyright || !header.identifiers.is_empty();
        headed |= header_present;
        let mut copyright = false;
        let mut ids: BTreeSet<String> = BTreeSet::new();
        let mut include_header = !overridden;
        for annotation in &matching {
            match annotation.precedence {
                Precedence::Closest => {
                    if header_present {
                        copyright = false;
                        ids.clear();
                        include_header = true;
                    } else {
                        copyright = annotation.copyright;
                        ids = annotation.identifiers.iter().cloned().collect();
                        include_header = false;
                    }
                }
                Precedence::Override => {
                    copyright = annotation.copyright;
                    ids = annotation.identifiers.iter().cloned().collect();
                    include_header = false;
                }
                Precedence::Aggregate => {
                    copyright |= annotation.copyright;
                    ids.extend(annotation.identifiers.iter().cloned());
                }
            }
        }
        if include_header && header_present {
            copyright |= header.copyright;
            ids.extend(header.identifiers.iter().cloned());
        }
        in_use.extend(ids.iter().cloned());
        if copyright && !ids.is_empty() {
            continue;
        }
        if !copyright && ids.is_empty() {
            out.push(format!("{file}: no licensing declaration covers it"));
        } else if include_header && header_present {
            out.push(half(&format!("{file}: the header"), copyright));
        } else if !matching.iter().any(|a| {
            a.precedence != Precedence::Aggregate && a.copyright != !a.identifiers.is_empty()
        }) {
            out.push(half(&format!("{file}: REUSE.toml"), copyright));
        }
    }
    if annotations.is_empty() && !declared && !headed {
        println!(
            "meow-licence check: licensing is undeclared: no REUSE.toml, no [licence], and no header"
        );
        return UNCHECKED;
    }
    out.extend(licence_texts(root, &in_use));
    for finding in &out {
        println!("{finding}");
    }
    let plural = if out.len() == 1 { "" } else { "s" };
    println!(
        "{} files, {} licensing finding{plural}",
        files.len(),
        out.len()
    );
    if out.is_empty() { CLEAN } else { FOUND }
}

/// A declaration naming one half of a licensing statement and not the other
/// (REQ-1022).
fn half(what: &str, has_copyright: bool) -> String {
    if has_copyright {
        format!("{what} names a copyright and no licence identifier")
    } else {
        format!("{what} names a licence and no copyright")
    }
}

/// The files the repository's version control tracks, relative to its root,
/// excluding submodule gitlinks (`160000`).
fn tracked(root: &Path) -> Option<Vec<String>> {
    let done = profile::reading_git()
        .current_dir(root)
        .args(["ls-files", "-s", "-z"])
        .output()
        .ok()?;
    if !done.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&done.stdout);
    let mut unique = BTreeSet::new();
    for entry in text.split('\0').filter(|entry| !entry.is_empty()) {
        let Some((meta, path)) = entry.split_once('\t') else {
            continue;
        };
        let mode = meta.split_whitespace().next().unwrap_or("");
        if mode == "160000" || path.is_empty() {
            continue;
        }
        unique.insert(path.to_string());
    }
    Some(unique.into_iter().collect())
}

/// A licence text is the licence itself, and needs no declaration.
fn is_licence_text(file: &str) -> bool {
    if file.starts_with("LICENSES/") {
        return true;
    }
    let name = file.rsplit('/').next().unwrap_or(file);
    let (stem, extension) = match name.split_once('.') {
        Some((stem, extension)) => (stem, extension.to_ascii_lowercase()),
        None => (name, String::new()),
    };
    // A text's extension, if it has one, names a text format: a source file
    // called licence.rs is code about licences, not a licence.
    let textual = ["", "txt", "md", "rst", "html"].contains(&extension.as_str());
    let stem = stem.to_ascii_uppercase();
    textual
        && ["LICENSE", "LICENCE", "COPYING"]
            .iter()
            .any(|text| stem == *text || stem.starts_with(&format!("{text}-")))
}

fn annotations(root: &Path) -> Result<Vec<Annotation>, String> {
    let path = root.join("REUSE.toml");
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let table: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| e.message().to_string())?;
    let mut out = Vec::new();
    for entry in table
        .get("annotations")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
    {
        let Some(entry) = entry.as_table() else {
            continue;
        };
        let paths = match entry.get("path") {
            Some(toml::Value::String(one)) => vec![one.clone()],
            Some(toml::Value::Array(many)) => many
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect(),
            _ => Vec::new(),
        };
        let copyright = entry
            .get("SPDX-FileCopyrightText")
            .is_some_and(|v| !is_empty(v));
        let identifiers = match entry.get("SPDX-License-Identifier") {
            Some(toml::Value::String(expression)) => identifiers_in(expression),
            _ => Vec::new(),
        };
        let precedence = match entry.get("precedence").and_then(toml::Value::as_str) {
            Some("aggregate") => Precedence::Aggregate,
            Some("toml" | "override") => Precedence::Override,
            _ => Precedence::Closest,
        };
        out.push(Annotation {
            paths: paths.iter().map(|glob| glob_regex(glob)).collect(),
            precedence,
            copyright,
            identifiers,
        });
    }
    Ok(out)
}

fn is_empty(value: &toml::Value) -> bool {
    match value {
        toml::Value::String(text) => text.trim().is_empty(),
        toml::Value::Array(items) => items.is_empty(),
        _ => false,
    }
}

/// A REUSE glob as a pattern: `**` crosses zero or more directories, `*` stays in one.
fn glob_regex(glob: &str) -> Regex {
    let mut pattern = String::from("^");
    let mut chars = glob.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '*' if chars.peek() == Some(&'*') => {
                chars.next();
                if chars.peek() == Some(&'/') {
                    chars.next();
                    pattern.push_str("(?:.*/)?");
                } else {
                    pattern.push_str(".*");
                }
            }
            '*' => pattern.push_str("[^/]*"),
            '?' => pattern.push_str("[^/]"),
            other => pattern.push_str(&regex::escape(&other.to_string())),
        }
    }
    pattern.push('$');
    Regex::new(&pattern).unwrap_or_else(|_| Regex::new("$^").expect("a pattern matching nothing"))
}

/// The licence identifiers in an SPDX expression, such as `MIT OR Apache-2.0`.
fn identifiers_in(expression: &str) -> Vec<String> {
    expression
        .split(|c: char| c.is_whitespace() || c == '(' || c == ')')
        .filter(|word| !word.is_empty() && !["AND", "OR", "WITH"].contains(word))
        .map(str::to_string)
        .collect()
}

/// What a file declares in its first lines, or in the `.license` file beside it.
fn header(root: &Path, file: &str) -> Header {
    let mut found = read_header(&root.join(format!("{file}.license")));
    if !found.copyright && found.identifiers.is_empty() {
        found = read_header(&root.join(file));
    }
    found
}

fn read_header(path: &Path) -> Header {
    let Ok(file) = std::fs::File::open(path) else {
        return Header::default();
    };
    let mut reader = BufReader::new(file.take(MAX_HEADER_BYTES));
    let mut buf = Vec::new();
    let mut found = Header::default();
    for _ in 0..HEADER_LINES {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let line = String::from_utf8_lossy(&buf);
        if line.contains(COPYRIGHT) {
            found.copyright = true;
        }
        if let Some((_, expression)) = line.split_once(IDENTIFIER) {
            let expression = expression
                .trim()
                .trim_end_matches(|c: char| "*/->#;".contains(c))
                .trim();
            found.identifiers.extend(identifiers_in(expression));
        }
    }
    found
}

/// Whether the profile declares a header, and a finding where the declared
/// header states half of what a licensing declaration must (REQ-1022).
fn declared_header(root: &Path, out: &mut Vec<String>) -> bool {
    let read = profile::read(root);
    for line in profile::report(&read) {
        println!("meow-licence check: {line}");
    }
    let Profile::Parsed(table, _) = read else {
        return false;
    };
    let Some(lines) = table
        .get("licence")
        .and_then(|t| t.get("header"))
        .and_then(|h| h.as_array())
    else {
        return false;
    };
    let lines: Vec<&str> = lines.iter().filter_map(|l| l.as_str()).collect();
    let copyright = lines.iter().any(|l| l.contains(COPYRIGHT));
    let identifier = lines.iter().any(|l| l.contains(IDENTIFIER));
    if copyright != identifier {
        out.push(half(
            ".meowpaw/profile.toml: the declared header",
            copyright,
        ));
    }
    true
}

/// Each licence text no declaration uses, and each identifier in use with no
/// text, where the repository keeps `LICENSES/` (REQ-3062).
fn licence_texts(root: &Path, in_use: &BTreeSet<String>) -> Vec<String> {
    let directory = root.join("LICENSES");
    let Ok(entries) = std::fs::read_dir(&directory) else {
        return Vec::new();
    };
    let mut texts = BTreeSet::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if let Some(id) = name.rsplit_once('.').map(|(stem, _)| stem.to_string()) {
            texts.insert(id);
        }
    }
    let mut out = Vec::new();
    for id in texts.difference(in_use) {
        out.push(format!("LICENSES/{id}.txt: no declaration uses {id}"));
    }
    for id in in_use.difference(&texts) {
        out.push(format!("LICENSES/: {id} is in use and has no text"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_double_star_crosses_directories_and_a_single_one_does_not() {
        assert!(glob_regex("project/**").is_match("project/adrs/ADR-1000.md"));
        assert!(glob_regex("docs/*.md").is_match("docs/README.md"));
        assert!(!glob_regex("docs/*.md").is_match("docs/sub/page.md"));
    }

    #[test]
    fn an_expression_yields_its_identifiers() {
        assert_eq!(
            identifiers_in("(MIT OR Apache-2.0) WITH LLVM-exception"),
            ["MIT", "Apache-2.0", "LLVM-exception"]
        );
    }

    #[test]
    fn a_licence_text_needs_no_declaration() {
        assert!(is_licence_text("LICENSE"));
        assert!(is_licence_text("LICENSES/MIT.txt"));
        assert!(is_licence_text("COPYING.md"));
        assert!(!is_licence_text("src/licence.rs"));
    }

    #[test]
    fn double_star_slash_matches_zero_directories() {
        // BUG-1870, REQ-3058: `**/*.md` matches root files and `foo/**/bar.txt` matches `foo/bar.txt`.
        assert!(glob_regex("**/*.md").is_match("README.md"));
        assert!(glob_regex("**/*.md").is_match("docs/README.md"));
        assert!(glob_regex("foo/**/bar.txt").is_match("foo/bar.txt"));
        assert!(glob_regex("foo/**/bar.txt").is_match("foo/a/b/bar.txt"));
        assert!(!glob_regex("foo/**/bar.txt").is_match("foox/bar.txt"));
    }

    #[test]
    fn reuse_toml_override_ignores_file_header_and_later_annotation_wins() {
        // BUG-1870, REQ-3058, REQ-3062: `precedence = "override"` supersedes file headers, and later annotations win.
        let dir = std::env::temp_dir().join(format!("meow-licence-bug1870-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("LICENSES")).unwrap();
        std::fs::write(dir.join("LICENSES/Apache-2.0.txt"), "Apache 2.0\n").unwrap();
        std::fs::write(
            dir.join("REUSE.toml"),
            r#"version = 1

[[annotations]]
path = "**"
precedence = "closest"
SPDX-FileCopyrightText = "2026 Author"
SPDX-License-Identifier = "MIT"

[[annotations]]
path = "fixture.txt"
precedence = "override"
SPDX-FileCopyrightText = "2026 Author"
SPDX-License-Identifier = "Apache-2.0"
"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("fixture.txt"),
            "// SPDX-FileCopyrightText: 2026 Other\n// SPDX-License-Identifier: GPL-3.0-only\n",
        )
        .unwrap();
        let git = |args: &[&str]| {
            assert!(
                profile::reading_git()
                    .current_dir(&dir)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        git(&["init", "-q"]);
        git(&["add", "-A"]);
        let code = check(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            code, CLEAN,
            "override annotation should supersede GPL-3.0-only header and later annotation should supersede MIT"
        );
    }

    #[test]
    fn empty_annotation_and_override_plus_aggregate_are_handled_strictly() {
        let dir = std::env::temp_dir().join(format!("meow-licence-r1-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("LICENSES")).unwrap();
        std::fs::write(dir.join("LICENSES/Apache-2.0.txt"), "Apache 2.0\n").unwrap();
        std::fs::write(
            dir.join("REUSE.toml"),
            r#"version = 1

[[annotations]]
path = "empty.txt"

[[annotations]]
path = "both.txt"
precedence = "override"
SPDX-FileCopyrightText = "2026 Author"
SPDX-License-Identifier = "Apache-2.0"

[[annotations]]
path = "both.txt"
precedence = "aggregate"
SPDX-FileCopyrightText = "2026 Co-Author"
"#,
        )
        .unwrap();
        std::fs::write(dir.join("empty.txt"), "no header\n").unwrap();
        std::fs::write(
            dir.join("both.txt"),
            "// SPDX-FileCopyrightText: 2026 Other\n// SPDX-License-Identifier: GPL-3.0-only\n",
        )
        .unwrap();
        let git = |args: &[&str]| {
            assert!(
                profile::reading_git()
                    .current_dir(&dir)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        git(&["init", "-q"]);
        git(&["add", "-A"]);
        // empty.txt must fail (not silently pass), while both.txt must not leak GPL-3.0-only.
        let code = check(&dir);
        assert_eq!(
            code, FOUND,
            "empty annotation must report an unlicensed file"
        );
        std::fs::write(
            dir.join("empty.txt"),
            "// SPDX-FileCopyrightText: 2026 Author\n// SPDX-License-Identifier: Apache-2.0\n",
        )
        .unwrap();
        let code2 = check(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            code2, CLEAN,
            "override followed by aggregate must not re-enable overridden GPL-3.0-only header"
        );
    }
}
