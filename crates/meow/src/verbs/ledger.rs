// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! The ledger of recorded stage results, outside the repository, each bound to
//! the tree it ran on (ADR-1480).
//!
//! A recorded result is one line of JSON whose keys name what ran and what it
//! ran on: `record` the record's own identifier, `verb` the stage, `command`
//! the exact command, `outcome` one of the four outcomes, `status` the exit
//! status, `time` when it ran, `before` and `after` the tree ids either side,
//! `output` the stage's own last lines, and `targets` the part of the work.
//!
//! A tree id is git's hash of the working state as a tree object, untracked
//! files included and ignored ones left out, built through a temporary index
//! so the repository's own index is untouched. It equals the tree of a commit
//! that adds every file it counted, which is what lets a reviewer compare a
//! result with a commit.

use crate::profile;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// A tree id, or `none` where the directory isn't a git work tree.
pub const UNBOUND: &str = "none";

fn temporary_index() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("meow-index-{}-{nanos}", std::process::id()))
}

/// The tree id of the working state, or `none` outside a git work tree.
pub fn tree_id(root: &Path) -> String {
    // An edit inside a submodule changes nothing in the parent's tree, so a
    // dirty submodule binds no result at all (ADR-1560).
    if dirty_submodule(root).is_some() {
        return UNBOUND.to_string();
    }
    let git = |args: &[&str]| {
        profile::reading_git()
            .current_dir(root)
            .args(args)
            .output()
            .ok()
    };
    let inside = git(&["rev-parse", "--is-inside-work-tree"])
        .is_some_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "true");
    if !inside {
        return UNBOUND.to_string();
    }
    let Some(index) = git(&["rev-parse", "--path-format=absolute", "--git-path", "index"])
        .filter(|o| o.status.success())
        .map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()))
    else {
        return UNBOUND.to_string();
    };
    let temporary = temporary_index();
    if index.is_file() && std::fs::copy(&index, &temporary).is_err() {
        return UNBOUND.to_string();
    }
    let with_index = |args: &[&str]| {
        profile::reading_git()
            .current_dir(root)
            .env("GIT_INDEX_FILE", &temporary)
            .args(args)
            .output()
            .ok()
    };
    let added = with_index(&["add", "--all", "--", "."]).is_some_and(|o| o.status.success());
    let written = with_index(&["write-tree"]).filter(|o| added && o.status.success());
    let _ = std::fs::remove_file(&temporary);
    match written {
        Some(done) => String::from_utf8_lossy(&done.stdout).trim().to_string(),
        None => UNBOUND.to_string(),
    }
}

/// The first submodule with uncommitted changes, untracked files included and
/// ignored ones left out, as the parent counts them (ADR-1560).
pub fn dirty_submodule(root: &Path) -> Option<String> {
    if !root.join(".gitmodules").is_file() {
        return None;
    }
    let done = profile::reading_git()
        .current_dir(root)
        .args([
            "submodule",
            "foreach",
            "--quiet",
            "--recursive",
            "test -z \"$(git status --porcelain)\" || echo \"$displaypath\"",
        ])
        .output()
        .ok()?;
    String::from_utf8_lossy(&done.stdout)
        .lines()
        .next()
        .map(str::to_string)
}

/// A commit's tree id, the id a result names for the work that commit holds,
/// so a reviewer can compare a cited result with a commit (ADR-1530).
pub fn tree_of_commit(root: &Path, commit: &str) -> std::result::Result<String, String> {
    let read = profile::reading_git()
        .current_dir(root)
        .args([
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{commit}^{{tree}}"),
        ])
        .output()
        .map_err(|e| e.to_string())?;
    if !read.status.success() {
        // git exits 1 for a name it can't resolve and 128 outside a work tree.
        return Err(if read.status.code() == Some(1) {
            format!("{commit} is not a commit here")
        } else {
            "this isn't a git work tree".to_string()
        });
    }
    Ok(String::from_utf8_lossy(&read.stdout).trim().to_string())
}

