// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Google Antigravity CLI camelCase hook payloads (ADR-5030, REQ-5802, REQ-5804).

#![cfg(all(
    feature = "git",
    feature = "github",
    feature = "prose",
    feature = "verbs",
    feature = "record",
    feature = "loop",
    feature = "unattended",
))]

use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> std::io::Result<Self> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("meow-agy-hooks-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path)?;
        Ok(Self(path))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_paw")
}

fn run_hook(
    args: &[&str],
    proc_cwd: &Path,
    state_dir: &Path,
    payload: &Value,
) -> (i32, String, String) {
    let mut child = Command::new(bin())
        .args(args)
        .current_dir(proc_cwd)
        .env("MEOWPAW_STATE", "on")
        .env("MEOWPAW_STATE_DIR", state_dir)
        .env_remove("MEOW_LOOP_RUN")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn paw");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(payload.to_string().as_bytes())
        .expect("write stdin");
    let out = child.wait_with_output().expect("wait");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn init_git_repo(dir: &Path) {
    let run = |args: &[&str]| {
        let status = Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .status()
            .expect("git");
        assert!(status.success(), "git {args:?} failed");
    };
    run(&["init", "-b", "main"]);
    run(&["config", "user.name", "Test User"]);
    run(&["config", "user.email", "test@example.com"]);
    std::fs::create_dir_all(dir.join(".meowpaw")).unwrap();
    std::fs::write(
        dir.join(".meowpaw/profile.toml"),
        "[git]\ntrunk = \"main\"\n\n[record]\nroot = \"project\"\n",
    )
    .unwrap();
    run(&["add", "."]);
    run(&["commit", "-m", "chore: init"]);
}

#[test]
fn agy_git_commit_guard_denies_with_exit_zero_using_payload_cwd() {
    let repo = TempDir::new().unwrap();
    let plugin_dir = TempDir::new().unwrap();
    let state = TempDir::new().unwrap();
    init_git_repo(repo.path());

    let payload = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "agy-conv-1",
        "cwd": repo.path().to_str().unwrap(),
        "toolCall": {
            "id": "call_1",
            "name": "run_command",
            "args": {
                "CommandLine": "git commit -m 'feat: direct on main'"
            }
        }
    });

    let (code, stdout, stderr) = run_hook(
        &["git", "commit-guard"],
        plugin_dir.path(),
        state.path(),
        &payload,
    );
    assert_eq!(code, 0, "Antigravity blocks must exit 0; stderr={stderr}");
    let parsed: Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("expected JSON stdout, got {stdout:?}: {e}"));
    assert_eq!(parsed["decision"], "deny");
    assert!(
        parsed["reason"].as_str().unwrap_or("").contains("main"),
        "expected trunk reason, got {parsed}"
    );
}

#[test]
fn agy_irreversible_and_governance_guards_emit_force_ask_and_ask() {
    let tmp = TempDir::new().unwrap();
    let state = TempDir::new().unwrap();

    let git_push = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "agy-conv-2",
        "cwd": tmp.path().to_str().unwrap(),
        "toolCall": {
            "id": "call_2",
            "name": "run_command",
            "args": { "CommandLine": "git push origin feat/x" }
        }
    });
    let (code, stdout, _) = run_hook(
        &["git", "irreversible-guard"],
        tmp.path(),
        state.path(),
        &git_push,
    );
    assert_eq!(code, 0);
    let parsed: Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(parsed["decision"], "force_ask");

    let gh_merge = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "agy-conv-2",
        "cwd": tmp.path().to_str().unwrap(),
        "toolCall": {
            "id": "call_3",
            "name": "run_command",
            "args": { "CommandLine": "gh pr merge 42 --squash" }
        }
    });
    let (code, stdout, _) = run_hook(
        &["github", "irreversible-guard"],
        tmp.path(),
        state.path(),
        &gh_merge,
    );
    assert_eq!(code, 0);
    let parsed: Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(parsed["decision"], "force_ask");

    let gh_gov = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "agy-conv-2",
        "cwd": tmp.path().to_str().unwrap(),
        "toolCall": {
            "id": "call_4",
            "name": "run_command",
            "args": { "CommandLine": "gh repo edit --delete-branch-on-merge" }
        }
    });
    let (code, stdout, _) = run_hook(
        &["github", "governance-guard"],
        tmp.path(),
        state.path(),
        &gh_gov,
    );
    assert_eq!(code, 0);
    let parsed: Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(parsed["decision"], "ask");
}

