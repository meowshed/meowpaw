// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! The `PreToolUse` hook that asks before a Bash command's `gh` changes how a
//! repository is governed (ADR-1810, REQ-2576). SPC-1080 states the kinds of
//! command it asks about.
//!
//! The guard reads the hook's input on standard input, splits the command into
//! parts at `&&`, `||`, `;`, `|`, `&` and each new line, and reads a part only
//! where its first word, after any variable assignments and a leading `env`,
//! is `gh`. It answers `ask` with a reason naming the method and the endpoint,
//! never the command, because a command can carry a token. For anything else
//! it prints nothing and exits 0, so the platform's own rules decide.

use super::request::{governance, path_of};
use serde_json::{Value, json};
use std::io::Read;

/// The long flags of `gh api` that take a value, as `gh api --help` lists
/// them in `gh` 2.101.0, so a value isn't read as the endpoint.
const VALUED: [&str; 10] = [
    "--cache",
    "--field",
    "--header",
    "--hostname",
    "--input",
    "--jq",
    "--method",
    "--preview",
    "--raw-field",
    "--template",
];

pub fn main() -> u8 {
    let mut text = String::new();
    let _ = std::io::stdin().read_to_string(&mut text);
    let event: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let Some(command) = event.pointer("/tool_input/command").and_then(Value::as_str) else {
        return 0;
    };
    let asked: Vec<String> = parts(command)
        .iter()
        .filter_map(|part| governs(part))
        .collect();
    if !asked.is_empty() {
        let reason = format!(
            "meow-github: {} changes how the repository is governed, which a person approves (REQ-2576)",
            asked.join(" and ")
        );
        let answer = json!({
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "ask",
                "permissionDecisionReason": reason,
            }
        });
        println!("{answer}");
    }
    0
}

/// Marks, inside a word, a `$` or a backtick the shell expands, so a query the
/// shell builds can be told from a GraphQL variable written in single quotes.
const EXPANDS: char = '\u{1}';

/// The command's words, grouped into the parts its separators divide it into.
/// Quotes group words and are dropped, and a backslash outside single quotes
/// keeps the next character as it is.
fn parts(command: &str) -> Vec<Vec<String>> {
    let mut parts = vec![Vec::new()];
    let mut word = String::new();
    let mut quoted = false;
    let (mut single, mut double) = (false, false);
    let mut chars = command.chars().peekable();
    let end_word = |word: &mut String, quoted: &mut bool, parts: &mut Vec<Vec<String>>| {
        if (!word.is_empty() || *quoted)
            && let Some(part) = parts.last_mut()
        {
            part.push(std::mem::take(word));
        }
        *quoted = false;
    };
    while let Some(c) = chars.next() {
        match c {
            '\'' if !double => {
                single = !single;
                quoted = true;
            }
            '"' if !single => {
                double = !double;
                quoted = true;
            }
            // A backslash before a new line continues the line, as the shell
            // reads it, so both go.
            '\\' if !single => match chars.next() {
                Some('\n') if !double => {}
                Some(next) => word.push(next),
                None => {}
            },
            '$' | '`' if !single => {
                word.push(EXPANDS);
                word.push(c);
            }
            c if single || double => word.push(c),
            // `2>&1` and `&>` are redirects, not a command sent to the
            // background.
            '&' if word.ends_with(['>', '<']) || chars.peek() == Some(&'>') => word.push('&'),
            c if c.is_whitespace() && c != '\n' => end_word(&mut word, &mut quoted, &mut parts),
            ';' | '|' | '&' | '\n' => {
                end_word(&mut word, &mut quoted, &mut parts);
                if parts.last().is_some_and(|part| !part.is_empty()) {
                    parts.push(Vec::new());
                }
            }
            c => word.push(c),
        }
    }
    end_word(&mut word, &mut quoted, &mut parts);
    parts.retain(|part| !part.is_empty());
    parts
}

fn assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && name
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// The shell words that can stand before a command and run it.
const LEADS: [&str; 12] = [
    "then", "do", "else", "elif", "if", "while", "until", "time", "!", "exec", "{", "nohup",
];

/// The words a part runs after any variable assignments, a leading `env` or
/// `command` with its flags, and a shell word that runs what follows.
fn command_of(part: &[String]) -> Vec<&str> {
    let mut words = part.iter().map(String::as_str).peekable();
    loop {
        match words.peek() {
            Some(w) if assignment(w) || LEADS.contains(w) => {
                words.next();
            }
            Some(&"command") => {
                words.next();
                while words.peek().is_some_and(|w| w.starts_with('-')) {
                    words.next();
                }
            }
            Some(&"env") => {
                words.next();
                while words
                    .peek()
                    .is_some_and(|w| assignment(w) || w.starts_with('-'))
                {
                    words.next();
                }
            }
            _ => break,
        }
    }
    words.collect()
}

