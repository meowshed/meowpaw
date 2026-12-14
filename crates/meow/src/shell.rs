// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Shared POSIX-aware shell command tokeniser for the guard hooks (BUG-1810).
//!
//! Splits a shell command into simple-command parts across `;`, `|`, `&`,
//! newlines, subshells `( ... )` and command substitutions `$( ... )` and
//! `` `...` ``, tracking subshell nesting depth so directory changes inside a
//! subshell never leak into commands that follow it.

/// Marks, inside a word, a `$` or a backtick the shell expands, so a query the
/// shell builds can be told from a literal written in single quotes.
#[cfg_attr(not(feature = "github"), allow(dead_code))]
pub(crate) const EXPANDS: char = '\u{1}';

/// One simple command and the subshell nesting depth it runs at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Part {
    pub words: Vec<String>,
    #[cfg_attr(not(feature = "git"), allow(dead_code))]
    pub depth: usize,
}

/// Split `command` into simple-command parts, including commands nested inside
/// subshells `( ... )` and command substitutions `$( ... )` or `` `...` ``.
pub(crate) fn parts(command: &str) -> Vec<Part> {
    let mut out = Vec::new();
    collect_parts(command, 0, &mut out);
    out
}

fn collect_parts(command: &str, base_depth: usize, out: &mut Vec<Part>) {
    let chars: Vec<char> = command.chars().collect();
    let mut current: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    let mut single = false;
    let mut double = false;
    let mut depth = base_depth;
    let mut nested: Vec<(String, usize)> = Vec::new();
    let mut i = 0;

    let end_word = |word: &mut String, quoted: &mut bool, current: &mut Vec<String>| {
        if !word.is_empty() || *quoted {
            current.push(std::mem::take(word));
        }
        *quoted = false;
    };

    let flush = |word: &mut String,
                 quoted: &mut bool,
                 current: &mut Vec<String>,
                 depth: usize,
                 out: &mut Vec<Part>| {
        end_word(word, quoted, current);
        if !current.is_empty() {
            out.push(Part {
                words: std::mem::take(current),
                depth,
            });
        }
    };

    while i < chars.len() {
        let c = chars[i];
        match c {
            '\'' if !double => {
                single = !single;
                quoted = true;
                i += 1;
            }
            '"' if !single => {
                double = !double;
                quoted = true;
                i += 1;
            }
            '\\' if !single => {
                if i + 1 < chars.len() {
                    if chars[i + 1] == '\n' {
                        i += 2;
                        continue;
                    }
                    if chars[i + 1] == '\r' && chars.get(i + 2) == Some(&'\n') {
                        i += 3;
                        continue;
                    }
                    let next = chars[i + 1];
                    if double {
                        // POSIX double quotes only escape $, `, ", \ and newline.
                        if matches!(next, '$' | '`' | '"' | '\\') {
                            word.push(next);
                        } else {
                            word.push('\\');
                            word.push(next);
                        }
                        i += 2;
                    } else if is_windows_drive_path(&word) {
                        // Unquoted Windows drive path like C:\Tools\gh.exe.
                        word.push('\\');
                        i += 1;
                    } else {
                        word.push(next);
                        i += 2;
                    }
                } else {
                    i += 1;
                }
            }
            '$' if !single && chars.get(i + 1) == Some(&'(') => {
                let end = closing_substitution(&chars, i + 2);
                let inner: String = chars[i + 2..end.saturating_sub(1).min(chars.len())]
                    .iter()
                    .collect();
                if !inner.trim().is_empty() {
                    nested.push((inner, depth + 1));
                }
                word.push(EXPANDS);
                word.extend(&chars[i..end.min(chars.len())]);
                i = end;
            }
            '`' if !single => {
                let end = closing_backtick(&chars, i + 1);
                let inner: String = chars[i + 1..end.min(chars.len())].iter().collect();
                if !inner.trim().is_empty() {
                    nested.push((inner, depth + 1));
                }
                word.push(EXPANDS);
                word.extend(&chars[i..(end + 1).min(chars.len())]);
                i = (end + 1).min(chars.len());
            }
            '$' if !single => {
                word.push(EXPANDS);
                word.push(c);
                i += 1;
            }
            c if single || double => {
                word.push(c);
                i += 1;
            }
            '#' if word.is_empty() && !quoted => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '(' => {
                flush(&mut word, &mut quoted, &mut current, depth, out);
                depth += 1;
                i += 1;
            }
            ')' => {
                flush(&mut word, &mut quoted, &mut current, depth, out);
                depth = depth.saturating_sub(1).max(base_depth);
                i += 1;
            }
            // `2>&1`, `<&0` and `&>` are redirects, not a command separator.
            '&' if word.ends_with(['>', '<']) || chars.get(i + 1) == Some(&'>') => {
                word.push('&');
                i += 1;
            }
            ';' | '|' | '&' | '\n' => {
                flush(&mut word, &mut quoted, &mut current, depth, out);
                i += 1;
            }
            c if c.is_whitespace() => {
                end_word(&mut word, &mut quoted, &mut current);
                i += 1;
            }
            c => {
                word.push(c);
                i += 1;
            }
        }
    }
    flush(&mut word, &mut quoted, &mut current, depth, out);
    for (inner, sub_depth) in nested {
        collect_parts(&inner, sub_depth, out);
    }
}

