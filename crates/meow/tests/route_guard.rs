// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! `paw route-prompt` and `paw route-guard` enforce the visible route report
//! before tool use (BUG-1360, ADR-5010, REQ-0332, REQ-0366, REQ-0376, REQ-0378).

#![cfg(feature = "record")]

use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let count = COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "meow-route-{name}-{}-{stamp}-{count}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).unwrap();
        Dir(path)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(
    dir: &Path,
    state: &Path,
    subcommand: &str,
    payload: &Value,
    extra_env: &[(&str, &str)],
) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_paw"));
    cmd.args(["record", subcommand])
        .current_dir(dir)
        .env("MEOWPAW_STATE_DIR", state)
        .env("XDG_STATE_HOME", state)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env_remove("MEOW_LOOP_RUN")
        .env_remove("MEOWPAW_STATE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    let mut child = cmd.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn valid_route() -> &'static str {
    "size: none\nshape: new work\nreason: `README.md` has a typo in prose.\nambiguous: no\noverride words: route none, route reduced, route full\n"
}

fn assistant_text_line(text: &str) -> String {
    json!({
        "type": "assistant",
        "message": {
            "role": "assistant",
            "content": [{"type": "text", "text": text}]
        }
    })
    .to_string()
}

fn assistant_thinking_line(text: &str) -> String {
    json!({
        "type": "assistant",
        "message": {
            "role": "assistant",
            "content": [{"type": "thinking", "thinking": text}]
        }
    })
    .to_string()
}

fn user_text_line(text: &str) -> String {
    json!({
        "type": "user",
        "message": {
            "role": "user",
            "content": text
        }
    })
    .to_string()
}

fn assert_denied(output: &Output, tool: &str) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "expected exit 0 JSON deny, got: {output:?}"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("expected JSON deny, got {stdout:?}: {e}"));
    let specific = &parsed["hookSpecificOutput"];
    assert_eq!(specific["hookEventName"], "PreToolUse");
    assert_eq!(specific["permissionDecision"], "deny");
    let reason = specific["permissionDecisionReason"].as_str().unwrap_or("");
    assert!(reason.contains(tool), "reason missed tool {tool}: {reason}");
    assert!(
        reason.contains("meow-flow:route"),
        "reason missed skill: {reason}"
    );
    for field in [
        "size:",
        "shape:",
        "reason:",
        "ambiguous:",
        "override words:",
    ] {
        assert!(reason.contains(field), "reason missed {field}: {reason}");
    }
    assert!(
        reason.contains("Read") && reason.contains("Grep") && reason.contains("Glob"),
        "reason missed allowed read tools: {reason}"
    );
    // REQ-0380: the refusal says only this turn's visible text counts.
    assert!(
        reason.contains("in this turn") && reason.contains("thinking") && reason.contains("earlier turn"),
        "reason missed what counts as a report: {reason}"
    );
    // REQ-0382: Grep and Glob are named only as tools a host may lack.
    assert!(
        reason.contains("Grep and Glob where this host offers them"),
        "reason named Grep and Glob as always present: {reason}"
    );
    assert!(!stdout.contains("\"allow\""), "must never allow: {stdout}");
    assert!(
        !stdout.contains("updatedInput"),
        "must never rewrite input: {stdout}"
    );
}

fn assert_silent_ok(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "unexpected status: {output:?}"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.trim().is_empty(),
        "expected silence, got: {stdout:?}"
    );
}

#[test]
fn denies_when_no_route_report_or_only_thinking_exists() {
    let dir = Dir::new("deny-thinking");
    let state = Dir::new("deny-thinking-state");
    let transcript = dir.0.join("transcript.jsonl");
    let lines = [
        user_text_line("fix the typo in README.md"),
        assistant_thinking_line(valid_route()),
    ]
    .join("\n")
        + "\n";
    std::fs::write(&transcript, &lines).unwrap();

    for tool in ["Bash", "Edit", "Write", "NotebookEdit"] {
        let payload = json!({
            "hook_event_name": "PreToolUse",
            "session_id": "sess-1",
            "transcript_path": transcript.display().to_string(),
            "cwd": dir.0.display().to_string(),
            "tool_name": tool,
            "tool_input": {"command": "echo hi"}
        });
        let out = run(&dir.0, &state.0, "route-guard", &payload, &[]);
        assert_denied(&out, tool);
    }
}

