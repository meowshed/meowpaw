// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! `meow-unattended plan`: the posture an unattended run declares and the deny
//! rules it yields (SPC-1200).
//!
//! The posture comes from the `[unattended]` table and never from a session's
//! default (REQ-2388), so a table that is missing or wrong is unresolved. The
//! `loop` feature compiles this module in too, so the start hook and the
//! guard read the posture without running another unit's program. `plan`
//! writes nothing and starts nothing.

use crate::profile::{self, Profile};
use std::path::{Path, PathBuf};

const MODES: [&str; 3] = ["dontAsk", "acceptEdits", "auto"];
const GATES: [&str; 7] = [
    "research",
    "requirements",
    "design",
    "spec",
    "implement",
    "review",
    "merge",
];
const REQUIRED: [&str; 3] = ["permission_mode", "gates", "release"];
const NO_TABLE: &str = "unresolved: no [unattended] table in .meowpaw/profile.toml";
const SKIP: [&str; 5] = ["node_modules", "target", "templates", "_archive", "evals"];

const LIMITS: &str = "\
The deny rules have three limits:
- A Bash deny matches the command's text, so a push hidden in a script isn't
  denied, and neither is a push to a branch that is the trunk under another name.
- A merge through the code host's interface needs no push, so no deny rule stops
  it. The checks the run makes before a merge hold it, and the deny rules are a
  second line.
- A new record whose front matter supersedes or withdraws an approved one retires
  it without editing its file, and `paw withdraw` edits a topic file from Bash,
  so no deny rule stops either.";

/// The table as it resolved, with each default filled in.
#[cfg_attr(not(feature = "loop"), allow(dead_code))]
pub(crate) struct Posture {
    pub mode: String,
    pub gates: Vec<String>,
    /// The release command, or none where the table says `false`.
    pub release: Option<String>,
    pub amend_approved: bool,
    pub trunk: String,
}

/// What each subcommand determines, what a person reads in its place, and its
/// kinds of line (SPC-1080).
#[cfg_attr(not(feature = "unattended"), allow(dead_code))]
pub(crate) const HELP: [crate::help::Entry; 2] = [
    crate::help::Entry {
        name: "plan",
        determines: "the posture and deny rules an unattended run is held to, from the profile",
        by_hand: "read the `[unattended]` table of `.meowpaw/profile.toml` and each default the specification states",
        lines: "profile: unresolved: [unattended] permission_mode gates release amend_approved the deny Edit Bash none A The - denied, it. second it so",
        json: "",
    },
    crate::help::Entry {
        name: "guard",
        determines: "whether a call to a tool that needs a person is denied, because a run holds the session",
        by_hand: "read whether `paw loop` holds an active run for the session the hook names",
        lines: "<json>",
        json: "hookSpecificOutput",
    },
];

/// Why a run denies a tool that needs a person: nobody is there to answer, so
/// a call would wait for nothing (REQ-2390).
#[cfg(feature = "loop")]
const NO_PERSON: &str = "meow-unattended: a run holds this session and no person answers it, so a question to a person is denied; decide it yourself against the written principles and record the decision in the run's report (REQ-2390)";

#[cfg_attr(not(feature = "unattended"), allow(dead_code))]
pub fn main(args: &[String]) -> u8 {
    if let Some(code) = crate::help::answer("meow-unattended", &HELP, args) {
        return code;
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["plan"] => plan(&root()),
        ["guard"] => guard(),
        _ => {
            eprintln!("usage: meow-unattended plan | guard");
            2
        }
    }
}

/// The `PreToolUse` hook on the tools that need a person: while the session
/// holds an active run, it denies the call, and the denial joins the run's
/// report. With no run, or in a build without the runner, it says nothing.
fn guard() -> u8 {
    let mut text = String::new();
    let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut text);
    #[cfg(feature = "loop")]
    {
        let event: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
        if crate::runloop::run_is_active(&event) {
            crate::runloop::refuse(&event, NO_PERSON);
        }
    }
    0
}

fn root() -> PathBuf {
    let root = profile::repository_root();
    std::fs::canonicalize(&root).unwrap_or(root)
}

/// The posture the repository at `root` declares, or each refusal found in it.
#[cfg_attr(not(feature = "loop"), allow(dead_code))]
pub(crate) fn posture(root: &Path) -> Result<Posture, Vec<String>> {
    from_profile(profile::read(root))
}

fn from_profile(read: Profile) -> Result<Posture, Vec<String>> {
    let data = match read {
        Profile::Parsed(data, _) => data,
        Profile::Absent => return Err(vec![NO_TABLE.to_string()]),
        Profile::Unparseable(reason) => {
            return Err(vec![format!(
                "unresolved: the profile doesn't parse: {reason}"
            )]);
        }
    };
    let Some(table) = data.get("unattended").and_then(toml::Value::as_table) else {
        return Err(vec![NO_TABLE.to_string()]);
    };
    let trunk = data
        .get("git")
        .and_then(|git| git.get("trunk"))
        .and_then(toml::Value::as_str)
        .map(str::to_string);
    resolve(table, trunk)
}

