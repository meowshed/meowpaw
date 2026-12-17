// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Repeat one prompt in fresh `claude -p` calls until one step's work is done
//! and the named stages pass, or the ceiling ends the run.
//!
//! SPC-1201 states the behaviour. `start` refuses to begin without a
//! condition, a ceiling and a budget (REQ-0872), keeps a run's files under the
//! state directory and never in the work tree, and holds the ceiling in this
//! process, so nothing a call prints or writes extends it. A run is bound to
//! one step of the method over inputs that are ready (REQ-0888), and the
//! runner decides the condition from the step's test on the record and each
//! stage's exit status at one tree, reading nothing the model printed
//! (REQ-0884). Every call gets the prompt's bytes as they were at start and one
//! fixed preamble, in a new session (REQ-0880), and what an iteration leaves
//! for the next goes in the run's progress file (REQ-0882). Before each call
//! the runner checks that the spend so far and one more call as large as the
//! largest so far fit the budget (REQ-0878), and a call whose cost it can't
//! read ends the run, because a spend that can't be summed bounds nothing.

use crate::profile;
use crate::record;
use crate::unattended;
use crate::verbs::{self, ledger};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const FINISHED: u8 = 0;
const ENDED: u8 = 1;
const USAGE: u8 = 2;
const UNRESOLVED: u8 = 3;

/// The one permission mode RES-0300 saw run a call.
const MODE: &str = "dontAsk";
/// What a sum of costs may pass the budget by and still count as within it:
/// a billionth of a dollar, which covers the error of adding decimal costs in
/// binary floating point and is far below any cost a call reports.
const SLACK: f64 = 1e-9;
/// How many of a work tree's runs are kept, the new one among them (ADR-2010).
const KEPT: usize = 20;
const VALUED: [&str; 9] = [
    "--step",
    "--inputs",
    "--prompt",
    "--until",
    "--iterations",
    "--budget-usd",
    "--permission-mode",
    "--allowed-tools",
    "--plugin-dir",
];

/// What the person typed, read once and held for the whole run.
struct Terms {
    step: String,
    inputs: Vec<String>,
    prompt: Vec<u8>,
    verbs: Vec<String>,
    iterations: i64,
    budget_usd: f64,
    allowed: Vec<String>,
    plugin_dirs: Vec<String>,
}

/// The terms the command line states, or every usage error in it, so one
/// attempt names every flag to fix.
fn terms(args: &[String]) -> Result<Terms, Vec<String>> {
    let mut errors = Vec::new();
    let mut single: Vec<(&str, &str)> = Vec::new();
    let (mut allowed, mut plugin_dirs) = (Vec::new(), Vec::new());
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        if !VALUED.contains(&flag.as_str()) {
            errors.push(format!("{flag} is not a term of start"));
            continue;
        }
        let Some(value) = rest.next() else {
            errors.push(format!("{flag} needs a value"));
            continue;
        };
        match flag.as_str() {
            "--allowed-tools" => allowed.push(value.clone()),
            "--plugin-dir" => plugin_dirs.push(value.clone()),
            _ => single.push((flag, value)),
        }
    }
    let mut stated = |flag: &str| {
        let found = single.iter().rev().find(|(name, _)| *name == flag);
        if found.is_none() {
            errors.push(format!("{flag} is required"));
        }
        found.map(|(_, value)| *value)
    };
    let (step, prompt, until, iterations, budget, mode) = (
        stated("--step"),
        stated("--prompt"),
        stated("--until"),
        stated("--iterations"),
        stated("--budget-usd"),
        stated("--permission-mode"),
    );

    let given = single
        .iter()
        .rev()
        .find(|(name, _)| *name == "--inputs")
        .map(|(_, list)| *list);
    let mut inputs: Vec<String> = given
        .into_iter()
        .flat_map(|list| list.split(','))
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
        .collect();
    // An input named twice is one input, so `run.toml` and every line count it
    // once.
    let mut seen = std::collections::BTreeSet::new();
    inputs.retain(|id| seen.insert(id.clone()));
    let step = step.and_then(|step| {
        if !record::RUN_STEPS.contains(&step) {
            errors.push(format!("--step {step} is not a step a run takes"));
            None
        } else if step == "research" && given.is_some() {
            errors.push("research takes no --inputs".to_string());
            None
        } else if step != "research" && inputs.is_empty() {
            errors.push(format!("--step {step} needs --inputs"));
            None
        } else {
            Some(step.to_string())
        }
    });
    let prompt = prompt.and_then(|file| {
        std::fs::read(file)
            .map_err(|_| errors.push(format!("--prompt {file} can't be read")))
            .ok()
    });
    let mut named: Vec<String> = Vec::new();
    match until.map(|value| (value, value.strip_prefix("verbs="))) {
        None => {}
        Some((value, None)) => errors.push(format!("--until {value} is not a condition kind")),
        Some((_, Some(list))) => {
            for name in list.split(',').filter(|name| !name.is_empty()) {
                if !verbs::VERBS.contains(&name) {
                    errors.push(format!("{name} is not a stage"));
                } else if !named.iter().any(|seen| seen == name) {
                    named.push(name.to_string());
                }
            }
            if list.split(',').all(str::is_empty) {
                errors.push("--until names no stage".to_string());
            }
        }
    }
    let ceiling = iterations.and_then(|value| {
        // `run.toml` holds the ceiling as a TOML integer, which is signed.
        let digits = !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
        match value.parse::<i64>() {
            Ok(ceiling) if digits && ceiling >= 1 => Some(ceiling),
            Err(_) if digits => {
                errors.push(format!("--iterations {value} is above {}", i64::MAX));
                None
            }
            _ => {
                errors.push(format!("--iterations {value} is not at least 1"));
                None
            }
        }
    });
    let budget_usd = budget.and_then(|value| {
        // Only the one form every reader of a budget agrees on is accepted:
        // digits, with one optional point.
        let (whole, fraction) = value.split_once('.').unwrap_or((value, "0"));
        let decimal = [whole, fraction]
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
        let zero = value.bytes().all(|b| b == b'0' || b == b'.');
        let amount = value
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite() && *n > 0.0);
        let refused = match amount {
            _ if !decimal => "is not a decimal number",
            _ if zero => "is not above 0",
            // The digits state a number above 0 that the parse lost.
            None => "is too large or too small to hold",
            Some(amount) => return Some(amount),
        };
        errors.push(format!("--budget-usd {value} {refused}"));
        None
    });
    if let Some(value) = mode.filter(|value| *value != MODE) {
        errors.push(format!("--permission-mode {value} is refused"));
    }

    match (step, prompt, ceiling, budget_usd) {
        (Some(step), Some(prompt), Some(iterations), Some(budget_usd)) if errors.is_empty() => {
            Ok(Terms {
                step,
                inputs,
                prompt,
                verbs: named,
                iterations,
                budget_usd,
                allowed,
                plugin_dirs,
            })
        }
        _ => Err(errors),
    }
}

fn in_work_tree() -> bool {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    in_work_tree_at(&cwd)
}

fn in_work_tree_at(dir: &Path) -> bool {
    profile::reading_git()
        .current_dir(dir)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "true")
}

#[cfg(unix)]
fn runnable(candidate: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(candidate).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn runnable(candidate: &Path) -> bool {
    candidate.is_file()
}

/// The first `claude` on the path that can be run, which every call of the
/// run then starts, as an absolute path because a call starts in the work
/// tree's root and not where the path was read.
fn claude() -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) {
        &["claude.exe", "claude.cmd"]
    } else {
        &["claude"]
    };
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|candidate| runnable(candidate))
        .and_then(|candidate| std::path::absolute(candidate).ok())
}

/// Takes the work tree's lock, or says why it can't. The operating system
/// holds the lock on the open file, so it ends with this process however the
/// process ends, and a killed run leaves none behind.
fn lock(runs: &Path) -> Result<File, String> {
    let path = runs.join("lock");
    let (new_dir, new_file) = (!runs.exists(), !path.exists());
    // A refused start leaves nothing behind, so what this attempt created goes
    // again. `remove_dir` takes only an empty directory, so nothing else does.
    let cant = |error: std::io::Error| {
        if new_file {
            let _ = std::fs::remove_file(&path);
        }
        if new_dir {
            let _ = std::fs::remove_dir(runs);
            let _ = runs.parent().map(std::fs::remove_dir);
        }
        format!("can't take the lock {}: {error}", path.display())
    };
    std::fs::create_dir_all(runs).map_err(cant)?;
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(cant)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err("a run already holds this work tree".to_string()),
        Err(TryLockError::Error(error)) => Err(cant(error)),
    }
}

/// Removes the oldest runs so that `KEPT` remain, counting the new one, which
/// is never among those removed, and prints each one removed. A run's id sorts
/// by when it started.
fn remove_old_runs(runs: &Path, new: &Path) -> Vec<String> {
    let mut ids: Vec<String> = std::fs::read_dir(runs)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir() && entry.path() != new)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    ids.sort();
    let surplus = (ids.len() + 1).saturating_sub(KEPT);
    let mut said = Vec::new();
    for id in &ids[..surplus] {
        match std::fs::remove_dir_all(runs.join(id)) {
            Ok(()) => said.push(format!("removed {id}")),
            Err(error) => said.push(format!("can't remove {id}: {error}")),
        }
    }
    said
}

/// Creates the run's directory, named by the time in nanoseconds so that the
/// ids of a work tree's runs sort oldest first.
fn new_run_dir(runs: &Path) -> std::io::Result<PathBuf> {
    let mut nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    loop {
        let dir = runs.join(format!("{nanos:020}"));
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => nanos += 1,
            Err(error) => return Err(error),
        }
    }
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The terms as `run.toml` holds them, before the run has an ending.
fn run_table(root: &Path, terms: &Terms, commands: &[(String, String)]) -> toml::Table {
    let strings = |items: &[String]| {
        toml::Value::Array(items.iter().cloned().map(toml::Value::String).collect())
    };
    let mut table = toml::Table::new();
    table.insert("step".into(), terms.step.clone().into());
    table.insert("inputs".into(), strings(&terms.inputs));
    table.insert("prompt_sha256".into(), sha256(&terms.prompt).into());
    let settings = match std::fs::read(root.join(".claude").join("settings.json")) {
        Ok(bytes) => sha256(&bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => "absent".to_string(),
        Err(error) => format!("unreadable: {error}"),
    };
    table.insert("settings_sha256".into(), settings.into());
    table.insert("iterations".into(), terms.iterations.into());
    table.insert("budget_usd".into(), terms.budget_usd.into());
    table.insert("permission_mode".into(), MODE.into());
    table.insert("allowed_tools".into(), strings(&terms.allowed));
    table.insert("plugin_dirs".into(), strings(&terms.plugin_dirs));
    let who = ["USER", "USERNAME"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|v| !v.is_empty()));
    table.insert(
        "started_by".into(),
        who.unwrap_or_else(|| "unknown".into()).into(),
    );
    table.insert("started".into(), ledger::now().into());
    if let Some(identity) = ledger::repository_identity(root) {
        table.insert("repository".into(), identity.into());
    }
    let mut resolved = toml::Table::new();
    for (verb, command) in commands {
        resolved.insert(verb.clone(), command.clone().into());
    }
    let mut until = toml::Table::new();
    until.insert("verbs".into(), resolved.into());
    table.insert("until".into(), until.into());
    table
}

/// Serialises short critical sections that read and update session run state
/// (creating a run, pruning old runs, writing an ending) without colliding with
/// the long-lived `lock` file that deprecated `start()` holds (REQ-2654).
fn state_lock(runs: &Path) -> Result<File, String> {
    std::fs::create_dir_all(runs)
        .map_err(|error| format!("can't create {}: {error}", runs.display()))?;
    let path = runs.join("state.lock");
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|error| format!("can't open {}: {error}", path.display()))?;
    file.lock()
        .map_err(|error| format!("can't lock {}: {error}", path.display()))?;
    Ok(file)
}

/// SHA-256 digest of a file, or `absent` / `unreadable: ...` so a later check
/// detects creation, removal or mutation (REQ-0874).
fn file_digest(path: &Path) -> String {
    match std::fs::read(path) {
        Ok(bytes) => sha256(&bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => "absent".to_string(),
        Err(error) => format!("unreadable: {error}"),
    }
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(|error| format!("can't write {}: {error}", path.display()))
}

/// Writes `bytes` to a sibling temporary file and renames it into place so a
/// crash or concurrent reader never observes a truncated `run.toml` or `.seal`
/// (REQ-2654).
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("state");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let (tmp, mut file) = loop {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(".{name}.tmp.{}.{nanos}.{seq}", std::process::id()));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => break (candidate, file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("can't write {}: {error}", path.display())),
        }
    };
    if let Err(error) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("can't write {}: {error}", path.display()));
    }
    drop(file);
    if let Err(error) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("can't write {}: {error}", path.display()));
    }
    Ok(())
}