#[test]
fn agy_prose_gate_denies_with_exit_zero() {
    let tmp = TempDir::new().unwrap();
    let state = TempDir::new().unwrap();
    let payload = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "agy-conv-3",
        "cwd": tmp.path().to_str().unwrap(),
        "toolCall": {
            "id": "call_5",
            "name": "run_command",
            "args": {
                "CommandLine": "git commit -F /tmp/body.txt"
            }
        }
    });
    let (code, stdout, stderr) = run_hook(&["prose", "check"], tmp.path(), state.path(), &payload);
    assert_eq!(code, 0, "stderr={stderr}");
    let parsed: Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("expected JSON stdout, got {stdout:?}: {e}"));
    assert_eq!(parsed["decision"], "deny");
    assert!(parsed["reason"].as_str().unwrap_or("").contains("P3"));
}

#[test]
fn agy_checks_revision_advances_workspace_cwd_not_plugin_cwd() {
    let repo = TempDir::new().unwrap();
    let plugin_dir = TempDir::new().unwrap();
    let state = TempDir::new().unwrap();
    init_git_repo(repo.path());

    let payload = json!({
        "hookEventName": "PostToolUse",
        "conversationId": "agy-conv-4",
        "cwd": repo.path().to_str().unwrap(),
        "toolCall": {
            "id": "call_6",
            "name": "write_file",
            "args": { "Path": "foo.txt" }
        }
    });

    let (code, stdout, stderr) = run_hook(
        &["verbs", "revision"],
        plugin_dir.path(),
        state.path(),
        &payload,
    );
    assert_eq!(code, 0, "stderr={stderr}");
    let parsed: Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(parsed, json!({}));

    let state_out = Command::new(bin())
        .args(["verbs", "state"])
        .current_dir(repo.path())
        .env("MEOWPAW_STATE", "on")
        .env("MEOWPAW_STATE_DIR", state.path())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&state_out.stdout);
    assert!(
        text.contains("revision: 1"),
        "expected repo revision to advance to 1, got: {text}"
    );
}

#[test]
fn agy_status_waiting_hook_resolves_payload_cwd_and_emits_inject_steps() {
    let repo = TempDir::new().unwrap();
    let plugin_dir = TempDir::new().unwrap();
    let state = TempDir::new().unwrap();
    init_git_repo(repo.path());

    // Empty record -> silent {}
    let payload = json!({
        "hookEventName": "SessionStart",
        "conversationId": "agy-ss-1",
        "cwd": repo.path().to_str().unwrap()
    });
    let (code, stdout, stderr) = run_hook(
        &["record", "status", "--waiting", "--agy-hook"],
        plugin_dir.path(),
        state.path(),
        &payload,
    );
    assert_eq!(code, 0, "stderr={stderr}");
    assert_eq!(
        serde_json::from_str::<Value>(stdout.trim()).unwrap(),
        json!({})
    );

    // Add a draft ADR -> SessionStart injects systemMessage naming ADR-0001
    std::fs::create_dir_all(repo.path().join("project/adrs")).unwrap();
    std::fs::write(
        repo.path().join("project/adrs/ADR-0001-draft.md"),
        "---\nid: ADR-0001\nartifact: adr\nstatus: draft\nrevised: 2026-12-17\naddresses: []\nsupersedes: []\n---\n\n# 0001. Draft\n",
    )
    .unwrap();
    let layout = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("plugins/meow-flow/lib/layout.toml");
    let mut child = Command::new(bin())
        .args(["record", "status", "--waiting", "--agy-hook"])
        .current_dir(plugin_dir.path())
        .env("MEOW_LAYOUT", &layout)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let parsed: Value = serde_json::from_slice(&out.stdout).unwrap();
    let msg = parsed["injectSteps"][0]["systemMessage"]["systemMessage"]
        .as_str()
        .unwrap_or("");
    assert!(
        msg.contains("ADR-0001"),
        "expected waiting ADR-0001 in {parsed}"
    );
}