/// The directory holding every work tree's ledger: `$XDG_STATE_HOME` where it
/// is set, and otherwise `%LOCALAPPDATA%` on Windows and `~/.local/state`
/// elsewhere.
fn state_dir() -> Option<PathBuf> {
    let set = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if state_off() {
        return None;
    }
    // `MEOWPAW_STATE_DIR` moves the whole state directory (REQ-2960).
    if let Some(moved) = set("MEOWPAW_STATE_DIR") {
        return Some(moved.join("evidence"));
    }
    let base = set("XDG_STATE_HOME").or_else(|| {
        if cfg!(windows) {
            set("LOCALAPPDATA")
        } else {
            set("HOME").map(|home| home.join(".local").join("state"))
        }
    })?;
    Some(base.join("meowpaw").join("evidence"))
}

/// Whether `MEOWPAW_STATE=off` forbids every write outside the repository (REQ-2960).
pub fn state_off() -> bool {
    std::env::var("MEOWPAW_STATE").is_ok_and(|v| v == "off")
}

/// Why nothing can be recorded, where nothing can.
pub fn no_state_reason() -> &'static str {
    if state_off() {
        "state writing is off (MEOWPAW_STATE=off)"
    } else {
        "no state directory: set XDG_STATE_HOME, MEOWPAW_STATE_DIR or HOME"
    }
}

/// The repository's identity, the hash of its first commit, which every clone
/// and work tree of it shares (REQ-0752).
pub fn repository_identity(root: &Path) -> Option<String> {
    let done = profile::reading_git()
        .current_dir(root)
        .args(["rev-list", "--max-parents=0", "HEAD"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&done.stdout);
    text.lines()
        .next()
        .filter(|_| done.status.success())
        .map(str::to_string)
}

/// The runtime directory a lock lives in: user-owned, and cleaned by the system
/// (REQ-2958).
fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
}

/// How old a lock may be before it is taken as a dead process's: a rewrite of
/// one file takes well under this (ADR-1530).
const STALE_LOCK: std::time::Duration = std::time::Duration::from_secs(60);

/// A held lock on one work tree's ledger, released when dropped (REQ-2967).
pub struct Lock {
    path: PathBuf,
    file: Option<std::fs::File>,
}

impl Drop for Lock {
    fn drop(&mut self) {
        #[cfg(unix)]
        let same = {
            use std::os::unix::fs::MetadataExt;
            matches!(
                (
                    self.file.as_ref().and_then(|f| f.metadata().ok()),
                    std::fs::metadata(&self.path).ok()
                ),
                (Some(a), Some(b)) if a.dev() == b.dev() && a.ino() == b.ino()
            )
        };
        #[cfg(not(unix))]
        let same = {
            // Close the handle before removing the file on Windows to avoid sharing violations.
            self.file.take();
            true
        };
        if same {
            let _ = std::fs::remove_file(&self.path);
        }
        self.file.take();
    }
}

fn lock_path(root: &Path) -> Option<PathBuf> {
    let (ledger, _) = ledger_of(root)?;
    let key = ledger.file_stem()?.to_string_lossy().to_string();
    Some(runtime_dir().join(format!("meowpaw-{key}.lock")))
}

/// Takes the ledger's lock, replacing a stale unheld lock older than a minute
/// without a TOCTOU unlink race (BUG-1840); waits for it when `wait` is set,
/// and otherwise gives up at once.
pub fn lock(root: &Path, wait: bool) -> Option<Lock> {
    let path = lock_path(root)?;
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let started = std::time::Instant::now();
    loop {
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                let _ = file.lock();
                let _ = write!(file, "{}", std::process::id());
                return Some(Lock {
                    path,
                    file: Some(file),
                });
            }
            Err(e)
                if e.kind() != std::io::ErrorKind::AlreadyExists
                    && !(cfg!(windows) && e.kind() == std::io::ErrorKind::PermissionDenied) =>
            {
                return None;
            }
            Err(_) => {
                let stale = std::fs::metadata(&path)
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.elapsed().ok())
                    .is_some_and(|a| a > STALE_LOCK);
                if stale
                    && let Ok(existing) = std::fs::OpenOptions::new()
                        .read(true)
                        .write(true)
                        .open(&path)
                    && existing.try_lock().is_ok()
                {
                    let still_stale = existing
                        .metadata()
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.elapsed().ok())
                        .is_some_and(|a| a > STALE_LOCK);
                    #[cfg(unix)]
                    let same_inode = {
                        use std::os::unix::fs::MetadataExt;
                        matches!(
                            (existing.metadata(), std::fs::metadata(&path)),
                            (Ok(a), Ok(b)) if a.dev() == b.dev() && a.ino() == b.ino()
                        )
                    };
                    #[cfg(not(unix))]
                    let same_inode = true;
                    if still_stale && same_inode {
                        #[cfg(not(unix))]
                        drop(existing);
                        let _ = std::fs::remove_file(&path);
                        #[cfg(unix)]
                        drop(existing);
                        continue;
                    }
                }
                if !wait || started.elapsed() > STALE_LOCK + std::time::Duration::from_secs(5) {
                    return None;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }
}