fn plan(root: &Path) -> u8 {
    let read = profile::read(root);
    for line in profile::report(&read) {
        println!("{line}");
    }
    let record_root = match &read {
        Profile::Parsed(data, _) => root.join(
            data.get("record")
                .and_then(toml::Value::as_table)
                .and_then(|r| r.get("root"))
                .and_then(toml::Value::as_str)
                .unwrap_or("project"),
        ),
        _ => root.join("project"),
    };
    let posture = match from_profile(read) {
        Ok(posture) => posture,
        Err(refusals) => return unresolved(&refusals),
    };
    println!("{}", table_text(&posture));
    match &posture.release {
        Some(command) => {
            println!("the run runs `{command}` once, after a merge, from the repository's root")
        }
        None => println!("the run releases nothing"),
    }
    println!();
    println!("deny rules:");
    println!("  Edit or Write of .meowpaw/** and .claude/** in the work tree");
    println!(
        "  Bash git push naming {}, HEAD or no branch, so the run lands work through a pull request",
        posture.trunk
    );
    if posture.amend_approved {
        println!("  none for an approved record: amend_approved is true");
    } else {
        println!(
            "  Edit or Write of a file holding an approved requirement or decision ({} files now), a topic file included, so the run amends or withdraws one only through a new record",
            approved(&record_root).len()
        );
    }
    println!();
    println!("A requirement or decision approved after this plan is protected as soon as it is.");
    println!();
    println!("{LIMITS}");
    0
}

fn unresolved(refusals: &[String]) -> u8 {
    for refusal in refusals {
        println!("{refusal}");
    }
    3
}

/// The table's keys, checked, or every refusal found in it.
fn resolve(table: &toml::Table, trunk: Option<String>) -> Result<Posture, Vec<String>> {
    let mut refusals = Vec::new();
    for key in REQUIRED {
        if !table.contains_key(key) {
            refusals.push(format!("unresolved: [unattended] {key} is not declared"));
        }
    }
    let mode = match table.get("permission_mode") {
        Some(toml::Value::String(mode)) if MODES.contains(&mode.as_str()) => mode.clone(),
        Some(value) => {
            refusals.push(format!(
                "unresolved: [unattended] permission_mode {} is refused",
                shown(value)
            ));
            String::new()
        }
        None => String::new(),
    };
    let gates = strings(table, "gates", &mut refusals);
    for gate in &gates {
        if !GATES.contains(&gate.as_str()) {
            refusals.push(format!(
                "unresolved: [unattended] gates names {gate}, which is not a gate"
            ));
        }
    }
    let release = match table.get("release") {
        None | Some(toml::Value::Boolean(false)) => None,
        Some(toml::Value::String(command)) if !command.trim().is_empty() => Some(command.clone()),
        Some(value) => {
            refusals.push(format!(
                "unresolved: [unattended] release {} is not a command or false",
                shown(value)
            ));
            None
        }
    };
    let amend_approved = flag(table, "amend_approved", &mut refusals);
    if trunk.is_none() {
        refusals
            .push("unresolved: [git] trunk is not declared, so the push rule has no trunk".into());
    }
    if refusals.is_empty() {
        Ok(Posture {
            mode,
            gates,
            release,
            amend_approved,
            trunk: trunk.unwrap_or_default(),
        })
    } else {
        Err(refusals)
    }
}

fn strings(table: &toml::Table, key: &str, refusals: &mut Vec<String>) -> Vec<String> {
    let Some(value) = table.get(key) else {
        return Vec::new();
    };
    let list: Option<Vec<String>> = value.as_array().and_then(|items| {
        items
            .iter()
            .map(|item| item.as_str().map(str::to_string))
            .collect()
    });
    list.unwrap_or_else(|| {
        refusals.push(format!(
            "unresolved: [unattended] {key} {} is not a list of strings",
            shown(value)
        ));
        Vec::new()
    })
}

fn flag(table: &toml::Table, key: &str, refusals: &mut Vec<String>) -> bool {
    match table.get(key) {
        None => false,
        Some(toml::Value::Boolean(value)) => *value,
        Some(value) => {
            refusals.push(format!(
                "unresolved: [unattended] {key} {} is not true or false",
                shown(value)
            ));
            false
        }
    }
}

