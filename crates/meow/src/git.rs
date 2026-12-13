// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Refuse a commit on the trunk, and check every commit a push would publish.
//!
//! SPC-1060 states the behaviour. The hooks pass the tool call as JSON on
//! standard input; a guard blocks by exiting 2 with its reason on standard
//! error, and lets the command through by exiting 0. `commit-guard` blocks a
//! commit on the declared trunk (REQ-1292). `push-guard` checks each commit a
//! push would publish through `meow-scm check-message` where that unit is
//! installed, and reports the check as unrun where it isn't (REQ-0079), and
//! passes only a good signature from a trusted key where the repository
//! requires one (REQ-1326, REQ-2530). `restack` rebuilds a stack of branches
//! and pushes nothing (REQ-1824, REQ-1826, REQ-1828).

mod restack;

use crate::profile::{self, Profile};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const BLOCK: u8 = 2;
const ALLOW: u8 = 0;

fn git(root: &Path, args: &[&str]) -> (bool, String) {
    let done = crate::profile::reading_git()
        .args(args)
        .current_dir(root)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_PAGER", "cat")
        .stdin(Stdio::null())
        .output();
    match done {
        Ok(out) => (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        ),
        Err(_) => (false, String::new()),
    }
}

/// The session's directory and the shell command, from the hook's input.
fn read_event() -> (PathBuf, Option<String>) {
    let mut text = String::new();
    let _ = std::io::stdin().read_to_string(&mut text);
    let event: serde_json::Value =
        serde_json::from_str(if text.trim().is_empty() { "{}" } else { &text })
            .unwrap_or(serde_json::Value::Null);
    let cwd = match event.get("cwd").and_then(|cwd| cwd.as_str()) {
        Some(cwd) if !cwd.is_empty() => PathBuf::from(cwd),
        _ => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    };
    let command = event
        .pointer("/tool_input/command")
        .and_then(|c| c.as_str())
        .map(str::to_string);
    (cwd, command)
}

/// Where the shell command runs `git <subcommand>`, if it runs it at all: the
/// directory named by `git -C`, or else by the last `cd` before it, or else
/// the session's own.
///
/// Claude Code runs a hook whenever it can't tell which commands a Bash input
/// runs, so the `if` rule alone doesn't mean the command commits or pushes.
/// This scan errs towards yes: text that only mentions `git commit` inside
/// quotes counts, because refusing a command wrongly costs a retry and letting
/// a commit through on the trunk costs the rule.
fn invocation(command: &str, subcommand: &str) -> Option<Option<String>> {
    let words: Vec<&str> = command
        .split(|c: char| c.is_whitespace() || ";&|()`\"'$".contains(c))
        .filter(|w| !w.is_empty())
        .collect();
    let mut directory: Option<String> = None;
    let mut i = 0;
    while i < words.len() {
        if words[i] == "cd" {
            // A relative cd moves from where the command already is (BUG-1220).
            directory = words.get(i + 1).map(|d| match &directory {
                Some(before) if !Path::new(d).is_absolute() => {
                    Path::new(before).join(d).display().to_string()
                }
                _ => d.to_string(),
            });
        } else if words[i] == "git" {
            let mut at = directory.clone();
            let mut j = i + 1;
            while j < words.len() && words[j].starts_with('-') {
                if words[j] == "-C" {
                    at = words.get(j + 1).map(|d| d.to_string());
                }
                let takes_value = matches!(
                    words[j],
                    "-C" | "-c" | "--git-dir" | "--work-tree" | "--namespace"
                );
                j += if takes_value { 2 } else { 1 };
            }
            if words.get(j) == Some(&subcommand) {
                return Some(at);
            }
        }
        i += 1;
    }
    None
}

struct Policy {
    trunk: Option<String>,
    signatures: bool,
    declared: bool,
    /// The lines naming the profile's state and its unknown keys (SPC-1080).
    profile: Vec<String>,
}