/// How long a record is kept: one older names a tree the work has long left
/// (REQ-2962).
const RETENTION_DAYS: u64 = 30;

/// Rewrites a ledger through a temporary file renamed into place (REQ-2966).
fn rewrite(ledger: &Path, lines: &[String]) -> std::io::Result<()> {
    let partial = ledger.with_extension("jsonl.partial");
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    std::fs::write(&partial, text)?;
    std::fs::rename(&partial, ledger)
}

/// Drops every record older than 30 days and its output file, where the lock
/// can be taken at once; a held lock skips the prune for the next run.
pub fn prune(root: &Path) -> usize {
    let Some((ledger, outputs)) = ledger_of(root) else {
        return 0;
    };
    let Ok(text) = std::fs::read_to_string(&ledger) else {
        return 0;
    };
    let cutoff = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
        .saturating_sub(RETENTION_DAYS * 86_400);
    let old = |line: &str| {
        serde_json::from_str::<Value>(line)
            .ok()
            .and_then(|v| v.get("time").and_then(Value::as_str).and_then(seconds_of))
            .is_some_and(|t| t < cutoff)
    };
    if !text.lines().any(old) {
        return 0;
    }
    let Some(_held) = lock(root, false) else {
        return 0;
    };
    let Ok(text) = std::fs::read_to_string(&ledger) else {
        return 0;
    };
    let (dropped, kept): (Vec<&str>, Vec<&str>) = text.lines().partition(|l| old(l));
    for line in &dropped {
        if let Some(id) = serde_json::from_str::<Value>(line)
            .ok()
            .and_then(|v| v.get("record").and_then(Value::as_str).map(str::to_string))
        {
            let _ = std::fs::remove_file(outputs.join(format!("{id}.log")));
        }
    }
    let kept: Vec<String> = kept.iter().map(|l| l.to_string()).collect();
    if rewrite(&ledger, &kept).is_ok() {
        dropped.len()
    } else {
        0
    }
}

/// Drops every record in a work tree's ledger, and their output files.
pub fn purge(root: &Path) -> std::result::Result<usize, String> {
    let (ledger, outputs) = ledger_of(root).ok_or(no_state_reason())?;
    let _held =
        lock(root, true).ok_or("the ledger's lock is held and fresh; try again in a minute")?;
    let count = std::fs::read_to_string(&ledger)
        .map(|t| t.lines().count())
        .unwrap_or(0);
    let _ = std::fs::remove_dir_all(&outputs);
    rewrite(&ledger, &[]).map_err(|e| e.to_string())?;
    Ok(count)
}

/// Seconds since the epoch of an ISO 8601 time this module wrote.
fn seconds_of(time: &str) -> Option<u64> {
    let (date, clock) = time.strip_suffix('Z').unwrap_or(time).split_once('T')?;
    let mut d = date.split('-');
    let y = d.next()?.parse::<i64>().ok()?;
    let m = d.next()?.parse::<i64>().ok()?;
    let day = d.next()?.parse::<i64>().ok()?;
    if d.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&day) {
        return None;
    }
    let mut c = clock.split(':');
    let h = c.next()?.parse::<u64>().ok()?;
    let mi = c.next()?.parse::<u64>().ok()?;
    let se = c.next()?.parse::<u64>().ok()?;
    if c.next().is_some() || h >= 24 || mi >= 60 || se > 60 {
        return None;
    }
    // Howard Hinnant's days-from-civil, the inverse of `now`.
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let days = u64::try_from(days).ok()?;
    days.checked_mul(86_400)?
        .checked_add(h * 3_600)?
        .checked_add(mi * 60)?
        .checked_add(se)
}