#[test]
fn denies_incomplete_or_invalid_route_fields() {
    let dir = Dir::new("incomplete");
    let state = Dir::new("incomplete-state");
    let cases = [
        "size: none\nshape: new work\nreason: typo\nambiguous: no\n",
        "size: tiny\nshape: new work\nreason: typo\nambiguous: no\noverride words: route none\n",
        "size: none\nshape: new work\nreason: typo\nambiguous: maybe\noverride words: route none\n",
        "size: none\nshape: new work\nreason: typo\nambiguous: no\noverride words: none\n",
        "size: none\nshape: \nreason: typo\nambiguous: no\noverride words: route none\n",
    ];
    for (idx, body) in cases.iter().enumerate() {
        let payload = json!({
            "hook_event_name": "PreToolUse",
            "session_id": format!("sess-bad-{idx}"),
            "cwd": dir.0.display().to_string(),
            "tool_name": "Edit",
            "assistant_texts": [body]
        });
        let out = run(&dir.0, &state.0, "route-guard", &payload, &[]);
        assert_denied(&out, "Edit");
    }
}

#[test]
fn allows_once_five_fields_appear_and_resets_on_next_prompt() {
    let dir = Dir::new("lifecycle");
    let state = Dir::new("lifecycle-state");
    let transcript = dir.0.join("transcript.jsonl");
    std::fs::write(
        &transcript,
        format!("{}\n", user_text_line("first request")),
    )
    .unwrap();

    let prompt1 = json!({
        "hook_event_name": "UserPromptSubmit",
        "session_id": "sess-life",
        "transcript_path": transcript.display().to_string(),
        "cwd": dir.0.display().to_string(),
        "prompt": "first request SECRET-PROMPT-MARKER"
    });
    assert_silent_ok(&run(&dir.0, &state.0, "route-prompt", &prompt1, &[]));

    let guard_payload = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "sess-life",
        "transcript_path": transcript.display().to_string(),
        "cwd": dir.0.display().to_string(),
        "tool_name": "Bash",
        "tool_input": {"command": "echo SECRET-TOOL-MARKER"}
    });
    assert_denied(
        &run(&dir.0, &state.0, "route-guard", &guard_payload, &[]),
        "Bash",
    );

    // Append a formatted assistant route report (with bold / list prefixes and mixed case).
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&transcript)
        .unwrap();
    writeln!(
        file,
        "{}",
        assistant_text_line(
            "- **Size:** reduced\n- **Shape:** a defect\n- **Reason:** `BUG-1360` is approved.\n- **Ambiguous:** No\n- **Override words:** `route none`, `route full`"
        )
    )
    .unwrap();
    drop(file);

    assert_silent_ok(&run(&dir.0, &state.0, "route-guard", &guard_payload, &[]));

    // A new prompt resets the turn state and requires a fresh route report.
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&transcript)
        .unwrap();
    writeln!(file, "{}", user_text_line("second request")).unwrap();
    drop(file);

    let prompt2 = json!({
        "hook_event_name": "UserPromptSubmit",
        "session_id": "sess-life",
        "transcript_path": transcript.display().to_string(),
        "cwd": dir.0.display().to_string(),
        "prompt": "second request"
    });
    assert_silent_ok(&run(&dir.0, &state.0, "route-prompt", &prompt2, &[]));
    assert_denied(
        &run(&dir.0, &state.0, "route-guard", &guard_payload, &[]),
        "Bash",
    );

    // Verify no prompt or tool text was persisted to state files.
    for entry in std::fs::read_dir(state.0.join("route")).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        assert!(!text.contains("SECRET-PROMPT-MARKER"), "{text}");
        assert!(!text.contains("SECRET-TOOL-MARKER"), "{text}");
        assert!(!text.contains("BUG-1360"), "{text}");
    }
}

