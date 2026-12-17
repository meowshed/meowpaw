// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! `meow-markdown`: whether a work tree holds a Markdown corpus, what it
//! configured, the `[stages]` table that configuration binds, and the settings
//! behind its stages that are missing or have no effect (SPC-1195).
//!
//! `status`, `bind` and `check` read the files git tracks, run git alone and
//! write nothing (SPC-1190), so detection and binding start none of the tools
//! they name. `links` runs lychee and classifies each result from its JSON.

use crate::detect::{self, Marker};
use crate::pack::{self, Binding, Candidate};
use crate::profile::{self, Profile};
use std::collections::BTreeSet;
use std::path::PathBuf;
use yaml_rust2::{Yaml, YamlLoader};

const UNRESOLVED: u8 = 3;
const FOUND: u8 = 1;
const USAGE: &str =
    "usage: meow-markdown status | bind | check | links [<input>...] | diagrams [<input>...]";
const KNOWN_TARGETS: [&str; 7] = [
    "github",
    "gitlab",
    "mkdocs",
    "docusaurus",
    "hugo",
    "mdbook",
    "obsidian",
];
const SITE_GENERATORS: [(&str, &str); 3] = [
    ("mkdocs.yml", "MkDocs"),
    ("book.toml", "mdBook"),
    ("hugo.toml", "Hugo"),
];
const MISE_CONFIGURATION: [&str; 6] = [
    "mise.toml",
    ".mise.toml",
    "mise/config.toml",
    ".mise/config.toml",
    ".config/mise/config.toml",
    ".config/mise.toml",
];
const TASKFILES: [&str; 8] = [
    "Taskfile.yml",
    "taskfile.yml",
    "Taskfile.yaml",
    "taskfile.yaml",
    "Taskfile.dist.yml",
    "taskfile.dist.yml",
    "Taskfile.dist.yaml",
    "taskfile.dist.yaml",
];

/// What each subcommand determines, what a person reads in its place, and its
/// kinds of line (SPC-1080).
pub(crate) const HELP: [crate::help::Entry; 5] = [
    crate::help::Entry {
        name: "status",
        determines: "how Markdown is configured in this repository",
        by_hand: "list the tracked `.md` files and the markdownlint, prettier and render-target files beside them",
        lines: "meow-markdown profile: unresolved: markdown render markdownlint scope: marker: other lychee <path>",
        json: "",
    },
    crate::help::Entry {
        name: "bind",
        determines: "the `[stages]` lines that bind each stage to a Markdown tool the repository configures",
        by_hand: "match each configuration file with the tool that reads it, and write that tool's command for its stage",
        lines: "meow-markdown profile: unresolved: # [stages] format lint test build",
        json: "",
    },
    crate::help::Entry {
        name: "check",
        determines: "whether the Markdown configuration files agree with each other",
        by_hand: "read each markdownlint configuration and the render target against the skill's rules",
        lines: "meow-markdown profile: unresolved: <path> no markdownlint link skipped,",
        json: "",
    },
    crate::help::Entry {
        name: "links",
        determines: "whether each link in the given files resolves",
        by_hand: "open each link in the files, with `lychee` where it is installed",
        lines: "meow-markdown profile: unresolved: tool skipped, every no findings: unreachable, unresolved, <path> left evidence:",
        json: "",
    },
    crate::help::Entry {
        name: "diagrams",
        determines: "whether each `mermaid` block parses and no record document embeds an image",
        by_hand: "render each `mermaid` block with `mmdc`, and search the record's documents for image links to a `.png` or `.svg` file",
        lines: "meow-markdown profile: unresolved: tool no findings <path>",
        json: "",
    },
];

pub fn main(args: &[String]) -> u8 {
    if let Some(code) = crate::help::answer("meow-markdown", &HELP, args) {
        return code;
    }
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["status"] => status(),
        ["bind"] => bind(),
        ["check"] => check(),
        ["links", inputs @ ..] => links(inputs),
        ["diagrams", inputs @ ..] => diagrams(inputs),
        _ => {
            eprintln!("{USAGE}");
            2
        }
    }
}

/// The work tree as the program reads it: its root, what git tracks and the profile.
struct Corpus {
    root: PathBuf,
    tracked: BTreeSet<String>,
    profile: toml::Table,
}

impl Corpus {
    /// The corpus, or the reason it can't be read, in the order SPC-1195 lists
    /// them. `say` gets the profile's state and its unknown keys (SPC-1080).
    fn read(say: fn(&str)) -> Result<Corpus, String> {
        let root = profile::repository_root();
        let root = std::fs::canonicalize(&root).unwrap_or(root);
        let mut tracked = BTreeSet::new();
        if let Ok(done) = profile::reading_git()
            .args(["ls-files", "-z"])
            .current_dir(&root)
            .output()
        {
            for path in done.stdout.split(|b| *b == 0).filter(|p| !p.is_empty()) {
                tracked.insert(String::from_utf8_lossy(path).into_owned());
            }
        }
        if !detected(&tracked) {
            return Err("not a Markdown repository".into());
        }
        let read = profile::read(&root);
        for line in profile::report(&read) {
            say(&line);
        }
        let profile = match read {
            Profile::Absent => return Err(format!("no profile at {}", profile::PROFILE)),
            Profile::Unparseable(message) => {
                return Err(format!("the profile doesn't parse: {message}"));
            }
            Profile::Parsed(table, _) => table,
        };
        Ok(Corpus {
            root,
            tracked,
            profile,
        })
    }

    /// Tracked files whose name, wherever they lie, satisfies `test`.
    fn named(&self, test: impl Fn(&str) -> bool) -> Vec<&str> {
        self.tracked
            .iter()
            .map(String::as_str)
            .filter(|path| test(file_name(path)))
            .collect()
    }

    /// Tracked files at the root whose name satisfies `test`.
    fn at_root(&self, test: impl Fn(&str) -> bool) -> Vec<&str> {
        self.tracked
            .iter()
            .map(String::as_str)
            .filter(|path| !path.contains('/') && test(path))
            .collect()
    }

