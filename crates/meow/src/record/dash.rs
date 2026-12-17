// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! `paw dash <view>`: one live, read-only view of the method, drawn in the
//! terminal it runs in (SPC-1400, ADR-4980). A view reads the record through
//! the derivation every other subcommand uses, writes nothing and runs no
//! other program.

use super::{
    CHECKS, Doc, OLD_FORM, Record, USAGE, approved, bare, check_needs, conclusion, defect_open,
    gate_of, kind_of, known, load_layout, of_kind, position, read_record, record_root, run_check,
    show_lines, state_of, test_links, title, unavailable_for, unready, upgrade,
};
use crate::profile;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout as Split};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};
use std::collections::BTreeMap;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const VIEWS: [&str; 3] = ["attention", "chain", "requirements"];

/// How often a view reads the record where the platform gives no file events.
const POLL: Duration = Duration::from_secs(2);

/// The smallest terminal a view draws in, as columns and rows.
const MIN_COLS: u16 = 60;
const MIN_ROWS: u16 = 8;

/// One state a row shows, as a word and a symbol beside its colour (REQ-5614).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum State {
    Waiting,
    Failing,
    Unresolved,
    Next,
    NotReady,
    Ready,
    Reopened,
    NotBuilt,
    Postponed,
    Open,
    Closed,
}

impl State {
    pub(crate) fn word(self) -> &'static str {
        match self {
            State::Waiting => "waiting",
            State::Failing => "failing",
            State::Unresolved => "unresolved",
            State::Next => "next",
            State::NotReady => "not ready",
            State::Ready => "ready",
            State::Reopened => "reopened",
            State::NotBuilt => "not built yet",
            State::Postponed => "postponed",
            State::Open => "open",
            State::Closed => "closed",
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            State::Waiting => "!",
            State::Failing => "x",
            State::Unresolved => "?",
            State::Next => ">",
            State::NotReady => "-",
            State::Ready => "+",
            State::Reopened => "^",
            State::NotBuilt => ".",
            State::Postponed => "~",
            State::Open => "o",
            State::Closed => "=",
        }
    }

    fn colour(self) -> Color {
        match self {
            State::Waiting => Color::Yellow,
            State::Failing => Color::Red,
            State::Unresolved => Color::Magenta,
            State::Next => Color::Cyan,
            State::NotReady => Color::Yellow,
            State::Ready => Color::Green,
            State::Reopened => Color::Red,
            State::NotBuilt => Color::Yellow,
            State::Postponed => Color::Blue,
            State::Open => Color::Cyan,
            State::Closed => Color::Green,
        }
    }
}

/// One line of a view, what Enter opens on it, and its own rows where it
/// groups others.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub(crate) state: State,
    pub(crate) text: String,
    pub(crate) detail: Vec<String>,
    pub(crate) children: Vec<Row>,
    /// The artifact whose `paw show` text Enter opens, read only then,
    /// because reading it for every row would cost a read of the record each.
    pub(crate) shows: Option<String>,
}

impl Row {
    fn new(state: State, text: String) -> Row {
        Row {
            state,
            text,
            detail: Vec::new(),
            children: Vec::new(),
            shows: None,
        }
    }
}

/// What one read of the record gave a view: its rows, or a notice in their
/// place where there is nothing to show them from.
struct Snapshot {
    rows: Vec<Row>,
    /// The record the rows came from, which Enter reads an artifact's text
    /// from, and the repository it is in.
    record: Option<(Record, PathBuf)>,
    notice: Option<String>,
    read: Instant,
    took: Duration,
}

/// The binary this view runs, with its path and version, cached once for the
/// process lifetime (REQ-5602, BUG-1840).
fn binary() -> String {
    static CACHED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CACHED
        .get_or_init(|| {
            let path = std::env::current_exe()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "paw".to_string());
            match profile::unit_version() {
                version if version.is_empty() => format!("{path}, version unknown"),
                version => format!("{path}, version {version}"),
            }
        })
        .clone()
}