/// Verifies `run.toml` against `.seal`, and `.meowpaw/profile.toml` and
/// `.claude/settings.json` against the digests recorded in `run.toml` at start.
/// Returns the parsed `run.toml` table, or an error naming every tampered or
/// missing sealed file (REQ-0874, REQ-0876, REQ-2372).
fn verify_run_seal(dir: &Path, root: &Path) -> Result<toml::Table, String> {
    let file = dir.join("run.toml");
    let raw_bytes =
        std::fs::read(&file).map_err(|error| format!("can't read {}: {error}", file.display()))?;
    let text = String::from_utf8(raw_bytes.clone())
        .map_err(|error| format!("can't read {}: {error}", file.display()))?;
    let table: toml::Table = text
        .parse()
        .map_err(|error| format!("can't read {}: {error}", file.display()))?;
    let mut tampered = Vec::new();
    let seal_path = dir.join(".seal");
    match std::fs::read_to_string(&seal_path) {
        Ok(expected) if expected.trim() == sha256(&raw_bytes) => {}
        _ => tampered.push(file.display().to_string()),
    }
    let profile_path = root.join(".meowpaw").join("profile.toml");
    match table.get("profile_sha256").and_then(toml::Value::as_str) {
        Some(expected) if file_digest(&profile_path) == expected => {}
        _ => tampered.push(profile_path.display().to_string()),
    }
    let settings_path = root.join(".claude").join("settings.json");
    match table.get("settings_sha256").and_then(toml::Value::as_str) {
        Some(expected) if file_digest(&settings_path) == expected => {}
        _ => tampered.push(settings_path.display().to_string()),
    }
    if let Some(expected) = table
        .get("agents_hooks_sha256")
        .and_then(toml::Value::as_str)
    {
        let hooks_path = root.join(".agents").join("hooks.json");
        if file_digest(&hooks_path) != expected {
            tampered.push(hooks_path.display().to_string());
        }
    }
    if let Some(expected) = table
        .get("agents_plugins_sha256")
        .and_then(toml::Value::as_str)
    {
        let plugins_path = root.join(".agents").join("plugins.json");
        if file_digest(&plugins_path) != expected {
            tampered.push(plugins_path.display().to_string());
        }
    }
    if !tampered.is_empty() {
        return Err(format!("the run's terms changed: {}", tampered.join(", ")));
    }
    Ok(table)
}

/// How a run ended, and what the last line of output names after the ending:
/// each record that crossed, and the stage where an evaluation did.
struct Ended {
    name: &'static str,
    named: String,
}

impl From<&'static str> for Ended {
    fn from(name: &'static str) -> Self {
        Ended {
            name,
            named: String::new(),
        }
    }
}

/// What one evaluation found: whether the condition holds, or that a stage it
/// ran changed the record across a gate.
enum Evaluated {
    Holds(bool),
    Crossed { verb: String, records: Vec<String> },
}

/// One evaluation of the condition: it holds only when the step's test passes,
/// every named stage's command exits 0, and the tree is identified and the same
/// after the stages as before the test. Where the stages changed the tree, the
/// evaluation runs once more and that second result stands, so a stage that
/// settles after one pass can finish the run and one that changes the tree on
/// every pass never does. `copy` is the record held at start, which the first
/// evaluation runs without. A stage that changed the tree is followed by a
/// comparison of the record with the copy, so a stage that crosses a gate ends
/// the run `crossed` naming that stage.
fn evaluate(
    root: &Path,
    context: &Context,
    copy: Option<&record::Held>,
) -> Result<Evaluated, String> {
    for _ in 0..2 {
        let before = ledger::tree_id(root);
        let read = record::read_for_run(root, &context.record_root)?;
        let mut passed = record::step_holds(&read, copy, &context.step, &context.inputs);
        match passed {
            true => println!("step {}: its test holds", context.step),
            false => println!("step {}: its test doesn't hold", context.step),
        }
        // Each stage runs the command it resolved to at start, so a call that
        // rewrites the profile changes no condition (REQ-0874).
        for (verb, command) in &context.held {
            let ran = verbs::run_recorded(root, verb, command)
                .map_err(|reason| format!("stage {verb} didn't run: {reason}"))?;
            match ran.status {
                0 => println!("{verb}: passed"),
                status => println!("{verb}: failed, exit status {status}"),
            }
            if let Err(reason) = &ran.recorded {
                println!("not recorded: {verb} ({reason})");
            }
            passed &= ran.status == 0;
            let changed = ran.before != ran.after
                || ran.before == ledger::UNBOUND
                || ran.after == ledger::UNBOUND;
            if let (Some(copy), true) = (copy, changed) {
                let read = record::read_for_run(root, &context.record_root)?;
                let records = record::crossings(&read, copy, &context.step);
                if !records.is_empty() {
                    return Ok(Evaluated::Crossed {
                        verb: verb.clone(),
                        records,
                    });
                }
            }
        }
        let after = ledger::tree_id(root);
        if before == ledger::UNBOUND || after == ledger::UNBOUND {
            return Ok(Evaluated::Holds(false));
        }
        if before == after {
            return Ok(Evaluated::Holds(passed));
        }
    }
    Ok(Evaluated::Holds(false))
}

/// What one call left: its exit status, or none where a signal ended it, and
/// the JSON result it printed, where it printed one.
struct Called {
    status: Option<i32>,
    result: Option<Value>,
}

/// What every call of a run is given beside the terms, fixed at start.
struct Context {
    /// The run's `progress` directory, as an absolute path with every link
    /// and `..` resolved, because a permission rule names the file as the
    /// platform finds it.
    progress: PathBuf,
    preamble: String,
    /// `meow-loop`'s own directory, which every call names first with
    /// `--plugin-dir`, so the unit's hook loads in every call.
    unit: PathBuf,
    /// Each named stage with the command it resolved to at start.
    held: Vec<(String, String)>,
    /// The run's id, which every call's environment holds as `MEOW_LOOP_RUN`.
    id: String,
    /// The step the run is bound to, and its inputs.
    step: String,
    inputs: Vec<String>,
    /// The record's root, checked at start.
    record_root: PathBuf,
    /// The files whose change ends the run `tampered`: the run's `run.toml`
    /// and `prompt.md`, and the work tree's `.claude/settings.json`.
    watched: [PathBuf; 3],
}

impl Context {
    fn new(
        dir: &Path,
        root: &Path,
        terms: &Terms,
        unit: PathBuf,
        held: Vec<(String, String)>,
        record_root: PathBuf,
    ) -> Result<Self, String> {
        let progress = dir.join("progress");
        let progress = progress
            .canonicalize()
            .map_err(|error| format!("can't resolve {}: {error}", progress.display()))?;
        let preamble = preamble(&progress.join("progress.md"), terms);
        let watched = [
            dir.join("run.toml"),
            dir.join("prompt.md"),
            root.join(".claude").join("settings.json"),
        ];
        Ok(Context {
            progress,
            preamble,
            unit,
            held,
            id: dir
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            step: terms.step.clone(),
            inputs: terms.inputs.clone(),
            record_root,
            watched,
        })
    }

    /// The sha256 of each watched file, or `absent` where it doesn't exist and
    /// `unreadable` where it can't be read, which a later read can't match
    /// unless it fails the same way.
    fn seal(&self) -> Vec<String> {
        self.watched
            .iter()
            .map(|path| match std::fs::read(path) {
                Ok(bytes) => sha256(&bytes),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => "absent".to_string(),
                Err(error) => format!("unreadable: {error}"),
            })
            .collect()
    }

    /// The watched files whose sha256 differs from `sealed`.
    fn tampered(&self, sealed: &[String]) -> Vec<String> {
        self.seal()
            .iter()
            .zip(sealed)
            .zip(&self.watched)
            .filter(|((now, then), _)| now != then)
            .map(|(_, path)| path.display().to_string())
            .collect()
    }
}

/// What each step may write, as SPC-1201's table states.
fn may_write(step: &str) -> &'static str {
    match step {
        "research" => "research records",
        "requirements" => "requirements",
        "design" => "decisions",
        "spec" => "specifications",
        _ => {
            "the decision or defect in work, its plan and `pr:`, and any path outside the record's root"
        }
    }
}

/// The preamble every call of a run carries. It holds no iteration number and
/// no spend, so its bytes are the same on every call (REQ-0880).
fn preamble(progress: &Path, terms: &Terms) -> String {
    let over = match terms.inputs.as_slice() {
        [] => String::new(),
        inputs => format!(" over {}", inputs.join(", ")),
    };
    format!(
        "<role>
This session is one iteration of a run that `meow-loop` repeats. Each
iteration is a new session given this same prompt, so nothing an earlier
iteration said is in this conversation.
</role>

<rules name=\"the run\">
- L1. Read `{file}` before you start, because it is the only place an earlier
  iteration could leave what it did, what is left and what failed.
- L2. Before you stop, bring that file up to date with what is done, what is
  left and what failed, keeping what it already holds that is still true,
  because this conversation ends with the session and the file carries over.
- L3. Work until the `{step}` step's test holds on the record and the
  condition `verbs={verbs}` holds at one tree, and never report either
  as held, because the runner checks both itself after this session and
  decides from them whether the run is finished.
- L4. Never try to extend the run, because the runner holds its bounds in its
  own process and nothing this session writes or prints changes them.
- L5. Do the `{step}` step of the method{over}, and write only {writes}, or a
  defect or an insight as a draft, because the run is bound to that one step
  and the runner applies that step's test to the record.
- L6. Never give a record a decided status, change an approved record, or
  change another step's files, because each ends the run early: a decided
  status and an approved record are a person's to change.
- L7. Where the work shows an approved artifact is wrong, record a defect as a
  draft and leave the artifact as it is, because a person decides the change.
</rules>
",
        file = progress.display(),
        verbs = terms.verbs.join(","),
        step = terms.step,
        writes = may_write(&terms.step),
    )
}

/// An amount to six decimal places, without the zeros that end it, so a sum
/// such as 0.8999999999999999 reads as 0.9.
fn dollars(amount: f64) -> String {
    let text = format!("{amount:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The cap one call gets for `left`, the budget less the spend so far: six
/// decimal places, or every digit where six would round it to nothing, and
/// never below 0.
fn cap(left: f64) -> String {
    if left >= 0.000001 {
        dollars(left)
    } else {
        left.max(0.0).to_string()
    }
}

/// Makes one call, capped at `left`, the budget less the spend so far. The cap
/// is the platform's limit on this one call, and the check before the call is
/// what bounds the run.
fn call(
    claude: &Path,
    root: &Path,
    terms: &Terms,
    context: &Context,
    left: f64,
) -> Result<Called, String> {
    let mut command = Command::new(claude);
    // The hook's status rule is active only where this is set.
    command.env("MEOW_LOOP_RUN", &context.id);
    command.current_dir(root).args([
        "-p",
        "--output-format",
        "json",
        "--no-session-persistence",
        "--setting-sources",
        "project",
    ]);
    command.arg("--plugin-dir").arg(&context.unit);
    for dir in &terms.plugin_dirs {
        command.args(["--plugin-dir", dir]);
    }
    command.args(["--permission-mode", MODE]);
    for rule in &terms.allowed {
        command.args(["--allowedTools", rule]);
    }
    // The run's id is fixed only at start, so no rule the person types can
    // name the progress file. A rule writes an absolute path after one more
    // slash.
    let file = context.progress.join("progress.md");
    for tool in ["Edit", "Write"] {
        command.args(["--allowedTools", &format!("{tool}(/{})", file.display())]);
    }
    command.args(["--permission-prompts", "none", "--add-dir"]);
    command.arg(&context.progress);
    command.args([
        "--max-budget-usd",
        &cap(left),
        // A call can't start a nested run by either name (REQ-0894).
        "--disallowedTools",
        "Bash(meow-loop *)",
        "Bash(meow loop *)",
        "--append-system-prompt",
        &context.preamble,
    ]);
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("claude can't be started: {error}"))?;
    let stdin = child.stdin.take();
    // The prompt is written from another thread, so a call that prints before
    // it has read its whole input can't stall both ends of the pipes.
    let output = std::thread::scope(|scope| {
        scope.spawn(|| {
            if let Some(mut stdin) = stdin {
                let _ = stdin.write_all(&terms.prompt);
            }
        });
        child.wait_with_output()
    })
    .map_err(|error| format!("claude can't be waited for: {error}"))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let result = serde_json::from_str::<Value>(text.trim())
        .ok()
        .or_else(|| {
            text.lines()
                .rev()
                .find(|line| !line.trim().is_empty())
                .and_then(|line| serde_json::from_str(line.trim()).ok())
        })
        .filter(Value::is_object);
    let status = output.status.code();
    // A file the system can't run is handed to the shell, which reports it
    // with one of these two statuses, and no call was made.
    if result.is_none() && matches!(status, Some(126 | 127)) {
        return Err(format!(
            "claude can't be started: {} exited {} and printed no result",
            claude.display(),
            status.unwrap_or_default()
        ));
    }
    Ok(Called { status, result })
}

/// Where a line of the log starts, and how many bytes it holds before its end.
struct Logged {
    start: u64,
    length: usize,
}

/// Writes one line of the log: at its end, or over the line `over` names. A
/// call's line is written before the condition is evaluated, so a run stopped
/// during the stages still shows the call, and written again in place once the
/// result is known. The log is never cut back, so at every moment it holds
/// the line in one form or the other, and a shorter line is padded with spaces
/// to cover the one it replaces.
fn log_line(log: &Path, over: Option<&Logged>, line: &Value) -> Result<Logged, String> {
    let mut text = line.to_string();
    let length = text.len().max(over.map_or(0, |old| old.length));
    text.push_str(&" ".repeat(length - text.len()));
    text.push('\n');
    let put = || {
        let mut file = OpenOptions::new().write(true).open(log)?;
        let start = file.seek(match over {
            Some(old) => SeekFrom::Start(old.start),
            None => SeekFrom::End(0),
        })?;
        file.write_all(text.as_bytes())?;
        Ok(Logged { start, length })
    };
    put().map_err(|error: std::io::Error| format!("can't write {}: {error}", log.display()))
}

/// The work tree's paths that differ between two tree ids, or why it can't
/// list them. `git diff-tree` between the tree read just before a call and the
/// one after it lists only what the call changed, because the runner reads
/// the first id after its own evaluation (RES-0301).
fn changed_paths(root: &Path, before: &str, after: &str) -> Result<Vec<String>, String> {
    if before == ledger::UNBOUND || after == ledger::UNBOUND {
        return Err("the tree couldn't be identified".to_string());
    }
    let listed = profile::reading_git()
        .current_dir(root)
        .args(["diff-tree", "-r", "--name-only", "--no-renames", "-z"])
        .args([before, after])
        .output()
        .map_err(|error| format!("git couldn't be run: {error}"))?;
    if !listed.status.success() {
        let code = listed.status.code();
        return Err(format!(
            "git diff-tree {}",
            code.map_or("was ended by a signal".to_string(), |code| format!(
                "exited {code}"
            ))
        ));
    }
    Ok(String::from_utf8_lossy(&listed.stdout)
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_string)
        .collect())
}