/// The words after `gh` and its repository flag, where a part runs `gh`.
fn gh_args(part: &[String]) -> Option<Vec<&str>> {
    let words = command_of(part);
    let (first, rest) = words.split_first()?;
    if !(*first == "gh" || first.ends_with("/gh")) {
        return None;
    }
    let mut rest = rest.to_vec();
    // `gh` takes a repository flag before the subcommand, and it hides nothing.
    while let Some(first) = rest.first() {
        if matches!(*first, "-R" | "--repo") && rest.len() > 1 {
            rest.drain(..2);
        } else if first.starts_with("--repo=") {
            rest.remove(0);
        } else {
            break;
        }
    }
    Some(rest)
}

/// What a part changes, as the method and the endpoint, where it runs `gh` to
/// change governance; `None` otherwise.
fn governs(part: &[String]) -> Option<String> {
    let rest = gh_args(part)?;
    match rest.as_slice() {
        ["api", args @ ..] => api(args),
        [
            "repo",
            action @ ("edit" | "rename" | "archive" | "unarchive" | "delete"),
            ..,
        ]
        | ["workflow", action @ ("enable" | "disable"), ..] => {
            Some(format!("gh {} {action}", rest[0]))
        }
        [
            noun @ ("secret" | "variable"),
            action @ ("set" | "delete" | "remove"),
            ..,
        ] => Some(format!("gh {noun} {action}")),
        _ => None,
    }
}

/// The short flags of `gh api` that take a value, written alone or joined to
/// their value or to other short flags, as in `-iXPUT`.
const SHORT_VALUED: [char; 7] = ['X', 'f', 'F', 'H', 'q', 't', 'p'];

/// The HTTP methods a reason may name; anything else is named as a method
/// other than `GET`, so no word of the command reaches the reason.
const METHODS: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

/// What a `gh api` call changes, where it changes governance.
fn api(args: &[&str]) -> Option<String> {
    let call = api_call(args)?;
    if call.graphql {
        return call
            .mutates
            .then(|| format!("gh api {} graphql", call.shown));
    }
    (call.method != "GET" && governance(&call.path))
        .then(|| format!("gh api {} {}", call.shown, call.path))
}

/// A `gh api` call as read: its method, the method as a reason may name it,
/// its path, and for a GraphQL call whether it may mutate.
struct ApiCall {
    method: String,
    shown: String,
    path: String,
    graphql: bool,
    mutates: bool,
}

/// Reads the method, the endpoint and the body of a `gh api` call.
fn api_call(args: &[&str]) -> Option<ApiCall> {
    let (mut method, mut endpoint, mut body) = (None, None, false);
    let mut query: Vec<String> = Vec::new();
    let mut take = |flag: &str, value: &str, method: &mut Option<String>| match flag {
        "-X" | "--method" => *method = Some(value.to_ascii_uppercase()),
        "-f" | "-F" | "--field" | "--raw-field" => {
            body = true;
            if let Some(("query", text)) = value.split_once('=') {
                query.push(text.to_string());
            }
        }
        "--input" => {
            body = true;
            query.push("@input".to_string());
        }
        _ => {}
    };
    let mut i = 0;
    while i < args.len() {
        let arg = args[i];
        if [">", ">>", "<", "2>", "2>>", "&>"].contains(&arg) {
            i += 2;
            continue;
        }
        if arg.starts_with(['<', '>'])
            || arg.starts_with("&>")
            || (arg.starts_with(|c: char| c.is_ascii_digit()) && arg.contains('>'))
        {
            i += 1;
            continue;
        }
        if let Some(long) = arg.strip_prefix("--") {
            let (name, inline) = match long.split_once('=') {
                Some((name, value)) => (name, Some(value)),
                None => (long, None),
            };
            let flag = format!("--{name}");
            if VALUED.contains(&flag.as_str()) {
                let value = match inline {
                    Some(value) => value,
                    None => {
                        i += 1;
                        args.get(i).copied().unwrap_or("")
                    }
                };
                take(&flag, value, &mut method);
            }
        } else if let Some(cluster) = arg.strip_prefix('-').filter(|c| !c.is_empty()) {
            for (at, c) in cluster.char_indices() {
                if SHORT_VALUED.contains(&c) {
                    let joined = &cluster[at + c.len_utf8()..];
                    // pflag reads `-f=v` as the value `v`.
                    let joined = joined.strip_prefix('=').unwrap_or(joined);
                    let value = if joined.is_empty() {
                        i += 1;
                        args.get(i).copied().unwrap_or("")
                    } else {
                        joined
                    };
                    take(&format!("-{c}"), value, &mut method);
                    break;
                }
            }
        } else if endpoint.is_none() {
            endpoint = Some(arg);
        }
        i += 1;
    }
    let endpoint = endpoint?.replace(EXPANDS, "");
    let path = path_of(&endpoint).to_string();
    let method = method.unwrap_or_else(|| if body { "POST" } else { "GET" }.to_string());
    let shown = if METHODS.contains(&method.as_str()) {
        method.clone()
    } else {
        "a method other than GET".to_string()
    };
    let graphql = path == "graphql" || path == "api/graphql";
    // A query from a file, from standard input or from the shell can't be
    // read here, so it is asked about as a mutation would be.
    let mutates = graphql
        && query
            .iter()
            .any(|q| q.contains("mutation") || q.starts_with('@') || q.contains(EXPANDS));
    Some(ApiCall {
        method,
        shown,
        path,
        graphql,
        mutates,
    })
}