fn policy(root: &Path) -> Policy {
    let read = profile::read(root);
    let lines = profile::report(&read);
    let data = match read {
        Profile::Parsed(data, _) => data,
        _ => toml::Table::new(),
    };
    let empty = toml::Table::new();
    let table = match data.get("git") {
        Some(toml::Value::Table(table)) => table,
        _ => &empty,
    };
    Policy {
        trunk: table
            .get("trunk")
            .and_then(|value| value.as_str())
            .map(str::to_string),
        signatures: table
            .get("require_signatures")
            .and_then(|value| value.as_bool())
            == Some(true),
        declared: !table.is_empty(),
        profile: lines,
    }
}

/// `meow-scm`'s launcher, where it is installed, and never installed by this pack.
fn find_meow_scm() -> Option<PathBuf> {
    if let Ok(named) = std::env::var("MEOW_SCM") {
        let named = PathBuf::from(named);
        return named.is_file().then_some(named);
    }
    // The binary sits at <pack>/bin/<target>/paw.
    let pack = std::env::current_exe()
        .ok()?
        .canonicalize()
        .ok()?
        .parent()?
        .parent()?
        .parent()?
        .to_path_buf();
    let beside = pack.parent()?.join("meow-scm").join("bin").join("meow-scm");
    if beside.is_file() {
        return Some(beside);
    }
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    let cache = PathBuf::from(home)
        .join(".claude")
        .join("plugins")
        .join("cache");
    let mut found: Vec<(Vec<u64>, PathBuf)> = Vec::new();
    for marketplace in std::fs::read_dir(&cache).ok()?.flatten() {
        let Ok(versions) = std::fs::read_dir(marketplace.path().join("meow-scm")) else {
            continue;
        };
        for version in versions.flatten() {
            let launcher = version.path().join("bin").join("meow-scm");
            if launcher.is_file() {
                let name = version.file_name().to_string_lossy().into_owned();
                let key = name
                    .split(|c: char| !c.is_ascii_digit())
                    .filter_map(|n| n.parse().ok())
                    .collect();
                found.push((key, launcher));
            }
        }
    }
    found.sort();
    found.pop().map(|(_, launcher)| launcher)
}

fn commit_guard(root: &Path) -> u8 {
    let policy = policy(root);
    for line in &policy.profile {
        println!("meow-git commit-guard: {line}");
    }
    let trunk = match policy.trunk {
        Some(trunk) => trunk,
        None => {
            println!("meow-git commit-guard: no trunk declared under [git]; nothing refused");
            return ALLOW;
        }
    };
    let (ok, branch) = git(root, &["symbolic-ref", "--short", "-q", "HEAD"]);
    let branch = branch.trim();
    if ok && branch == trunk {
        eprintln!(
            "meow-git: refused a commit on `{trunk}`, the trunk this repository declares. Take a branch and commit there."
        );
        return BLOCK;
    }
    let shown = if branch.is_empty() {
        "a detached head"
    } else {
        branch
    };
    println!("meow-git commit-guard: `{shown}` isn't the trunk `{trunk}`");
    ALLOW
}

/// None where the commit's signature is good, otherwise what is wrong with it.
fn signature(root: &Path, commit: &str) -> Option<String> {
    let verdict = git(root, &["log", "-1", "--format=%G?", commit])
        .1
        .trim()
        .to_string();
    if verdict == "G" {
        return None;
    }
    let raw = git(root, &["cat-file", "commit", commit]).1;
    let signed = raw.contains("\ngpgsig ") || raw.starts_with("gpgsig ");
    Some(match verdict.as_str() {
        "E" | "N" if signed => "is signed, but the signature is unverifiable here: the key material or the list of allowed signers is missing".to_string(),
        "N" => "is unsigned".to_string(),
        "U" => "signed by a key this repository doesn't trust".to_string(),
        "B" => "carries a bad signature".to_string(),
        "X" => "carries a signature that has expired".to_string(),
        "Y" => "was signed by a key that has expired".to_string(),
        "R" => "was signed by a key that has been revoked".to_string(),
        other => format!("has the signature verdict '{other}'"),
    })
}