/// The rows of `view`, read from the record of `repository`, or the notice
/// that says why there are none.
fn read(view: &str, repository: &Path) -> Result<(Vec<Row>, Record), String> {
    let layout = load_layout()?;
    let root = record_root(repository)?;
    if !root.is_dir() {
        return Err(format!(
            "the record root {} doesn't exist; set [record] root in .meowpaw/profile.toml to the record, then run paw check",
            root.display()
        ));
    }
    if upgrade::old_form(&root) {
        return Err(OLD_FORM.to_string());
    }
    let record = read_record(layout, repository, &root);
    if let Some(refusal) = record.declaration.refused.first() {
        return Err(format!(
            "the profile's record declaration is refused: {refusal}"
        ));
    }
    if record.docs.iter().all(|doc| doc.kind.is_none()) {
        return Err(format!(
            "the record at {} holds no artifact, as {} read it",
            root.display(),
            binary()
        ));
    }
    let rows = match view {
        "chain" => chain(&record),
        "requirements" => requirements(&record),
        _ => attention(&record, repository, &root),
    };
    Ok((rows, record))
}

/// What waits on a person, then what fails or is unresolved, then each
/// record's next step (REQ-5606, REQ-5610).
pub(crate) fn attention(record: &Record, repository: &Path, root: &Path) -> Vec<Row> {
    let mut rows = Vec::new();
    let known = known(record);
    for doc in known
        .values()
        .filter(|doc| bare(doc.value("status")) == "draft")
    {
        let id = bare(doc.id());
        let kind = kind_of(record, doc);
        let mut row = Row::new(
            State::Waiting,
            format!("{kind} {id}: {}, approve with paw approve {id}", title(doc)),
        );
        row.detail = vec![doc.shown.clone(), format!("paw approve {id}")];
        rows.push(row);
    }
    for check in CHECKS {
        if let Some(why) = unavailable_for(record, check_needs(check)) {
            rows.push(Row::new(
                State::Unresolved,
                format!("check {check}: unavailable: {why}"),
            ));
            continue;
        }
        let findings = run_check(check, record, root, repository);
        if findings.is_empty() {
            continue;
        }
        let mut row = Row::new(
            State::Failing,
            format!(
                "check {check}: {} finding{}",
                findings.len(),
                if findings.len() == 1 { "" } else { "s" }
            ),
        );
        row.detail = findings
            .iter()
            .map(|f| match f.line {
                Some(line) => format!("{}:{line}: {}", f.shown, f.message),
                None => format!("{}: {}", f.shown, f.message),
            })
            .collect();
        rows.push(row);
    }
    let mut open: Vec<&Doc> = of_kind(record, "decision")
        .into_iter()
        .chain(of_kind(record, "defect"))
        .filter(|doc| approved(doc))
        .collect();
    open.sort_by_key(|doc| bare(doc.id()).to_string());
    for doc in open {
        let kind = kind_of(record, doc);
        let id = bare(doc.id());
        let place = if kind == "defect" {
            if !defect_open(doc) {
                continue;
            }
            let enters = bare(doc.value("enters"));
            if enters.is_empty() || enters == "implement" {
                position(record, doc)
            } else {
                format!("next: {enters} {id} (enters at {enters})")
            }
        } else {
            let place = position(record, doc);
            if place.starts_with("closed:") {
                continue;
            }
            place
        };
        let mut row = Row::new(State::Next, format!("{id} {}: {place}", title(doc)));
        row.detail = vec![doc.shown.clone()];
        rows.push(row);
    }
    rows
}