/// What took a call off its step: a record of a kind the step doesn't write, a
/// path outside the record root where the step doesn't allow one, or an input
/// that no longer passes the test `start` applied. Where the changed paths
/// can't be listed, the records that differ from the copy stand in for them,
/// because a record's kind needs no list, and a step that writes only records
/// ends `off-step` for that reason.
fn off_step(
    root: &Path,
    context: &Context,
    read: &record::Record,
    copy: &record::Held,
    before: &str,
    after: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    // `start` checked that the record root sits inside the work tree, but a
    // symlink may have changed during a call; report off-step rather than panic.
    let Ok(prefix) = context
        .record_root
        .strip_prefix(resolved(root))
        .map(|prefix| prefix.to_string_lossy().replace('\\', "/"))
    else {
        out.push("the record root no longer sits inside the work tree".to_string());
        return out;
    };
    match changed_paths(root, before, after) {
        Ok(paths) => out.extend(record::off_step(read, copy, &context.step, &prefix, &paths)),
        Err(reason) => {
            let stand_in = record::changed_record_paths(read, copy, &prefix);
            out.extend(record::off_step(
                read,
                copy,
                &context.step,
                &prefix,
                &stand_in,
            ));
            if context.step != "implement" {
                out.push(format!(
                    "the changed paths can't be listed, because {reason}"
                ));
            }
        }
    }
    out.extend(record::unready(read, &context.step, &context.inputs));
    out
}