/// The facts about a work tree's ledger a person reads (REQ-0756).
pub fn facts(root: &Path) -> Vec<String> {
    let Some((ledger, _)) = ledger_of(root) else {
        return vec![no_state_reason().to_string()];
    };
    let records = records(root);
    let times: Vec<String> = records
        .iter()
        .filter_map(|r| r.get("time").and_then(Value::as_str).map(str::to_string))
        .collect();
    vec![
        format!("ledger: {}", ledger.display()),
        format!("records: {}", records.len()),
        format!(
            "oldest: {}",
            times.iter().min().cloned().unwrap_or_else(|| "none".into())
        ),
        format!(
            "newest: {}",
            times.iter().max().cloned().unwrap_or_else(|| "none".into())
        ),
        format!(
            "lock: {}",
            lock_path(root)
                .map(|p| p.display().to_string())
                .unwrap_or_default()
        ),
    ]
}

/// Every other work tree's records that name this repository, by the path
/// each names (REQ-2970).
pub fn other_work_trees(root: &Path) -> Vec<(String, Vec<Value>)> {
    let (Some(identity), Some((mine, _)), Some(dir)) =
        (repository_identity(root), ledger_of(root), state_dir())
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return out;
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "jsonl") && *p != mine)
        .collect();
    paths.sort();
    for path in paths {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let found: Vec<Value> = text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter(|v| v.get("repository").and_then(Value::as_str) == Some(identity.as_str()))
            .collect();
        if let Some(tree) = found.iter().rev().find_map(|v| {
            v.get("work_tree")
                .and_then(Value::as_str)
                .map(str::to_string)
        }) {
            out.push((tree, found));
        }
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The ledger file for a work tree, keyed by a hash of its absolute path, so
/// two work trees of one repository keep separate ledgers.
fn ledger_of(root: &Path) -> Option<(PathBuf, PathBuf)> {
    let absolute = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let key = hex(&Sha256::digest(absolute.to_string_lossy().as_bytes()))[..16].to_string();
    let dir = state_dir()?;
    Some((dir.join(format!("{key}.jsonl")), dir.join(key)))
}

/// The revision counter of a work tree, in a file beside its ledger.
fn counter_of(root: &Path) -> Option<PathBuf> {
    let (ledger, _) = ledger_of(root)?;
    Some(ledger.with_extension("revision"))
}

/// The count of tool uses this work tree has seen, or none where nothing has
/// been counted (SPC-1240 "The revision counter").
pub fn revision(root: &Path) -> u64 {
    counter_of(root)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

/// Adds one to the counter under the ledger's lock, through a temporary file
/// renamed into place, and returns the new count. It writes the count and
/// nothing a hook read (REQ-2724, REQ-2728).
pub fn advance(root: &Path) -> std::result::Result<u64, String> {
    let path = counter_of(root).ok_or(no_state_reason())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
    }
    // A hook has ten seconds, so the lock is tried for five and then given up.
    let mut held = None;
    for _ in 0..100 {
        held = lock(root, false);
        if held.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let _held = held.ok_or("the ledger's lock stayed held; the counter didn't advance")?;
    let next = revision(root) + 1;
    let partial = path.with_extension("revision.partial");
    std::fs::write(&partial, format!("{next}\n"))
        .map_err(|e| format!("can't write the counter: {e}"))?;
    std::fs::rename(&partial, &path).map_err(|e| format!("can't replace the counter: {e}"))?;
    Ok(next)
}

/// Now, as an ISO 8601 time in UTC.
pub fn now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Howard Hinnant's civil-from-days, so the time needs no calendar crate.
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let rest = secs % 86_400;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

/// The directory every work tree's runs sit under, `<state>/meowpaw/runs`.
#[cfg(feature = "loop")]
pub fn runs_root() -> Option<PathBuf> {
    Some(state_dir()?.parent()?.join("runs"))
}

/// The directory holding a work tree's runs and the lock that lets one run
/// hold it at a time, beside the ledger under the same state directory and
/// keyed the same way (SPC-1201).
#[cfg(feature = "loop")]
pub fn runs_dir(root: &Path) -> Option<PathBuf> {
    let (ledger, _) = ledger_of(root)?;
    let key = ledger.file_stem()?.to_owned();
    Some(ledger.parent()?.parent()?.join("runs").join(key))
}

/// One stage's result, as `run` hands it over.
pub struct Result<'a> {
    pub verb: &'a str,
    pub command: Option<&'a str>,
    pub outcome: &'a str,
    pub status: Option<i32>,
    pub before: &'a str,
    pub after: &'a str,
    pub output: &'a str,
    /// The part of the work a subset run covered, or `None` for the whole.
    pub targets: Option<&'a [String]>,
    /// The part the run covered, or `repository` (REQ-3043).
    pub scope: &'a str,
}

/// The directory a run started in, which decides the files it can reach,
/// the instructions that load and the settings that apply (REQ-3044).
fn started_in() -> Option<String> {
    let here = std::env::current_dir().ok()?;
    Some(
        std::fs::canonicalize(&here)
            .unwrap_or(here)
            .display()
            .to_string(),
    )
}

/// Appends one record, and its whole output beside the ledger, returning the
/// record's identifier or why it couldn't be written.
pub fn record(
    root: &Path,
    result: &Result,
    started: Option<&str>,
) -> std::result::Result<String, String> {
    let (ledger, outputs) = ledger_of(root).ok_or(no_state_reason())?;
    let time = now();
    let id = started
        .map(str::to_string)
        .unwrap_or_else(|| new_id(result.verb));
    let line = json!({
        "record": id,
        "phase": "ended",
        "verb": result.verb,
        "command": result.command,
        "outcome": result.outcome,
        "status": result.status,
        "time": time,
        "tree_before": result.before,
        "tree": result.after,
        "revision": revision(root),
        "targets": result.targets,
        "scope": result.scope,
        "directory": started_in(),
        "repository": repository_identity(root),
        "work_tree": std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()).display().to_string(),
    });
    std::fs::create_dir_all(&outputs)
        .map_err(|e| format!("can't create {}: {e}", outputs.display()))?;
    std::fs::write(outputs.join(format!("{id}.log")), result.output)
        .map_err(|e| format!("can't write the output: {e}"))?;
    append(root, &ledger, &line)?;
    Ok(id)
}