#[test]
fn exempts_flow_and_loop_commands_and_active_loop_runs() {
    let dir = Dir::new("exempt");
    let state = Dir::new("exempt-state");
    let transcript = dir.0.join("transcript.jsonl");
    std::fs::write(
        &transcript,
        format!("{}\n", user_text_line("/meow-flow:run")),
    )
    .unwrap();

    for (idx, prompt) in ["/meow-flow:run", "  /meow-loop:run BUG-1360"]
        .iter()
        .enumerate()
    {
        let sid = format!("sess-exempt-{idx}");
        let p = json!({
            "hook_event_name": "UserPromptSubmit",
            "session_id": sid,
            "transcript_path": transcript.display().to_string(),
            "cwd": dir.0.display().to_string(),
            "prompt": prompt
        });
        assert_silent_ok(&run(&dir.0, &state.0, "route-prompt", &p, &[]));
        let g = json!({
            "hook_event_name": "PreToolUse",
            "session_id": sid,
            "transcript_path": transcript.display().to_string(),
            "cwd": dir.0.display().to_string(),
            "tool_name": "Bash"
        });
        assert_silent_ok(&run(&dir.0, &state.0, "route-guard", &g, &[]));
    }

    // Active MEOW_LOOP_RUN abstains even without exemption.
    let g = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "sess-loop-env",
        "cwd": dir.0.display().to_string(),
        "tool_name": "Edit",
        "assistant_texts": []
    });
    assert_silent_ok(&run(
        &dir.0,
        &state.0,
        "route-guard",
        &g,
        &[("MEOW_LOOP_RUN", "run-123")],
    ));
}

#[test]
fn pi_assistant_texts_and_missing_context_abstention() {
    let dir = Dir::new("pi");
    let state = Dir::new("pi-state");

    // Pi empty assistant_texts denies.
    let empty = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "sess-pi",
        "cwd": dir.0.display().to_string(),
        "tool_name": "Write",
        "assistant_texts": []
    });
    assert_denied(&run(&dir.0, &state.0, "route-guard", &empty, &[]), "Write");

    // Pi with valid route text allows silently.
    let reported = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "sess-pi",
        "cwd": dir.0.display().to_string(),
        "tool_name": "Write",
        "assistant_texts": [valid_route()]
    });
    assert_silent_ok(&run(&dir.0, &state.0, "route-guard", &reported, &[]));

    // Missing both transcript_path and assistant_texts abstains silently (REQ-2714).
    let no_ctx = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "sess-no-ctx",
        "cwd": dir.0.display().to_string(),
        "tool_name": "Bash"
    });
    assert_silent_ok(&run(&dir.0, &state.0, "route-guard", &no_ctx, &[]));
}

#[test]
fn bounded_tail_read_and_state_off() {
    let dir = Dir::new("bounded");
    let state = Dir::new("bounded-state");
    let transcript = dir.0.join("huge.jsonl");
    let mut f = std::fs::File::create(&transcript).unwrap();
    let filler = "x".repeat(4096);
    for _ in 0..200 {
        writeln!(f, "{}", user_text_line(&filler)).unwrap();
    }
    writeln!(f, "{}", user_text_line("last prompt")).unwrap();
    writeln!(f, "{}", assistant_text_line(valid_route())).unwrap();
    drop(f);

    let g = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "sess-huge",
        "transcript_path": transcript.display().to_string(),
        "cwd": dir.0.display().to_string(),
        "tool_name": "Bash"
    });
    assert_silent_ok(&run(
        &dir.0,
        &state.0,
        "route-guard",
        &g,
        &[("MEOWPAW_STATE", "off")],
    ));
    assert!(
        !state.0.join("route").exists(),
        "MEOWPAW_STATE=off must write no state files"
    );
}