/// Each open decision and defect with the step it stands at, its next step
/// and what `paw ready` says about that step, the waiting ones first.
pub(crate) fn chain(record: &Record) -> Vec<Row> {
    let mut rows: Vec<(u8, Row)> = Vec::new();
    let mut docs: Vec<&Doc> = of_kind(record, "decision")
        .into_iter()
        .chain(of_kind(record, "defect"))
        .collect();
    docs.sort_by_key(|doc| bare(doc.id()).to_string());
    for doc in docs {
        let id = bare(doc.id()).to_string();
        let kind = kind_of(record, doc);
        let status = bare(doc.value("status"));
        if status == "draft" {
            let mut row = Row::new(
                State::Waiting,
                format!(
                    "{id} {}: at {}, next: paw approve {id}, paw ready implement: not approved",
                    title(doc),
                    gate_of(kind)
                ),
            );
            row.detail = vec![doc.shown.clone()];
            rows.push((0, row));
            continue;
        }
        let open = approved(doc) && (kind != "defect" || defect_open(doc));
        if !open || position(record, doc).starts_with("postponing:") {
            continue;
        }
        let enters = if kind == "defect" {
            bare(doc.value("enters"))
        } else {
            ""
        };
        if !enters.is_empty() && enters != "implement" {
            let mut row = Row::new(
                State::Ready,
                format!("{id} {}: at {enters}, next: {enters} {id}", title(doc)),
            );
            row.detail = vec![doc.shown.clone(), format!("enters: {enters}")];
            rows.push((2, row));
            continue;
        }
        let missing = unready(record, "implement", std::slice::from_ref(&id));
        let (rank, state, verdict) = match missing.first() {
            None => (2, State::Ready, "ready".to_string()),
            Some(first) => (1, State::NotReady, format!("not ready, {first}")),
        };
        let mut row = Row::new(
            state,
            format!(
                "{id} {}: at implement, next: implement {id}, paw ready implement: {verdict}",
                title(doc)
            ),
        );
        row.detail = std::iter::once(doc.shown.clone()).chain(missing).collect();
        rows.push((rank, row));
    }
    rows.sort_by_key(|(rank, _)| *rank);
    rows.into_iter().map(|(_, row)| row).collect()
}

/// How many of a topic's requirements in force stand in each state.
#[derive(Default)]
pub(crate) struct Tally {
    pub(crate) in_force: usize,
    closed: usize,
    closed_mechanical: usize,
    tests_linked: usize,
    not_built: usize,
    postponed: usize,
    reopened: usize,
    open: usize,
}

/// The state a row shows for a requirement's derived state.
fn requirement_row_state(state: &str) -> State {
    match state {
        "closed" => State::Closed,
        "not built yet" => State::NotBuilt,
        "postponed" => State::Postponed,
        "reopened by a defect" => State::Reopened,
        _ => State::Open,
    }
}

/// The requirement topics, one row a topic file with its counts, each
/// opening on its requirements, each of which opens on what `paw show`
/// prints for it (REQ-5654).
pub(crate) fn requirements(record: &Record) -> Vec<Row> {
    let mut topics: BTreeMap<String, (Tally, Vec<Row>)> = BTreeMap::new();
    for doc in of_kind(record, "requirement")
        .into_iter()
        .filter(|doc| approved(doc))
    {
        let topic = doc
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        let id = bare(doc.id());
        let derived = state_of(record, id);
        let state = requirement_row_state(derived);
        let (tally, rows) = topics.entry(topic).or_default();
        tally.in_force += 1;
        match state {
            State::Closed => {
                tally.closed += 1;
                if bare(doc.value("verification")) != "judgement" {
                    tally.closed_mechanical += 1;
                    if test_links(doc).is_some_and(|t| !t.is_empty()) {
                        tally.tests_linked += 1;
                    }
                }
            }
            State::NotBuilt => tally.not_built += 1,
            State::Postponed => tally.postponed += 1,
            State::Reopened => tally.reopened += 1,
            _ => tally.open += 1,
        }
        let mut row = Row::new(state, format!("{id}: {}", conclusion(record, doc)));
        row.shows = Some(id.to_string());
        rows.push(row);
    }
    topics
        .into_iter()
        .map(|(topic, (tally, children))| {
            let state = if tally.reopened > 0 {
                State::Reopened
            } else if tally.not_built > 0 {
                State::NotBuilt
            } else if tally.open > 0 {
                State::Open
            } else if tally.postponed > 0 {
                State::Postponed
            } else {
                State::Closed
            };
            let tests_summary = if tally.closed_mechanical > 0 {
                format!(", {}/{} tests linked", tally.tests_linked, tally.closed_mechanical)
            } else {
                String::new()
            };
            let mut row = Row::new(
                state,
                format!(
                    "{topic}: {} in force, {} closed, {} not built yet, {} postponed, {} reopened, {} open{tests_summary}",
                    tally.in_force,
                    tally.closed,
                    tally.not_built,
                    tally.postponed,
                    tally.reopened,
                    tally.open
                ),
            );
            row.children = children;
            row
        })
        .collect()
}