/// A value as the profile wrote it, a string without its quotes.
fn shown(value: &toml::Value) -> String {
    match value {
        toml::Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn table_text(posture: &Posture) -> String {
    let gates: Vec<String> = posture.gates.iter().map(|g| format!("{g:?}")).collect();
    let release = match &posture.release {
        Some(command) => format!("{command:?}"),
        None => "false".to_string(),
    };
    format!(
        "[unattended]\npermission_mode = {:?}\ngates = [{}]\nrelease = {release}\namend_approved = {}\n",
        posture.mode,
        gates.join(", "),
        posture.amend_approved
    )
}

/// One parsed simple command from a shell command line, together with its
/// unquoted words, any output-redirection targets, and whether it sits inside
/// a subshell (so `cd` inside `(...)` does not leak to outer commands).
#[cfg_attr(not(feature = "loop"), allow(dead_code))]
#[derive(Debug, Clone)]
pub(crate) struct ShellCommand {
    pub words: Vec<String>,
    pub output_redirects: Vec<String>,
    pub cwd_override: Option<PathBuf>,
}

/// Tokenises a shell script into simple commands with quote/escape handling,
/// preserving output redirections (`>`, `>>`, `>|`, `&>`, `&>>`, `<>`, `1>`),
/// descending into subshells `(...)`, groups `{...}`, `$(...)`, backticks and
/// `sh -c`/`bash -c` scripts, and tracking sequential `cd <dir>` changes.
#[cfg_attr(not(feature = "loop"), allow(dead_code))]
pub(crate) fn parse_shell_commands(script: &str, initial_cwd: &Path) -> Vec<ShellCommand> {
    let mut out = Vec::new();
    collect_shell_commands(script, initial_cwd, 0, &mut out);
    out
}

#[cfg_attr(not(feature = "loop"), allow(dead_code))]
fn collect_shell_commands(
    script: &str,
    initial_cwd: &Path,
    depth: usize,
    out: &mut Vec<ShellCommand>,
) {
    if depth > 8 {
        return;
    }
    #[derive(Debug)]
    enum Tok {
        Word(String),
        Sep,
        OutRedir,
        OutOrDupRedir,
        InRedir,
        Subshell(String),
        Subst(String),
    }

    let mut tokens: Vec<Tok> = Vec::new();
    let chars: Vec<char> = script.chars().collect();
    let mut i = 0;
    let mut word = String::new();
    let mut in_word = false;

    let flush = |word: &mut String, in_word: &mut bool, tokens: &mut Vec<Tok>| {
        if *in_word {
            tokens.push(Tok::Word(std::mem::take(word)));
            *in_word = false;
        }
    };

    while i < chars.len() {
        let c = chars[i];
        match c {
            '#' if !in_word => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '\'' => {
                in_word = true;
                i += 1;
                while i < chars.len() && chars[i] != '\'' {
                    word.push(chars[i]);
                    i += 1;
                }
                if i < chars.len() {
                    i += 1;
                }
            }
            '$' if i + 1 < chars.len() && chars[i + 1] == '\'' => {
                in_word = true;
                let (decoded, next_i) = read_ansi_c_quote(&chars, i + 2);
                word.push_str(&decoded);
                i = next_i;
            }
            '$' if i + 1 < chars.len() && chars[i + 1] == '"' => {
                // Bash locale quoting `$"..."` behaves like double quotes.
                i += 1;
            }
            '"' => {
                in_word = true;
                i += 1;
                while i < chars.len() && chars[i] != '"' {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        let next = chars[i + 1];
                        if matches!(next, '"' | '\\' | '$' | '`') {
                            word.push(next);
                            i += 2;
                            continue;
                        } else if next == '\n' {
                            i += 2;
                            continue;
                        }
                    }
                    if chars[i] == '$' && i + 1 < chars.len() && chars[i + 1] == '(' {
                        let (inner, next_i) = read_balanced(&chars, i + 2, '(', ')');
                        tokens.push(Tok::Subst(inner));
                        word.push_str("$()");
                        i = next_i;
                        continue;
                    }
                    if chars[i] == '`' {
                        let (inner, next_i) = read_backtick(&chars, i + 1);
                        tokens.push(Tok::Subst(inner));
                        word.push('`');
                        i = next_i;
                        continue;
                    }
                    word.push(chars[i]);
                    i += 1;
                }
                if i < chars.len() {
                    i += 1;
                }
            }
            '\\' => {
                if i + 1 < chars.len() {
                    if chars[i + 1] == '\n' {
                        i += 2;
                        continue;
                    }
                    in_word = true;
                    word.push(chars[i + 1]);
                    i += 2;
                } else {
                    i += 1;
                }
            }
            '$' if i + 1 < chars.len() && chars[i + 1] == '(' => {
                in_word = true;
                let (inner, next_i) = read_balanced(&chars, i + 2, '(', ')');
                tokens.push(Tok::Subst(inner));
                word.push_str("$()");
                i = next_i;
            }
            '`' => {
                in_word = true;
                let (inner, next_i) = read_backtick(&chars, i + 1);
                tokens.push(Tok::Subst(inner));
                word.push('`');
                i = next_i;
            }
            ' ' | '\t' | '\r' => {
                flush(&mut word, &mut in_word, &mut tokens);
                i += 1;
            }
            ';' | '\n' => {
                flush(&mut word, &mut in_word, &mut tokens);
                tokens.push(Tok::Sep);
                i += 1;
            }
            '|' => {
                flush(&mut word, &mut in_word, &mut tokens);
                tokens.push(Tok::Sep);
                if i + 1 < chars.len() && matches!(chars[i + 1], '|' | '&') {
                    i += 2;
                } else {
                    i += 1;
                }
            }
            '&' => {
                if i + 1 < chars.len() && chars[i + 1] == '>' {
                    flush(&mut word, &mut in_word, &mut tokens);
                    i += 2;
                    if i < chars.len() && chars[i] == '>' {
                        i += 1;
                    }
                    tokens.push(Tok::OutRedir);
                } else {
                    flush(&mut word, &mut in_word, &mut tokens);
                    tokens.push(Tok::Sep);
                    if i + 1 < chars.len() && chars[i + 1] == '&' {
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
            }
            '>' => {
                // Only drop a preceding token when it is strictly a file
                // descriptor (`1>`, `2>`, `{fd}>`); otherwise keep the word
                // (`echo x>file` keeps `x`).
                let is_fd = in_word
                    && (word.bytes().all(|b| b.is_ascii_digit())
                        || (word.starts_with('{') && word.ends_with('}')));
                if is_fd {
                    word.clear();
                    in_word = false;
                } else {
                    flush(&mut word, &mut in_word, &mut tokens);
                }
                i += 1;
                if i < chars.len() && chars[i] == '&' {
                    i += 1;
                    tokens.push(Tok::OutOrDupRedir);
                } else {
                    if i < chars.len() && matches!(chars[i], '>' | '|') {
                        i += 1;
                    }
                    tokens.push(Tok::OutRedir);
                }
            }
            '<' => {
                if i + 1 < chars.len() && chars[i + 1] == '>' {
                    flush(&mut word, &mut in_word, &mut tokens);
                    i += 2;
                    tokens.push(Tok::OutRedir);
                } else {
                    flush(&mut word, &mut in_word, &mut tokens);
                    i += 1;
                    if i < chars.len() && matches!(chars[i], '<' | '&') {
                        i += 1;
                        if i < chars.len() && chars[i] == '<' {
                            i += 1;
                        }
                    }
                    tokens.push(Tok::InRedir);
                }
            }
            '(' if !in_word => {
                let (inner, next_i) = read_balanced(&chars, i + 1, '(', ')');
                tokens.push(Tok::Subshell(inner));
                i = next_i;
            }
            ')' if !in_word => {
                tokens.push(Tok::Sep);
                i += 1;
            }
            '{' | '}'
                if !in_word
                    && (i + 1 == chars.len()
                        || chars[i + 1].is_whitespace()
                        || matches!(chars[i + 1], ';' | '\n' | '|' | '&')) =>
            {
                tokens.push(Tok::Sep);
                i += 1;
            }
            _ => {
                in_word = true;
                word.push(c);
                i += 1;
            }
        }
    }
    flush(&mut word, &mut in_word, &mut tokens);

    let mut cwd = initial_cwd.to_path_buf();
    let mut cur_words: Vec<String> = Vec::new();
    let mut cur_redirs: Vec<String> = Vec::new();
    let mut expect_out = false;
    let mut expect_out_or_dup = false;
    let mut expect_in = false;

    let finish_cmd = |cur_words: &mut Vec<String>,
                      cur_redirs: &mut Vec<String>,
                      cwd: &mut PathBuf,
                      out: &mut Vec<ShellCommand>| {
        let mut words = std::mem::take(cur_words);
        let redirs = std::mem::take(cur_redirs);
        if words.is_empty() && redirs.is_empty() {
            return;
        }
        // Strip leading shell control keywords (`if`, `then`, `else`, `do`, `!`, `time`, `exec`).
        while let Some(first) = words.first().map(String::as_str) {
            if matches!(
                first,
                "if" | "then"
                    | "elif"
                    | "else"
                    | "fi"
                    | "do"
                    | "done"
                    | "while"
                    | "until"
                    | "!"
                    | "time"
                    | "exec"
            ) {
                words.remove(0);
            } else {
                break;
            }
        }
        // Strip leading `VAR=val` assignments and `env`/`sudo`/`command`/`nohup`
        // wrappers, tracking `env -C <dir>` / `env --chdir=<dir>` for this command.
        let mut cmd_cwd = cwd.clone();
        let mut idx = 0;
        while idx < words.len() {
            let w = words[idx].as_str();
            if w == "env" {
                idx += 1;
                while idx < words.len() && (words[idx].starts_with('-') || words[idx].contains('='))
                {
                    let flag = words[idx].as_str();
                    if flag == "-C" || flag == "--chdir" {
                        if let Some(dir) = words.get(idx + 1) {
                            let target = Path::new(dir);
                            cmd_cwd = if target.is_absolute() {
                                target.to_path_buf()
                            } else {
                                cmd_cwd.join(target)
                            };
                        }
                        idx += 2;
                    } else if let Some(dir) = flag
                        .strip_prefix("--chdir=")
                        .or_else(|| flag.strip_prefix("-C").filter(|d| !d.is_empty()))
                    {
                        let target = Path::new(dir);
                        cmd_cwd = if target.is_absolute() {
                            target.to_path_buf()
                        } else {
                            cmd_cwd.join(target)
                        };
                        idx += 1;
                    } else if flag == "-u" {
                        idx += 2;
                    } else {
                        idx += 1;
                    }
                }
            } else if matches!(w, "command" | "nohup" | "sudo") {
                idx += 1;
                while idx < words.len() && (words[idx].starts_with('-') || words[idx].contains('='))
                {
                    if matches!(words[idx].as_str(), "-u" | "-g" | "-C") {
                        idx += 2;
                    } else {
                        idx += 1;
                    }
                }
            } else if w.contains('=') && !w.starts_with('=') && !w.starts_with('-') {
                idx += 1;
            } else {
                break;
            }
        }
        let stripped: Vec<String> = if idx < words.len() {
            words[idx..].to_vec()
        } else {
            Vec::new()
        };
        // Track `cd <dir>` and `pushd <dir>` for subsequent commands in this scope.
        if matches!(stripped.first().map(String::as_str), Some("cd" | "pushd"))
            && let Some(dir) = stripped.iter().skip(1).find(|a| !a.starts_with('-'))
        {
            let target = Path::new(dir);
            *cwd = if target.is_absolute() {
                target.to_path_buf()
            } else {
                cwd.join(target)
            };
        }
        // Descend into `sh`/`bash`/`zsh`/`dash`/`ksh` `-c` scripts, scanning all
        // options (`-o <opt>`, `-c -e`, `-c -- <script>`) until the first operand.
        if stripped
            .first()
            .and_then(|p| p.rsplit(['/', '\\']).next())
            .is_some_and(|p| matches!(p, "sh" | "bash" | "zsh" | "dash" | "ksh"))
        {
            let mut saw_c = false;
            let mut k = 1;
            while k < stripped.len() {
                let flag = stripped[k].as_str();
                if flag == "--" {
                    k += 1;
                    break;
                }
                if flag == "-o" || flag == "+o" {
                    k += 2;
                    continue;
                }
                if (flag.starts_with('-') || flag.starts_with('+')) && flag.len() > 1 {
                    if flag.starts_with('-') && !flag.starts_with("--") && flag[1..].contains('c') {
                        saw_c = true;
                    }
                    k += 1;
                    continue;
                }
                break;
            }
            if saw_c && let Some(inner) = stripped.get(k) {
                collect_shell_commands(inner, &cmd_cwd, depth + 1, out);
            }
        }
        out.push(ShellCommand {
            words: stripped,
            output_redirects: redirs,
            cwd_override: Some(cmd_cwd),
        });
    };

    for tok in tokens {
        match tok {
            Tok::Sep => {
                expect_out = false;
                expect_out_or_dup = false;
                expect_in = false;
                finish_cmd(&mut cur_words, &mut cur_redirs, &mut cwd, out);
            }
            Tok::OutRedir => {
                expect_out = true;
                expect_out_or_dup = false;
                expect_in = false;
            }
            Tok::OutOrDupRedir => {
                expect_out_or_dup = true;
                expect_out = false;
                expect_in = false;
            }
            Tok::InRedir => {
                expect_in = true;
                expect_out = false;
                expect_out_or_dup = false;
            }
            Tok::Subshell(inner) => {
                finish_cmd(&mut cur_words, &mut cur_redirs, &mut cwd, out);
                // Subshell inherits `cwd` without mutating outer `cwd`.
                collect_shell_commands(&inner, &cwd, depth + 1, out);
            }
            Tok::Subst(inner) => {
                // Command substitutions run in the `cwd` active at their site.
                collect_shell_commands(&inner, &cwd, depth + 1, out);
            }
            Tok::Word(w) => {
                if expect_out {
                    cur_redirs.push(w);
                    expect_out = false;
                } else if expect_out_or_dup {
                    let fd_dup =
                        w == "-" || (!w.is_empty() && w.bytes().all(|b| b.is_ascii_digit()));
                    if !fd_dup {
                        cur_redirs.push(w);
                    }
                    expect_out_or_dup = false;
                } else if expect_in {
                    expect_in = false;
                } else {
                    cur_words.push(w);
                }
            }
        }
    }
    finish_cmd(&mut cur_words, &mut cur_redirs, &mut cwd, out);
}

/// Decodes a Bash `$'...'` ANSI-C quoted string starting immediately after `$'`.
#[cfg_attr(not(feature = "loop"), allow(dead_code))]
fn read_ansi_c_quote(chars: &[char], start: usize) -> (String, usize) {
    let mut out = String::new();
    let mut i = start;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' {
            i += 1;
            break;
        }
        if c == '\\' && i + 1 < chars.len() {
            let next = chars[i + 1];
            match next {
                '\\' | '\'' | '"' | '?' => {
                    out.push(next);
                    i += 2;
                }
                'n' => {
                    out.push('\n');
                    i += 2;
                }
                'r' => {
                    out.push('\r');
                    i += 2;
                }
                't' => {
                    out.push('\t');
                    i += 2;
                }
                'a' => {
                    out.push('\x07');
                    i += 2;
                }
                'b' => {
                    out.push('\x08');
                    i += 2;
                }
                'e' | 'E' => {
                    out.push('\x1b');
                    i += 2;
                }
                'f' => {
                    out.push('\x0c');
                    i += 2;
                }
                'v' => {
                    out.push('\x0b');
                    i += 2;
                }
                'x' => {
                    let mut hex = String::new();
                    let mut j = i + 2;
                    while j < chars.len() && hex.len() < 2 && chars[j].is_ascii_hexdigit() {
                        hex.push(chars[j]);
                        j += 1;
                    }
                    if let Ok(val) = u32::from_str_radix(&hex, 16)
                        && let Some(ch) = char::from_u32(val)
                    {
                        out.push(ch);
                        i = j;
                    } else {
                        out.push('\\');
                        out.push('x');
                        i += 2;
                    }
                }
                'u' | 'U' => {
                    let limit = if next == 'u' { 4 } else { 8 };
                    let mut hex = String::new();
                    let mut j = i + 2;
                    while j < chars.len() && hex.len() < limit && chars[j].is_ascii_hexdigit() {
                        hex.push(chars[j]);
                        j += 1;
                    }
                    if let Ok(val) = u32::from_str_radix(&hex, 16)
                        && let Some(ch) = char::from_u32(val)
                    {
                        out.push(ch);
                        i = j;
                    } else {
                        out.push('\\');
                        out.push(next);
                        i += 2;
                    }
                }
                '0'..='7' => {
                    let mut oct = String::new();
                    let mut j = i + 1;
                    while j < chars.len() && oct.len() < 3 && matches!(chars[j], '0'..='7') {
                        oct.push(chars[j]);
                        j += 1;
                    }
                    if let Ok(val) = u32::from_str_radix(&oct, 8)
                        && let Some(ch) = char::from_u32(val)
                    {
                        out.push(ch);
                        i = j;
                    } else {
                        i += 2;
                    }
                }
                _ => {
                    out.push('\\');
                    out.push(next);
                    i += 2;
                }
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    (out, i)
}

#[cfg_attr(not(feature = "loop"), allow(dead_code))]
fn read_balanced(chars: &[char], start: usize, open: char, close: char) -> (String, usize) {
    let mut inner = String::new();
    let mut i = start;
    let mut depth = 1usize;
    let mut quote: Option<char> = None;
    while i < chars.len() {
        let c = chars[i];
        match quote {
            Some(q) if c == q => {
                quote = None;
                inner.push(c);
                i += 1;
            }
            Some('"') if c == '\\' && i + 1 < chars.len() => {
                inner.push(c);
                inner.push(chars[i + 1]);
                i += 2;
            }
            Some(_) => {
                inner.push(c);
                i += 1;
            }
            None if c == '\'' || c == '"' => {
                quote = Some(c);
                inner.push(c);
                i += 1;
            }
            None if c == '\\' && i + 1 < chars.len() => {
                inner.push(c);
                inner.push(chars[i + 1]);
                i += 2;
            }
            None if c == open => {
                depth += 1;
                inner.push(c);
                i += 1;
            }
            None if c == close => {
                depth -= 1;
                i += 1;
                if depth == 0 {
                    break;
                }
                inner.push(c);
            }
            None => {
                inner.push(c);
                i += 1;
            }
        }
    }
    (inner, i)
}

#[cfg_attr(not(feature = "loop"), allow(dead_code))]
fn read_backtick(chars: &[char], start: usize) -> (String, usize) {
    let mut inner = String::new();
    let mut i = start;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            inner.push(chars[i + 1]);
            i += 2;
        } else if chars[i] == '`' {
            i += 1;
            break;
        } else {
            inner.push(chars[i]);
            i += 1;
        }
    }
    (inner, i)
}

/// Whether a command's text runs `paw withdraw`, which amends an approved
/// requirement (REQ-2406, BUG-1810). Like `push_denied`, it reads the text and
/// not what it expands to.
#[cfg_attr(not(feature = "loop"), allow(dead_code))]
pub(crate) fn withdraws(command: &str) -> bool {
    paw_subcommands(command)
        .into_iter()
        .any(|(sub, _)| sub == "withdraw")
}

/// Reason a command's `paw approve` crosses a gate not named in `gates`
/// (REQ-2372). Each argument is mapped by its record prefix (`RES-` ->
/// `research`, `REQ-` -> `requirements`, `ADR-` -> `design`); `BUG-` crosses
/// no posture gate. An unresolvable target (shell variable, glob, brace
/// expansion, missing id or unknown identifier) fails closed unless all three
/// gates are open.
#[cfg_attr(not(feature = "loop"), allow(dead_code))]
pub(crate) fn approves_denied(command: &str, gates: &[String]) -> Option<String> {
    let has = |gate: &str| gates.iter().any(|g| g == gate);
    let all_three = has("research") && has("requirements") && has("design");
    for (sub, args) in paw_subcommands(command) {
        if sub != "approve" {
            continue;
        }
        let ids: Vec<&str> = args
            .iter()
            .map(String::as_str)
            .filter(|a| !a.starts_with('-'))
            .collect();
        if ids.is_empty() {
            if !all_three {
                return Some(
                    "meow-loop: `paw approve` is denied while a run is active unless the posture opens its gate (REQ-2372)"
                        .to_string(),
                );
            }
            continue;
        }
        for id in ids {
            let has_shell_meta = id
                .chars()
                .any(|c| matches!(c, '$' | '`' | '*' | '?' | '[' | ']' | '{' | '}'));
            if has_shell_meta {
                if !all_three {
                    return Some(format!(
                        "meow-loop: `paw approve {id}` can't be checked against the posture's gates and is denied (REQ-2372)"
                    ));
                }
                continue;
            }
            let upper = id.to_ascii_uppercase();
            let gate = if upper.starts_with("RES-") {
                Some("research")
            } else if upper.starts_with("REQ-") {
                Some("requirements")
            } else if upper.starts_with("ADR-") {
                Some("design")
            } else if upper.starts_with("BUG-") {
                None
            } else if !all_three {
                return Some(format!(
                    "meow-loop: `paw approve {id}` can't be mapped to an allowed gate and is denied (REQ-2372)"
                ));
            } else {
                None
            };
            if let Some(gate) = gate
                && !has(gate)
            {
                return Some(format!(
                    "meow-loop: `paw approve {id}` crosses the {gate} gate, which the posture's gates don't name (REQ-2372)"
                ));
            }
        }
    }
    None
}

/// Extracts `(subcommand, trailing_args)` pairs for `paw <subcommand>` or
/// `paw record <subcommand>` across shell commands, including subshells,
/// groups, `bash -c`/`sh -c`, quotes and escape sequences.
#[cfg_attr(not(feature = "loop"), allow(dead_code))]
fn paw_subcommands(command: &str) -> Vec<(String, Vec<String>)> {
    let mut found = Vec::new();
    for cmd in parse_shell_commands(command, Path::new(".")) {
        let Some(program) = cmd.words.first().map(String::as_str) else {
            continue;
        };
        let name = crate::shell::basename(program);
        if !(name.eq_ignore_ascii_case("paw") || name.eq_ignore_ascii_case("meow")) {
            continue;
        }
        let rest = &cmd.words[1..];
        let (sub, args) = if rest.first().map(String::as_str) == Some("record") {
            match rest.get(1) {
                Some(sub) => (sub.clone(), rest[2..].to_vec()),
                None => continue,
            }
        } else {
            match rest.first() {
                Some(sub) => (sub.clone(), rest[1..].to_vec()),
                None => continue,
            }
        };
        found.push((sub, args));
    }
    found
}

/// Strip a git reflog or revision suffix (`@{...}`) so `main@{0}` and `@{0}`
/// compare by their base ref name.
#[cfg_attr(not(feature = "loop"), allow(dead_code))]
fn base_ref(reference: &str) -> &str {
    reference.split_once("@{").map_or(
        reference,
        |(before, _)| if before.is_empty() { "@" } else { before },
    )
}

/// Whether a command's text is a `git push` the posture forbids: one that
/// names the trunk, `HEAD` or `@`, pushes every branch, or names no branch, so
/// a run lands work only through a pull request (REQ-3718, BUG-1810). It reads
/// the text and not what it expands to.
#[cfg_attr(not(feature = "loop"), allow(dead_code))]
pub(crate) fn push_denied(command: &str, trunk: &str) -> bool {
    for part in crate::shell::parts(command) {
        let words = crate::shell::command_of(&part.words);
        let Some((first, rest)) = words.split_first() else {
            continue;
        };
        if !crate::shell::basename(first).eq_ignore_ascii_case("git") {
            continue;
        }
        let mut j = 0;
        while j < rest.len() && rest[j].starts_with('-') {
            let flag = rest[j];
            if matches!(
                flag,
                "-C" | "-c" | "--git-dir" | "--work-tree" | "--namespace"
            ) {
                j += 2;
            } else {
                j += 1;
            }
        }
        if rest.get(j) != Some(&"push") {
            continue;
        }
        let after = &rest[j + 1..];
        let mut arguments: Vec<&str> = Vec::new();
        let mut k = 0;
        while k < after.len() {
            let arg = after[k];
            if arg == "--" {
                arguments.extend_from_slice(&after[k + 1..]);
                break;
            }
            if arg == "--all" || arg == "--mirror" {
                return true;
            }
            if matches!(
                arg,
                "-o" | "--push-option"
                    | "--repo"
                    | "--receive-pack"
                    | "--exec"
                    | "--recurse-submodules"
            ) {
                k += 2;
                continue;
            }
            if arg.starts_with('-') {
                k += 1;
                continue;
            }
            arguments.push(arg);
            k += 1;
        }
        if arguments.len() < 2 {
            return true;
        }
        for argument in &arguments[1..] {
            let argument = argument.trim_start_matches('+');
            let (source, destination) = match argument.rsplit_once(':') {
                Some((src, dst)) => (base_ref(src), base_ref(dst)),
                None => (base_ref(argument), base_ref(argument)),
            };
            if destination == trunk
                || destination == "HEAD"
                || destination == "@"
                || destination.ends_with(&format!("refs/heads/{trunk}"))
                || source == "HEAD"
                || source == "@"
            {
                return true;
            }
        }
    }
    false
}

/// Each file under the record that holds an approved requirement or decision:
/// a requirement or decision whose front matter says `status: approved`, and a
/// topic file, `artifact: requirements`, one of whose sections carries a
/// `- status: approved` line. A write to a topic file is denied whole, because
/// an edit there can amend or withdraw the approved requirement it holds.
pub(crate) fn approved(record: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    markdown_under(record, &mut files);
    files
        .into_iter()
        .filter(|path| {
            let text = std::fs::read_to_string(path).unwrap_or_default();
            let fields = front_matter(&text);
            let field = |key: &str| {
                fields
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| v.as_str())
            };
            match field("artifact").map(bare) {
                Some("requirement" | "adr") => field("status").map(bare) == Some("approved"),
                Some("requirements") => text.lines().any(|line| {
                    line.strip_prefix("- status:")
                        .is_some_and(|status| bare(status) == "approved")
                }),
                _ => false,
            }
        })
        .collect()
}

fn markdown_under(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if !name.starts_with('.') && !SKIP.contains(&name) {
                markdown_under(&path, out);
            }
        } else if name.ends_with(".md") {
            out.push(path);
        }
    }
}

