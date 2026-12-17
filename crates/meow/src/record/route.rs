// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Native hooks enforcing the route report before tool use (BUG-1360, ADR-5010,
//! REQ-0332, REQ-0366, REQ-0376, REQ-0378).
//!
//! `paw route-prompt` runs on `UserPromptSubmit` (Claude Code) and `input`
//! (Pi), recording only the transcript byte offset, an exemption flag for
//! `/meow-flow:*` and `/meow-loop:*` commands, and `reported = false` in a
//! per-session file under the run state directory. It never persists prompt
//! text, transcript text or tool input.
//!
//! `paw route-guard` runs on `PreToolUse` (`Bash|Edit|Write|NotebookEdit` in
//! Claude Code) and `tool_call` (`bash`, `edit`, `write` in Pi). It inspects
//! visible assistant `text` blocks written since the turn began (ignoring
//! `thinking`, `tool_use` and `tool_result` entries) for all five route fields
//! (`size:`, `shape:`, `reason:`, `ambiguous:` and `override words:`), abstains
//! silently on exempt turns, active `meow-loop` runs, already-reported turns or
//! missing conversation context, and denies the tool call otherwise.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const CLEAN: u8 = 0;
/// Maximum bytes read from the tail of a transcript file (REQ-2716).
const MAX_TRANSCRIPT_READ: u64 = 512 * 1024;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct RouteState {
    offset: u64,
    exempt: bool,
    reported: bool,
    turn_steps: Option<u64>,
}

fn route_state_dir() -> Option<PathBuf> {
    crate::state::subdir("route").ok()
}