/// Runs the loop to its ending, or to the state it can't read past.
fn run(
    root: &Path,
    terms: &Terms,
    context: &Context,
    claude: &Path,
    log: &Path,
) -> Result<Ended, String> {
    let sealed = context.seal();
    // A changed term is reported as that, whichever bound the run also
    // reached, so this check comes first before a call and after it.
    let tampered = || {
        let changed = context.tampered(&sealed);
        (!changed.is_empty()).then(|| {
            println!("the run's terms changed: {}", changed.join(", "));
            "tampered"
        })
    };
    if matches!(evaluate(root, context, None)?, Evaluated::Holds(true)) {
        // The stages may themselves have changed a watched file.
        if let Some(ending) = tampered() {
            return Ok(ending.into());
        }
        return Ok("finished".into());
    }
    // The copy is taken after the first evaluation, so a stage that rewrote a
    // record then is never blamed on the first call (SPC-1201).
    let copy = record::hold(&record::read_for_run(root, &context.record_root)?);
    let (mut spend, mut largest) = (0.0_f64, 0.0_f64);
    let progress = context.progress.join("progress.md");
    // A progress file the runner can't read counts as changed, as an
    // unidentified tree does, so neither can end a run `idle`. An absent file
    // is a state of its own, so a call that removes it can't keep a run busy.
    let digest = || match std::fs::read(&progress) {
        Ok(bytes) => Some(sha256(&bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some("absent".to_string()),
        Err(_) => None,
    };
    let mut idle_before = false;
    for iteration in 1..=terms.iterations {
        if let Some(ending) = tampered() {
            return Ok(ending.into());
        }
        // The next call may cost as much as the largest so far, so the run
        // ends before a call that could pass the budget, not after it.
        if spend + largest > terms.budget_usd + SLACK {
            println!(
                "the next call could pass the budget: {} spent, {} the largest call, {} the budget",
                dollars(spend),
                dollars(largest),
                dollars(terms.budget_usd)
            );
            return Ok("budget".into());
        }
        // Read after the last evaluation, so a stage that writes to the tree
        // never counts as a change this call made.
        let before = ledger::tree_id(root);
        let progress_before = digest();
        let called = call(claude, root, terms, context, terms.budget_usd - spend)?;
        let after = ledger::tree_id(root);
        let progress_after = digest();
        let progress_changed = progress_before.is_none() || progress_before != progress_after;
        let unidentified = before == ledger::UNBOUND || after == ledger::UNBOUND;
        // An iteration changes nothing when both the tree and the progress
        // file are as they were (REQ-0886).
        let idle = !unidentified && before == after && !progress_changed;
        let result = called.result.as_ref();
        // A cost that isn't a number of dollars at or above 0 can't be summed.
        let cost = result
            .and_then(|r| r.get("total_cost_usd"))
            .and_then(Value::as_f64)
            .filter(|cost| cost.is_finite() && *cost >= 0.0);
        let mut line = json!({
            "iteration": iteration,
            "tree_before": before,
            "tree_after": after,
            "total_cost_usd": result
                .and_then(|r| r.get("total_cost_usd"))
                .filter(|cost| cost.is_number()),
            "sum_usd": cost.map(|cost| spend + cost),
            "permission_denials": result
                .and_then(|r| r.get("permission_denials"))
                .and_then(Value::as_array)
                .map(Vec::len),
            "exit_status": called.status,
            "progress_changed": progress_changed,
            "unidentified": unidentified,
            "condition": null,
        });
        let logged = log_line(log, None, &line)?;
        if let Some(ending) = tampered() {
            return Ok(ending.into());
        }
        let shown = match called.status {
            Some(status) => format!("exit status {status}"),
            None => "ended by a signal".to_string(),
        };
        // A broken bound is reported before a success, so both endings come
        // before the condition is evaluated.
        let Some(cost) = cost else {
            println!(
                "iteration {iteration}: {shown}, the call reported no cost the runner can sum"
            );
            return Ok("unmetered".into());
        };
        spend += cost;
        largest = largest.max(cost);
        let subtype = result
            .and_then(|r| r.get("subtype"))
            .and_then(Value::as_str);
        if subtype == Some("error_max_budget_usd") {
            println!("iteration {iteration}: {shown}, the call reached its own cap");
            return Ok("budget".into());
        }
        // A call that crossed a gate ends the run before the condition is
        // evaluated, so a call that approves a draft and makes the stages pass
        // isn't finished. Only two equal, identified trees skip the
        // comparison.
        if unidentified || before != after {
            let read = record::read_for_run(root, &context.record_root)?;
            let records = record::crossings(&read, &copy, &context.step);
            if !records.is_empty() {
                return Ok(Ended {
                    name: "crossed",
                    named: format!("after iteration {iteration}: {}", records.join("; ")),
                });
            }
            let off = off_step(root, context, &read, &copy, &before, &after);
            if !off.is_empty() {
                return Ok(Ended {
                    name: "off-step",
                    named: format!("after iteration {iteration}: {}", off.join("; ")),
                });
            }
        }
        // An unchanged tree would repeat the last result.
        let held = if after != before || after == ledger::UNBOUND {
            let held = match evaluate(root, context, Some(&copy))? {
                Evaluated::Holds(held) => held,
                Evaluated::Crossed { verb, records } => {
                    if let Some(ending) = tampered() {
                        return Ok(ending.into());
                    }
                    return Ok(Ended {
                        name: "crossed",
                        named: format!(
                            "in the evaluation after iteration {iteration}, stage {verb}: {}",
                            records.join("; ")
                        ),
                    });
                }
            };
            line["condition"] = json!(held);
            log_line(log, Some(&logged), &line)?;
            Some(held)
        } else {
            None
        };
        match held {
            Some(true) => {
                // The stages may themselves have changed a watched file, and
                // a changed term is reported before a success.
                if let Some(ending) = tampered() {
                    return Ok(ending.into());
                }
                println!("iteration {iteration}: {shown}, the condition holds");
                return Ok("finished".into());
            }
            Some(false) => println!("iteration {iteration}: {shown}, the condition doesn't hold"),
            None => println!("iteration {iteration}: {shown}, the tree didn't change"),
        }
        if idle && idle_before {
            println!("two iterations in a row changed neither the tree nor the progress file");
            return Ok("idle".into());
        }
        idle_before = idle;
    }
    if let Some(ending) = tampered() {
        return Ok(ending.into());
    }
    Ok("ceiling".into())
}

fn start(args: &[String]) -> u8 {
    // The first line, because a removal is announced a release before it lands (REQ-3004).
    println!("{DEPRECATION}");
    let terms = match terms(args) {
        Ok(terms) => terms,
        Err(errors) => {
            for error in errors {
                eprintln!("usage: {error}");
            }
            return USAGE;
        }
    };
    // A session inside Claude Code sets `CLAUDECODE`, so a run started from
    // one was started by the model, and only a person starts a run
    // (REQ-0894). Nothing is written before this refusal.
    if std::env::var_os("CLAUDECODE").is_some() {
        println!("unresolved: a run starts from a terminal outside Claude Code");
        return UNRESOLVED;
    }
    let refuse = |what: &str| {
        println!("unresolved: {what}");
        UNRESOLVED
    };
    if !in_work_tree() {
        return refuse("not a git work tree");
    }
    let root = profile::repository_root();
    if ledger::state_off() {
        return refuse("state writing is off, and a run needs state");
    }
    let Some(runs) = ledger::runs_dir(&root) else {
        return refuse(ledger::no_state_reason());
    };
    let Some(claude) = claude() else {
        return refuse("claude is not on the path");
    };
    let Some(unit) = own_unit() else {
        return refuse("meow-loop's own directory can't be found from its program's path");
    };
    for line in profile::report(&profile::read(&root)) {
        println!("{line}");
    }
    let mut commands = Vec::new();
    let mut unresolved = false;
    for verb in &terms.verbs {
        match verbs::command_of(&root, verb) {
            Ok(command) => commands.push((verb.clone(), command)),
            Err(_) => {
                unresolved = true;
                refuse(&format!("stage {verb} resolves to no command"));
            }
        }
    }
    if unresolved {
        return UNRESOLVED;
    }
    let record_root = match ready(&root, &terms) {
        Ok(record_root) => record_root,
        Err(lines) => {
            for line in lines {
                refuse(&line);
            }
            return UNRESOLVED;
        }
    };
    let _held = match lock(&runs) {
        Ok(file) => file,
        Err(reason) => return refuse(&reason),
    };

    let dir = match new_run_dir(&runs) {
        Ok(dir) => dir,
        Err(error) => {
            return refuse(&format!(
                "can't create a run in {}: {error}",
                runs.display()
            ));
        }
    };
    let mut table = run_table(&root, &terms, &commands);
    let (terms_file, log) = (dir.join("run.toml"), dir.join("log.jsonl"));
    let written = write(&terms_file, table.to_string().as_bytes())
        .and_then(|()| write(&dir.join("prompt.md"), &terms.prompt))
        .and_then(|()| {
            std::fs::create_dir(dir.join("progress"))
                .map_err(|error| format!("can't create {}/progress: {error}", dir.display()))
        })
        .and_then(|()| write(&dir.join("progress").join("progress.md"), b""))
        .and_then(|()| write(&log, b""))
        .and_then(|()| Context::new(&dir, &root, &terms, unit, commands.clone(), record_root));
    let context = match written {
        Ok(context) => context,
        Err(reason) => {
            let _ = std::fs::remove_dir_all(&dir);
            return refuse(&reason);
        }
    };
    // Old runs go only once the new one is whole, so a refused start removes none.
    for line in remove_old_runs(&runs, &dir) {
        println!("{line}");
    }
    println!("run {}", dir.display());

    let ended = match run(&root, &terms, &context, &claude, &log) {
        Ok(ended) => ended,
        Err(reason) => return refuse(&reason),
    };
    let ending = ended.name;
    table.insert("ending".into(), ending.into());
    if let Err(reason) = write_atomic(&terms_file, table.to_string().as_bytes()) {
        return refuse(&reason);
    }
    // The last line names each record that crossed, and the stage where an
    // evaluation did.
    if ended.named.is_empty() {
        println!("{ending}");
    } else {
        println!("{ending}: {}", ended.named);
    }
    if ending == "finished" {
        FINISHED
    } else {
        ENDED
    }
}

/// The record's root, where it can hold the step's test, and the step's
/// inputs are the right kind and ready for it; or each reason one isn't. An
/// input of the wrong kind gets a line of its own, and each other input the
/// lines `paw ready` would print. The root has to sit inside the work tree,
/// exist and be kept by git, because otherwise the tree id leaves the record
/// out and binds the step's test to no tree. No Markdown file under it may be
/// unreadable.
fn ready(root: &Path, terms: &Terms) -> Result<PathBuf, Vec<String>> {
    let declared = record::declared_root(root).map_err(|reason| vec![reason])?;
    let record_root = resolved(&root.join(&declared));
    let tree = resolved(root);
    let Ok(inside) = record_root.strip_prefix(&tree) else {
        return Err(vec![format!(
            "record root {declared} is outside the work tree"
        )]);
    };
    if !record_root.is_dir() {
        return Err(vec![format!("record root {declared} is missing")]);
    }
    // `check-ignore` exits 0 for an ignored path and 1 for a kept one, and
    // anything else leaves it unknown whether the tree id covers the record.
    let checked = profile::reading_git()
        .current_dir(&tree)
        .args(["check-ignore", "-q", "--"])
        .arg(if inside.as_os_str().is_empty() {
            Path::new(".")
        } else {
            inside
        })
        .status();
    match checked.as_ref().map(std::process::ExitStatus::code) {
        Ok(Some(1)) => {}
        Ok(Some(0)) => return Err(vec![format!("record root {declared} is ignored by git")]),
        Ok(code) => {
            return Err(vec![format!(
                "can't check whether record root {declared} is ignored by git: git check-ignore {}",
                code.map_or("was ended by a signal".to_string(), |code| format!(
                    "exited {code}"
                ))
            )]);
        }
        Err(error) => {
            return Err(vec![format!(
                "can't check whether record root {declared} is ignored by git: {error}"
            )]);
        }
    }
    // A file the reader can't read counts as empty text, which no later check
    // would show, so `start` refuses it.
    let unreadable = record::unreadable_files(&record_root);
    if !unreadable.is_empty() {
        return Err(unreadable
            .into_iter()
            .map(|(path, error)| {
                format!(
                    "record file {} can't be read: {error}",
                    path.strip_prefix(&tree).unwrap_or(&path).display()
                )
            })
            .collect());
    }
    let read = record::read_for_run(root, &record_root).map_err(|reason| vec![reason])?;
    // An input of the wrong kind gets its own line and no line from the
    // readiness test, because the reader fixes the kind and not what the test
    // would blame.
    let wrong = record::wrong_kind(&read, &terms.step, &terms.inputs);
    let rest: Vec<String> = terms
        .inputs
        .iter()
        .filter(|id| !wrong.iter().any(|(named, _)| named == *id))
        .cloned()
        .collect();
    let mut missing: Vec<String> = wrong.into_iter().map(|(_, line)| line).collect();
    missing.extend(record::unready(&read, &terms.step, &rest));
    if missing.is_empty() {
        Ok(record_root)
    } else {
        Err(missing)
    }
}

/// `meow-loop`'s own directory, from `MEOW_LOOP_UNIT` and the program's path
/// (TSK-5260, BUG-1410).
fn own_unit() -> Option<PathBuf> {
    let program = std::env::current_exe().ok()?.canonicalize().ok()?;
    let named = std::env::var_os("MEOW_LOOP_UNIT").map(PathBuf::from);
    unit_from(&program, named.as_deref())
}

/// The loop's unit for a program at `<unit>/bin/<target>/paw`: the directory
/// `named` gives, then the program's own unit, then the `meow-loop` beside it,
/// because the binary ships with the core package under ADR-2810. A candidate
/// is the unit only where its manifest names `meow-loop`, because a call that
/// names another directory loads no hook.
fn unit_from(program: &Path, named: Option<&Path>) -> Option<PathBuf> {
    let own = program.parent()?.parent()?.parent()?;
    let beside = own.parent().map(|packages| packages.join("meow-loop"));
    named
        .map(Path::to_path_buf)
        .into_iter()
        .chain(std::iter::once(own.to_path_buf()))
        .chain(beside)
        .find(|unit| names_meow_loop(unit))
}

fn names_meow_loop(unit: &Path) -> bool {
    std::fs::read_to_string(unit.join(".claude-plugin").join("plugin.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .is_some_and(|manifest| manifest.get("name").and_then(Value::as_str) == Some("meow-loop"))
}

/// Strips a Windows `\\?\` verbatim prefix so lexical and canonicalized paths
/// compare consistently.
fn strip_verbatim(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(s) = path.to_str()
            && let Some(stripped) = s.strip_prefix(r"\\?\")
        {
            return PathBuf::from(stripped);
        }
    }
    path
}

/// Case-folded path equality on case-insensitive filesystems (macOS, Windows).
fn path_eq(a: &Path, b: &Path) -> bool {
    if cfg!(any(target_os = "macos", windows)) {
        let mut ia = a.components();
        let mut ib = b.components();
        loop {
            match (ia.next(), ib.next()) {
                (Some(ca), Some(cb)) => {
                    if !ca
                        .as_os_str()
                        .to_string_lossy()
                        .eq_ignore_ascii_case(&cb.as_os_str().to_string_lossy())
                    {
                        return false;
                    }
                }
                (None, None) => return true,
                _ => return false,
            }
        }
    } else {
        a == b
    }
}

/// Case-folded `starts_with` on case-insensitive filesystems (macOS, Windows).
fn path_starts_with(path: &Path, base: &Path) -> bool {
    if cfg!(any(target_os = "macos", windows)) {
        let mut ip = path.components();
        for cb in base.components() {
            let Some(cp) = ip.next() else {
                return false;
            };
            if !cp
                .as_os_str()
                .to_string_lossy()
                .eq_ignore_ascii_case(&cb.as_os_str().to_string_lossy())
            {
                return false;
            }
        }
        true
    } else {
        path.starts_with(base)
    }
}

/// Strips `base` from `path` using case-folded comparison on macOS/Windows.
fn path_strip_prefix(path: &Path, base: &Path) -> Option<PathBuf> {
    if !path_starts_with(path, base) {
        return None;
    }
    let count = base.components().count();
    Some(path.components().skip(count).collect())
}

/// `path` as an absolute path with every symlink (including dangling symlinks
/// whose target does not exist yet) and `..` resolved, canonicalizing the
/// longest existing ancestor so on-disk casing is normalised on macOS/Windows.
fn resolved(path: &Path) -> PathBuf {
    use std::path::Component;
    #[derive(Clone)]
    enum Step {
        PrefixOrRoot(std::ffi::OsString),
        Parent,
        Normal(std::ffi::OsString),
    }
    let push_components = |p: &Path, pending: &mut Vec<Step>| {
        for comp in p.components().rev() {
            match comp {
                Component::Prefix(pr) => {
                    pending.push(Step::PrefixOrRoot(pr.as_os_str().to_os_string()));
                }
                Component::RootDir => pending.push(Step::PrefixOrRoot(std::ffi::OsString::from(
                    std::path::MAIN_SEPARATOR_STR,
                ))),
                Component::CurDir => {}
                Component::ParentDir => pending.push(Step::Parent),
                Component::Normal(n) => pending.push(Step::Normal(n.to_os_string())),
            }
        }
    };
    let mut pending = Vec::new();
    let absolute = strip_verbatim(std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()));
    push_components(&absolute, &mut pending);
    let mut out = PathBuf::new();
    let mut hops = 0usize;
    while let Some(step) = pending.pop() {
        match step {
            Step::PrefixOrRoot(part) => {
                out.push(&part);
            }
            Step::Parent => {
                out.pop();
            }
            Step::Normal(part) => {
                out.push(&part);
                if hops < 40
                    && let Ok(link_target) = std::fs::read_link(&out)
                {
                    hops += 1;
                    let link_target = strip_verbatim(link_target);
                    let base = if link_target.is_absolute() {
                        link_target
                    } else {
                        out.parent()
                            .unwrap_or_else(|| Path::new(""))
                            .join(link_target)
                    };
                    out.clear();
                    push_components(&base, &mut pending);
                }
            }
        }
    }
    // Canonicalize the longest existing prefix so case-insensitive filesystems
    // normalize existing path casing, then re-attach the non-existent tail.
    let mut existing = out.as_path();
    let mut tail = Vec::new();
    while !existing.exists() {
        match (existing.parent(), existing.file_name()) {
            (Some(parent), Some(name)) => {
                tail.push(name.to_os_string());
                existing = parent;
            }
            _ => break,
        }
    }
    let mut final_path = existing
        .canonicalize()
        .map(strip_verbatim)
        .unwrap_or_else(|_| existing.to_path_buf());
    for name in tail.into_iter().rev() {
        final_path.push(name);
    }
    final_path
}

/// The target file path of an Edit, Write or NotebookEdit tool call.
fn tool_file_path(event: &Value) -> Option<&str> {
    crate::hook::tool_file_path(event)
}

/// The active run directory for this hook call, if either a session run or a
/// deprecated `MEOW_LOOP_RUN` run holds the work tree.
fn current_run_dir(event: &Value) -> Option<PathBuf> {
    if let Some(dir) = active_dir(event) {
        return Some(dir);
    }
    let id = std::env::var("MEOW_LOOP_RUN")
        .ok()
        .filter(|id| !id.is_empty())?;
    let root = profile::repository_root_from(&crate::hook::cwd(event));
    let runs = ledger::runs_dir(&root)?;
    Some(runs.join(id))
}

fn resolve_from(base: &Path, path: &str) -> PathBuf {
    let p = Path::new(path);
    if p.is_absolute() {
        resolved(p)
    } else {
        resolved(&base.join(p))
    }
}

/// The `PreToolUse` hook on Bash, Edit, Write and NotebookEdit: it denies a
/// Bash command that starts a run (REQ-0894), and a write of any path under
/// the runs directory other than the active run's `progress/progress.md` and
/// `report.md`, because a run's files hold its terms and only the runner writes
/// them (REQ-0874). The hash check decides whether the terms changed, whether
/// or not this ran.
fn guard() -> u8 {
    let event = crate::hook::read_event();
    if let Some(reason) = posture_denial(&event) {
        refuse(&event, &reason);
        return FINISHED;
    }
    if let Some(command) = crate::hook::tool_command(&event) {
        if starts_a_run(command) {
            refuse(
                &event,
                "meow-loop: a run starts from the start command a person types in the session, so a Bash command that starts one is denied (REQ-0894)",
            );
        } else if names_the_runner(command) && run_is_active(&event) {
            refuse(
                &event,
                "meow-loop: a Bash command that names the runner is denied while a run is active, so the harness can't start, cancel or extend its own run (REQ-2660)",
            );
        } else {
            crate::hook::empty_ok_for(&event);
        }
        return FINISHED;
    }
    let Some(path) = tool_file_path(&event) else {
        crate::hook::empty_ok_for(&event);
        return FINISHED;
    };
    let base_cwd = crate::hook::cwd(&event);
    let target = resolve_from(&base_cwd, path);
    let Some(runs) = ledger::runs_root().map(|runs| resolved(&runs)) else {
        if !status_rule(&event, &target) {
            crate::hook::empty_ok_for(&event);
        }
        return FINISHED;
    };
    let Some(inside) = path_strip_prefix(&target, &runs) else {
        if !status_rule(&event, &target) {
            crate::hook::empty_ok_for(&event);
        }
        return FINISHED;
    };
    if let Some(active) = current_run_dir(&event) {
        let active = resolved(&active);
        if path_eq(&target, &active.join("progress").join("progress.md"))
            || path_eq(&target, &active.join("report.md"))
        {
            crate::hook::empty_ok_for(&event);
            return FINISHED;
        }
    } else {
        let names: Vec<String> = inside
            .iter()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
            .collect();
        if let [_, _, progress, file] = names.as_slice()
            && progress == "progress"
            && file == "progress.md"
        {
            crate::hook::empty_ok_for(&event);
            return FINISHED;
        }
        if let [_, _, file] = names.as_slice()
            && file == "report.md"
        {
            crate::hook::empty_ok_for(&event);
            return FINISHED;
        }
    }
    let tool = crate::hook::tool_name(&event).unwrap_or("A write");
    refuse(
        &event,
        &format!(
            "meow-loop: {tool} of {} under the runs directory is denied, because a run's files hold its terms and only the runner writes them; a call writes only its own progress/progress.md and report.md (REQ-0874)",
            inside.display()
        ),
    );
    FINISHED
}

/// Denies an Edit, Write or NotebookEdit that would give a file under the
/// record root a decided status when `MEOW_LOOP_RUN` is set (deprecated
/// `start()`, SPC-1201 "The status rule"), or when an active session run would
/// cross a gate not named in `[unattended] gates` (REQ-2372).
fn status_rule(event: &Value, target: &Path) -> bool {
    let legacy_run = std::env::var_os("MEOW_LOOP_RUN").is_some();
    let repository = profile::repository_root_from(&crate::hook::cwd(event));
    let session_gates = if legacy_run {
        None
    } else {
        active_dir(event).and_then(|_| {
            unattended::posture(&repository)
                .ok()
                .map(|posture| posture.gates)
        })
    };
    if !legacy_run && session_gates.is_none() {
        return false;
    }
    let tool = crate::hook::tool_name(event).unwrap_or("A write");
    let input = |key: &str| event.pointer(&format!("/tool_input/{key}"));
    let agy_arg = |key: &str| event.pointer(&format!("/toolCall/args/{key}"));
    let before = std::fs::read_to_string(target).ok();
    let plain = |text: &str| text.replace("\r\n", "\n");
    let apply_range = |text: &str,
                       old: &str,
                       new: &str,
                       all: bool,
                       start_line: Option<usize>,
                       end_line: Option<usize>|
     -> String {
        if start_line.is_none() && end_line.is_none() {
            return if all {
                text.replace(old, new)
            } else {
                text.replacen(old, new, 1)
            };
        }
        let lines: Vec<&str> = text.split_inclusive('\n').collect();
        let lo = start_line.unwrap_or(1).saturating_sub(1).min(lines.len());
        let hi = end_line.unwrap_or(lines.len()).min(lines.len());
        if lo >= hi {
            return text.to_string();
        }
        let prefix: String = lines[..lo].concat();
        let slice: String = lines[lo..hi].concat();
        let suffix: String = lines[hi..].concat();
        let replaced = if all {
            slice.replace(old, new)
        } else {
            slice.replacen(old, new, 1)
        };
        format!("{prefix}{replaced}{suffix}")
    };
    let apply_one = |current: Option<&str>,
                     old: Option<&str>,
                     new: Option<&str>,
                     all: bool,
                     start_line: Option<usize>,
                     end_line: Option<usize>|
     -> Option<String> {
        match (current.map(plain), old.map(plain), new.map(plain)) {
            (None, Some(old), Some(new)) if old.is_empty() => Some(new),
            (Some(text), Some(old), Some(new)) => {
                Some(apply_range(&text, &old, &new, all, start_line, end_line))
            }
            _ => None,
        }
    };
    let after = match tool {
        "Write" | "write" | "write_file" | "write_to_file" => input("content")
            .or_else(|| agy_arg("Content"))
            .or_else(|| agy_arg("CodeContent"))
            .and_then(Value::as_str)
            .map(str::to_string),
        "Edit" | "edit" | "edit_file" | "replace_file_content" => {
            if let Some(edits) = agy_arg("Edits").and_then(Value::as_array) {
                let mut cur = before.clone();
                let mut ok = !edits.is_empty();
                for item in edits {
                    let old = item
                        .get("Target")
                        .or_else(|| item.get("TargetContent"))
                        .or_else(|| item.get("OldString"))
                        .or_else(|| item.get("OldText"))
                        .or_else(|| item.get("old_string"))
                        .or_else(|| item.get("oldText"))
                        .and_then(Value::as_str);
                    let new = item
                        .get("Replacement")
                        .or_else(|| item.get("ReplacementContent"))
                        .or_else(|| item.get("NewString"))
                        .or_else(|| item.get("NewText"))
                        .or_else(|| item.get("new_string"))
                        .or_else(|| item.get("newText"))
                        .and_then(Value::as_str);
                    let all = item
                        .get("AllowMultiple")
                        .or_else(|| item.get("ReplaceAll"))
                        .or_else(|| item.get("replace_all"))
                        .and_then(Value::as_bool)
                        == Some(true)
                        || tool == "edit_file";
                    let start_line = item
                        .get("StartLine")
                        .and_then(Value::as_u64)
                        .and_then(|n| usize::try_from(n).ok());
                    let end_line = item
                        .get("EndLine")
                        .and_then(Value::as_u64)
                        .and_then(|n| usize::try_from(n).ok());
                    if let Some(next) =
                        apply_one(cur.as_deref(), old, new, all, start_line, end_line)
                    {
                        cur = Some(next);
                    } else {
                        ok = false;
                        break;
                    }
                }
                if ok { cur } else { None }
            } else {
                let (old, new) = (
                    input("old_string")
                        .or_else(|| input("oldText"))
                        .or_else(|| agy_arg("Target"))
                        .or_else(|| agy_arg("TargetContent"))
                        .or_else(|| agy_arg("OldString"))
                        .or_else(|| agy_arg("OldText"))
                        .and_then(Value::as_str),
                    input("new_string")
                        .or_else(|| input("newText"))
                        .or_else(|| agy_arg("Replacement"))
                        .or_else(|| agy_arg("ReplacementContent"))
                        .or_else(|| agy_arg("NewString"))
                        .or_else(|| agy_arg("NewText"))
                        .and_then(Value::as_str),
                );
                let all = input("replace_all")
                    .or_else(|| agy_arg("AllowMultiple"))
                    .or_else(|| agy_arg("ReplaceAll"))
                    .and_then(Value::as_bool)
                    == Some(true)
                    || tool == "edit_file";
                let start_line = agy_arg("StartLine")
                    .and_then(Value::as_u64)
                    .and_then(|n| usize::try_from(n).ok());
                let end_line = agy_arg("EndLine")
                    .and_then(Value::as_u64)
                    .and_then(|n| usize::try_from(n).ok());
                apply_one(before.as_deref(), old, new, all, start_line, end_line)
            }
        }
        "NotebookEdit" | "notebook_edit" => input("new_source")
            .and_then(Value::as_str)
            .map(str::to_string),
        "multi_replace_file_content" => before.as_deref().and_then(|text| {
            let mut cur = plain(text);
            let chunks = agy_arg("ReplacementChunks").and_then(Value::as_array)?;
            let mut parsed = Vec::with_capacity(chunks.len());
            for chunk in chunks {
                let old = chunk.get("TargetContent").and_then(Value::as_str)?;
                let new = chunk.get("ReplacementContent").and_then(Value::as_str)?;
                let all = chunk
                    .get("AllowMultiple")
                    .or_else(|| chunk.get("ReplaceAll"))
                    .and_then(Value::as_bool)
                    == Some(true);
                let start_line = chunk
                    .get("StartLine")
                    .and_then(Value::as_u64)
                    .and_then(|n| usize::try_from(n).ok());
                let end_line = chunk
                    .get("EndLine")
                    .and_then(Value::as_u64)
                    .and_then(|n| usize::try_from(n).ok());
                parsed.push((start_line, end_line, old, new, all));
            }
            // Apply ranged chunks from bottom to top so line-count changes do
            // not shift the StartLine/EndLine of earlier chunks.
            parsed.sort_by(|a, b| match (a.0, b.0) {
                (Some(sa), Some(sb)) => sb.cmp(&sa),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            });
            for (start_line, end_line, old, new, all) in parsed {
                cur = apply_range(&cur, &plain(old), &plain(new), all, start_line, end_line);
            }
            Some(cur)
        }),
        _ => None,
    };
    let Some(after) = after else {
        return false;
    };
    let declared = match record::declared_root(&repository) {
        Ok(declared) => declared,
        Err(reason) => {
            if !legacy_run {
                refuse(
                    event,
                    &format!(
                        "meow-loop: the record root can't be read while a run is active, so {tool} is denied ({reason}) (REQ-2372)"
                    ),
                );
                return true;
            }
            return false;
        }
    };
    let root = resolved(&repository.join(declared));
    let decided = match record::decided_by_edit_with_gate(
        &repository,
        &root,
        target,
        before.as_deref(),
        &after,
    ) {
        Ok(found) => found,
        Err(reason) => {
            if !legacy_run {
                refuse(
                    event,
                    &format!(
                        "meow-loop: the record layout can't be loaded while a run is active, so {tool} is denied ({reason}) (REQ-2372)"
                    ),
                );
                return true;
            }
            return false;
        }
    };
    let Some((status, gate)) = decided else {
        return false;
    };
    if legacy_run {
        refuse(
            event,
            &format!(
                "meow-loop: {tool} of {} would set its status to {status}, a decided status, and a run never decides one; a person approves (REQ-0888)",
                target.display()
            ),
        );
        return true;
    } else if let (Some(gates), Some(gate)) = (session_gates, gate)
        && !gates.iter().any(|allowed| allowed == gate)
    {
        refuse(
            event,
            &format!(
                "meow-loop: {tool} of {} would set its status to {status}, crossing the {gate} gate, which the posture's gates don't name (REQ-2372)",
                target.display()
            ),
        );
        return true;
    }
    false
}

/// Denies the call with `reason`, and where the session holds an active
/// run, adds the denial to the run's report as a thing it couldn't do, so
/// the report's list is built from the denials themselves (REQ-2386).
pub(crate) fn refuse(event: &Value, reason: &str) {
    crate::hook::deny_for(event, reason);
    if let Some(dir) = active_dir(event) {
        report(&dir, reason);
    }
}

/// Appends one line to a run's `report.md`, naming a thing the run couldn't
/// do. A line the report already holds isn't written again, because a gate
/// the run declined is found again on every iteration. A report that can't
/// be written leaves the hook's answer as it is.
fn report(dir: &Path, what: &str) {
    use std::io::Write;
    let line = format!("- couldn't: {what}\n");
    let path = dir.join("report.md");
    if std::fs::read_to_string(&path).is_ok_and(|text| text.contains(&line)) {
        return;
    }
    let _ = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&path)
        .and_then(|mut file| file.write_all(line.as_bytes()));
}

/// The directory of the active run of the session the hook input names, in
/// the work tree the hook runs in.
fn active_dir(event: &Value) -> Option<PathBuf> {
    let session = crate::hook::session_id(event)?;
    let root = profile::repository_root_from(&crate::hook::cwd(event));
    active_run(&ledger::runs_dir(&root)?, session)
}

/// Whether a command's text starts a run: a word ending in `meow-loop`
/// followed by `start`, or a word ending in `paw` or the earlier `meow`
/// followed by `loop start`, because an install older than ADR-2920 keeps
/// the old spelling.
/// It reads the text and not what the text expands to, so it catches a
/// path-qualified runner and one inside `bash -c`, and misses a name hidden
/// in a script, a variable or a command substitution, or split by quotes or
/// a backslash (SPC-1201). A redirect is dropped wherever it stands, because the shell
/// passes the words around it on as they are.
fn starts_a_run(command: &str) -> bool {
    let raw = command
        .split(|c: char| c.is_whitespace() || "'\"`;|()\\".contains(c))
        .filter(|w| !w.is_empty());
    let mut words: Vec<&str> = Vec::new();
    let mut target = false;
    for word in raw {
        // A runner's name is never taken as a redirect's target, because
        // a `>` the split separated from what follows it, as in `'>'; x`,
        // isn't one.
        if std::mem::take(&mut target)
            && !word.ends_with("meow-loop")
            && !word.ends_with("meow")
            && !word.ends_with("paw")
        {
            continue;
        }
        match word.find(['<', '>']) {
            Some(at) => {
                let (before, redirect) = word.split_at(at);
                let before = before.trim_matches('&');
                // A descriptor, by number or by name as in `{fd}>`, belongs
                // to the redirect.
                let descriptor = before.bytes().all(|b| b.is_ascii_digit())
                    || (before.starts_with('{') && before.ends_with('}'));
                if !before.is_empty() && !descriptor {
                    words.push(before);
                }
                // A redirect with nothing after its operator takes the next
                // word as its target, as in `> out.log`; `2>&1` takes none.
                target = redirect.trim_start_matches(['<', '>', '&']).is_empty();
            }
            None => words.extend(word.split('&').filter(|w| !w.is_empty())),
        }
    }
    words
        .windows(2)
        .any(|pair| pair[0].ends_with("meow-loop") && pair[1] == "start")
        || words.windows(3).any(|three| {
            (three[0].ends_with("paw") || three[0].ends_with("meow"))
                && three[1] == "loop"
                && three[2] == "start"
        })
}

// The run that lives in the session (SPC-1201, EPC-2300).

const START_COMMAND: &str = "/meow-loop:run";
const DEPRECATION: &str =
    "meow-loop start is deprecated: a run now lives in the session, so type /meow-loop:run there";

/// The prompt every iteration of a run is given, the same bytes each time
/// (REQ-3702).
fn frozen_prompt(id: &str, progress: &Path) -> String {
    format!(
        "meow-loop run {id}: run /meow-flow:run once and carry the chain to its next stop. Read {} first and update it before you finish. The record decides when this run ends; you don't.",
        progress.display()
    )
}

/// What a hook reads on standard input, or null where it isn't JSON.
fn read_event() -> Value {
    crate::hook::read_json().unwrap_or(Value::Null)
}

/// A hook that has nothing to inject says one line and lets the session go on.
fn say_only(event: &Value, message: &str) {
    crate::hook::system_message_for(event, message);
}

/// A run's directory that holds a run of `session` with no ending, newest first.
fn active_run(runs: &Path, session: &str) -> Option<PathBuf> {
    let mut ids: Vec<PathBuf> = std::fs::read_dir(runs)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    ids.sort();
    ids.into_iter().rev().find(|dir| {
        std::fs::read_to_string(dir.join("run.toml"))
            .ok()
            .and_then(|text| text.parse::<toml::Table>().ok())
            .is_some_and(|table| {
                table.get("session_id").and_then(toml::Value::as_str) == Some(session)
                    && !table.contains_key("ending")
            })
    })
}

/// Writes an ending into a run's `run.toml` atomically, updating `.seal`.
/// Does nothing if an ending is already recorded so a concurrent `stop` never
/// overwrites a person's cancellation. Callers hold `state_lock` on `runs`.
fn end_run(dir: &Path, ending: &str, extra: &[(&str, &str)]) -> Result<(), String> {
    let file = dir.join("run.toml");
    let text = std::fs::read_to_string(&file)
        .map_err(|error| format!("can't read {}: {error}", file.display()))?;
    let mut table: toml::Table = text
        .parse()
        .map_err(|error| format!("can't read {}: {error}", file.display()))?;
    if table.contains_key("ending") {
        return Ok(());
    }
    table.insert("ending".into(), ending.into());
    table.insert("ended_at".into(), ledger::now().into());
    for (key, value) in extra {
        table.insert((*key).into(), (*value).into());
    }
    let bytes = table.to_string().into_bytes();
    // Write `run.toml` (with `ending`) before `.seal` so lockless `guard`
    // readers immediately see the run as ended rather than active with a
    // mismatched seal.
    write_atomic(&file, &bytes)?;
    write_atomic(
        &dir.join(".seal"),
        format!("{}\n", sha256(&bytes)).as_bytes(),
    )
}

/// What a start command's bounds come to (REQ-3724, REQ-3726, REQ-3730).
struct Bounds {
    iterations: i64,
    hours: f64,
    iterations_default: bool,
    hours_default: bool,
    /// A `--tokens` the command still carries, with its value where it has
    /// one, which holds no bound.
    tokens: Option<String>,
}

const DEFAULT_ITERATIONS: i64 = 10;
const DEFAULT_HOURS: f64 = 4.0;

/// The bounds a start names, each omitted one at its default, or one line for
/// each that isn't a number above 0 written in digits.
fn bounds(words: &[&str]) -> Result<Bounds, Vec<String>> {
    // `Some(None)` is a flag named with no value after it.
    let mut found: [Option<Option<&str>>; 3] = [None; 3];
    let names = ["--iterations", "--hours", "--tokens"];
    let mut errors = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let (flag, inline) = match words[i].split_once('=') {
            Some((flag, value)) => (flag, Some(value)),
            None => (words[i], None),
        };
        match names.iter().position(|name| *name == flag) {
            Some(at) => {
                let value = match inline {
                    Some(value) => Some(value),
                    None => {
                        i += 1;
                        words.get(i).copied()
                    }
                };
                found[at] = Some(value);
            }
            None => errors.push(format!("unresolved: /meow-loop:run doesn't take {flag}")),
        }
        i += 1;
    }
    let mut result = Bounds {
        iterations: DEFAULT_ITERATIONS,
        hours: DEFAULT_HOURS,
        iterations_default: true,
        hours_default: true,
        tokens: found[2].map(|value| value.unwrap_or_default().to_string()),
    };
    for (at, name) in names.iter().enumerate().take(2) {
        let Some(value) = found[at] else {
            continue;
        };
        let value = value.unwrap_or("");
        match at {
            0 => {
                let digits = !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
                match value.parse::<i64>() {
                    Ok(number) if digits && number >= 1 => {
                        result.iterations = number;
                        result.iterations_default = false;
                    }
                    _ => errors.push(format!(
                        "unresolved: {name} {value} is not a number above 0"
                    )),
                }
            }
            _ => {
                let (whole, fraction) = value.split_once('.').unwrap_or((value, "0"));
                let decimal = [whole, fraction]
                    .iter()
                    .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
                let parsed = if decimal {
                    value
                        .parse::<f64>()
                        .ok()
                        .filter(|n| n.is_finite() && *n > 0.0 && (*n * 3_600.0).is_finite())
                } else {
                    None
                };
                match parsed {
                    Some(number) => {
                        result.hours = number;
                        result.hours_default = false;
                    }
                    None => errors.push(format!(
                        "unresolved: {name} {value} is not a number above 0"
                    )),
                }
            }
        }
    }
    if errors.is_empty() {
        Ok(result)
    } else {
        Err(errors)
    }
}

/// The `UserPromptSubmit` hook: it starts a run where the person typed the
/// start command, and cancels the session's active run on any other prompt
/// (REQ-3700, REQ-3728, REQ-3712, REQ-0890).
fn prompt() -> u8 {
    let event = read_event();
    let agy = crate::hook::is_agy(&event);
    if agy && crate::hook::stop_active(&event) {
        crate::hook::empty_ok_for(&event);
        return FINISHED;
    }
    let raw_prompt = crate::hook::prompt(&event).unwrap_or("").trim();
    let text = if let Some((_, rest)) = raw_prompt.split_once("<USER_REQUEST>") {
        rest.trim()
            .split_once("</USER_REQUEST>")
            .map_or(rest.trim(), |(inner, _)| inner.trim())
            .to_string()
    } else {
        raw_prompt.to_string()
    };
    let session = crate::hook::session_id(&event).unwrap_or("").to_string();
    let words: Vec<&str> = text.split_whitespace().collect();
    let is_start = words.first() == Some(&START_COMMAND);
    let root = profile::repository_root_from(&crate::hook::cwd(&event));
    let runs = ledger::runs_dir(&root);
    if agy
        && let Some(runs_dir) = &runs
        && !session.is_empty()
        && let Some(dir) = active_run(runs_dir, &session)
    {
        let id = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let current_steps = crate::hook::initial_num_steps(&event);
        let turn_file = dir.join(".agy-turn");
        let turn_marker = std::fs::read_to_string(&turn_file)
            .ok()
            .map(|s| s.trim().to_string());
        let is_frozen_continuation =
            !id.is_empty() && text.starts_with(&format!("meow-loop run {id}:"));
        if turn_marker.as_deref() == Some("continuing") && (is_start || is_frozen_continuation) {
            let next = current_steps.map_or_else(String::new, |n| format!("{n}\n"));
            let _ = write_atomic(&turn_file, next.as_bytes());
            crate::hook::empty_ok_for(&event);
            return FINISHED;
        }
        let saved_steps = turn_marker
            .as_deref()
            .and_then(|s| s.parse::<u64>().ok())
            .or_else(|| {
                std::fs::read_to_string(dir.join("run.toml"))
                    .ok()
                    .and_then(|t| t.parse::<toml::Table>().ok())
                    .and_then(|tbl| {
                        tbl.get("initial_num_steps")
                            .and_then(toml::Value::as_integer)
                            .and_then(|n| u64::try_from(n).ok())
                    })
            });
        let same_turn = saved_steps.is_some() && saved_steps == current_steps;
        if same_turn || is_frozen_continuation {
            crate::hook::empty_ok_for(&event);
            return FINISHED;
        }
    }
    if !is_start {
        let mut said = false;
        if let Some(runs) = &runs
            && !session.is_empty()
            && runs.exists()
        {
            let _guard = match state_lock(runs) {
                Ok(guard) => guard,
                Err(reason) => {
                    say_only(&event, &format!("unresolved: {reason}"));
                    return FINISHED;
                }
            };
            if let Some(dir) = active_run(runs, &session) {
                let id = dir
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                match end_run(&dir, "cancelled", &[("cancelled_by", "person")]) {
                    Ok(()) => say_only(
                        &event,
                        &format!("meow-loop run {id} ended: cancelled by the person"),
                    ),
                    Err(reason) => say_only(&event, &format!("unresolved: {reason}")),
                }
                said = true;
            }
        }
        if !said {
            crate::hook::empty_ok_for(&event);
        }
        return FINISHED;
    }
    let refuse = |lines: Vec<String>| {
        say_only(&event, &lines.join("\n"));
        FINISHED
    };
    let held = match bounds(&words[1..]) {
        Ok(held) => held,
        Err(errors) => return refuse(errors),
    };
    let (iterations, hours) = (held.iterations, held.hours);
    if session.is_empty() {
        return refuse(vec!["unresolved: the hook input names no session".into()]);
    }
    if !in_work_tree_at(&root) {
        return refuse(vec!["unresolved: not a git work tree".into()]);
    }
    if ledger::state_off() {
        return refuse(vec![
            "unresolved: state writing is off, and a run needs state".into(),
        ]);
    }
    let Some(runs) = runs else {
        return refuse(vec![format!("unresolved: {}", ledger::no_state_reason())]);
    };
    if active_run(&runs, &session).is_some() {
        return refuse(vec![
            "unresolved: a run already holds this work tree".into(),
        ]);
    }
    let posture = match unattended::posture(&root) {
        Ok(posture) => posture,
        Err(refusals) => return refuse(refusals),
    };
    if let Some(mode) = event.get("permission_mode").and_then(Value::as_str)
        && mode != posture.mode
    {
        return refuse(vec![format!(
            "unresolved: the session is in {mode}, and the posture declares {}",
            posture.mode
        )]);
    }
    let (requirements, defects) = match record::open_counts(&root) {
        Ok(counts) => counts,
        Err(reason) => {
            return refuse(vec![format!(
                "unresolved: the record can't be read: {reason}"
            )]);
        }
    };
    if let Err(error) = std::fs::create_dir_all(&runs) {
        return refuse(vec![format!(
            "unresolved: can't create a run in {}: {error}",
            runs.display()
        )]);
    }
    let _state = match state_lock(&runs) {
        Ok(lock) => lock,
        Err(reason) => return refuse(vec![format!("unresolved: {reason}")]),
    };
    if active_run(&runs, &session).is_some() {
        return refuse(vec![
            "unresolved: a run already holds this work tree".into(),
        ]);
    }
    let dir = match new_run_dir(&runs) {
        Ok(dir) => dir,
        Err(error) => {
            return refuse(vec![format!(
                "unresolved: can't create a run in {}: {error}",
                runs.display()
            )]);
        }
    };
    let id = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let progress = dir.join("progress").join("progress.md");
    let mut table = toml::Table::new();
    table.insert("session_id".into(), session.clone().into());
    table.insert("iterations".into(), iterations.into());
    table.insert("hours".into(), hours.into());
    table.insert("started_by".into(), "person".into());
    table.insert("permission_mode".into(), posture.mode.clone().into());
    table.insert(
        "gates".into(),
        toml::Value::Array(
            posture
                .gates
                .iter()
                .cloned()
                .map(toml::Value::String)
                .collect(),
        ),
    );
    // `false` is a run that releases nothing (REQ-3722).
    table.insert(
        "release".into(),
        match &posture.release {
            Some(command) => toml::Value::String(command.clone()),
            None => toml::Value::Boolean(false),
        },
    );
    table.insert("amend_approved".into(), posture.amend_approved.into());
    table.insert("started_at".into(), ledger::now().into());
    table.insert("open_requirements".into(), (requirements as i64).into());
    table.insert("open_defects".into(), (defects as i64).into());
    table.insert("tree".into(), ledger::tree_id(&root).into());
    table.insert(
        "profile_sha256".into(),
        file_digest(&root.join(".meowpaw").join("profile.toml")).into(),
    );
    table.insert(
        "settings_sha256".into(),
        file_digest(&root.join(".claude").join("settings.json")).into(),
    );
    table.insert(
        "agents_hooks_sha256".into(),
        file_digest(&root.join(".agents").join("hooks.json")).into(),
    );
    table.insert(
        "agents_plugins_sha256".into(),
        file_digest(&root.join(".agents").join("plugins.json")).into(),
    );
    if let Some(steps) = crate::hook::initial_num_steps(&event)
        && let Ok(steps_i64) = i64::try_from(steps)
    {
        table.insert("initial_num_steps".into(), steps_i64.into());
    }
    let run_bytes = table.to_string().into_bytes();
    let seal = format!("{}\n", sha256(&run_bytes));
    let written = std::fs::create_dir(dir.join("progress"))
        .map_err(|error| format!("can't create {}/progress: {error}", dir.display()))
        .and_then(|()| write(&progress, b""))
        .and_then(|()| write(&dir.join("report.md"), b""))
        .and_then(|()| write_atomic(&dir.join(".seal"), seal.as_bytes()))
        .and_then(|()| write_atomic(&dir.join("run.toml"), &run_bytes));
    if let Err(reason) = written {
        let _ = std::fs::remove_dir_all(&dir);
        return refuse(vec![format!(
            "unresolved: can't create a run in {}: {reason}",
            runs.display()
        )]);
    }
    // Old runs go only once the new one is whole, so a refused start removes none.
    let _ = remove_old_runs(&runs, &dir);
    let said = |is_default: bool| if is_default { " (default)" } else { "" };
    let notice = match &held.tokens {
        Some(value) => format!(
            " --tokens{} is no longer a bound: a run ends on its iterations and its hours only, and the flag is dropped in the release after this one.",
            if value.is_empty() {
                String::new()
            } else {
                format!(" {value}")
            }
        ),
        None => String::new(),
    };
    let context = format!(
        "A meow-loop run {id} has started in this session: {iterations} iterations and {hours} hours, as --iterations {iterations}{} and --hours {hours}{}.{notice} Its progress file is {}. First iteration: {}",
        said(held.iterations_default),
        said(held.hours_default),
        progress.display(),
        frozen_prompt(&id, &progress)
    );
    crate::hook::user_prompt_context_for(&event, &context, &format!("meow-loop run {id} started"));
    FINISHED
}

/// A UTC time written as `YYYY-MM-DDTHH:MM:SSZ`, in seconds since 1970.
fn epoch(iso: &str) -> Option<i64> {
    let core = iso.strip_suffix('Z')?;
    let (date, time) = core.split_once('T')?;
    let mut d = date.split('-');
    let (y, m, day) = (
        d.next()?.parse::<i64>().ok()?,
        d.next()?.parse::<i64>().ok()?,
        d.next()?.parse::<i64>().ok()?,
    );
    if d.next().is_some() {
        return None;
    }
    let mut t = time.split(':');
    let (h, mi, s) = (
        t.next()?.parse::<i64>().ok()?,
        t.next()?.parse::<i64>().ok()?,
        t.next()?.parse::<i64>().ok()?,
    );
    if t.next().is_some() {
        return None;
    }
    if !(1970..=9999).contains(&y)
        || !(1..=12).contains(&m)
        || !(0..=23).contains(&h)
        || !(0..=59).contains(&mi)
        || !(0..=60).contains(&s)
    {
        return None;
    }
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let max_day = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        _ => return None,
    };
    if !(1..=max_day).contains(&day) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146_097 + doe - 719_468) * 86_400 + h * 3_600 + mi * 60 + s)
}