    fn prettier(&self) -> Vec<&str> {
        let mut found =
            self.named(|n| n.starts_with(".prettierrc") || n.starts_with("prettier.config."));
        let keyed = self.tracked.contains("package.json")
            && std::fs::read_to_string(self.root.join("package.json"))
                .ok()
                .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
                .is_some_and(|json| json.get("prettier").is_some());
        if keyed {
            found.push("package.json");
        }
        found
    }

    fn mdformat(&self) -> Vec<&str> {
        self.at_root(|n| n == ".mdformat.toml")
    }

    fn markdownlint(&self) -> Vec<&str> {
        self.named(|n| n.starts_with(".markdownlint-cli2.") || n.starts_with(".markdownlint."))
    }

    /// Each `.markdownlintrc`, which markdownlint-cli alone reads, and only
    /// in the directory it runs from (SPC-1195).
    fn markdownlintrc(&self) -> Vec<&str> {
        self.named(|n| n == ".markdownlintrc")
    }

    fn remark(&self) -> Vec<&str> {
        self.named(|n| n.starts_with(".remarkrc"))
    }

    fn textlint(&self) -> Vec<&str> {
        self.named(|n| n.starts_with(".textlintrc"))
    }

    fn lychee(&self) -> Option<&str> {
        self.at_root(|n| n == "lychee.toml").into_iter().next()
    }