fn new_id(verb: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seed = format!("{verb}\n{nanos}\n{}", std::process::id());
    hex(&Sha256::digest(seed.as_bytes()))[..12].to_string()
}

/// Appends one whole line under the lock, so no line is lost to a prune
/// (REQ-0758), with one write per line so a reader sees it whole or not at all.
fn append(root: &Path, ledger: &Path, line: &Value) -> std::result::Result<(), String> {
    if let Some(dir) = ledger.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
    }
    let _held =
        lock(root, true).ok_or("the ledger's lock stayed held; the result wasn't recorded")?;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(ledger)
        .map_err(|e| format!("can't open {}: {e}", ledger.display()))?;
    file.write_all(format!("{line}\n").as_bytes())
        .map_err(|e| format!("can't append: {e}"))
}

/// When a process started, as the system reports it, so a reused process id
/// isn't read as the same run (REQ-2968). On Linux reads `/proc/<pid>/stat`
/// directly (field 22, starttime) to avoid spawning `ps` and locale drift.
fn process_start(pid: u32) -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        if let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat"))
            && let Some((_, after)) = stat.rsplit_once(')')
            && let Some(start) = after.split_whitespace().nth(19)
            && !start.is_empty()
        {
            return Some(start.to_string());
        }
    }
    let done = Command::new("ps")
        .args(["-o", "lstart=", "-p", &pid.to_string()])
        .env("LC_ALL", "C")
        .env("TZ", "UTC")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&done.stdout).trim().to_string();
    (done.status.success() && !text.is_empty()).then_some(text)
}

fn host() -> String {
    Command::new("hostname")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

/// Records a stage as started before it runs, naming this process, so a run
/// cut short reads as interrupted and never as a result (REQ-2968).
pub fn start(
    root: &Path,
    verb: &str,
    command: &str,
    targets: Option<&[String]>,
    before: &str,
    scope: &str,
) -> Option<String> {
    let (ledger, _) = ledger_of(root)?;
    let id = new_id(verb);
    let pid = std::process::id();
    let line = json!({
        "record": id,
        "phase": "started",
        "verb": verb,
        "command": command,
        "targets": targets,
        "scope": scope,
        "directory": started_in(),
        "tree_before": before,
        "time": now(),
        "pid": pid,
        "process_start": process_start(pid),
        "host": host(),
        "repository": repository_identity(root),
        "work_tree": std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()).display().to_string(),
    });
    append(root, &ledger, &line).ok().map(|_| id)
}