/// The `Stop` hook: after every turn it logs the iteration, checks the five
/// endings in the order SPC-1201 gives, and otherwise blocks the stop with the
/// frozen prompt. A state it can't read allows the stop and ends nothing, so
/// the run reads as interrupted and never goes on past a bound it couldn't
/// check (REQ-3702, REQ-3704, REQ-3706, REQ-3724, REQ-3710).
fn stop() -> u8 {
    let event = read_event();
    let session = crate::hook::session_id(&event).unwrap_or("").to_string();
    let root = profile::repository_root_from(&crate::hook::cwd(&event));
    let Some(runs) = ledger::runs_dir(&root) else {
        crate::hook::empty_ok_for(&event);
        return FINISHED;
    };
    if !runs.exists() {
        crate::hook::empty_ok_for(&event);
        return FINISHED;
    }
    let unresolved = |what: String| {
        say_only(&event, &format!("unresolved: {what}"));
        FINISHED
    };
    let _state = match state_lock(&runs) {
        Ok(lock) => lock,
        Err(reason) => return unresolved(reason),
    };
    let Some(dir) = active_run(&runs, &session) else {
        crate::hook::empty_ok_for(&event);
        return FINISHED;
    };
    let id = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let file = dir.join("run.toml");
    // Verify the seal over `run.toml`, `.meowpaw/profile.toml` and
    // `.claude/settings.json` so a tampered run never continues past altered
    // terms or posture (REQ-0874, REQ-0876, REQ-2372).
    let table = match verify_run_seal(&dir, &root) {
        Ok(table) => table,
        Err(reason) => return unresolved(reason),
    };
    let number = |key: &str| -> Option<f64> {
        table
            .get(key)
            .and_then(|v| v.as_float().or_else(|| v.as_integer().map(|i| i as f64)))
    };
    let (Some(iterations), Some(hours)) = (number("iterations"), number("hours")) else {
        return unresolved(format!("{} holds no bounds", file.display()));
    };
    if !iterations.is_finite()
        || iterations < 1.0
        || !hours.is_finite()
        || hours <= 0.0
        || !(hours * 3_600.0).is_finite()
    {
        return unresolved(format!("{} holds invalid bounds", file.display()));
    }
    // A draft at a gate the posture doesn't name is a gate the run declined,
    // so the report lists it whatever the iteration said (REQ-2386).
    let gates: Vec<&str> = table
        .get("gates")
        .and_then(toml::Value::as_array)
        .map(|gates| gates.iter().filter_map(toml::Value::as_str).collect())
        .unwrap_or_default();
    for (record, gate, at) in record::waiting_at_gates(&root) {
        if !gates.contains(&gate) {
            report(
                &dir,
                &format!(
                    "{record} waits at {at}, which the posture's gates don't name, so a person decides it"
                ),
            );
        }
    }
    let Some(started) = table
        .get("started_at")
        .and_then(toml::Value::as_str)
        .and_then(epoch)
    else {
        return unresolved(format!("{} holds no valid started_at", file.display()));
    };
    let (requirements, defects) = match record::open_counts(&root) {
        Ok(counts) => counts,
        Err(reason) => return unresolved(format!("the record can't be read: {reason}")),
    };
    let tree = ledger::tree_id(&root);
    let progress = dir.join("progress").join("progress.md");
    let hash = sha256(&std::fs::read(&progress).unwrap_or_default());
    let log = dir.join("log.jsonl");
    let earlier: Vec<Value> = std::fs::read_to_string(&log)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let last = earlier.last();
    let text_of = |value: Option<&Value>, key: &str| -> Option<String> {
        value
            .and_then(|v| v.get(key))
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    let count_of = |value: Option<&Value>, key: &str| -> Option<u64> {
        value.and_then(|v| v.get(key)).and_then(Value::as_u64)
    };
    let tree_before = text_of(last, "tree_after")
        .or_else(|| {
            table
                .get("tree")
                .and_then(toml::Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_default();
    let requirements_before = count_of(last, "open_requirements").or_else(|| {
        table
            .get("open_requirements")
            .and_then(toml::Value::as_integer)
            .map(|n| n as u64)
    });
    let defects_before = count_of(last, "open_defects").or_else(|| {
        table
            .get("open_defects")
            .and_then(toml::Value::as_integer)
            .map(|n| n as u64)
    });
    let hash_before = text_of(last, "progress_hash").unwrap_or_else(|| sha256(b""));
    let changed = hash != hash_before;
    let unchanged = tree == tree_before
        && Some(requirements as u64) == requirements_before
        && Some(defects as u64) == defects_before
        && !changed;
    let n = earlier.len() as u64 + 1;
    let line = json!({
        "iteration": n,
        "tree_before": tree_before,
        "tree_after": tree,
        "open_requirements": requirements,
        "open_defects": defects,
        "progress_changed": changed,
        "progress_hash": hash,
        "unchanged": unchanged,
    });
    let written = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
        .and_then(|mut f| writeln!(f, "{line}"));
    if let Err(error) = written {
        return unresolved(format!("can't write {}: {error}", log.display()));
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let elapsed = (now - started) as f64;
    let previous_unchanged = last
        .and_then(|l| l.get("unchanged"))
        .and_then(Value::as_bool)
        == Some(true);
    let ending = if requirements == 0 && defects == 0 {
        Some("finished")
    } else if (n as f64) >= iterations {
        Some("ceiling")
    } else if elapsed >= hours * 3_600.0 {
        Some("time")
    } else if unchanged && previous_unchanged {
        Some("stuck")
    } else {
        None
    };
    match ending {
        Some(ending) => {
            if let Err(reason) = end_run(&dir, ending, &[]) {
                return unresolved(reason);
            }
            let named = if ending == "stuck" {
                format!(
                    ": two iterations in a row changed nothing, with {requirements} requirements and {defects} defects open"
                )
            } else {
                String::new()
            };
            say_only(
                &event,
                &format!("meow-loop run {id} ended: {ending}{named}"),
            );
        }
        None => {
            if crate::hook::is_agy(&event) {
                let _ = write_atomic(&dir.join(".agy-turn"), b"continuing\n");
            }
            crate::hook::stop_block_for(&event, &frozen_prompt(&id, &progress));
        }
    }
    FINISHED
}

/// `meow-loop purge`: removes every run of this work tree.
fn purge() -> u8 {
    let root = profile::repository_root();
    let Some(runs) = ledger::runs_dir(&root) else {
        println!("unresolved: {}", ledger::no_state_reason());
        return UNRESOLVED;
    };
    let mut removed = 0;
    for entry in std::fs::read_dir(&runs).into_iter().flatten().flatten() {
        if entry.path().is_dir() && std::fs::remove_dir_all(entry.path()).is_ok() {
            removed += 1;
        }
    }
    println!("removed {removed} runs");
    FINISHED
}

/// The words of a command's text, split as the runner check reads them.
fn command_words(command: &str) -> Vec<&str> {
    let raw = command
        .split(|c: char| c.is_whitespace() || "'\"`;|()\\".contains(c))
        .filter(|w| !w.is_empty());
    let mut words: Vec<&str> = Vec::new();
    for word in raw {
        words.extend(word.split('&').filter(|w| !w.is_empty()));
    }
    words
}

/// Whether `path` falls inside `.meowpaw/`, `.claude/` or a protected path
/// under `<state>/meowpaw/runs/` (everything except the active run's own
/// `progress/progress.md` and `report.md`).
fn protected_path_label(
    candidate: &Path,
    tree: &Path,
    runs_root: Option<&Path>,
    active_run_dir: &Path,
) -> Option<&'static str> {
    let target = resolved(candidate);
    if path_starts_with(&target, &tree.join(".meowpaw")) {
        return Some(".meowpaw/");
    }
    if path_starts_with(&target, &tree.join(".claude")) {
        return Some(".claude/");
    }
    if path_starts_with(&target, &tree.join(".agents")) {
        return Some(".agents/");
    }
    if let Some(runs) = runs_root
        && path_starts_with(&target, runs)
        && !path_eq(
            &target,
            &active_run_dir.join("progress").join("progress.md"),
        )
        && !path_eq(&target, &active_run_dir.join("report.md"))
    {
        return Some("the runs directory");
    }
    None
}

/// Checks whether a Bash command redirects output to or runs a mutating utility
/// against `.meowpaw/`, `.claude/` or a protected path under the runs directory
/// while an active run holds the session, including across `>|`, no-space `>`,
/// `<>`, subshells, groups, `bash -c`/`sh -c`, `cd <dir> && ...` and attached
/// `-t<dir>` flags (REQ-0874, REQ-3718).
fn bash_mutates_protected(
    command: &str,
    root: &Path,
    start_cwd: &Path,
    active_run_dir: &Path,
) -> Option<String> {
    let tree = resolved(root);
    let runs_root = ledger::runs_root().map(|r| resolved(&r));
    let active = resolved(active_run_dir);
    let start_cwd = resolved(start_cwd);
    let check = |raw: &str, base: &Path| -> Option<String> {
        if raw.is_empty() || raw.starts_with('-') {
            return None;
        }
        let path = Path::new(raw);
        let full = if path.is_absolute() {
            path.to_path_buf()
        } else {
            base.join(path)
        };
        protected_path_label(&full, &tree, runs_root.as_deref(), &active).map(|label| {
            format!(
                "meow-loop: a Bash write targeting {label} is denied while a run is active, so the run can't change its posture, settings or terms (REQ-0874, REQ-3718)"
            )
        })
    };
    for cmd in unattended::parse_shell_commands(command, &start_cwd) {
        let cwd = cmd.cwd_override.as_deref().unwrap_or(&start_cwd);
        for target in &cmd.output_redirects {
            if let Some(reason) = check(target, cwd) {
                return Some(reason);
            }
        }
        let Some(prog_raw) = cmd.words.first() else {
            continue;
        };
        let prog = prog_raw.rsplit(['/', '\\']).next().unwrap_or("");
        let args = &cmd.words[1..];
        let mutates_all_args = matches!(
            prog,
            "rm" | "mv"
                | "tee"
                | "chmod"
                | "chown"
                | "truncate"
                | "touch"
                | "shred"
                | "unlink"
                | "mkdir"
                | "rmdir"
        );
        let mutates_in_place = matches!(prog, "sed" | "perl" | "ruby" | "awk" | "gawk")
            && args.iter().any(|a| {
                a == "--in-place"
                    || a.starts_with("--in-place=")
                    || (a.starts_with('-') && !a.starts_with("--") && a[1..].contains('i'))
            });
        if mutates_all_args || mutates_in_place {
            let mut j = 0;
            while j < args.len() {
                let arg = args[j].as_str();
                if arg == "-t" || arg == "--target-directory" {
                    if let Some(dir) = args.get(j + 1)
                        && let Some(reason) = check(dir, cwd)
                    {
                        return Some(reason);
                    }
                    j += 2;
                    continue;
                }
                if let Some(dir) = arg
                    .strip_prefix("--target-directory=")
                    .or_else(|| arg.strip_prefix("-t").filter(|d| !d.is_empty()))
                {
                    if let Some(reason) = check(dir, cwd) {
                        return Some(reason);
                    }
                } else if let Some(reason) = check(arg, cwd) {
                    return Some(reason);
                }
                j += 1;
            }
        } else if prog == "dd" {
            for arg in args {
                if let Some(dest) = arg.strip_prefix("of=")
                    && let Some(reason) = check(dest, cwd)
                {
                    return Some(reason);
                }
            }
        } else if matches!(prog, "cp" | "ln" | "install") {
            let mut target_dir = None;
            let mut create_dirs = false;
            let mut positional = Vec::new();
            let mut j = 0;
            while j < args.len() {
                let a = args[j].as_str();
                if a == "-t" || a == "--target-directory" {
                    target_dir = args.get(j + 1).map(String::as_str);
                    j += 2;
                    continue;
                }
                if matches!(
                    a,
                    "-S" | "--suffix"
                        | "-m"
                        | "--mode"
                        | "-o"
                        | "--owner"
                        | "-g"
                        | "--group"
                        | "-Z"
                        | "--context"
                ) {
                    j += 2;
                    continue;
                }
                if let Some(dir) = a
                    .strip_prefix("--target-directory=")
                    .or_else(|| a.strip_prefix("-t").filter(|d| !d.is_empty()))
                {
                    target_dir = Some(dir);
                } else if prog == "install"
                    && (a == "-d"
                        || a == "--directory"
                        || (a.starts_with('-') && !a.starts_with("--") && a[1..].contains('d')))
                {
                    create_dirs = true;
                } else if !a.starts_with('-') {
                    positional.push(a);
                }
                j += 1;
            }
            if let Some(dir) = target_dir
                && let Some(reason) = check(dir, cwd)
            {
                return Some(reason);
            }
            if create_dirs {
                for dir in &positional {
                    if let Some(reason) = check(dir, cwd) {
                        return Some(reason);
                    }
                }
            } else {
                for dest in positional.iter().skip(1) {
                    if let Some(reason) = check(dest, cwd) {
                        return Some(reason);
                    }
                }
            }
        }
    }
    None
}

/// The reason the declared posture denies a tool call, while the session has
/// an active run: a tampered seal, a write of the profile or the session's
/// settings, a push that names the trunk, `HEAD` or no branch, a `paw approve`
/// outside the declared gates, a Bash write to protected paths, and a write of
/// an approved requirement or decision where `amend_approved` is false
/// (REQ-3718, REQ-2372, REQ-2406). The seal and posture are verified on every
/// call, failing closed if the seal breaks or the profile becomes unreadable
/// while a run is active (REQ-0874, REQ-2388).
fn posture_denial(event: &Value) -> Option<String> {
    let session = crate::hook::session_id(event)?;
    let base_cwd = crate::hook::cwd(event);
    let root = profile::repository_root_from(&base_cwd);
    let active_run_dir = active_run(&ledger::runs_dir(&root)?, session)?;
    if let Err(reason) = verify_run_seal(&active_run_dir, &root) {
        return Some(format!(
            "meow-loop: {reason}; tool calls are denied until the run ends (REQ-0874, REQ-2372)"
        ));
    }
    let posture = match unattended::posture(&root) {
        Ok(posture) => posture,
        Err(refusals) => {
            return Some(format!(
                "meow-loop: the posture can't be read while a run is active, so tool calls are denied until it is fixed ({}) (REQ-2388, REQ-3718)",
                refusals.join("; ")
            ));
        }
    };
    if let Some(command) = crate::hook::tool_command(event) {
        if !posture.amend_approved && unattended::withdraws(command) {
            return Some(
                "meow-loop: `paw withdraw` is denied while a run is active and its posture doesn't allow amending an approved record (REQ-2406)"
                    .to_string(),
            );
        }
        if let Some(reason) = unattended::approves_denied(command, &posture.gates) {
            return Some(reason);
        }
        if unattended::push_denied(command, &posture.trunk) {
            return Some(format!(
                "meow-loop: a push that names {}, HEAD or no branch is denied while a run is active, so the run lands work through a pull request (REQ-3718)",
                posture.trunk
            ));
        }
        return bash_mutates_protected(command, &root, &base_cwd, &active_run_dir);
    }
    let path = tool_file_path(event)?;
    let target = resolve_from(&base_cwd, path);
    let tree = resolved(&root);
    for protected in [".meowpaw", ".claude", ".agents"] {
        if path_starts_with(&target, &tree.join(protected)) {
            return Some(format!(
                "meow-loop: a write under {protected}/ is denied while a run is active, so the run can't change its own posture or the session's settings (REQ-3718)"
            ));
        }
    }
    if !posture.amend_approved {
        let declared = match record::declared_root(&root) {
            Ok(declared) => declared,
            Err(reason) => {
                return Some(format!(
                    "meow-loop: the record root can't be read while a run is active, so writes are denied ({reason}) (REQ-2406)"
                ));
            }
        };
        let record_root = resolved(&root.join(declared));
        if unattended::approved(&record_root)
            .iter()
            .any(|approved| path_eq(&resolved(approved), &target))
        {
            return Some(format!(
                "meow-loop: a write of {} is denied, because it holds an approved requirement or decision and the posture doesn't let a run amend or withdraw one; write a new record that amends it (REQ-2406)",
                target.display()
            ));
        }
    }
    None
}

/// Whether the session the hook input names has an active run in the work
/// tree the hook runs in.
pub(crate) fn run_is_active(event: &Value) -> bool {
    let Some(session) = crate::hook::session_id(event) else {
        return false;
    };
    let root = profile::repository_root_from(&crate::hook::cwd(event));
    ledger::runs_dir(&root).is_some_and(|runs| active_run(&runs, session).is_some())
}

/// Whether a command's text names the runner at all: a word ending in
/// `meow-loop`, or `paw` or the earlier `meow` followed by `loop` (REQ-2660).
fn names_the_runner(command: &str) -> bool {
    let words = command_words(command);
    words.iter().any(|w| w.ends_with("meow-loop"))
        || words.windows(2).any(|pair| {
            (pair[0].ends_with("paw") || pair[0].ends_with("meow")) && pair[1] == "loop"
        })
}

/// What each subcommand determines, what a person reads in its place, and its
/// kinds of line (SPC-1080).
pub(crate) const HELP: [crate::help::Entry; 5] = [
    crate::help::Entry {
        name: "start",
        determines: "the whole run of a step from a terminal, which the session's `/meow-loop:run` replaces",
        by_hand: "type `/meow-loop:run` in the session, or run `/meow-flow:run` again until `paw status` names nothing to do",
        lines: "meow-loop usage: unresolved: run removed step iteration not the two format: lint: check: test: build: <text>",
        json: "",
    },
    crate::help::Entry {
        name: "guard",
        determines: "whether a tool call of a run is denied by its posture",
        by_hand: "read the run's `[unattended]` posture and the command the hook is about to run",
        lines: "<json>",
        json: "hookSpecificOutput",
    },
    crate::help::Entry {
        name: "prompt",
        determines: "that `/meow-loop:run` starts a run in the session, or that another prompt cancels the active one",
        by_hand: "type `/meow-loop:run` in the session, which writes the run's files under the state directory",
        lines: "<json>",
        json: "hookSpecificOutput systemMessage",
    },
    crate::help::Entry {
        name: "stop",
        determines: "whether the run in this session ends now, from its record",
        by_hand: "read the run's `log.jsonl` against its bounds and the record's open count",
        lines: "<json>",
        json: "decision reason systemMessage",
    },
    crate::help::Entry {
        name: "purge",
        determines: "that the state of every run of this work tree is removed",
        by_hand: "remove the run directories of this work tree under the state directory",
        lines: "removed unresolved:",
        json: "",
    },
];

pub fn main(args: &[String]) -> u8 {
    if let Some(code) = crate::help::answer("meow-loop", &HELP, args) {
        return code;
    }
    match args.split_first() {
        Some((command, rest)) if command == "start" => start(rest),
        Some((command, rest)) if command == "guard" && rest.is_empty() => guard(),
        Some((command, rest)) if command == "prompt" && rest.is_empty() => prompt(),
        Some((command, rest)) if command == "purge" && rest.is_empty() => purge(),
        Some((command, rest)) if command == "stop" && rest.is_empty() => stop(),
        _ => {
            eprintln!(
                "usage: meow-loop start --step <step> [--inputs <id>[,<id>...]] --prompt <file> --until verbs=<verb>[,<verb>...] --iterations <n> --budget-usd <amount> --permission-mode dontAsk [--allowed-tools <rule>]... [--plugin-dir <dir>]..."
            );
            USAGE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(args: &[&str]) -> Result<Terms, Vec<String>> {
        terms(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
    }

    fn errors(args: &[&str]) -> Vec<String> {
        typed(args).err().unwrap_or_default()
    }

    /// TSK-3370: an amount prints without the error of a binary sum, and the
    /// cap a call gets is never rounded down to nothing.
    #[test]
    fn an_amount_reads_as_its_decimal_figure() {
        assert_eq!(dollars(0.3 + 0.3 + 0.3), "0.9");
        assert_eq!(dollars(1.0), "1");
        assert_eq!(dollars(10.0), "10");
        assert_eq!(dollars(0.0), "0");
        assert_eq!(cap(1.0 - 0.3), "0.7");
        assert_eq!(cap(10.0), "10");
        assert_eq!(cap(0.0000004), "0.0000004");
        assert_eq!(cap(-0.0000000001), "0");
    }

    /// A packages directory with each named unit's manifest, and the program's
    /// path inside the first one, as `<unit>/bin/<target>/paw`.
    fn packages(case: &str, units: &[&str]) -> (PathBuf, PathBuf) {
        let base =
            std::env::temp_dir().join(format!("meow-loop-unit-{case}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        for unit in units {
            let manifest = base.join(unit).join(".claude-plugin");
            std::fs::create_dir_all(&manifest).unwrap();
            std::fs::write(
                manifest.join("plugin.json"),
                format!("{{\"name\": \"{unit}\"}}"),
            )
            .unwrap();
        }
        let program = base.join(units[0]).join("bin").join("target").join("paw");
        std::fs::create_dir_all(program.parent().unwrap()).unwrap();
        std::fs::write(&program, "").unwrap();
        (base, program)
    }

    /// TSK-5260, criterion 1, REQ-0894: the binary ships in the core package,
    /// so the unit is the sibling whose manifest names `meow-loop`.
    #[test]
    fn the_unit_is_the_sibling_where_the_binary_ships_in_another_package() {
        let (base, program) = packages("sibling", &["meow-core", "meow-loop"]);
        assert_eq!(unit_from(&program, None), Some(base.join("meow-loop")));
    }

    /// TSK-5260, criterion 2, REQ-0894: the override comes before the walk.
    #[test]
    fn the_override_is_taken_before_the_programs_own_unit() {
        let (base, program) = packages("override", &["meow-loop", "elsewhere", "meow-core"]);
        let named = base.join("elsewhere");
        std::fs::write(
            named.join(".claude-plugin").join("plugin.json"),
            "{\"name\": \"meow-loop\"}",
        )
        .unwrap();
        assert_eq!(unit_from(&program, Some(&named)), Some(named));
    }

    /// TSK-5260, criterion 3, REQ-0894: a candidate that doesn't name
    /// `meow-loop` is never returned, so a call loads no foreign hook.
    #[test]
    fn a_directory_that_names_another_unit_is_refused() {
        let (base, program) = packages("refused", &["meow-core", "meow-git"]);
        let named = base.join("meow-git");
        assert_eq!(unit_from(&program, Some(&named)), None);
    }

    /// TSK-5260, criterion 4, REQ-0894: the unit the program sits in still
    /// counts where its manifest names `meow-loop`.
    #[test]
    fn the_programs_own_unit_is_returned_where_it_names_meow_loop() {
        let (base, program) = packages("own", &["meow-loop", "meow-core"]);
        assert_eq!(unit_from(&program, None), Some(base.join("meow-loop")));
    }

    #[test]
    fn every_missing_term_is_named_in_one_attempt() {
        // REQ-0872: no run starts without a condition, a ceiling and a budget.
        let found = errors(&[]);
        for flag in [
            "--step",
            "--prompt",
            "--until",
            "--iterations",
            "--budget-usd",
            "--permission-mode",
        ] {
            assert!(
                found.contains(&format!("{flag} is required")),
                "{flag} in {found:?}"
            );
        }
        assert_eq!(found.len(), 6);
    }

    #[test]
    fn a_condition_names_only_verbs() {
        let rest = [
            "--iterations",
            "1",
            "--budget-usd",
            "1",
            "--permission-mode",
            "dontAsk",
        ];
        let with = |until: &str| errors(&[&["--until", until], &rest[..]].concat());
        assert!(with("verbs=").contains(&"--until names no stage".to_string()));
        assert!(with("verbs=test,deploy").contains(&"deploy is not a stage".to_string()));
        assert!(
            with("phrase=done")
                .contains(&"--until phrase=done is not a condition kind".to_string())
        );
    }

    #[test]
    fn a_bound_that_bounds_nothing_is_refused() {
        let with = |flag: &str, value: &str| errors(&[flag, value]);
        let said = |flag: &str, value: &str, what: &str| {
            let found = with(flag, value);
            assert!(
                found.contains(&format!("{flag} {value} {what}")),
                "{found:?}"
            );
        };
        for value in ["0", "-1", "many", "1.5", "+3", ""] {
            said("--iterations", value, "is not at least 1");
        }
        said(
            "--iterations",
            "9223372036854775808",
            "is above 9223372036854775807",
        );
        for value in ["0", "0.0", "00"] {
            said("--budget-usd", value, "is not above 0");
        }
        for value in [
            "+1e1", "1e1", "-2", "inf", "NaN", "free", "1.", ".5", "1.2.3", "", "+1",
        ] {
            said("--budget-usd", value, "is not a decimal number");
        }
        let (huge, tiny) = ("9".repeat(400), format!("0.{}1", "0".repeat(400)));
        for value in [huge.as_str(), tiny.as_str()] {
            said("--budget-usd", value, "is too large or too small to hold");
        }
        said("--budget-usd", &"0".repeat(400), "is not above 0");
        for value in ["1", "2.50", "0.01"] {
            let found = with("--budget-usd", value);
            assert!(
                found.iter().all(|e| !e.starts_with("--budget-usd")),
                "{found:?}"
            );
        }
        for value in ["acceptEdits", "bypassPermissions", "default"] {
            said("--permission-mode", value, "is refused");
        }
    }

    /// TSK-5350, REQ-3726: an omitted bound takes its default and is marked so.
    #[test]
    fn a_bare_start_takes_both_defaults() {
        let held = bounds(&[]).expect("a bare start has no error");
        assert_eq!((held.iterations, held.hours), (10, 4.0));
        assert!(held.iterations_default && held.hours_default);
        assert!(held.tokens.is_none());
    }

    /// TSK-5350, REQ-3726: both spellings of a flag name its value.
    #[test]
    fn a_named_bound_replaces_only_its_own_default() {
        let held = bounds(&["--iterations=3", "--hours", "0.5"]).expect("both parse");
        assert_eq!((held.iterations, held.hours), (3, 0.5));
        assert!(!held.iterations_default && !held.hours_default);
        let held = bounds(&["--iterations", "7"]).expect("one parses");
        assert_eq!((held.iterations, held.hours), (7, 4.0));
        assert!(!held.iterations_default && held.hours_default);
    }

    /// TSK-5350, SPC-1201: a bound that is named and has no usable value is
    /// refused, and never taken as the default or overwritten by a later flag.
    #[test]
    fn a_named_bound_with_no_usable_value_is_refused() {
        for words in [
            vec!["--iterations"],
            vec!["--hours"],
            vec!["--iterations=", "--hours", "2"],
            vec!["--hours", "0"],
        ] {
            let errors = bounds(&words).err().unwrap_or_default();
            assert!(
                errors.iter().any(|e| e.contains("is not a number above 0")),
                "{words:?} gave {errors:?}"
            );
        }
        let errors = bounds(&["--iterations", "5", "--iterations"])
            .err()
            .unwrap_or_default();
        assert!(!errors.is_empty(), "a trailing duplicate overwrote the 5");
    }

    /// TSK-5350, REQ-3730: any form of `--tokens` is reported, and none holds a bound.
    #[test]
    fn every_form_of_a_tokens_flag_is_reported() {
        for words in [
            vec!["--tokens", "100"],
            vec!["--tokens=100"],
            vec!["--tokens"],
            vec!["--iterations", "3", "--tokens"],
        ] {
            let held = bounds(&words).expect("the flag is accepted");
            assert!(held.tokens.is_some(), "{words:?} was not reported");
        }
        assert!(bounds(&["--iterations", "3"]).unwrap().tokens.is_none());
    }

    /// BUG-1820, REQ-0870, REQ-0876: overflowing or non-finite bounds are
    /// refused rather than saturating to `i64::MAX` or `f64::INFINITY`.
    #[test]
    fn non_finite_or_overflowing_bounds_are_refused() {
        let huge = "9".repeat(400);
        for words in [
            vec!["--iterations", huge.as_str()],
            vec!["--iterations", "9223372036854775808"],
            vec!["--hours", huge.as_str()],
            vec!["--hours", "1e308"],
            vec!["--hours", "1."],
            vec!["--hours", ".5"],
        ] {
            let errors = bounds(&words).err().unwrap_or_default();
            assert!(
                errors.iter().any(|e| e.contains("is not a number above 0")),
                "{words:?} gave {errors:?}"
            );
        }
    }

    /// BUG-1820, REQ-0876: malformed timestamps return `None` instead of
    /// computing nonsense seconds.
    #[test]
    fn malformed_epoch_returns_none() {
        assert_eq!(epoch("2026-01-01T00:00:00Z"), Some(1_767_225_600));
        for bad in [
            "2026-13-01T00:00:00Z",
            "2026-00-01T00:00:00Z",
            "2026-01-32T00:00:00Z",
            "2026-01-00T00:00:00Z",
            "2026-01-01T24:00:00Z",
            "2026-01-01T00:60:00Z",
            "2026-01-01T00:00:61Z",
            "2026-01-01T00:00:00",
            "2026-01-01T00:00:00Zextra",
            "2026-01-01T00:00:00Z:00",
        ] {
            assert_eq!(epoch(bad), None, "{bad} should fail");
        }
    }
}