/// What reads the record again: a file change under the record root or in
/// git's refs, or the poll where the platform gives no file events.
struct Trigger {
    changed: Mutex<bool>,
    wake: Condvar,
}

impl Trigger {
    fn fire(&self) {
        *self.changed.lock().unwrap() = true;
        self.wake.notify_one();
    }

    /// Waits for a change, or for `poll` where one is given, and reports
    /// whether a change came.
    fn wait(&self, poll: Option<Duration>) -> bool {
        let mut changed = self.changed.lock().unwrap();
        while !*changed {
            match poll {
                Some(poll) => {
                    let (guard, timeout) = self.wake.wait_timeout(changed, poll).unwrap();
                    changed = guard;
                    if timeout.timed_out() {
                        break;
                    }
                }
                None => changed = self.wake.wait(changed).unwrap(),
            }
        }
        std::mem::replace(&mut *changed, false)
    }
}

enum Message {
    Changed,
    Read(Box<Snapshot>),
}

/// Watches the record root and git's `HEAD` and refs, and returns the watcher,
/// or `None` where the platform gives no file events.
fn watch(
    repository: &Path,
    trigger: Arc<Trigger>,
    tell: Sender<Message>,
) -> Option<notify::RecommendedWatcher> {
    use notify::{RecursiveMode, Watcher};
    let mut watcher = notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
        if result.is_ok() {
            let _ = tell.send(Message::Changed);
            trigger.fire();
        }
    })
    .ok()?;
    let root = record_root(repository).ok()?;
    let target = if root.is_dir() {
        root
    } else {
        repository.to_path_buf()
    };
    watcher.watch(&target, RecursiveMode::Recursive).ok()?;
    let profile_dir = repository.join(".meowpaw");
    if profile_dir.is_dir() {
        let _ = watcher.watch(&profile_dir, RecursiveMode::NonRecursive);
    } else {
        let _ = watcher.watch(repository, RecursiveMode::NonRecursive);
    }
    let git_path = |flag: &str| -> Option<PathBuf> {
        let out = profile::reading_git()
            .args(["rev-parse", "--path-format=absolute", flag])
            .current_dir(repository)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let p = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
        p.is_dir().then_some(p)
    };
    if let Some(git_dir) = git_path("--git-dir") {
        let _ = watcher.watch(&git_dir, RecursiveMode::NonRecursive);
        let refs = git_dir.join("refs");
        if refs.is_dir() {
            let _ = watcher.watch(&refs, RecursiveMode::Recursive);
        }
        if let Some(common_dir) = git_path("--git-common-dir")
            && common_dir != git_dir
        {
            let _ = watcher.watch(&common_dir, RecursiveMode::NonRecursive);
            let common_refs = common_dir.join("refs");
            if common_refs.is_dir() {
                let _ = watcher.watch(&common_refs, RecursiveMode::Recursive);
            }
        }
    }
    Some(watcher)
}

/// Reads the record on its own thread, once at the start and again on each
/// trigger, so a slow read never holds up a key or a redraw.
fn reader(
    view: &'static str,
    repository: PathBuf,
    trigger: Arc<Trigger>,
    polling: bool,
    tell: Sender<Message>,
) {
    std::thread::spawn(move || {
        loop {
            let start = Instant::now();
            let (rows, record, notice) = match read(view, &repository) {
                Ok((rows, record)) => (rows, Some((record, repository.clone())), None),
                Err(notice) => (Vec::new(), None, Some(notice)),
            };
            let snapshot = Snapshot {
                rows,
                record,
                notice,
                read: Instant::now(),
                took: start.elapsed(),
            };
            if tell.send(Message::Read(Box::new(snapshot))).is_err() {
                return;
            }
            trigger.wait(polling.then_some(POLL));
        }
    });
}