fn plural(count: usize) -> &'static str {
    if count > 1 { "s" } else { "" }
}

/// What a branch name repeats of what the code host stores: a date, or the
/// author's name (REQ-2818).
fn stored_in_name(branch: &str, author: &str) -> Option<String> {
    let chars: Vec<char> = branch.chars().collect();
    let digits: Vec<bool> = chars.iter().map(|c| c.is_ascii_digit()).collect();
    // A year of this century or the last followed by a real month, so an
    // issue number followed by a number isn't read as a date.
    let month = |a: char, b: char| matches!((a, b), ('0', '1'..='9') | ('1', '0'..='2'));
    for i in 0..chars.len() {
        if i > 0 && digits[i - 1] {
            continue;
        }
        let run = digits[i..].iter().take_while(|d| **d).count();
        let century = run >= 4 && matches!((chars[i], chars[i + 1]), ('1', '9') | ('2', '0'));
        let packed = run == 8 && century && month(chars[i + 4], chars[i + 5]);
        let separated = run == 4
            && century
            && i + 7 <= chars.len()
            && !digits[i + 4]
            && month(chars[i + 5], chars[i + 6]);
        if packed || separated {
            return Some("a date".to_string());
        }
    }
    let lower = branch.to_lowercase();
    let words: Vec<String> = author
        .to_lowercase()
        .split_whitespace()
        .map(str::to_string)
        .collect();
    let forms = [
        words.join("-"),
        words.join("."),
        words.join("_"),
        words.concat(),
    ];
    forms
        .iter()
        .find(|form| form.len() >= 4 && lower.contains(form.as_str()))
        .map(|_| format!("the author's name, {author}"))
}

fn push_guard(root: &Path) -> u8 {
    let policy = policy(root);
    let (ok, listed) = git(
        root,
        &["rev-list", "--reverse", "HEAD", "--not", "--remotes"],
    );
    let commits: Vec<String> = if ok {
        listed.split_whitespace().map(str::to_string).collect()
    } else {
        Vec::new()
    };
    for line in &policy.profile {
        println!("meow-git push-guard: {line}");
    }
    let mut notes: Vec<String> = Vec::new();
    if !policy.declared {
        notes.push("no [git] table: the trunk and the signing policy are undeclared".to_string());
    }
    if commits.is_empty() {
        println!("meow-git push-guard: no commit to publish was found; checked nothing");
        return ALLOW;
    }

    let branch = git(root, &["symbolic-ref", "--short", "-q", "HEAD"])
        .1
        .trim()
        .to_string();
    let author = git(root, &["config", "user.name"]).1.trim().to_string();
    let mut failures: Vec<String> = Vec::new();
    if let Some(what) = stored_in_name(&branch, &author) {
        failures.push(format!(
            "the branch `{branch}`\n    branch name: it carries {what}, which the code host already stores; name the branch for the change"
        ));
    }
    let scm = find_meow_scm();
    if scm.is_none() {
        notes.push(
            "meow-scm isn't installed: the message check is unrun for every commit".to_string(),
        );
    }
    for commit in &commits {
        let subject = git(root, &["log", "-1", "--format=%h %s", commit])
            .1
            .trim()
            .to_string();
        if let Some(scm) = &scm {
            let message = git(root, &["log", "-1", "--format=%B", commit]).1;
            let author = git(root, &["log", "-1", "--format=%an%x00%ae", commit]).1;
            let (name, email) = author.trim_end().split_once('\0').unwrap_or(("", ""));
            if let Some((code, stdout)) = run_check(scm, root, &message, (name, email)) {
                if code == 1 {
                    let lines: Vec<String> = stdout
                        .lines()
                        .filter(|line| line.starts_with("line "))
                        .map(|line| format!("    {line}"))
                        .collect();
                    failures.push(format!("{subject}\n{}", lines.join("\n")));
                } else if code == 3 && !notes.iter().any(|note| note.contains("convention")) {
                    let last = stdout.trim().lines().last().unwrap_or_default().to_string();
                    notes.push(format!("meow-scm: {last}"));
                }
            }
        }
        if policy.signatures
            && let Some(problem) = signature(root, commit)
        {
            failures.push(format!("{subject}\n    signature: the commit {problem}"));
        }
    }

    for note in &notes {
        println!("meow-git push-guard: {note}");
    }
    if !failures.is_empty() {
        eprintln!(
            "meow-git: refused the push; {} problem{} in the {} commit{} it would publish:\n\n{}",
            failures.len(),
            plural(failures.len()),
            commits.len(),
            plural(commits.len()),
            failures.join("\n")
        );
        return BLOCK;
    }
    println!(
        "meow-git push-guard: {} commit{} checked",
        commits.len(),
        plural(commits.len())
    );
    ALLOW
}