fn session_hash(session_id: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(session_id.as_bytes());
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn state_path(session_id: &str) -> Option<PathBuf> {
    if session_id.is_empty() {
        return None;
    }
    Some(route_state_dir()?.join(format!("{}.toml", session_hash(session_id))))
}

fn read_state(session_id: &str) -> Option<RouteState> {
    let path = state_path(session_id)?;
    let text = std::fs::read_to_string(path).ok()?;
    let table: toml::Table = text.parse().ok()?;
    let offset = table
        .get("offset")
        .and_then(toml::Value::as_integer)
        .and_then(|n| u64::try_from(n).ok())
        .unwrap_or(0);
    let exempt = table
        .get("exempt")
        .and_then(toml::Value::as_bool)
        .unwrap_or(false);
    let reported = table
        .get("reported")
        .and_then(toml::Value::as_bool)
        .unwrap_or(false);
    let turn_steps = table
        .get("turn_steps")
        .and_then(toml::Value::as_integer)
        .and_then(|n| u64::try_from(n).ok());
    Some(RouteState {
        offset,
        exempt,
        reported,
        turn_steps,
    })
}

fn write_state(session_id: &str, state: RouteState) {
    let Some(path) = state_path(session_id) else {
        return;
    };
    let Some(parent) = path.parent() else {
        return;
    };
    if std::fs::create_dir_all(parent).is_err() {
        return;
    }
    let mut body = format!(
        "offset = {}\nexempt = {}\nreported = {}\n",
        state.offset, state.exempt, state.reported
    );
    if let Some(steps) = state.turn_steps {
        body.push_str(&format!("turn_steps = {steps}\n"));
    }
    let temp = parent.join(format!(
        ".{}.{}.tmp",
        session_hash(session_id),
        std::process::id()
    ));
    if std::fs::write(&temp, body).is_err() {
        return;
    }
    if std::fs::rename(&temp, &path).is_err() {
        let _ = std::fs::remove_file(&temp);
    }
}

fn read_stdin_json() -> Option<Value> {
    crate::hook::read_json()
}

fn is_exempt_prompt(prompt: &str) -> bool {
    let trimmed = prompt.trim_start();
    if trimmed.starts_with("/meow-flow:")
        || trimmed.starts_with("/meow-loop:")
        || trimmed.contains("<command-name>/meow-flow:")
        || trimmed.contains("<command-name>/meow-loop:")
    {
        return true;
    }
    if let Some((_, rest)) = prompt.split_once("<USER_REQUEST>") {
        let inner = rest.trim_start();
        return inner.starts_with("/meow-flow:") || inner.starts_with("/meow-loop:");
    }
    false
}

/// `paw route-prompt`: resets per-session turn state on prompt submission.
pub(crate) fn route_prompt(_rest: &[String]) -> u8 {
    let Some(event) = read_stdin_json() else {
        return CLEAN;
    };
    let session_id = crate::hook::session_id(&event).unwrap_or("");
    if session_id.is_empty() {
        crate::hook::empty_ok_for(&event);
        return CLEAN;
    }
    let turn_steps = crate::hook::initial_num_steps(&event);
    if let Some(steps) = turn_steps
        && let Some(prev) = read_state(session_id)
        && prev.turn_steps == Some(steps)
    {
        // Antigravity fires PreInvocation before every model call in the same
        // user turn; keep the saved offset and reported flag untouched.
        crate::hook::empty_ok_for(&event);
        return CLEAN;
    }
    let prompt = crate::hook::prompt(&event).unwrap_or("");
    let exempt = is_exempt_prompt(prompt);
    let offset = crate::hook::transcript_path(&event)
        .filter(|p| !p.is_empty())
        .and_then(|p| std::fs::metadata(p).ok())
        .map(|m| m.len())
        .unwrap_or(0);
    write_state(
        session_id,
        RouteState {
            offset,
            exempt,
            reported: false,
            turn_steps,
        },
    );
    crate::hook::empty_ok_for(&event);
    CLEAN
}

fn loop_is_active(event: &Value) -> bool {
    if std::env::var_os("MEOW_LOOP_RUN").is_some() {
        return true;
    }
    #[cfg(feature = "loop")]
    {
        if crate::runloop::run_is_active(event) {
            return true;
        }
    }
    let _ = event;
    false
}

fn read_bounded_transcript(path: &Path, saved_offset: Option<u64>) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let file_len = file.metadata().ok()?.len();
    match saved_offset {
        Some(off) if file_len >= off && file_len - off <= MAX_TRANSCRIPT_READ => {
            file.seek(SeekFrom::Start(off)).ok()?;
            let mut buf = Vec::new();
            file.take(MAX_TRANSCRIPT_READ).read_to_end(&mut buf).ok()?;
            Some(String::from_utf8_lossy(&buf).into_owned())
        }
        Some(off) if file_len > off => {
            // Large single-turn reads (> 512 KiB): inspect both the turn's head
            // (where an early route report lives) and its tail within the 512 KiB budget.
            let half = MAX_TRANSCRIPT_READ / 2;
            file.seek(SeekFrom::Start(off)).ok()?;
            let mut head_buf = Vec::new();
            (&mut file).take(half).read_to_end(&mut head_buf).ok()?;
            let mut head = String::from_utf8_lossy(&head_buf).into_owned();
            if let Some(last_nl) = head.rfind('\n') {
                head.truncate(last_nl + 1);
            } else {
                head.clear();
            }

            let tail_start = file_len.saturating_sub(half);
            file.seek(SeekFrom::Start(tail_start)).ok()?;
            let mut tail_buf = Vec::new();
            (&mut file).take(half).read_to_end(&mut tail_buf).ok()?;
            let mut tail = String::from_utf8_lossy(&tail_buf).into_owned();
            if let Some(idx) = tail.find('\n') {
                tail = tail[idx + 1..].to_string();
            } else {
                tail.clear();
            }
            Some(format!("{head}{tail}"))
        }
        _ => {
            let start = file_len.saturating_sub(MAX_TRANSCRIPT_READ);
            file.seek(SeekFrom::Start(start)).ok()?;
            let mut buf = Vec::new();
            file.take(MAX_TRANSCRIPT_READ).read_to_end(&mut buf).ok()?;
            let mut text = String::from_utf8_lossy(&buf).into_owned();
            if start > 0 {
                if let Some(idx) = text.find('\n') {
                    text = text[idx + 1..].to_string();
                } else {
                    text.clear();
                }
            }
            Some(text)
        }
    }
}