/// The top-level `key: value` pairs of a file's YAML front matter, with LF or
/// CRLF line endings.
fn front_matter(text: &str) -> Vec<(String, String)> {
    let text = text.replace("\r\n", "\n");
    let Some(rest) = text.strip_prefix("---\n") else {
        return Vec::new();
    };
    let end = rest.find("\n---").unwrap_or(0);
    rest[..end]
        .lines()
        .filter(|line| !line.starts_with([' ', '\t']))
        .filter_map(|line| line.split_once(':'))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

/// A value without its trailing comment and its quotes, as `paw check` reads
/// it, so the two agree on which records are approved.
fn bare(value: &str) -> &str {
    let value = value.split(" #").next().unwrap_or(value).trim();
    value.trim_matches('"').trim_matches('\'')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(text: &str) -> toml::Table {
        text.parse().unwrap()
    }

    #[test]
    fn every_refusal_is_reported_in_one_run() {
        let refusals = resolve(
            &table("permission_mode = \"manual\"\ngates = [\"verify\"]\n"),
            None,
        )
        .err()
        .unwrap();
        assert!(
            refusals
                .iter()
                .any(|r| r.contains("permission_mode manual is refused"))
        );
        assert!(refusals.iter().any(|r| r.contains("gates names verify")));
        assert!(
            refusals
                .iter()
                .any(|r| r.contains("release is not declared"))
        );
        assert!(
            refusals
                .iter()
                .any(|r| r.contains("[git] trunk is not declared"))
        );
    }

    #[test]
    fn a_release_of_false_resolves_to_none() {
        let posture = resolve(
            &table("permission_mode = \"dontAsk\"\ngates = []\nrelease = false\n"),
            Some("main".into()),
        )
        .ok()
        .unwrap();
        assert!(posture.release.is_none());
        assert!(!posture.amend_approved);
    }

    #[test]
    fn a_command_that_withdraws_a_record_is_recognised() {
        // REQ-2406, BUG-1810: `paw withdraw` amends an approved requirement,
        // even behind env assignments, wrappers, subshells or Windows .exe.
        assert!(withdraws(
            "plugins/meow-flow/bin/paw withdraw REQ-0001 --by ADR-0002"
        ));
        assert!(withdraws("paw record withdraw REQ-0001 --by ADR-0002"));
        assert!(withdraws("cd x && paw withdraw REQ-0001 --by ADR-0002"));
        assert!(withdraws("FOO=1 paw withdraw REQ-0001 --by ADR-0002"));
        assert!(withdraws("(paw withdraw REQ-0001 --by ADR-0002)"));
        assert!(withdraws("env paw.exe withdraw REQ-0001 --by ADR-0002"));
        assert!(!withdraws("paw status"));
        assert!(!withdraws("echo paw withdraw is documented"));
    }

    #[test]
    fn a_push_is_denied_unless_it_names_a_branch_that_is_not_the_trunk() {
        // REQ-3718, BUG-1810: command boundaries, valued flags, arbitrary git
        // global flags and @/reflog synonyms are handled accurately.
        assert!(push_denied("git push", "main"));
        assert!(push_denied("git push origin", "main"));
        assert!(push_denied("git push origin && true", "main"));
        assert!(push_denied("git push; echo ok", "main"));
        assert!(push_denied("git push -o x origin", "main"));
        assert!(push_denied(
            "git push --recurse-submodules on-demand origin",
            "main"
        ));
        assert!(push_denied(
            "git -c a=1 -c b=2 -c c=3 push origin main",
            "main"
        ));
        assert!(push_denied("git push origin main", "main"));
        assert!(push_denied("git push origin HEAD", "main"));
        assert!(push_denied("git push origin @", "main"));
        assert!(push_denied("git push origin main@{0}", "main"));
        assert!(push_denied("git push origin feat/x:main", "main"));
        assert!(push_denied("git push --all origin", "main"));
        assert!(!push_denied("git push origin feat/x", "main"));
        assert!(!push_denied("git push -u origin feat/x", "main"));
        assert!(!push_denied("git push origin feat/x && echo main", "main"));
        assert!(!push_denied("git status", "main"));
    }

    #[test]
    fn a_topic_file_holding_an_approved_requirement_is_protected() {
        let record = std::env::temp_dir().join(format!(
            "meow-unattended-approved-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let topic = |status: &str| {
            format!(
                "---\nartifact: requirements\ntopic: t\nrevised: 2026-01-01\n---\n\n# T\n\n## REQ-0001\n\n- class: functional\n- status: draft\n\nThe run MUST stop.\n\n## REQ-0002\n\n- class: functional\n- status: {status}\n\nThe run MUST end.\n"
            )
        };
        let dir = record.join("requirements");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("held.md"), topic("approved")).unwrap();
        std::fs::write(dir.join("drafts.md"), topic("draft")).unwrap();
        let found = approved(&record);
        let _ = std::fs::remove_dir_all(&record);
        assert_eq!(found, vec![dir.join("held.md")]);
    }

    #[test]
    fn front_matter_reads_top_level_keys() {
        let fields = front_matter("---\nid: REQ-1\nstatus: approved # frozen\n---\n\n# T\n");
        assert_eq!(bare(&fields[1].1), "approved");
    }
}