    /// Each site generator's configuration at the root, with the generator's name.
    fn sites(&self) -> Vec<(&str, &'static str)> {
        let mut found: Vec<(&str, &'static str)> = SITE_GENERATORS
            .iter()
            .filter(|(file, _)| self.tracked.contains(*file))
            .map(|(file, name)| (*file, *name))
            .collect();
        found.extend(
            self.at_root(|n| n.starts_with("docusaurus.config."))
                .into_iter()
                .map(|file| (file, "Docusaurus")),
        );
        found
    }

    /// Each runner's configuration, with the pack that reads its tasks.
    fn runners(&self) -> Vec<(&str, &'static str, &'static str)> {
        let mut found = Vec::new();
        for file in MISE_CONFIGURATION {
            if let Some(path) = self.tracked.get(file) {
                found.push((path.as_str(), "mise", "meow-mise"));
            }
        }
        for file in TASKFILES {
            if let Some(path) = self.tracked.get(file) {
                found.push((path.as_str(), "Task", "meow-gotask"));
            }
        }
        found
    }

    /// Whether any tracked document holds a `mermaid` block (REQ-2292).
    fn mermaid_blocks(&self) -> bool {
        self.tracked
            .iter()
            .filter(|path| path.ends_with(".md"))
            .filter_map(|path| std::fs::read_to_string(self.root.join(path)).ok())
            .any(|text| !scan(&text).blocks.is_empty())
    }

    /// The directory the record lives in, `[record] root` or `project`.
    fn record_root(&self) -> String {
        self.profile
            .get("record")
            .and_then(|r| r.get("root"))
            .and_then(toml::Value::as_str)
            .unwrap_or("project")
            .trim_matches('/')
            .trim_start_matches("./")
            .to_string()
    }

    fn declared(&self, verb: &str) -> bool {
        crate::profile::stages(&self.profile)
            .and_then(toml::Value::as_table)
            .is_some_and(|stages| stages.contains_key(verb))
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Two tracked `*.md` files, or any `.markdownlint*` file (REQ-2352): a lone
/// README is no corpus, and a markdownlint file says the repository lints one.
fn detected(tracked: &BTreeSet<String>) -> bool {
    let markdown = tracked.iter().filter(|p| p.ends_with(".md")).count();
    markdown >= 2
        || tracked
            .iter()
            .any(|p| file_name(p).starts_with(".markdownlint"))
}

/// Each tracked markdownlint file, which makes its directory a linted corpus;
/// where the repository tracks none, two tracked `*.md` files make the root
/// one (REQ-2352, REQ-3048). It reads paths alone, so no tool starts.
pub(crate) fn markers(tracked: &BTreeSet<String>) -> Vec<Marker> {
    let linted: Vec<Marker> = tracked
        .iter()
        .filter(|path| file_name(path).starts_with(".markdownlint"))
        .map(|path| Marker {
            file: path.clone(),
            directory: detect::directory_of(path),
        })
        .collect();
    let count = tracked.iter().filter(|p| p.ends_with(".md")).count();
    if linted.is_empty() && count >= 2 {
        return vec![Marker {
            file: format!("*.md, {count} tracked"),
            directory: ".".to_string(),
        }];
    }
    linted
}

/// Which markdownlint front end reads a configuration file, by its name.
fn readers(path: &str) -> Option<&'static str> {
    let name = file_name(path);
    if name.starts_with(".markdownlint-cli2.") {
        Some("markdownlint-cli2 alone")
    } else if name == ".markdownlintrc" {
        Some("markdownlint-cli alone, run in its directory")
    } else if name.starts_with(".markdownlint.") {
        Some("markdownlint-cli2 and markdownlint-cli")
    } else {
        None
    }
}

fn status() -> u8 {
    println!("meow-markdown status");
    let corpus = match Corpus::read(|line| println!("{line}")) {
        Ok(corpus) => corpus,
        Err(reason) => {
            println!("unresolved: {reason}");
            return UNRESOLVED;
        }
    };
    let count = corpus.tracked.iter().filter(|p| p.ends_with(".md")).count();
    println!("markdown files: {count} tracked");
    let target = corpus
        .profile
        .get("markdown")
        .and_then(|m| m.get("target"))
        .and_then(toml::Value::as_str)
        .filter(|t| !t.is_empty());
    match target {
        Some(t) if KNOWN_TARGETS.contains(&t) => println!("render target: {t}, known to the skill"),
        Some(t) => println!("render target: {t}, declared and unknown to the skill"),
        None => println!("render target: not declared in [markdown] target"),
    }
    if corpus.markdownlint().is_empty() && corpus.markdownlintrc().is_empty() {
        println!("markdownlint configuration: none tracked");
    }
    // One report for each directory a marker activates, naming the part
    // that holds it (REQ-3048).
    let parts = detect::parts(&corpus.root);
    for (directory, files) in detect::by_directory(&markers(&corpus.tracked)) {
        println!("{}", detect::scope(&parts, &directory));
        for file in files {
            match readers(&file) {
                Some(readers) => println!("marker: {file}: read by {readers}"),
                None => println!("marker: {file}"),
            }
        }
    }
    let mut tools = Vec::new();
    for (files, tool) in [
        (corpus.prettier(), "prettier"),
        (corpus.mdformat(), "mdformat"),
        (corpus.remark(), "remark-lint"),
        (corpus.textlint(), "textlint"),
    ] {
        tools.extend(files.into_iter().map(|file| format!("  {file}: {tool}")));
    }
    if let Some(file) = corpus.lychee() {
        tools.push(format!("  {file}: lychee"));
    }
    for (file, name) in corpus.sites() {
        tools.push(format!("  {file}: {name}, a site generator"));
    }
    if tools.is_empty() {
        println!("other tools configured: none recognised");
    } else {
        println!("other tools configured:");
        for line in tools {
            println!("{line}");
        }
    }
    if let Some(file) = corpus.lychee() {
        let cached = std::fs::read_to_string(corpus.root.join(file))
            .ok()
            .and_then(|text| text.parse::<toml::Table>().ok())
            .and_then(|table| table.get("cache").and_then(toml::Value::as_bool))
            == Some(true);
        if cached {
            println!("lychee writes .lycheecache at the root, since {file} sets cache = true");
        }
    }
    0
}

/// A `[stages]` table bound from what the repository committed, never from
/// what is installed, and printed, never written (ADR-1900). It exits 0 once
/// the table is printed, because a stage printed with its reason is settled.
fn bind() -> u8 {
    // What `bind` prints is pasted into the profile, so the state goes to
    // standard error.
    let corpus = match Corpus::read(|line| eprintln!("{line}")) {
        Ok(corpus) => corpus,
        Err(reason) => {
            println!("meow-markdown bind");
            println!("unresolved: {reason}");
            return UNRESOLVED;
        }
    };
    println!("# meow-markdown bind: paste what follows into .meowpaw/profile.toml");
    println!("[stages]");
    let owned = |files: Vec<&str>| files.into_iter().map(str::to_string).collect::<Vec<_>>();
    let format = pack::choose(
        "format",
        &[
            Candidate::new(
                "prettier",
                "prettier --check '**/*.md'",
                owned(corpus.prettier()),
            ),
            Candidate::new("mdformat", "mdformat --check .", owned(corpus.mdformat())),
        ],
        ".prettierrc*, prettier.config.*, a prettier key in package.json and .mdformat.toml",
    );
    let others: Vec<(&str, &str)> = corpus
        .remark()
        .into_iter()
        .map(|file| (file, "remark-lint"))
        .chain(corpus.textlint().into_iter().map(|file| (file, "textlint")))
        .collect();
    let front_ends = [
        Candidate::new(
            "markdownlint-cli2",
            "markdownlint-cli2 '**/*.md'",
            owned(corpus.markdownlint()),
        ),
        Candidate::new(
            "markdownlint",
            "markdownlint '**/*.md'",
            owned(corpus.at_root(|n| n == ".markdownlintrc")),
        ),
    ];
    let lint = if front_ends.iter().any(|c| !c.configured_by.is_empty()) {
        pack::choose("lint", &front_ends, "")
            .note("meow-markdown check runs the settings checks; this lint command doesn't")
    } else if others.is_empty() {
        Binding::bound("lint", "meow-markdown", "meow-markdown check")
    } else {
        Binding::unbound(
            "lint",
            "looked for .markdownlint-cli2.*, .markdownlint.* and .markdownlintrc, and found only a linter this pack binds no command for",
        )
    };
    let check = if corpus.mermaid_blocks() {
        Binding::bound("check", "meow-markdown", "meow-markdown diagrams")
    } else {
        Binding::unresolved("check", "Markdown has no types")
    };
    let test = pack::choose(
        "test",
        &[Candidate::new(
            "lychee",
            "meow-markdown links",
            corpus.lychee().into_iter().map(str::to_string).collect(),
        )],
        "lychee.toml",
    );
    let build = match corpus.sites().first() {
        Some((file, _)) => Binding::unbound("build", &format!("{file} configures a site build")),
        None => Binding::unbound(
            "build",
            "looked for mkdocs.yml, book.toml, hugo.toml and docusaurus.config.*",
        ),
    };
    for binding in [format, lint] {
        if !corpus.declared(&binding.stage) {
            binding.lines().iter().for_each(|line| println!("{line}"));
        }
    }
    for (file, linter) in &others {
        println!("# {file} configures {linter}, which this pack binds no command for");
    }
    for binding in [check, test, build] {
        if !corpus.declared(&binding.stage) {
            binding.lines().iter().for_each(|line| println!("{line}"));
        }
    }
    for (file, runner, pack) in corpus.runners() {
        println!(
            "# {file} configures {runner}; to bind a stage to its tasks, run {pack} bind, since this pack doesn't read them"
        );
    }
    0
}

/// The findings in the settings behind the stages: a missing render target
/// (REQ-2452), a markdownlint configuration the `lint` stage lacks, ignores or
/// never applies (REQ-2434), and a link check that leaves its network
/// behaviour undeclared (REQ-2454). It reads the profile and the tracked
/// files, and exits 1 on any finding.
fn check() -> u8 {
    println!("meow-markdown check");
    let corpus = match Corpus::read(|line| println!("{line}")) {
        Ok(corpus) => corpus,
        Err(reason) => {
            println!("unresolved: {reason}");
            return UNRESOLVED;
        }
    };
    let (unresolved, findings): (Vec<String>, Vec<String>) = findings(&corpus)
        .into_iter()
        .partition(|line| line.starts_with("unresolved: "));
    if findings.is_empty() && !unresolved.is_empty() {
        unresolved.iter().for_each(|line| println!("{line}"));
        return UNRESOLVED;
    }
    if findings.is_empty() {
        let clean = pack::Clean {
            said: "no findings".into(),
            groups: CHECKS.iter().map(|c| c.to_string()).collect(),
            hides_below_a_level: false,
            level: None,
        };
        match clean.line() {
            Ok(line) => println!("{line}"),
            Err(reason) => println!("unresolved: {reason}"),
        }
        return 0;
    }
    for line in findings.iter().chain(&unresolved) {
        println!("{line}");
    }
    FOUND
}

/// The fenced `mermaid` blocks of a document, each with the line its fence
/// opens on, and the image links it embeds, each with its line and target.
#[derive(Default)]
struct Scanned {
    blocks: Vec<(usize, String)>,
    images: Vec<(usize, String)>,
}

/// Reads a document's fences and image links. An image link inside a fence
/// is code and not an image, so it is skipped.
fn scan(text: &str) -> Scanned {
    let mut found = Scanned::default();
    let mut open: Option<(char, usize, bool)> = None;
    let mut block = String::new();
    let mut started = 0;
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        let fence = trimmed.chars().next().filter(|c| matches!(c, '`' | '~'));
        let run = fence.map_or(0, |c| trimmed.chars().take_while(|x| *x == c).count());
        match open {
            Some((mark, length, mermaid)) => {
                let closes = fence == Some(mark)
                    && run >= length
                    && trimmed[run..].trim().is_empty()
                    && indent < 4;
                if closes {
                    if mermaid {
                        found.blocks.push((started, std::mem::take(&mut block)));
                    }
                    open = None;
                } else if mermaid {
                    block.push_str(line);
                    block.push('\n');
                }
            }
            None => {
                let backtick_info_has_backtick = fence == Some('`') && trimmed[run..].contains('`');
                if run >= 3 && indent < 4 && !backtick_info_has_backtick {
                    let word = trimmed[run..].split_whitespace().next().unwrap_or("");
                    let mermaid = word.eq_ignore_ascii_case("mermaid");
                    open = Some((fence.unwrap_or('`'), run, mermaid));
                    started = number;
                    block.clear();
                } else {
                    for target in image_targets(line) {
                        found.images.push((number, target));
                    }
                }
            }
        }
    }
    found
}

/// Removes inline CommonMark backtick code spans from `line` so examples such
/// as `` `![diagram](diagram.png)` `` are not read as live images.
fn strip_code_spans(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            let start = i;
            while i < bytes.len() && bytes[i] == b'`' {
                i += 1;
            }
            let ticks = i - start;
            // Find matching closing run of exact length `ticks`.
            let mut j = i;
            let mut closed = None;
            while j < bytes.len() {
                if bytes[j] == b'`' {
                    let cstart = j;
                    while j < bytes.len() && bytes[j] == b'`' {
                        j += 1;
                    }
                    if j - cstart == ticks {
                        closed = Some(j);
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            if let Some(end) = closed {
                i = end;
            } else {
                out.push_str(&line[start..i]);
            }
        } else {
            let ch = line[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

/// The targets of the Markdown image links on a line that name a `.png` or
/// `.svg` file, ignoring a query or a fragment and inline code spans (REQ-2290).
fn image_targets(line: &str) -> Vec<String> {
    let stripped = strip_code_spans(line);
    let mut targets = Vec::new();
    let mut rest = stripped.as_str();
    while let Some(at) = rest.find("![") {
        rest = &rest[at + 2..];
        let Some(close) = rest.find("](") else {
            break;
        };
        let after = &rest[close + 2..];
        let Some(end) = after.find(')') else {
            break;
        };
        let target = after[..end]
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches(|c| c == '<' || c == '>');
        let path = target.split(['?', '#']).next().unwrap_or("").to_lowercase();
        if path.ends_with(".png") || path.ends_with(".svg") {
            targets.push(target.to_string());
        }
        rest = &after[end..];
    }
    targets
}

/// Parses each `mermaid` block of the tracked Markdown, or of the inputs
/// given, with `mmdc`, writing its files outside the working tree, and reports
/// an image link to a `.png` or `.svg` file in a document under the record's
/// root (REQ-2304, REQ-2290).
fn diagrams(inputs: &[&str]) -> u8 {
    println!("meow-markdown diagrams");
    let corpus = match Corpus::read(|line| println!("{line}")) {
        Ok(corpus) => corpus,
        Err(reason) => {
            println!("unresolved: {reason}");
            return UNRESOLVED;
        }
    };
    let files: Vec<String> = if inputs.is_empty() {
        corpus
            .tracked
            .iter()
            .filter(|path| path.ends_with(".md"))
            .cloned()
            .collect()
    } else {
        inputs.iter().map(|path| path.to_string()).collect()
    };
    let record = corpus.record_root();
    let mut findings = Vec::new();
    let mut blocks = Vec::new();
    for file in &files {
        let Ok(text) = std::fs::read_to_string(corpus.root.join(file)) else {
            continue;
        };
        let scanned = scan(&text);
        let normalised = file.replace('\\', "/");
        let normalised = normalised.trim_start_matches("./");
        if !record.is_empty() && normalised.starts_with(&format!("{record}/")) {
            for (line, target) in scanned.images {
                findings.push(format!(
                    "{file}:{line}: image {target} embedded; a diagram is a fenced block in the document"
                ));
            }
        }
        for (line, block) in scanned.blocks {
            blocks.push((file.clone(), line, block));
        }
    }
    let mut broken = None;
    if !blocks.is_empty() {
        match parse_blocks(&corpus, &blocks) {
            Ok(failed) => findings.extend(failed),
            Err(line) => broken = Some(line),
        }
    }
    for finding in &findings {
        println!("{finding}");
    }
    if let Some(line) = &broken {
        println!("{line}");
    }
    if !findings.is_empty() {
        return FOUND;
    }
    if broken.is_some() {
        return UNRESOLVED;
    }
    let clean = pack::Clean {
        said: "no findings".into(),
        groups: vec!["the mermaid blocks".into(), "the image links".into()],
        hides_below_a_level: false,
        level: None,
    };
    match clean.line() {
        Ok(line) => println!("{line}"),
        Err(reason) => println!("unresolved: {reason}"),
    }
    0
}

/// One line for each block `mmdc` rejects, or the line saying `mmdc` is absent
/// or broken.
fn parse_blocks(
    corpus: &Corpus,
    blocks: &[(String, usize, String)],
) -> Result<Vec<String>, String> {
    let place = pack::outside("meow-markdown", &corpus.root)
        .map_err(|reason| {
            format!("unresolved: nowhere outside the working tree for mmdc's output: {reason}")
        })?
        .join("diagrams");
    std::fs::create_dir_all(&place)
        .map_err(|error| format!("unresolved: {} can't be made: {error}", place.display()))?;
    let mut failed = Vec::new();
    for (number, (file, line, block)) in blocks.iter().enumerate() {
        let input = place.join(format!("block-{number}.mmd"));
        let output = place.join(format!("block-{number}.svg"));
        std::fs::write(&input, block).map_err(|error| {
            format!("unresolved: {} can't be written: {error}", input.display())
        })?;
        let (input_path, output_path) = (input.to_string_lossy(), output.to_string_lossy());
        let invocation = pack::Invocation::new(
            "check",
            "mmdc",
            &["--quiet", "-i", &input_path, "-o", &output_path],
        );
        let done = pack::run_in(&corpus.root, &invocation, None)?;
        match done.status {
            Some(0) => {}
            Some(1) => {
                let said = String::from_utf8_lossy(&done.stderr);
                let said = said
                    .lines()
                    .map(str::trim)
                    .find(|l| !l.is_empty())
                    .unwrap_or("mmdc rejected the block");
                failed.push(format!(
                    "{file}:{line}: mermaid block doesn't parse: {said}"
                ));
            }
            other => {
                let status =
                    other.map_or("no exit status".to_string(), |c| format!("exit status {c}"));
                return Err(format!(
                    "tool broken: mmdc ended with {status}, checking nothing"
                ));
            }
        }
    }
    Ok(failed)
}

/// What `check` checks, named in its clean report (REQ-2432).
const CHECKS: [&str; 4] = [
    "the render target",
    "the markdownlint settings",
    "the link check's settings",
    "the diagram notation",
];

/// The notations that need a build step to render, which the record refuses
/// (REQ-2294). A notation GitHub renders from the Markdown alone isn't here.
const BUILD_STEP_NOTATIONS: [&str; 8] = [
    "plantuml",
    "graphviz",
    "dot",
    "d2",
    "structurizr",
    "tikz",
    "latex",
    "drawio",
];

fn findings(corpus: &Corpus) -> Vec<String> {
    let mut found = Vec::new();
    let target = corpus
        .profile
        .get("markdown")
        .and_then(|m| m.get("target"))
        .and_then(toml::Value::as_str)
        .unwrap_or("");
    if target.trim().is_empty() {
        found.push("no render target: declare [markdown] target".to_string());
    }
    let lint_commands: Vec<&str> =
        match crate::profile::stages(&corpus.profile).and_then(|v| v.get("lint")) {
            Some(toml::Value::String(s)) => vec![s.as_str()],
            Some(toml::Value::Table(t)) => ["command", "subset"]
                .into_iter()
                .filter_map(|k| t.get(k).and_then(toml::Value::as_str))
                .collect(),
            _ => Vec::new(),
        };
    let configurations = corpus.markdownlint();
    let at_root = corpus.at_root(|n| n.starts_with(".markdownlint.") || n == ".markdownlintrc");
    let mut cli2_defaults = false;
    let mut cli_defaults = false;
    let mut cli_used = false;
    for cmd in &lint_commands {
        let progs = programs(cmd);
        let cmd_words = words(cmd);
        if progs.contains(&"markdownlint-cli2")
            && configurations.is_empty()
            && !names_a_config(&cmd_words)
        {
            cli2_defaults = true;
        }
        let uses_cli = progs
            .iter()
            .any(|p| matches!(*p, "markdownlint" | "markdownlint-cli"));
        if uses_cli {
            cli_used = true;
            if at_root.is_empty() && !names_a_cli_config(&cmd_words) {
                cli_defaults = true;
            }
        }
    }
    if cli2_defaults {
        found.push("markdownlint-cli2 runs its defaults: no configuration file".to_string());
    }
    if cli_defaults {
        found.push("markdownlint runs its defaults: no configuration file".to_string());
    }
    if cli_used {
        for file in configurations.iter().filter(|p| is_cli2(p)) {
            found.push(format!("markdownlint ignores {file}"));
        }
    }
    for dir in configurations
        .iter()
        .map(|p| directory(p))
        .collect::<BTreeSet<_>>()
    {
        let here: Vec<&str> = configurations
            .iter()
            .copied()
            .filter(|p| directory(p) == dir)
            .collect();
        let applied = here.iter().find(|p| !is_cli2(p));
        let place = if dir.is_empty() { "." } else { dir };
        for b in here.iter().filter(|p| is_cli2(p)) {
            let Some(a) = applied else { break };
            match cli2_sets_rules(&corpus.root.join(b)) {
                Some(true) => {
                    found.push(format!(
                        "{place}: {a} and {b} both configure rules; markdownlint-cli2 applies {a}"
                    ));
                    break;
                }
                Some(false) => {}
                None => found.push(format!(
                    "unresolved: {place}: {b} is code that check doesn't run, so whether it configures rules beside {a} isn't known"
                )),
            }
        }
    }
    for finding in link_settings(corpus) {
        if !found.contains(&finding) {
            found.push(finding);
        }
    }
    let notation = corpus
        .profile
        .get("docs")
        .and_then(|d| d.get("diagrams"))
        .and_then(toml::Value::as_str)
        .unwrap_or("")
        .trim()
        .to_lowercase();
    if BUILD_STEP_NOTATIONS.contains(&notation.as_str()) {
        found.push(format!(
            "[docs] diagrams = {notation} needs a build step; the record can't use it"
        ));
    }
    found
}

/// The settings a link check must declare, by their names in `lychee.toml`.
const LINK_SETTINGS: [&str; 3] = ["offline", "max_retries", "cache"];

/// The findings for each stage that runs `lychee` or `meow-markdown links`:
/// a setting neither its settings file nor its flags declare, a settings file
/// that doesn't parse, and a cache the repository's ignore files leave
/// unignored (REQ-2454).
fn link_settings(corpus: &Corpus) -> Vec<String> {
    let mut found = Vec::new();
    let Some(verbs) = crate::profile::stages(&corpus.profile).and_then(toml::Value::as_table)
    else {
        return found;
    };
    let mut stage_commands: Vec<&str> = Vec::new();
    for value in verbs.values() {
        match value {
            toml::Value::String(s) => stage_commands.push(s.as_str()),
            toml::Value::Table(t) => {
                for key in ["command", "subset"] {
                    if let Some(s) = t.get(key).and_then(toml::Value::as_str) {
                        stage_commands.push(s);
                    }
                }
            }
            _ => {}
        }
    }
    for command in stage_commands {
        for part in crate::shell::parts(command) {
            let cmd = crate::shell::command_of(&part.words);
            let Some((&first, args)) = cmd.split_first() else {
                continue;
            };
            let prog = crate::shell::basename(first);
            let words_vec = words_for_lychee(prog, args);
            let refs: Vec<&str> = words_vec.iter().map(String::as_str).collect();
            let direct = refs.first().is_some_and(|w| program(w) == "lychee");
            let links = refs
                .windows(2)
                .any(|pair| program(pair[0]) == "meow-markdown" && pair[1] == "links");
            if !direct && !links {
                continue;
            }
            let flags = if direct {
                LinkFlags::read(&refs[1..])
            } else {
                LinkFlags::default()
            };
            let explicit_config = flags.config.is_some();
            let file = flags.config.clone().unwrap_or_else(|| "lychee.toml".into());
            let mut settings = toml::Table::new();
            match std::fs::read_to_string(corpus.root.join(&file)) {
                Ok(text) => match text.parse::<toml::Table>() {
                    Ok(table) => settings = table,
                    Err(error) => {
                        let message = error.message().replace('\n', " ");
                        found.push(format!("{file} doesn't parse as TOML: {message}"));
                        continue;
                    }
                },
                Err(error) if explicit_config => {
                    found.push(format!("{file} can't be read: {error}"));
                    continue;
                }
                Err(_) => {}
            }
            for setting in LINK_SETTINGS {
                let flagged = match setting {
                    "offline" => flags.offline,
                    "max_retries" => flags.max_retries,
                    _ => flags.cache.is_some(),
                };
                if !flagged && !settings.contains_key(setting) {
                    found.push(format!("link check declares no {setting}"));
                }
            }
            let cached = flags.cache.unwrap_or_else(|| {
                settings.get("cache").and_then(toml::Value::as_bool) == Some(true)
            });
            if cached && !ignored(&corpus.root, ".lycheecache") {
                found.push(".lycheecache isn't ignored".to_string());
            }
        }
    }
    found
}

/// Unwraps common wrapper commands (`npx`, `mise exec ... --`, `mise x ... --`)
/// so `lychee` or `meow-markdown links` is inspected with its own flags alone.
fn words_for_lychee(prog: &str, args: &[&str]) -> Vec<String> {
    if matches!(prog, "npx" | "bunx") {
        let mut i = 0;
        while i < args.len() && args[i].starts_with('-') {
            if args[i] == "--" {
                i += 1;
                break;
            }
            i += 1;
        }
        return args[i..].iter().map(|s| (*s).to_string()).collect();
    }
    if prog == "mise" && matches!(args.first().copied(), Some("exec" | "x")) {
        if let Some(sep) = args.iter().position(|w| *w == "--") {
            return args[sep + 1..].iter().map(|s| (*s).to_string()).collect();
        }
        return Vec::new();
    }
    let mut out = vec![prog.to_string()];
    out.extend(args.iter().map(|s| (*s).to_string()));
    out
}

/// What a `lychee` command's own flags declare (SPC-1195): `--offline`,
/// `--max-retries` and `--cache`, the last two with an optional value, and
/// the settings file `--config` names.
#[derive(Default)]
struct LinkFlags {
    offline: bool,
    max_retries: bool,
    /// Whether the flags turn the cache on, where they set it at all.
    cache: Option<bool>,
    config: Option<String>,
}

impl LinkFlags {
    fn read(words: &[&str]) -> LinkFlags {
        let mut flags = LinkFlags::default();
        for (i, word) in words.iter().enumerate() {
            let (name, value) = match word.split_once('=') {
                Some((name, value)) => (name, Some(value)),
                None => (*word, None),
            };
            match name {
                "--offline" => flags.offline = true,
                "--max-retries" => flags.max_retries = true,
                "--cache" => {
                    let arg = value.or_else(|| {
                        words
                            .get(i + 1)
                            .copied()
                            .filter(|next| matches!(*next, "true" | "false"))
                    });
                    flags.cache = Some(arg != Some("false"));
                }
                "--config" | "-c" => {
                    flags.config = value
                        .map(str::to_string)
                        .or_else(|| words.get(i + 1).map(|w| w.to_string()));
                }
                _ => {}
            }
        }
        flags
    }
}

/// Whether an ignore file the repository holds ignores `path`. A global
/// excludes file and `.git/info/exclude` protect one clone only, so they
/// don't count.
fn ignored(root: &std::path::Path, path: &str) -> bool {
    pack::repo_ignored(root, path)
}

/// The maps `links` reads from lychee's JSON, and the ones it knows and passes
/// over: a success, a redirect that resolved, and a suggestion for an address
/// already in `error_map` (SPC-1195).
const READ_MAPS: [&str; 3] = ["error_map", "timeout_map", "excluded_map"];
const KNOWN_MAPS: [&str; 6] = [
    "success_map",
    "error_map",
    "timeout_map",
    "suggestion_map",
    "redirect_map",
    "excluded_map",
];

/// How `links` classifies one result (SPC-1195).
#[derive(Clone, Copy, PartialEq)]
enum Class {
    Finding,
    Unreachable,
    Unresolved,
    Skipped,
}

impl Class {
    fn label(self) -> &'static str {
        match self {
            Class::Finding => "finding",
            Class::Unreachable => "unreachable",
            Class::Unresolved => "unresolved",
            Class::Skipped => "skipped",
        }
    }
}

/// Runs lychee from the root and classifies each result from its JSON, never
/// from its exit status, because lychee exits 2 for a timeout as for a broken
/// link (SPC-1195, REQ-2438). It exits 1 on any finding, 3 where none is and
/// anything is unreachable, unresolved, absent or broken, and 0 otherwise.
fn links(inputs: &[&str]) -> u8 {
    println!("meow-markdown links");
    let corpus = match Corpus::read(|line| println!("{line}")) {
        Ok(corpus) => corpus,
        Err(reason) => {
            println!("unresolved: {reason}");
            return UNRESOLVED;
        }
    };
    let inputs: Vec<&str> = if inputs.is_empty() {
        vec!["**/*.md"]
    } else {
        inputs.to_vec()
    };
    let args: Vec<&str> = ["--format", "json", "--no-progress", "--"]
        .into_iter()
        .chain(inputs.iter().copied())
        .collect();
    let invocation =
        pack::Invocation::new("test", "lychee", &args).reporting(pack::Format::Stdout {
            name: "lychee's JSON report".into(),
        });
    let done = match pack::run("meow-markdown", &corpus.root, &invocation) {
        Ok(done) => done,
        Err(line) => {
            println!("{line}");
            return UNRESOLVED;
        }
    };
    for line in &done.lines {
        println!("{line}");
    }
    // lychee writes its cache at the root where it is on, and `check` reports
    // the cache where no ignore file covers it, so the run names it and
    // leaves its exit status to the links (SPC-1195).
    for path in &done.left {
        println!("left in the working tree: {path}");
    }
    if !matches!(done.status, Some(0 | 2)) {
        let said = String::from_utf8_lossy(&done.stderr);
        let said = said
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("")
            .trim();
        let status = done.status.map_or("no exit status".to_string(), |code| {
            format!("exit status {code}")
        });
        println!("tool broken: lychee ended with {status}, checking nothing: {said}");
        return UNRESOLVED;
    }
    let results = match classify(&done.stdout, &corpus.root) {
        Ok(results) => results,
        Err(reason) => {
            println!("tool broken: lychee printed {reason}");
            return UNRESOLVED;
        }
    };
    for (class, heading) in [
        (Class::Finding, "findings"),
        (Class::Unreachable, "unreachable, so not checked"),
        (Class::Unresolved, "unresolved, matching no class"),
    ] {
        let lines: Vec<&String> = results
            .iter()
            .filter(|(c, _)| *c == class)
            .map(|(_, line)| line)
            .collect();
        if !lines.is_empty() {
            println!("{heading}:");
            for line in lines {
                println!("  {line}");
            }
        }
    }
    let skipped: Vec<&String> = results
        .iter()
        .filter(|(c, _)| *c == Class::Skipped)
        .map(|(_, line)| line)
        .collect();
    if !skipped.is_empty() {
        println!("skipped, never checked: {}", skipped.len());
        for line in skipped {
            println!("  {line}");
        }
    }
    let any = |class| results.iter().any(|(c, _)| *c == class);
    if any(Class::Finding) {
        FOUND
    } else if any(Class::Unreachable) || any(Class::Unresolved) {
        UNRESOLVED
    } else {
        println!("every checked link resolved");
        0
    }
}

/// Each result in lychee's JSON with its class and the line that reports it,
/// or what made the output unreadable.
fn classify(stdout: &[u8], root: &std::path::Path) -> Result<Vec<(Class, String)>, String> {
    let json: serde_json::Value =
        serde_json::from_slice(stdout).map_err(|_| "output that isn't JSON".to_string())?;
    let Some(report) = json.as_object() else {
        return Err("JSON that isn't an object".into());
    };
    for key in report.keys().filter(|k| k.ends_with("_map")) {
        if !KNOWN_MAPS.contains(&key.as_str()) {
            return Err(format!("{key}, a map links doesn't know"));
        }
    }
    let mut results = Vec::new();
    for map in READ_MAPS {
        let Some(sources) = report.get(map).and_then(serde_json::Value::as_object) else {
            return Err(format!("no {map}"));
        };
        for (source, entries) in sources {
            let source = shown(source, root);
            for entry in entries.as_array().into_iter().flatten() {
                let url = entry["url"].as_str().unwrap_or("");
                let status = &entry["status"];
                let text = status["text"].as_str().unwrap_or("");
                let class = match map {
                    "timeout_map" => Class::Unreachable,
                    "excluded_map" => Class::Skipped,
                    _ => error_class(url, status),
                };
                let at = entry["span"]["line"]
                    .as_u64()
                    .map_or(String::new(), |line| format!(":{line}"));
                results.push((
                    class,
                    format!("{}: {source}{at}: {url}: {text}", class.label()),
                ));
            }
        }
    }
    Ok(results)
}

/// The class of an entry in `error_map`, from its address and its status.
fn error_class(url: &str, status: &serde_json::Value) -> Class {
    match status["code"].as_u64() {
        Some(500..=599 | 429 | 408 | 401 | 403) => Class::Unreachable,
        Some(400..=499) => Class::Finding,
        Some(_) => Class::Unresolved,
        None if url.starts_with("file://")
            && status["text"]
                .as_str()
                .is_some_and(|t| t.starts_with("File not found")) =>
        {
            Class::Finding
        }
        None if url.starts_with("http://") || url.starts_with("https://") => Class::Unreachable,
        None => Class::Unresolved,
    }
}

/// An input as lychee named it, relative to the root where it lies inside.
fn shown(source: &str, root: &std::path::Path) -> String {
    std::path::Path::new(source)
        .strip_prefix(root)
        .map_or(source.to_string(), |p| p.to_string_lossy().into_owned())
}

/// The directory a tracked path lies in, empty at the root.
fn directory(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

fn is_cli2(path: &str) -> bool {
    file_name(path).starts_with(".markdownlint-cli2.")
}

/// The name of each program a shell command runs or passes as a word, by its
/// last path component, so `npx markdownlint-cli2` and a path both count.
fn programs(command: &str) -> Vec<&str> {
    words(command).into_iter().map(program).collect()
}

/// A word as the program it names: its last path component without an
/// `@<version>` suffix, since `npx markdownlint-cli2@0.23.2` runs
/// markdownlint-cli2 (SPC-1195).
fn program(word: &str) -> &str {
    let name = file_name(word);
    match name.split_once('@') {
        Some((bare, _)) if !bare.is_empty() => bare,
        _ => name,
    }
}

/// Whether a `--config` word is followed by the file it names. markdownlint-cli2
/// reads `--config=<path>` as a glob, so that form names nothing (SPC-1195).
fn names_a_config(words: &[&str]) -> bool {
    words.windows(2).any(|pair| pair[0] == "--config")
}

/// Whether markdownlint-cli's command names its configuration: `-c <path>`,
/// `--config <path>` or `--config=<path>`. It reads `-c=<path>` as a file
/// whose name starts with `=`, so that form names none (SPC-1195).
fn names_a_cli_config(words: &[&str]) -> bool {
    words
        .windows(2)
        .any(|pair| matches!(pair[0], "-c" | "--config"))
        || words
            .iter()
            .any(|w| w.strip_prefix("--config=").is_some_and(|p| !p.is_empty()))
}

/// A shell command's words, split at white space and the shell's `;`, `&`,
/// `|`, `(` and `)`, with their quotes removed. The words `mise exec` or
/// `mise x` takes before its command, up to and including `--`, `-c` or
/// `--command`, are left out, because they name tools mise loads onto `PATH`
/// and runs none of (SPC-1195).
fn words(command: &str) -> Vec<&str> {
    let all: Vec<&str> = command
        .split(|c: char| c.is_whitespace() || ";&|()".contains(c))
        .map(|word| word.trim_matches(['\'', '"']))
        .filter(|word| !word.is_empty())
        .collect();
    let mut kept = Vec::with_capacity(all.len());
    let mut loading = false;
    for (at, word) in all.iter().enumerate() {
        if loading {
            loading = !matches!(*word, "--" | "-c" | "--command");
        } else if matches!(*word, "exec" | "x") && at > 0 && program(all[at - 1]) == "mise" {
            loading = true;
        } else {
            kept.push(*word);
        }
    }
    kept
}

/// Whether a `.markdownlint-cli2.*` file's `config` key sets any rule, or
/// none where the file is JavaScript, code the program doesn't run and never
/// reads as text (REQ-2424). A file that can't be read or parsed counts as
/// setting none, since markdownlint-cli2 then fails on it itself.
fn cli2_sets_rules(path: &std::path::Path) -> Option<bool> {
    let name = path.to_string_lossy();
    if name.ends_with(".cjs") || name.ends_with(".mjs") {
        return None;
    }
    let Ok(text) = std::fs::read_to_string(path) else {
        return Some(false);
    };
    if name.ends_with(".yaml") || name.ends_with(".yml") {
        return Some(
            YamlLoader::load_from_str(&text)
                .ok()
                .and_then(|docs| docs.into_iter().next())
                .is_some_and(|doc| match &doc["config"] {
                    Yaml::Hash(rules) => !rules.is_empty(),
                    Yaml::BadValue | Yaml::Null => false,
                    _ => true,
                }),
        );
    }
    Some(
        serde_json::from_str::<serde_json::Value>(&pack::plain_json(&text))
            .ok()
            .and_then(|json| json.get("config").cloned())
            .is_some_and(|config| match config {
                serde_json::Value::Object(rules) => !rules.is_empty(),
                serde_json::Value::Null => false,
                _ => true,
            }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracked(paths: &[&str]) -> BTreeSet<String> {
        paths.iter().map(|p| p.to_string()).collect()
    }

    #[test]
    fn two_markdown_files_are_a_corpus_and_one_is_not() {
        assert!(detected(&tracked(&["README.md", "docs/a.md"])));
        assert!(!detected(&tracked(&["README.md", "main.c"])));
    }

    #[test]
    fn a_command_names_its_programs_by_their_last_component() {
        assert_eq!(
            programs("npx markdownlint-cli2@0.23.2 '**/*.md' && node_modules/.bin/markdownlint x"),
            ["npx", "markdownlint-cli2", "*.md", "markdownlint", "x"]
        );
    }

    #[test]
    fn jsonc_loses_its_comments_and_trailing_commas() {
        let text = "{ // a comment\n \"config\": { \"MD013\": false, }, /* \"x\": 1 */ \"url\": \"a//b\", }";
        let json: serde_json::Value = serde_json::from_str(&pack::plain_json(text)).unwrap();
        assert_eq!(json["config"]["MD013"], false);
        assert_eq!(json["url"], "a//b");
    }

    #[test]
    fn a_nested_markdownlint_file_makes_a_corpus() {
        assert!(detected(&tracked(&[
            "README.md",
            "docs/.markdownlint.jsonc"
        ])));
    }

    #[test]
    fn inline_code_spans_and_inline_triple_backticks_do_not_corrupt_scan() {
        // BUG-1870, REQ-2290, REQ-2304: inline ```code``` is not a fence, and `![img](a.png)` in code is not an image.
        let text = "```inline```\nSee `![example](example.png)`.\n\n```mermaid\ngraph TD\n  A --> B\n```\n";
        let scanned = scan(text);
        assert_eq!(
            scanned.blocks.len(),
            1,
            "mermaid block after inline ``` must still be found"
        );
        assert!(
            scanned.images.is_empty(),
            "code-span image must not be flagged: {:?}",
            scanned.images
        );
    }
}