/// Plain `ps -o lstart=` without timezone overrides, used only as a fallback
/// when matching legacy or local-timezone start records already in a ledger.
fn ps_lstart_local(pid: u32) -> Option<String> {
    let done = Command::new("ps")
        .args(["-o", "lstart=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&done.stdout).trim().to_string();
    (done.status.success() && !text.is_empty()).then_some(text)
}

/// Whether the process a started record names still runs this stage.
fn still_running(started: &Value) -> bool {
    let pid = started.get("pid").and_then(Value::as_u64).unwrap_or(0) as u32;
    let same_host = started.get("host").and_then(Value::as_str) == Some(host().as_str());
    let Some(recorded) = started.get("process_start").and_then(Value::as_str) else {
        return false;
    };
    if !same_host || pid == 0 {
        return false;
    }
    if process_start(pid).as_deref() == Some(recorded) {
        return true;
    }
    !recorded.bytes().all(|b| b.is_ascii_digit())
        && ps_lstart_local(pid).as_deref() == Some(recorded)
}

/// Every record in a work tree's ledger, oldest first; a line that doesn't
/// parse is skipped.
pub fn records(root: &Path) -> Vec<Value> {
    let Some((ledger, _)) = ledger_of(root) else {
        return Vec::new();
    };
    let Ok(text) = std::fs::read_to_string(ledger) else {
        return Vec::new();
    };
    let lines: Vec<Value> = text
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    pair(lines)
}

/// One record per identifier, in the order each reached its last state: an
/// ended line stands for its record, and a start with no end reads as
/// `running` while its process lives and `interrupted` otherwise (REQ-2968).
fn pair(lines: Vec<Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for line in lines {
        let id = line
            .get("record")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if let Some(i) = out
            .iter()
            .position(|r| r.get("record").and_then(Value::as_str) == Some(id.as_str()))
        {
            out.remove(i);
        }
        out.push(line);
    }
    for record in &mut out {
        if record.get("phase").and_then(Value::as_str) == Some("started") {
            let outcome = if still_running(record) {
                "running"
            } else {
                "interrupted"
            };
            record["outcome"] = Value::from(outcome);
            let before = record.get("tree_before").cloned().unwrap_or(Value::Null);
            record["tree"] = before;
        }
    }
    out
}

/// The first twelve characters of a tree id, which is how it is shown.
pub fn short(tree: &str) -> &str {
    match tree.char_indices().nth(12) {
        Some((idx, _)) => &tree[..idx],
        None => tree,
    }
}

/// What one recorded result states, as the ledger's own documentation names
/// it, which the interface page carries (REQ-2992).
pub(crate) const EVIDENCE: &str = "A piece of evidence is one line of the ledger's JSON, whose keys are record, \
phase, verb, command, outcome, status, time, tree_before, tree, revision, targets, scope, directory, repository \
and work_tree (with the full command output written beside it in `<record>.log`): what ran, its exit status, \
the trees either side of it, the revision counter, the part it covered and the directory it started in. Cite the \
line `evidence` prints, which names the stage, the outcome, the record and the tree, and never restate it.";

#[cfg(test)]
mod tests {
    use super::*;

    /// BUG-1840: `seconds_of` rejects pre-1970 dates and invalid calendar fields
    /// instead of overflowing or wrapping.
    #[test]
    fn seconds_of_rejects_pre_1970_and_invalid_dates() {
        assert_eq!(seconds_of("1969-12-31T23:59:59Z"), None);
        assert_eq!(seconds_of("1900-01-01T00:00:00Z"), None);
        assert_eq!(seconds_of("2026-13-01T00:00:00Z"), None);
        assert_eq!(seconds_of("2026-01-01T25:00:00Z"), None);
        assert_eq!(seconds_of("1970-01-01T00:00:00Z"), Some(0));
    }
}