/// Whether `word` has the Windows drive prefix `X:` so subsequent `\` remain
/// path separators rather than POSIX escapes.
fn is_windows_drive_path(word: &str) -> bool {
    let bytes = word.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// Index just past the `)` closing a `$(` opened before `from`.
fn closing_substitution(chars: &[char], from: usize) -> usize {
    let mut i = from;
    let mut depth = 1usize;
    let mut single = false;
    let mut double = false;
    while i < chars.len() {
        match chars[i] {
            '\\' if !single => i += 2,
            '\'' if !double => {
                single = !single;
                i += 1;
            }
            '"' if !single => {
                double = !double;
                i += 1;
            }
            '(' if !single && !double => {
                depth += 1;
                i += 1;
            }
            ')' if !single && !double => {
                depth -= 1;
                i += 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => i += 1,
        }
    }
    chars.len()
}

/// Index of the closing unescaped backtick starting at `from`.
fn closing_backtick(chars: &[char], from: usize) -> usize {
    let mut i = from;
    while i < chars.len() {
        if chars[i] == '\\' {
            i += 2;
        } else if chars[i] == '`' {
            return i;
        } else {
            i += 1;
        }
    }
    chars.len()
}

/// Whether `word` is a POSIX `NAME=value` assignment.
pub(crate) fn assignment(word: &str) -> bool {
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

/// The words a simple command runs after variable assignments, shell keywords,
/// and common wrappers (`command`, `env`, `timeout`, `nice`, `stdbuf`).
pub(crate) fn command_of(part: &[String]) -> Vec<&str> {
    let words: Vec<&str> = part.iter().map(String::as_str).collect();
    let mut i = 0;
    while i < words.len() {
        let w = words[i];
        if assignment(w) || LEADS.contains(&w) {
            i += 1;
            continue;
        }
        match basename(w) {
            "command" => {
                i += 1;
                while i < words.len() && words[i].starts_with('-') {
                    let end = words[i] == "--";
                    i += 1;
                    if end {
                        break;
                    }
                }
            }
            "env" => {
                i += 1;
                while i < words.len() {
                    let arg = words[i];
                    if arg == "--" {
                        i += 1;
                        break;
                    }
                    if matches!(
                        arg,
                        "-u" | "-C" | "-S" | "--unset" | "--chdir" | "--split-string"
                    ) {
                        i += 2;
                    } else if assignment(arg) || arg.starts_with('-') {
                        i += 1;
                    } else {
                        break;
                    }
                }
            }
            "timeout" => {
                i += 1;
                while i < words.len() && words[i].starts_with('-') {
                    let arg = words[i];
                    if arg == "--" {
                        i += 1;
                        break;
                    }
                    if matches!(arg, "-k" | "-s" | "--kill-after" | "--signal") {
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                // Skip the required duration operand.
                if i < words.len() {
                    i += 1;
                }
            }
            "nice" => {
                i += 1;
                while i < words.len() && words[i].starts_with('-') {
                    let arg = words[i];
                    if arg == "--" {
                        i += 1;
                        break;
                    }
                    if matches!(arg, "-n" | "--adjustment") {
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
            }
            "stdbuf" => {
                i += 1;
                while i < words.len() && words[i].starts_with('-') {
                    let arg = words[i];
                    if arg == "--" {
                        i += 1;
                        break;
                    }
                    if matches!(arg, "-i" | "-o" | "-e" | "--input" | "--output" | "--error") {
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
            }
            _ => break,
        }
    }
    words[i..].to_vec()
}

/// The command's executable name without any directory prefix (`/` or `\`) or
/// Windows executable extension (`.exe`, `.cmd`, `.bat`).
pub(crate) fn basename(program: &str) -> &str {
    let name = program.rsplit(['/', '\\']).next().unwrap_or(program);
    for suffix in [".exe", ".EXE", ".cmd", ".CMD", ".bat", ".BAT"] {
        if let Some(stem) = name.strip_suffix(suffix) {
            return stem;
        }
    }
    name
}
