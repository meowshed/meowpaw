// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Shared hook stdin parsing and dual-host JSON response emitters (ADR-5020, ADR-5030, REQ-5202, REQ-5802).
//!
//! Centralises hook JSON envelope I/O so every hook subcommand supports both
//! Claude Code snake_case payloads and Google Antigravity CLI camelCase
//! protojson payloads through one audited boundary.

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

/// Returns `true` when `event` uses Google Antigravity CLI's camelCase protojson hook schema.
pub(crate) fn is_agy(event: &Value) -> bool {
    event.get("hookEventName").is_some()
        || event.get("toolCall").is_some()
        || event.get("conversationId").is_some()
}

/// Extracts the shell command string from a `PreToolUse` shell tool event.
pub(crate) fn tool_command(event: &Value) -> Option<&str> {
    event
        .pointer("/tool_input/command")
        .or_else(|| event.pointer("/toolCall/args/CommandLine"))
        .and_then(Value::as_str)
}

/// Extracts the tool name from a `PreToolUse` / `PostToolUse` event.
pub(crate) fn tool_name(event: &Value) -> Option<&str> {
    event
        .get("tool_name")
        .or_else(|| event.pointer("/toolCall/name"))
        .and_then(Value::as_str)
}

/// Extracts a target file path from a file-writing or editing tool event.
pub(crate) fn tool_file_path(event: &Value) -> Option<&str> {
    event
        .pointer("/tool_input/file_path")
        .or_else(|| event.pointer("/tool_input/notebook_path"))
        .or_else(|| event.pointer("/tool_input/path"))
        .or_else(|| event.pointer("/toolCall/args/Path"))
        .or_else(|| event.pointer("/toolCall/args/TargetFile"))
        .and_then(Value::as_str)
}

/// Extracts a named tool argument from either `tool_input` (Claude Code) or `toolCall.args` (Antigravity).
pub(crate) fn tool_arg<'a>(event: &'a Value, claude_key: &str, agy_key: &str) -> Option<&'a Value> {
    event
        .get("tool_input")
        .and_then(|v| v.get(claude_key))
        .or_else(|| event.pointer("/toolCall/args").and_then(|v| v.get(agy_key)))
}

/// Extracts the session or conversation identifier from a hook event.
pub(crate) fn session_id(event: &Value) -> Option<&str> {
    event
        .get("session_id")
        .or_else(|| event.get("conversationId"))
        .and_then(Value::as_str)
}

/// Extracts the transcript file path from a hook event.
pub(crate) fn transcript_path(event: &Value) -> Option<&str> {
    event
        .get("transcript_path")
        .or_else(|| event.get("transcriptPath"))
        .and_then(Value::as_str)
}

/// Extracts the user prompt text from a `UserPromptSubmit` / `PreInvocation` event.
pub(crate) fn prompt(event: &Value) -> Option<&str> {
    event
        .get("prompt")
        .or_else(|| event.get("lastUserInput"))
        .and_then(Value::as_str)
}

/// Extracts `initialNumSteps` from an Antigravity `PreInvocation` event.
pub(crate) fn initial_num_steps(event: &Value) -> Option<u64> {
    event.get("initialNumSteps").and_then(Value::as_u64)
}

/// Returns `true` when a continuation/stop-hook loop is already active.
pub(crate) fn stop_active(event: &Value) -> bool {
    event
        .get("continuationActive")
        .or_else(|| event.get("stop_hook_active"))
        .and_then(Value::as_bool)
        == Some(true)
}

/// Extracts the working directory from a hook event (`cwd`, then Antigravity
/// `workspacePaths[0]`), falling back to `current_dir`.
pub(crate) fn cwd(event: &Value) -> PathBuf {
    if let Some(dir) = event.get("cwd").and_then(Value::as_str)
        && !dir.is_empty()
    {
        return PathBuf::from(dir);
    }
    if let Some(dir) = event
        .get("workspacePaths")
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(Value::as_str)
        && !dir.is_empty()
    {
        return PathBuf::from(dir);
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Prints a Claude Code `PreToolUse` decision (`ask` or `deny`) with `reason`.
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

/// Prints a `PreToolUse` `ask` decision for Claude Code.
pub(crate) fn ask(reason: &str) {
    pre_tool_use_decision("ask", reason);
}

/// Prints a `PreToolUse` `ask` decision formatted for the host of `event`.
pub(crate) fn ask_for(event: &Value, reason: &str) {
    if is_agy(event) {
        println!("{}", json!({ "decision": "ask", "reason": reason }));
    } else {
        pre_tool_use_decision("ask", reason);
    }
}

/// Prints a `PreToolUse` confirmation decision that bypasses cached grants on Antigravity (`force_ask`).
pub(crate) fn force_ask_for(event: &Value, reason: &str) {
    if is_agy(event) {
        println!("{}", json!({ "decision": "force_ask", "reason": reason }));
    } else {
        pre_tool_use_decision("ask", reason);
    }
}

/// Prints a `PreToolUse` `deny` decision for Claude Code.
pub(crate) fn deny(reason: &str) {
    pre_tool_use_decision("deny", reason);
}

/// Prints a `PreToolUse` `deny` decision formatted for the host of `event`.
pub(crate) fn deny_for(event: &Value, reason: &str) {
    if is_agy(event) {
        println!("{}", json!({ "decision": "deny", "reason": reason }));
    } else {
        pre_tool_use_decision("deny", reason);
    }
}

/// Prints a `systemMessage` notice without blocking for Claude Code.
pub(crate) fn system_message(message: &str) {
    println!("{}", json!({ "systemMessage": message }));
}

/// Prints a non-blocking system message formatted for the host of `event`.
pub(crate) fn system_message_for(event: &Value, message: &str) {
    if is_agy(event) {
        agy_inject_system_message(message);
    } else {
        system_message(message);
    }
}

/// Prints an Antigravity `injectSteps` `systemMessage` envelope.
pub(crate) fn agy_inject_system_message(message: &str) {
    println!(
        "{}",
        json!({
            "injectSteps": [
                {
                    "systemMessage": {
                        "systemMessage": message,
                    }
                }
            ]
        })
    );
}

/// Prints a `UserPromptSubmit` / `PreInvocation` context response formatted for the host of `event`.
pub(crate) fn user_prompt_context_for(event: &Value, context: &str, message: &str) {
    if is_agy(event) {
        let combined = if message.is_empty() {
            context.to_string()
        } else if context.is_empty() {
            message.to_string()
        } else {
            format!("{message}\n\n{context}")
        };
        agy_inject_system_message(&combined);
    } else {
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
}

/// Prints a `Stop` block/continue decision formatted for the host of `event`.
pub(crate) fn stop_block_for(event: &Value, reason: &str) {
    if is_agy(event) {
        println!("{}", json!({ "decision": "continue", "reason": reason }));
    } else {
        println!(
            "{}",
            json!({
                "decision": "block",
                "reason": reason,
            })
        );
    }
}

/// Prints `{}` on Antigravity when a hook allows or abstains cleanly; prints nothing on Claude Code.
pub(crate) fn empty_ok_for(event: &Value) {
    if is_agy(event) {
        println!("{{}}");
    }
}