fn human_user_prompt(entry: &Value) -> Option<String> {
    if entry.get("isMeta").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    if entry.get("type").and_then(Value::as_str) == Some("USER_INPUT") {
        let text = match entry.get("content") {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Array(items)) => items
                .iter()
                .filter_map(|item| item.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n"),
            _ => String::new(),
        };
        return Some(text);
    }
    let role = entry
        .get("message")
        .and_then(|m| m.get("role"))
        .and_then(Value::as_str)
        .or_else(|| entry.get("type").and_then(Value::as_str));
    if role != Some("user") {
        return None;
    }
    let content = entry
        .get("message")
        .and_then(|m| m.get("content"))
        .or_else(|| entry.get("content"));
    match content {
        Some(Value::String(s)) if !s.trim().is_empty() => Some(s.clone()),
        Some(Value::Array(items)) => {
            let mut parts = Vec::new();
            let mut has_non_tool_result = false;
            for item in items {
                if item.get("type").and_then(Value::as_str) != Some("tool_result") {
                    has_non_tool_result = true;
                    if let Some(text) = item.get("text").and_then(Value::as_str) {
                        parts.push(text);
                    }
                }
            }
            if has_non_tool_result {
                Some(parts.join("\n"))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn extract_assistant_texts(entry: &Value, out: &mut Vec<String>) {
    if entry.get("type").and_then(Value::as_str) == Some("PLANNER_RESPONSE") {
        if let Some(s) = entry.get("content").and_then(Value::as_str)
            && !s.is_empty()
        {
            out.push(s.to_string());
        }
        return;
    }
    let role = entry
        .get("message")
        .and_then(|m| m.get("role"))
        .and_then(Value::as_str)
        .or_else(|| entry.get("type").and_then(Value::as_str));
    if role != Some("assistant") {
        return;
    }
    let content = entry
        .get("message")
        .and_then(|m| m.get("content"))
        .or_else(|| entry.get("content"));
    match content {
        Some(Value::String(s)) => {
            if !s.is_empty() {
                out.push(s.clone());
            }
        }
        Some(Value::Array(items)) => {
            for item in items {
                if item.get("type").and_then(Value::as_str) == Some("text")
                    && let Some(text) = item.get("text").and_then(Value::as_str)
                    && !text.is_empty()
                {
                    out.push(text.to_string());
                }
            }
        }
        _ => {}
    }
}

fn current_turn_from_transcript(jsonl: &str) -> (Vec<String>, bool) {
    let mut texts = Vec::new();
    let mut exempt = false;
    for line in jsonl.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(entry) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        if let Some(prompt) = human_user_prompt(&entry) {
            texts.clear();
            exempt = is_exempt_prompt(&prompt);
            continue;
        }
        extract_assistant_texts(&entry, &mut texts);
    }
    (texts, exempt)
}

fn has_override_word(val: &str) -> bool {
    let lower = val.to_ascii_lowercase();
    let tokens: Vec<String> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    tokens
        .windows(2)
        .any(|w| w[0] == "route" && matches!(w[1].as_str(), "none" | "reduced" | "full" | "one"))
}

fn strip_markdown_decorations(s: &str) -> String {
    s.trim()
        .trim_matches(|c: char| matches!(c, '*' | '_' | '`' | '"'))
        .trim()
        .to_string()
}

fn has_valid_route_report<S: AsRef<str>>(texts: &[S]) -> bool {
    let mut has_size = false;
    let mut has_shape = false;
    let mut has_reason = false;
    let mut has_ambiguous = false;
    let mut has_override = false;

    for text in texts {
        for raw_line in text.as_ref().lines() {
            let mut line = raw_line.trim_start();
            for bullet in ["- ", "* ", "+ "] {
                if let Some(rest) = line.strip_prefix(bullet) {
                    line = rest.trim_start();
                    break;
                }
            }
            let Some((raw_key, raw_val)) = line.split_once(':') else {
                continue;
            };
            let key = strip_markdown_decorations(raw_key).to_ascii_lowercase();
            let val = strip_markdown_decorations(raw_val);
            match key.as_str() {
                "size" => {
                    let token = val
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .trim_matches(|c: char| matches!(c, '*' | '_' | '`' | ',' | '.' | ';'))
                        .to_ascii_lowercase();
                    if matches!(token.as_str(), "none" | "reduced" | "full") {
                        has_size = true;
                    }
                }
                "shape" => {
                    if !val.is_empty() {
                        has_shape = true;
                    }
                }
                "reason" => {
                    if !val.is_empty() {
                        has_reason = true;
                    }
                }
                "ambiguous" => {
                    let token = val
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .trim_matches(|c: char| matches!(c, '*' | '_' | '`' | ',' | '.' | ';'))
                        .to_ascii_lowercase();
                    if matches!(token.as_str(), "yes" | "no") {
                        has_ambiguous = true;
                    }
                }
                "override words" if has_override_word(&val) => {
                    has_override = true;
                }
                _ => {}
            }
        }
    }

    has_size && has_shape && has_reason && has_ambiguous && has_override
}

fn print_deny(event: &Value, tool_name: &str) {
    let tool = if tool_name.is_empty() {
        "Tool call"
    } else {
        tool_name
    };
    let reason = format!(
        "paw route-guard: {tool} is blocked until you write the route report as visible assistant text with all five fields (size:, shape:, reason:, ambiguous:, override words:) per meow-flow:route. Before writing the route report, inspect the repository only with Read, Grep or Glob."
    );
    crate::hook::deny_for(event, &reason);
}

/// `paw route-guard`: blocks Bash/Edit/Write/NotebookEdit (and Antigravity
/// equivalents) until the turn's visible assistant text includes a complete
/// five-field route report.
pub(crate) fn route_guard(_rest: &[String]) -> u8 {
    let Some(event) = read_stdin_json() else {
        return CLEAN;
    };
    if std::env::var_os("MEOW_LOOP_RUN").is_some() {
        crate::hook::empty_ok_for(&event);
        return CLEAN;
    }
    if loop_is_active(&event) {
        crate::hook::empty_ok_for(&event);
        return CLEAN;
    }

    let session_id = crate::hook::session_id(&event).unwrap_or("");
    let state = read_state(session_id);
    if let Some(s) = state
        && s.exempt
    {
        crate::hook::empty_ok_for(&event);
        return CLEAN;
    }

    if crate::hook::prompt(&event).is_some_and(is_exempt_prompt) {
        crate::hook::empty_ok_for(&event);
        return CLEAN;
    }

    let tool_name = crate::hook::tool_name(&event).unwrap_or("");

    // Pi path: assistant_texts array passed directly by the extension.
    // Evaluate directly in memory rather than trusting cached `reported`, so a
    // new turn whose `route-prompt` didn't run cannot bypass the guard.
    if let Some(arr) = event.get("assistant_texts").and_then(Value::as_array) {
        let texts: Vec<&str> = arr.iter().filter_map(Value::as_str).collect();
        if has_valid_route_report(&texts) {
            if !session_id.is_empty() {
                let mut next = state.unwrap_or_default();
                next.reported = true;
                write_state(session_id, next);
            }
            crate::hook::empty_ok_for(&event);
            return CLEAN;
        }
        print_deny(&event, tool_name);
        return CLEAN;
    }

    // Claude Code & Antigravity path: bounded read of transcript_path / transcriptPath.
    let Some(transcript_path) = crate::hook::transcript_path(&event).filter(|p| !p.is_empty())
    else {
        // Missing conversation context: abstain silently (REQ-2714).
        crate::hook::empty_ok_for(&event);
        return CLEAN;
    };
    let path = Path::new(transcript_path);
    let Ok(meta) = std::fs::metadata(path) else {
        crate::hook::empty_ok_for(&event);
        return CLEAN;
    };
    let file_len = meta.len();
    if let Some(s) = state
        && s.reported
        && file_len >= s.offset
    {
        crate::hook::empty_ok_for(&event);
        return CLEAN;
    }

    let Some(jsonl) = read_bounded_transcript(path, state.map(|s| s.offset)) else {
        crate::hook::empty_ok_for(&event);
        return CLEAN;
    };
    let (texts, transcript_exempt) = current_turn_from_transcript(&jsonl);
    if transcript_exempt || has_valid_route_report(&texts) {
        if !session_id.is_empty() {
            let mut next = state.unwrap_or_default();
            if transcript_exempt {
                next.exempt = true;
            } else {
                next.reported = true;
            }
            write_state(session_id, next);
        }
        crate::hook::empty_ok_for(&event);
        return CLEAN;
    }

    print_deny(&event, tool_name);
    CLEAN
}