#[test]
fn agy_loop_guard_denies_starting_run_via_run_command() {
    let tmp = TempDir::new().unwrap();
    let state = TempDir::new().unwrap();
    let payload = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "agy-loop-1",
        "cwd": tmp.path().to_str().unwrap(),
        "toolCall": {
            "id": "call_l1",
            "name": "run_command",
            "args": { "CommandLine": "meow-loop start --iterations 5" }
        }
    });
    let (code, stdout, stderr) = run_hook(&["loop", "guard"], tmp.path(), state.path(), &payload);
    assert_eq!(code, 0, "stderr={stderr}");
    let parsed: Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(parsed["decision"], "deny");
}

#[test]
fn agy_workspace_paths_fallback() {
    let repo = TempDir::new().unwrap();
    let plugin_dir = TempDir::new().unwrap();
    let state = TempDir::new().unwrap();
    init_git_repo(repo.path());

    // 1. workspacePaths[0] resolves workspace when cwd is omitted.
    let payload = json!({
        "hookEventName": "PostToolUse",
        "conversationId": "agy-ws-1",
        "workspacePaths": [repo.path().to_str().unwrap()],
        "toolCall": { "id": "call_w1", "name": "write_file", "args": { "Path": "a.txt" } }
    });
    let (code, stdout, stderr) = run_hook(
        &["verbs", "revision"],
        plugin_dir.path(),
        state.path(),
        &payload,
    );
    assert_eq!(code, 0, "stderr={stderr}");
    assert_eq!(
        serde_json::from_str::<Value>(stdout.trim()).unwrap(),
        json!({})
    );

    let state_out = Command::new(bin())
        .args(["verbs", "state"])
        .current_dir(repo.path())
        .env("MEOWPAW_STATE", "on")
        .env("MEOWPAW_STATE_DIR", state.path())
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&state_out.stdout).contains("revision: 1"),
        "expected revision 1 via workspacePaths fallback"
    );
}

