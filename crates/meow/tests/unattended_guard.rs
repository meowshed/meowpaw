// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! While a run is active, `meow-unattended guard` denies the tools that need a
//! person, so the run never waits on an answer nobody will give, and an
//! attended session keeps them (REQ-2390, SPC-1200 "Tools that need a person").

#![cfg(all(feature = "unattended", feature = "loop"))]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// A scratch directory of its own, removed when the test ends.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "meow-unattended-{name}-{}-{stamp}",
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

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn git(dir: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .unwrap();
    assert!(done.status.success(), "git {args:?} failed: {done:?}");
}

fn paw(dir: &Path, state: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_paw"))
        .args(args)
        .current_dir(dir)
        .env("MEOWPAW_STATE_DIR", state)
        .env(
            "MEOW_LAYOUT",
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/meow-flow/lib/layout.toml"),
        )
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

/// A repository with a posture and one open requirement, so a run can start.
fn repository(name: &str) -> Dir {
    let repo = Dir::new(name);
    git(&repo.0, &["init", "-q", "-b", "main"]);
    write(
        &repo.0.join(".meowpaw/profile.toml"),
        "[git]\ntrunk = \"main\"\n\n[unattended]\npermission_mode = \"acceptEdits\"\ngates = []\nrelease = false\n",
    );
    write(
        &repo.0.join("project/requirements/REQ-0001-a-duty.md"),
        "---\nid: REQ-0001\nartifact: requirement\ntopic: loop\nclass: functional\nstatus: approved\nrevised: 2026-01-01\nelaborates: RES-0001\nverification: static\n---\n\n# REQ-0001\n\nThe run MUST stop.\n",
    );
    git(&repo.0, &["add", "-A"]);
    git(&repo.0, &["commit", "-q", "-m", "base"]);
    repo
}

fn ask(dir: &Path, state: &Path) -> String {
    let cwd = serde_json::to_string(&dir.display().to_string()).unwrap();
    let event = format!(
        "{{\"hook_event_name\":\"PreToolUse\",\"session_id\":\"s1\",\"cwd\":{cwd},\"tool_name\":\"AskUserQuestion\",\"tool_input\":{{\"questions\":[]}}}}"
    );
    let done = paw(dir, state, &["unattended", "guard"], &event);
    assert_eq!(done.status.code(), Some(0), "{done:?}");
    String::from_utf8_lossy(&done.stdout).into_owned()
}

#[test]
fn a_question_to_a_person_is_denied_while_a_run_is_active() {
    let repo = repository("active");
    let state = Dir::new("active-state");
    let cwd = serde_json::to_string(&repo.0.display().to_string()).unwrap();
    let start = paw(
        &repo.0,
        &state.0,
        &["loop", "prompt"],
        &format!(
            "{{\"hook_event_name\":\"UserPromptSubmit\",\"session_id\":\"s1\",\"cwd\":{cwd},\"prompt\":\"/meow-loop:run --iterations 3 --hours 1\",\"permission_mode\":\"acceptEdits\"}}"
        ),
    );
    assert!(
        String::from_utf8_lossy(&start.stdout).contains("additionalContext"),
        "no run started: {start:?}"
    );
    let answer = ask(&repo.0, &state.0);
    assert!(
        answer.contains("\"permissionDecision\":\"deny\""),
        "{answer}"
    );
    assert!(answer.contains("decide"), "{answer}");
}

#[test]
fn a_question_in_an_attended_session_passes() {
    let repo = repository("attended");
    let state = Dir::new("attended-state");
    assert_eq!(ask(&repo.0, &state.0), "");
}