/// Runs `meow-scm check-message` on one message, as its exit status and output.
/// The commit's own author goes with its message, because a sign-off is
/// compared with the author of the commit that carries it.
fn run_check(
    scm: &Path,
    root: &Path,
    message: &str,
    author: (&str, &str),
) -> Option<(i32, String)> {
    let mut child = Command::new(scm)
        .arg("check-message")
        .current_dir(root)
        .env("GIT_AUTHOR_NAME", author.0)
        .env("GIT_AUTHOR_EMAIL", author.1)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    if let Some(mut input) = child.stdin.take() {
        let _ = input.write_all(message.as_bytes());
    }
    let out = child.wait_with_output().ok()?;
    Some((
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}

/// What each subcommand determines, what a person reads in its place, and its
/// kinds of line (SPC-1080).
pub(crate) const HELP: [crate::help::Entry; 4] = [
    crate::help::Entry {
        name: "commit-guard",
        determines: "whether a commit is made on the trunk",
        by_hand: "read `git branch --show-current` and compare it with `[git] trunk` in `.meowpaw/profile.toml`",
        lines: "meow-git",
        json: "",
    },
    crate::help::Entry {
        name: "push-guard",
        determines: "whether each commit a push would publish meets the convention, and where `require_signatures` is true carries a good signature, and whether a branch name carries a stored credential",
        by_hand: "run `git log` over the commits the push would publish and read each against `meow-scm check-message`, `git log --show-signature` and the branch's name",
        lines: "meow-git",
        json: "",
    },
    crate::help::Entry {
        name: "restack",
        determines: "which branches of a stack, given from the bottom up, were rebased onto the layer below, which weren't reached, and the lease push that publishes each, pushing nothing",
        by_hand: "for each branch from the bottom up, run `git rebase --onto <new tip below> <old tip below> <branch>`, the first onto the trunk, read `git rev-parse origin/<branch>` before it, and push with `git push --force-with-lease=<branch>:<that revision> origin <branch>`",
        lines: "meow-git updated: not unchanged: conflict: git",
        json: "",
    },
    crate::help::Entry {
        name: "irreversible-guard",
        determines: "whether a tool call pushes from a session a person attends, which the person confirms for that one push",
        by_hand: "read the command a hook is about to run for `git push`, and the session's permission mode for `dontAsk`",
        lines: "<json>",
        json: "hookSpecificOutput",
    },
];

pub fn main(args: &[String]) -> u8 {
    if let Some(code) = crate::help::answer("meow-git", &HELP, args) {
        return code;
    }
    if let Some((first, branches)) = args.split_first()
        && first == "restack"
        && !branches.is_empty()
    {
        let (ok, top) = git(Path::new("."), &["rev-parse", "--show-toplevel"]);
        if !ok {
            println!("meow-git restack: not inside a repository; rewrote nothing");
            return 1;
        }
        let root = PathBuf::from(top.trim());
        let policy = policy(&root);
        for line in &policy.profile {
            println!("meow-git restack: {line}");
        }
        return restack::restack(&root, policy.trunk.as_deref(), policy.signatures, branches);
    }
    let name = match args {
        [name] if name == "commit-guard" || name == "push-guard" => name.as_str(),
        [name] if name == "irreversible-guard" => return irreversible_guard(),
        _ => {
            eprintln!(
                "usage: meow-git commit-guard | meow-git push-guard | meow-git irreversible-guard | meow-git restack <branch>..."
            );
            return 1;
        }
    };
    let (mut start, command) = read_event();
    let verb = if name == "commit-guard" {
        "commit"
    } else {
        "push"
    };
    if let Some(command) = &command {
        match invocation(command, verb) {
            None => {
                println!("meow-git {name}: the command doesn't {verb}; nothing checked");
                return ALLOW;
            }
            // A directory that doesn't exist can't hold the commit, so the
            // session's own is judged rather than letting the command through.
            Some(Some(directory)) if start.join(&directory).is_dir() => {
                start = start.join(directory)
            }
            Some(_) => {}
        }
    }
    let (ok, top) = git(&start, &["rev-parse", "--show-toplevel"]);
    if !ok {
        println!("meow-git {name}: not inside a repository; checked nothing");
        return ALLOW;
    }
    let root = PathBuf::from(top.trim());
    if name == "commit-guard" {
        commit_guard(&root)
    } else {
        push_guard(&root)
    }
}

/// Asks the person about each push from a session they attend, once for
/// that push, because a published commit can't be taken back from the
/// working tree (ADR-2750, REQ-1420, REQ-1422). It reads the hook's input on
/// standard input, prints the `ask` answer or nothing, and exits 0.
fn irreversible_guard() -> u8 {
    let mut text = String::new();
    let _ = std::io::stdin().read_to_string(&mut text);
    let event: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let pushes = event
        .pointer("/tool_input/command")
        .and_then(|c| c.as_str())
        .is_some_and(|command| invocation(command, "push").is_some());
    if pushes && crate::attended::attended(&event) {
        crate::attended::ask(
            "meow-git: git push publishes commits outside the repository, which a person confirms for each push (REQ-1420)",
        );
    }
    ALLOW
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The commit a scanned command runs, spelt so this file's own text isn't
    /// read as one by the guard.
    fn with(prefix: &str) -> String {
        format!("{prefix} && {} {} -m m", "git", "commit")
    }

    #[test]
    fn a_relative_cd_joins_the_directory_before_it() {
        // REQ-1292, BUG-1220: a relative cd joins the directory before it, and
        // a subshell's cd stays inside its subshell (BUG-1810).
        let command = with("cd /work/tree && cd plugins/x");
        assert_eq!(
            invocation(&command, "commit"),
            Some(Some("/work/tree/plugins/x".to_string()))
        );
        let subshell = with("cd /work/tree && (cd /tmp && true)");
        assert_eq!(
            invocation(&subshell, "commit"),
            Some(Some("/work/tree".to_string()))
        );
    }

    #[test]
    fn an_absolute_cd_replaces_the_directory() {
        let command = with("cd /work/tree && cd /other");
        assert_eq!(
            invocation(&command, "commit"),
            Some(Some("/other".to_string()))
        );
    }

    #[test]
    fn git_guard_parses_paths_attached_c_subshells_and_quotes() {
        // BUG-1810, REQ-1292, REQ-1420: path-qualified git, attached -C,
        // relative git -C after cd, and subshells are parsed accurately, while
        // quoted strings containing "git push" are not treated as git calls.
        assert_eq!(invocation("/usr/bin/git commit -m m", "commit"), Some(None));
        assert_eq!(invocation("git.exe push origin feat/x", "push"), Some(None));
        assert_eq!(
            invocation("git -C/other/repo commit -m m", "commit"),
            Some(Some("/other/repo".to_string()))
        );
        assert_eq!(
            invocation("cd /work/tree && git -C sub commit -m m", "commit"),
            Some(Some("/work/tree/sub".to_string()))
        );
        assert_eq!(
            invocation("(cd /tmp && true) && git commit -m m", "commit"),
            Some(None)
        );
        assert_eq!(invocation("echo \"git push\"", "push"), None);
        assert_eq!(
            invocation("git log --grep=\"git commit\"", "commit"),
            None
        );
    }
}