#[test]
fn r1_edge_cases_pi_stale_state_large_turn_is_meta_and_state_off_exempt() {
    let dir = Dir::new("r1-edges");
    let state = Dir::new("r1-edges-state");

    // 1. Pi path must not trust cached `reported = true` when new turn has empty assistant_texts.
    let pi_ok = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "sess-pi-stale",
        "cwd": dir.0.display().to_string(),
        "tool_name": "Edit",
        "assistant_texts": [valid_route()]
    });
    assert_silent_ok(&run(&dir.0, &state.0, "route-guard", &pi_ok, &[]));
    let pi_new_turn_empty = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "sess-pi-stale",
        "cwd": dir.0.display().to_string(),
        "tool_name": "Edit",
        "assistant_texts": []
    });
    assert_denied(
        &run(&dir.0, &state.0, "route-guard", &pi_new_turn_empty, &[]),
        "Edit",
    );

    // 2. "reroute none" must not satisfy override words.
    let bad_override = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "sess-reroute",
        "cwd": dir.0.display().to_string(),
        "tool_name": "Bash",
        "assistant_texts": ["size: none\nshape: new work\nreason: typo\nambiguous: no\noverride words: reroute none\n"]
    });
    assert_denied(
        &run(&dir.0, &state.0, "route-guard", &bad_override, &[]),
        "Bash",
    );

    // 3. Large single-turn reads (> 512 KiB) after an early route report still pass,
    //    and `isMeta: true` user entries (e.g. Skill injections) do not wipe the route report.
    let transcript = dir.0.join("big-turn.jsonl");
    std::fs::write(&transcript, format!("{}\n", user_text_line("do a task"))).unwrap();
    let prompt = json!({
        "hook_event_name": "UserPromptSubmit",
        "session_id": "sess-big-turn",
        "transcript_path": transcript.display().to_string(),
        "cwd": dir.0.display().to_string(),
        "prompt": "do a task"
    });
    assert_silent_ok(&run(&dir.0, &state.0, "route-prompt", &prompt, &[]));
    {
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(&transcript)
            .unwrap();
        writeln!(f, "{}", assistant_text_line(valid_route())).unwrap();
        writeln!(
            f,
            "{}",
            json!({
                "type": "user",
                "isMeta": true,
                "message": {"role": "user", "content": "injected skill instructions"}
            })
        )
        .unwrap();
        let big_read = "r".repeat(4096);
        for _ in 0..160 {
            writeln!(
                f,
                "{}",
                json!({
                    "type": "user",
                    "message": {"role": "user", "content": [{"type": "tool_result", "content": big_read}]}
                })
            )
            .unwrap();
        }
    }
    let guard_big = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "sess-big-turn",
        "transcript_path": transcript.display().to_string(),
        "cwd": dir.0.display().to_string(),
        "tool_name": "Edit"
    });
    assert_silent_ok(&run(&dir.0, &state.0, "route-guard", &guard_big, &[]));

    // 4. Exempt /meow-flow:* command still abstains under MEOWPAW_STATE=off.
    let exempt_t = dir.0.join("exempt-off.jsonl");
    std::fs::write(
        &exempt_t,
        format!(
            "{}\n",
            user_text_line("<command-name>/meow-flow:run</command-name>")
        ),
    )
    .unwrap();
    let guard_off = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "sess-off-exempt",
        "transcript_path": exempt_t.display().to_string(),
        "cwd": dir.0.display().to_string(),
        "tool_name": "Bash"
    });
    assert_silent_ok(&run(
        &dir.0,
        &state.0,
        "route-guard",
        &guard_off,
        &[("MEOWPAW_STATE", "off")],
    ));
}
