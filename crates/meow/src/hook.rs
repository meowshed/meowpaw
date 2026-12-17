// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Shared hook stdin parsing and JSON response emitters (ADR-5020, REQ-5202).
//!
//! Centralises hook JSON envelope I/O so every hook subcommand handles stdin
//! reading and `PreToolUse` / `UserPromptSubmit` / `Stop` / `systemMessage`
//! output through one audited boundary.

#![allow(dead_code)]

use serde_json::{Value, json};
use std::io::Read;
use std::path::PathBuf;

/// Maximum bytes read from stdin for bounded hook payloads (8 MiB covers large Write inputs).
const MAX_STDIN_READ: u64 = 8 * 1024 * 1024;

/// Reads stdin (bounded by `MAX_STDIN_READ`) and parses it as JSON, returning `None` on empty or invalid input.
pub(crate) fn read_json() -> Option<Value> {
    let mut buf = Vec::new();
    let stdin = std::io::stdin();
    let _ = stdin.lock().take(MAX_STDIN_READ).read_to_end(&mut buf);
    if buf.is_empty() {
        return None;
    }
    serde_json::from_slice(&buf).ok()
}

/// Reads stdin (bounded by `MAX_STDIN_READ`) as a JSON value, returning `{}`
/// only on empty/whitespace input and `Value::Null` on invalid UTF-8 or JSON.
pub(crate) fn read_event() -> Value {
    let mut buf = Vec::new();
    let stdin = std::io::stdin();
    let _ = stdin.lock().take(MAX_STDIN_READ).read_to_end(&mut buf);
    if buf.iter().all(u8::is_ascii_whitespace) {
        return Value::Object(serde_json::Map::new());
    }
    serde_json::from_slice(&buf).unwrap_or(Value::Null)
}

/// Extracts the shell command string from a `PreToolUse` Bash event.
pub(crate) fn tool_command(event: &Value) -> Option<&str> {
    event.pointer("/tool_input/command").and_then(Value::as_str)
}

/// Extracts the working directory from a hook event, falling back to `current_dir`.
pub(crate) fn cwd(event: &Value) -> PathBuf {
    match event.get("cwd").and_then(Value::as_str) {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    }
}

/// Prints a `PreToolUse` decision (`ask` or `deny`) with `reason`.
pub(crate) fn pre_tool_use_decision(decision: &str, reason: &str) {
    let answer = json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": decision,
            "permissionDecisionReason": reason,
        }
    });
    println!("{answer}");
}

/// Prints a `PreToolUse` `ask` decision with `reason`.
pub(crate) fn ask(reason: &str) {
    pre_tool_use_decision("ask", reason);
}

/// Prints a `PreToolUse` `deny` decision with `reason`.
pub(crate) fn deny(reason: &str) {
    pre_tool_use_decision("deny", reason);
}

/// Prints a `systemMessage` notice without blocking.
pub(crate) fn system_message(message: &str) {
    println!("{}", json!({ "systemMessage": message }));
}

/// Prints a `UserPromptSubmit` `additionalContext` response with a `systemMessage`.
pub(crate) fn user_prompt_context(context: &str, message: &str) {
    println!(
        "{}",
        json!({
            "hookSpecificOutput": {
                "hookEventName": "UserPromptSubmit",
                "additionalContext": context,
            },
            "systemMessage": message,
        })
    );
}

/// Prints a `Stop` `block` decision with `reason`.
pub(crate) fn stop_block(reason: &str) {
    println!(
        "{}",
        json!({
            "decision": "block",
            "reason": reason,
        })
    );
}