#[test]
fn agy_loop_protects_agents_dir_edits_array_and_continuation() {
    let repo = TempDir::new().unwrap();
    let plugin_dir = TempDir::new().unwrap();
    let state = TempDir::new().unwrap();
    init_git_repo(repo.path());
    std::fs::write(
        repo.path().join(".meowpaw/profile.toml"),
        "[git]\ntrunk = \"main\"\n\n[record]\nroot = \"project\"\n\n[unattended]\npermission_mode = \"dontAsk\"\ngates = [\"research\"]\nrelease = false\namend_approved = false\n",
    )
    .unwrap();
    std::fs::create_dir_all(repo.path().join("project/adrs")).unwrap();
    std::fs::create_dir_all(repo.path().join("project/requirements")).unwrap();
    std::fs::write(
        repo.path().join("project/requirements/core.md"),
        "---\nartifact: requirements\ntopic: core\nrevised: 2026-12-17\n---\n\n# Core\n\n## REQ-0001\n\n- class: functional\n- status: approved\n- revised: 2026-12-17\n- verification: behavioural\n\nThe tool MUST work.\n\nReason.\n",
    )
    .unwrap();
    let adr = repo.path().join("project/adrs/ADR-0001-test.md");
    std::fs::write(
        &adr,
        "---\nid: ADR-0001\nartifact: adr\nstatus: draft\nrevised: 2026-12-17\naddresses: []\nsupersedes: []\n---\n\n# 0001. Test\n",
    )
    .unwrap();

    let layout = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("plugins/meow-flow/lib/layout.toml");

    let run_with_layout = |args: &[&str], payload: &Value| -> (i32, String, String) {
        let mut child = Command::new(bin())
            .args(args)
            .current_dir(plugin_dir.path())
            .env("MEOWPAW_STATE", "on")
            .env("MEOWPAW_STATE_DIR", state.path())
            .env("MEOW_LAYOUT", &layout)
            .env_remove("MEOW_LOOP_RUN")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(payload.to_string().as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };

    // 1. Start loop via PreInvocation (initialNumSteps = 2)
    let start_ev = json!({
        "hookEventName": "PreInvocation",
        "conversationId": "agy-loop-full",
        "initialNumSteps": 2,
        "invocationNum": 0,
        "lastUserInput": "/meow-loop:run --iterations 2 --hours 1",
        "cwd": repo.path().to_str().unwrap()
    });
    let (code, stdout, stderr) = run_with_layout(&["loop", "prompt"], &start_ev);
    assert_eq!(code, 0, "stderr={stderr}");
    let started: Value = serde_json::from_str(stdout.trim()).unwrap();
    let msg = started["injectSteps"][0]["systemMessage"]["systemMessage"]
        .as_str()
        .unwrap_or("");
    assert!(
        msg.contains("started"),
        "expected loop started, got {started}"
    );

    // 2. Repeated PreInvocation with same initialNumSteps (and without invocationNum) stays active and emits {}.
    let mid_turn = json!({
        "hookEventName": "PreInvocation",
        "conversationId": "agy-loop-full",
        "initialNumSteps": 2,
        "lastUserInput": "/meow-loop:run --iterations 2 --hours 1",
        "cwd": repo.path().to_str().unwrap()
    });
    let (code, stdout, _) = run_with_layout(&["loop", "prompt"], &mid_turn);
    assert_eq!(code, 0);
    assert_eq!(
        serde_json::from_str::<Value>(stdout.trim()).unwrap(),
        json!({})
    );

    // 3. Stop continuation PreInvocation with continuationActive=true must NOT cancel the run.
    let cont_ev = json!({
        "hookEventName": "PreInvocation",
        "conversationId": "agy-loop-full",
        "initialNumSteps": 6,
        "continuationActive": true,
        "lastUserInput": "continue",
        "cwd": repo.path().to_str().unwrap()
    });
    let (code, stdout, _) = run_with_layout(&["loop", "prompt"], &cont_ev);
    assert_eq!(code, 0);
    assert_eq!(
        serde_json::from_str::<Value>(stdout.trim()).unwrap(),
        json!({})
    );

    // 4. Bash command mutating .agents/hooks.json is denied while run is active.
    let agents_bash = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "agy-loop-full",
        "cwd": repo.path().to_str().unwrap(),
        "toolCall": {
            "id": "call_a1",
            "name": "run_command",
            "args": { "CommandLine": "echo '{}' > .agents/hooks.json" }
        }
    });
    let (code, stdout, _) = run_with_layout(&["loop", "guard"], &agents_bash);
    assert_eq!(code, 0);
    assert_eq!(
        serde_json::from_str::<Value>(stdout.trim()).unwrap()["decision"],
        "deny"
    );

    // 5. Antigravity edit_file with Edits array promoting draft ADR to approved across ungranted design gate is denied.
    let edit_arr = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "agy-loop-full",
        "cwd": repo.path().to_str().unwrap(),
        "toolCall": {
            "id": "call_a2",
            "name": "edit_file",
            "args": {
                "Path": adr.to_str().unwrap(),
                "Edits": [
                    { "Target": "status: draft", "Replacement": "status: approved" }
                ]
            }
        }
    });
    let (code, stdout, _) = run_with_layout(&["loop", "guard"], &edit_arr);
    assert_eq!(code, 0);
    let parsed: Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(
        parsed["decision"], "deny",
        "expected status_rule denial, got {parsed}"
    );

    // 6. write_to_file with TargetFile + CodeContent promoting draft ADR is denied.
    let write_to = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "agy-loop-full",
        "cwd": repo.path().to_str().unwrap(),
        "toolCall": {
            "id": "call_a3",
            "name": "write_to_file",
            "args": {
                "TargetFile": adr.to_str().unwrap(),
                "CodeContent": "---\nid: ADR-0001\nartifact: adr\nstatus: approved\nrevised: 2026-12-17\naddresses: []\nsupersedes: []\n---\n\n# 0001. Test\n"
            }
        }
    });
    let (code, stdout, _) = run_with_layout(&["loop", "guard"], &write_to);
    assert_eq!(code, 0);
    let parsed: Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(
        parsed["decision"], "deny",
        "expected write_to_file denial, got {parsed}"
    );

    // 7. replace_file_content with StartLine/EndLine targeting line 4 (`status: draft`) when `draft`
    //    also appears earlier in the file must NOT fail open by replacing the earlier occurrence.
    std::fs::write(
        &adr,
        "---\n# draft note\nid: ADR-0001\nartifact: adr\nstatus: draft\nrevised: 2026-12-17\naddresses: []\nsupersedes: []\n---\n\n# 0001. Test\n",
    )
    .unwrap();
    let ranged = json!({
        "hookEventName": "PreToolUse",
        "conversationId": "agy-loop-full",
        "cwd": repo.path().to_str().unwrap(),
        "toolCall": {
            "id": "call_a4",
            "name": "replace_file_content",
            "args": {
                "TargetFile": adr.to_str().unwrap(),
                "StartLine": 5,
                "EndLine": 5,
                "TargetContent": "draft",
                "ReplacementContent": "approved",
                "AllowMultiple": false
            }
        }
    });
    let (code, stdout, _) = run_with_layout(&["loop", "guard"], &ranged);
    assert_eq!(code, 0);
    let parsed: Value = serde_json::from_str(stdout.trim()).unwrap();
    assert_eq!(
        parsed["decision"], "deny",
        "expected ranged replace_file_content denial, got {parsed}"
    );

    // 8. Stop emits continue and writes .agy-turn sidecar; next PreInvocation with unchanged
    //    lastUserInput and increased initialNumSteps stays active; a fresh non-start human turn
    //    even with invocationNum > 0 cancels the active run.
    let stop_ev = json!({
        "hookEventName": "Stop",
        "conversationId": "agy-loop-full",
        "cwd": repo.path().to_str().unwrap()
    });
    let (code, stdout, _) = run_with_layout(&["loop", "stop"], &stop_ev);
    assert_eq!(code, 0);
    assert_eq!(
        serde_json::from_str::<Value>(stdout.trim()).unwrap()["decision"],
        "continue"
    );

    let cont_unchanged = json!({
        "hookEventName": "PreInvocation",
        "conversationId": "agy-loop-full",
        "initialNumSteps": 10,
        "invocationNum": 4,
        "lastUserInput": "/meow-loop:run --iterations 2 --hours 1",
        "cwd": repo.path().to_str().unwrap()
    });
    let (code, stdout, _) = run_with_layout(&["loop", "prompt"], &cont_unchanged);
    assert_eq!(code, 0);
    assert_eq!(
        serde_json::from_str::<Value>(stdout.trim()).unwrap(),
        json!({})
    );

    let cancel_ev = json!({
        "hookEventName": "PreInvocation",
        "conversationId": "agy-loop-full",
        "initialNumSteps": 14,
        "invocationNum": 5,
        "lastUserInput": "stop working on this",
        "cwd": repo.path().to_str().unwrap()
    });
    let (code, stdout, _) = run_with_layout(&["loop", "prompt"], &cancel_ev);
    assert_eq!(code, 0);
    let cancelled: Value = serde_json::from_str(stdout.trim()).unwrap();
    let msg = cancelled["injectSteps"][0]["systemMessage"]["systemMessage"]
        .as_str()
        .unwrap_or("");
    assert!(
        msg.contains("cancelled"),
        "expected human turn with invocationNum>0 to cancel run, got {cancelled}"
    );
}