/// How a pushed detail pane refreshes itself when a new snapshot arrives.
#[derive(Clone)]
enum DetailSource {
    Shows(String),
    Row(String),
}

/// Where a person stands in a view: a list, or the detail Enter opened.
enum Level {
    List {
        key: Option<String>,
        rows: Vec<Row>,
        selected: usize,
    },
    Detail {
        source: DetailSource,
        lines: Vec<String>,
        scroll: usize,
    },
}

/// Stable prefix identifying a row across reloads (topic name before `:`, or
/// full text where there is none).
fn row_key(text: &str) -> String {
    text.split_once(':')
        .map(|(head, _)| head.to_string())
        .unwrap_or_else(|| text.to_string())
}

struct Screen {
    view: &'static str,
    snapshot: Option<Snapshot>,
    stack: Vec<Level>,
    help: bool,
    filter: Option<String>,
    typing: bool,
    stale: bool,
    polling: bool,
    colour: bool,
    detail_max_scroll: std::cell::Cell<usize>,
}

impl Screen {
    fn style(&self, state: State) -> Style {
        if self.colour {
            Style::default().fg(state.colour())
        } else {
            Style::default()
        }
    }

    fn clamp_selected(&mut self) {
        let wanted = self.filter.as_deref().unwrap_or("").to_lowercase();
        if let Some(Level::List { rows, selected, .. }) = self.stack.last_mut() {
            let visible_count = rows
                .iter()
                .filter(|row| wanted.is_empty() || row.text.to_lowercase().contains(&wanted))
                .count();
            *selected = (*selected).min(visible_count.saturating_sub(1));
        }
    }

    fn take(&mut self, snapshot: Snapshot) {
        if snapshot.notice.is_some() && !self.stack.is_empty() {
            self.snapshot = Some(snapshot);
            self.stale = false;
            return;
        }
        let root_rows = snapshot.rows.clone();
        let wanted = self.filter.as_deref().unwrap_or("").to_lowercase();
        let previous_depth = self.stack.len();
        if self.stack.is_empty() {
            self.stack.push(Level::List {
                key: None,
                rows: root_rows,
                selected: 0,
            });
        } else {
            let mut updated: Vec<Level> = Vec::with_capacity(self.stack.len());
            let mut current_rows = root_rows;
            let last_idx = self.stack.len().saturating_sub(1);
            for (idx, level) in std::mem::take(&mut self.stack).into_iter().enumerate() {
                match level {
                    Level::List {
                        key: None,
                        selected,
                        ..
                    } => {
                        let count = if idx == last_idx && !wanted.is_empty() {
                            current_rows
                                .iter()
                                .filter(|r| r.text.to_lowercase().contains(&wanted))
                                .count()
                        } else {
                            current_rows.len()
                        };
                        updated.push(Level::List {
                            key: None,
                            rows: current_rows.clone(),
                            selected: selected.min(count.saturating_sub(1)),
                        });
                    }
                    Level::List {
                        key: Some(parent_key),
                        selected,
                        ..
                    } => {
                        let Some(parent) = current_rows
                            .iter()
                            .find(|r| row_key(&r.text) == parent_key && !r.children.is_empty())
                        else {
                            break;
                        };
                        let child_rows = parent.children.clone();
                        let count = if idx == last_idx && !wanted.is_empty() {
                            child_rows
                                .iter()
                                .filter(|r| r.text.to_lowercase().contains(&wanted))
                                .count()
                        } else {
                            child_rows.len()
                        };
                        current_rows = child_rows.clone();
                        updated.push(Level::List {
                            key: Some(parent_key),
                            rows: child_rows,
                            selected: selected.min(count.saturating_sub(1)),
                        });
                    }
                    Level::Detail { source, scroll, .. } => {
                        let lines = match &source {
                            DetailSource::Shows(id) => snapshot
                                .record
                                .as_ref()
                                .map(|(rec, repo)| show_lines(rec, repo, id).0),
                            DetailSource::Row(k) => current_rows
                                .iter()
                                .find(|r| row_key(&r.text) == *k && !r.detail.is_empty())
                                .map(|r| r.detail.clone()),
                        };
                        let Some(lines) = lines else {
                            break;
                        };
                        let limit = self
                            .detail_max_scroll
                            .get()
                            .max(lines.len().saturating_sub(1));
                        updated.push(Level::Detail {
                            source,
                            scroll: scroll.min(limit),
                            lines,
                        });
                    }
                }
            }
            self.stack = updated;
            if self.stack.len() < previous_depth {
                self.filter = None;
                self.clamp_selected();
            }
        }
        self.snapshot = Some(snapshot);
        self.stale = false;
    }