/// The `PreToolUse` hook that asks, in a session a person attends, before a
/// Bash command merges a pull request, publishes a release or writes an
/// issue or a pull request, once for that invocation (ADR-2750, REQ-1420,
/// REQ-1422). A governance change is `governance-guard`'s, so this guard
/// leaves it alone and the person is asked once.
pub fn irreversible_main() -> u8 {
    let mut text = String::new();
    let _ = std::io::stdin().read_to_string(&mut text);
    let event: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let Some(command) = event.pointer("/tool_input/command").and_then(Value::as_str) else {
        return 0;
    };
    let mut asked: Vec<String> = Vec::new();
    for part in parts(command) {
        if let Some(found) = irreversible(&part)
            && !asked.contains(&found)
        {
            asked.push(found);
        }
    }
    if !asked.is_empty() && crate::attended::attended(&event) {
        crate::attended::ask(&format!(
            "meow-github: {} can't be taken back on the code host, which a person confirms for each invocation (REQ-1420)",
            asked.join(" and ")
        ));
    }
    0
}

/// What a part publishes on the code host that the attended rule asks about,
/// as the command's verbs or the method and the endpoint; `None` otherwise.
fn irreversible(part: &[String]) -> Option<String> {
    let words = command_of(part);
    // The pack's own writes: `project`, `sync`, `upgrade` and `retire` without `--check`.
    if let [
        first,
        verb @ ("project" | "sync" | "upgrade" | "retire"),
        rest @ ..,
    ] = words.as_slice()
        && first.ends_with("meow-github")
        && !rest.contains(&"--check")
    {
        return Some(format!("meow-github {verb}"));
    }
    let rest = gh_args(part)?;
    match rest.as_slice() {
        ["api", args @ ..] => {
            let call = api_call(args)?;
            (!call.graphql && call.method != "GET" && !governance(&call.path))
                .then(|| format!("gh api {} {}", call.shown, call.path))
        }
        [
            "pr",
            action @ ("merge" | "create" | "edit" | "comment" | "review" | "close" | "reopen"
            | "ready"),
            ..,
        ]
        | [
            "issue",
            action @ ("create" | "edit" | "comment" | "close" | "reopen" | "delete" | "transfer"
            | "lock" | "unlock" | "pin" | "unpin"),
            ..,
        ]
        | [
            "release",
            action @ ("create" | "edit" | "upload" | "delete" | "delete-asset"),
            ..,
        ] => Some(format!("gh {} {action}", rest[0])),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{governs, irreversible, parts};

    #[test]
    fn a_part_is_read_after_its_assignments() {
        let found: Vec<Option<String>> =
            parts("A=1 B=2 gh api -XPUT repos/o/r/hooks/1; ls | gh repo rename x")
                .iter()
                .map(|part| governs(part))
                .collect();
        assert_eq!(
            found,
            vec![
                Some("gh api PUT repos/o/r/hooks/1".to_string()),
                None,
                Some("gh repo rename".to_string())
            ]
        );
    }

    #[test]
    fn governance_guard_catches_subshells_wrappers_and_attached_repo() {
        // BUG-1810, REQ-2576: subshells, command substitutions, env flags,
        // timeout, attached -R, Windows gh.exe and dot segments all govern.
        for command in [
            "(gh repo delete o/r --yes)",
            "echo $(gh secret set TOKEN)",
            "echo `gh secret delete TOKEN`",
            "env -u FOO gh repo delete o/r --yes",
            "timeout 30 gh repo archive o/r",
            "gh -Ro/r repo delete o/r --yes",
            "C:\\Tools\\gh.exe secret set TOKEN",
            "gh api -X POST repos/o/r/issues/../rulesets",
            "gh api -X PUT repos/o/r/./branches/main/protection",
        ] {
            let found: Vec<String> = parts(command)
                .iter()
                .filter_map(|part| governs(part))
                .collect();
            assert!(!found.is_empty(), "missed governance command: {command}");
        }
    }

    #[test]
    fn irreversible_guard_catches_subshells_attached_repo_and_paw_github() {
        // BUG-1810, REQ-1420: subshells, attached -R and the unified paw binary
        // cannot bypass irreversible-guard.
        for command in [
            "(gh pr merge 12 --squash)",
            "gh -Ro/r pr merge 12 --squash",
            "paw github project ADR-0001",
            "/usr/local/bin/paw github retire --base HEAD",
            "paw.exe github sync ADR-0001",
            "env -u FOO gh release create v1 x.zip",
        ] {
            let found: Vec<String> = parts(command)
                .iter()
                .filter_map(|part| irreversible(part))
                .collect();
            assert!(!found.is_empty(), "missed irreversible command: {command}");
        }
        for safe in [
            "paw github project ADR-0001 --check",
            "paw github history",
        ] {
            let found: Vec<String> = parts(safe)
                .iter()
                .filter_map(|part| irreversible(part))
                .collect();
            assert!(found.is_empty(), "false positive on {safe}: {found:?}");
        }
    }
}