    fn visible<'a>(&self, rows: &'a [Row]) -> Vec<&'a Row> {
        let wanted = self.filter.as_deref().unwrap_or("").to_lowercase();
        rows.iter()
            .filter(|row| wanted.is_empty() || row.text.to_lowercase().contains(&wanted))
            .collect()
    }

    /// Acts on one key, and says whether the view should quit.
    fn key(&mut self, code: KeyCode, modifiers: KeyModifiers) -> bool {
        if modifiers.contains(KeyModifiers::CONTROL) && code == KeyCode::Char('c') {
            return true;
        }
        if self.typing {
            match code {
                KeyCode::Enter => self.typing = false,
                KeyCode::Esc => {
                    self.typing = false;
                    self.filter = None;
                }
                KeyCode::Backspace => {
                    if let Some(filter) = self.filter.as_mut() {
                        filter.pop();
                    }
                }
                KeyCode::Char(c) => self.filter.get_or_insert_with(String::new).push(c),
                _ => {}
            }
            self.clamp_selected();
            return false;
        }
        match code {
            KeyCode::Char('q') => return true,
            KeyCode::Char('?') => self.help = !self.help,
            KeyCode::Char('/') => {
                self.typing = true;
                self.filter = Some(String::new());
                self.clamp_selected();
            }
            KeyCode::Char('j') | KeyCode::Down => self.step(1),
            KeyCode::Char('k') | KeyCode::Up => self.step(-1),
            KeyCode::Enter | KeyCode::Char('l') | KeyCode::Right => self.open(),
            KeyCode::Esc | KeyCode::Char('h') | KeyCode::Left => {
                if self.help {
                    self.help = false;
                } else if self.stack.len() > 1 {
                    self.stack.pop();
                    self.filter = None;
                    self.clamp_selected();
                } else {
                    self.filter = None;
                    self.clamp_selected();
                }
            }
            _ => {}
        }
        false
    }

    fn step(&mut self, by: isize) {
        let filter = self.filter.clone();
        let wanted = filter.as_deref().unwrap_or("").to_lowercase();
        match self.stack.last_mut() {
            Some(Level::List { rows, selected, .. }) => {
                let count = rows
                    .iter()
                    .filter(|row| wanted.is_empty() || row.text.to_lowercase().contains(&wanted))
                    .count();
                if count > 0 {
                    *selected = (*selected as isize + by).clamp(0, count as isize - 1) as usize;
                }
            }
            Some(Level::Detail { lines, scroll, .. }) => {
                let limit = self
                    .detail_max_scroll
                    .get()
                    .max(lines.len().saturating_sub(1));
                *scroll = (*scroll as isize + by).clamp(0, limit as isize) as usize;
            }
            None => {}
        }
    }

    fn open(&mut self) {
        let Some(Level::List { rows, selected, .. }) = self.stack.last() else {
            return;
        };
        let visible = self.visible(rows);
        if visible.is_empty() {
            return;
        }
        let idx = (*selected).min(visible.len().saturating_sub(1));
        let row = visible[idx].clone();
        if !row.children.is_empty() {
            self.filter = None;
            self.stack.push(Level::List {
                key: Some(row_key(&row.text)),
                rows: row.children,
                selected: 0,
            });
        } else if let Some(id) = &row.shows
            && let Some((record, repository)) =
                self.snapshot.as_ref().and_then(|s| s.record.as_ref())
        {
            self.stack.push(Level::Detail {
                source: DetailSource::Shows(id.clone()),
                lines: show_lines(record, repository, id).0,
                scroll: 0,
            });
        } else if !row.detail.is_empty() {
            self.stack.push(Level::Detail {
                source: DetailSource::Row(row_key(&row.text)),
                lines: row.detail,
                scroll: 0,
            });
        }
    }

    fn footer(&self) -> String {
        let mut out = binary();
        if let Some(snapshot) = &self.snapshot {
            let age = snapshot.read.elapsed().as_secs();
            out.push_str(&format!(", read {age}s ago"));
            let late = self.polling && snapshot.read.elapsed() > POLL + snapshot.took;
            if self.stale || late {
                out.push_str(&format!(", stale {age}s"));
            }
        } else {
            out.push_str(", reading");
        }
        out.push_str(", ? keys, q quits");
        out
    }

    fn draw(&self, frame: &mut Frame) {
        let area = frame.area();
        if area.width < MIN_COLS || area.height < MIN_ROWS {
            frame.render_widget(
                Paragraph::new(format!(
                    "too small: {}x{}, needs {MIN_COLS}x{MIN_ROWS}",
                    area.width, area.height
                )),
                area,
            );
            return;
        }
        let [head, body, foot] = Split::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .areas(area);
        let mut heading = format!("paw dash {}", self.view);
        if let Some(filter) = &self.filter {
            heading.push_str(&format!(", filter /{filter}"));
            if self.typing {
                heading.push('_');
            }
        }
        frame.render_widget(
            Paragraph::new(heading).style(Style::default().add_modifier(Modifier::BOLD)),
            head,
        );
        frame.render_widget(Paragraph::new(self.footer()), foot);
        if self.help {
            frame.render_widget(
                Paragraph::new(KEYS.join("\n")).wrap(Wrap { trim: false }),
                body,
            );
            return;
        }
        let Some(snapshot) = &self.snapshot else {
            frame.render_widget(Paragraph::new("reading the record"), body);
            return;
        };
        if let Some(notice) = &snapshot.notice {
            frame.render_widget(
                Paragraph::new(notice.as_str()).wrap(Wrap { trim: false }),
                body,
            );
            return;
        }
        match self.stack.last() {
            Some(Level::List { rows, selected, .. }) => {
                let visible = self.visible(rows);
                if visible.is_empty() {
                    frame.render_widget(Paragraph::new("nothing to show"), body);
                    return;
                }
                let selected = (*selected).min(visible.len().saturating_sub(1));
                let height = body.height as usize;
                let first = selected.saturating_sub(height.saturating_sub(1));
                let lines: Vec<Line> = visible
                    .iter()
                    .enumerate()
                    .skip(first)
                    .take(height)
                    .map(|(i, row)| {
                        let marker = if i == selected { "> " } else { "  " };
                        Line::from(vec![
                            Span::raw(marker),
                            Span::styled(
                                format!("{} {}", row.state.symbol(), row.state.word()),
                                self.style(row.state),
                            ),
                            Span::raw(format!("  {}", row.text)),
                        ])
                    })
                    .collect();
                frame.render_widget(Paragraph::new(lines), body);
            }
            Some(Level::Detail { lines, scroll, .. }) => {
                let text: Vec<Line> = lines.iter().map(|l| Line::from(l.as_str())).collect();
                let width = usize::from(body.width).max(1);
                let visual: usize = lines
                    .iter()
                    .map(|l| l.chars().count().div_ceil(width).max(1))
                    .sum();
                let max_scroll = visual.saturating_sub(1);
                self.detail_max_scroll.set(max_scroll);
                let clamped = (*scroll).min(max_scroll);
                frame.render_widget(
                    Paragraph::new(text)
                        .wrap(Wrap { trim: false })
                        .scroll((u16::try_from(clamped).unwrap_or(u16::MAX), 0)),
                    body,
                );
            }
            None => {}
        }
    }
}

/// What `?` lists.
const KEYS: [&str; 7] = [
    "?  list these keys, and again to close",
    "j, k, up, down  move the selection",
    "l, right, Enter  open the selection",
    "h, left, Escape  go back",
    "/  filter the list by text, Enter to keep it, Escape to clear it",
    "q  quit",
    "No key changes anything.",
];

pub(crate) fn main(rest: &[String]) -> u8 {
    let [view] = rest else {
        eprintln!("usage: paw dash <{}>", VIEWS.join(" | "));
        return USAGE;
    };
    let Some(view) = VIEWS.iter().copied().find(|v| v == view) else {
        eprintln!(
            "paw dash: no view is named {view}; the views are {}",
            VIEWS.join(", ")
        );
        return USAGE;
    };
    if !std::io::stdout().is_terminal() {
        eprintln!("paw dash: the {view} view draws in a terminal, and standard output isn't one");
        return USAGE;
    }
    let mut terminal = ratatui::init();
    let code = run(&mut terminal, view);
    ratatui::restore();
    code
}

fn run(terminal: &mut DefaultTerminal, view: &'static str) -> u8 {
    let repository = profile::repository_root();
    let (tell, heard): (Sender<Message>, Receiver<Message>) = mpsc::channel();
    let trigger = Arc::new(Trigger {
        changed: Mutex::new(false),
        wake: Condvar::new(),
    });
    let watcher = watch(&repository, trigger.clone(), tell.clone());
    let polling = watcher.is_none();
    reader(view, repository, trigger, polling, tell);
    let quit = Arc::new(AtomicBool::new(false));
    // A signal only sets the flag, and the loop below restores the terminal
    // on its next turn, because ratatui handles no signal itself.
    #[cfg(unix)]
    for signal in [
        signal_hook::consts::SIGTERM,
        signal_hook::consts::SIGINT,
        signal_hook::consts::SIGHUP,
    ] {
        let _ = signal_hook::flag::register(signal, quit.clone());
    }
    let colour = std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
    let mut screen = Screen {
        view,
        snapshot: None,
        stack: Vec::new(),
        help: false,
        filter: None,
        typing: false,
        stale: false,
        polling,
        colour,
        detail_max_scroll: std::cell::Cell::new(0),
    };
    let mut drawn: Option<Instant> = None;
    loop {
        if quit.load(Ordering::Relaxed) {
            break;
        }
        let mut dirty = drawn.is_none();
        while let Ok(message) = heard.try_recv() {
            match message {
                Message::Changed => screen.stale = true,
                Message::Read(snapshot) => screen.take(*snapshot),
            }
            dirty = true;
        }
        if event::poll(Duration::from_millis(100)).unwrap_or(false) {
            // Every event waiting now is one batch, so a run of resizes
            // redraws once, at the last size.
            loop {
                match event::read() {
                    Ok(Event::Key(key)) if key.kind == KeyEventKind::Press => {
                        if screen.key(key.code, key.modifiers) {
                            quit.store(true, Ordering::Relaxed);
                        }
                    }
                    Ok(_) => {}
                    Err(_) => quit.store(true, Ordering::Relaxed),
                }
                if !event::poll(Duration::ZERO).unwrap_or(false) {
                    break;
                }
            }
            dirty = true;
        }
        if quit.load(Ordering::Relaxed) {
            break;
        }
        if dirty || drawn.is_none_or(|d| d.elapsed() >= Duration::from_secs(1)) {
            if terminal.draw(|frame| screen.draw(frame)).is_err() {
                break;
            }
            drawn = Some(Instant::now());
        }
    }
    drop(watcher);
    super::CLEAN
}
