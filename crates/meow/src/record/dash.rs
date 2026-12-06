// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! `paw dash <view>`: one live, read-only view of the method, drawn in the
//! terminal it runs in (SPC-1400, ADR-4980). A view reads the record through
//! the derivation every other subcommand uses, writes nothing and runs no
//! other program.

use super::{
    CHECKS, Doc, OLD_FORM, Record, USAGE, approved, bare, check_needs, kind_of, known, load_layout,
    of_kind, position, read_record, record_root, run_check, title, unavailable_for, upgrade,
};
use crate::profile;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout as Split};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const VIEWS: [&str; 1] = ["attention"];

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
}

impl State {
    pub(crate) fn word(self) -> &'static str {
        match self {
            State::Waiting => "waiting",
            State::Failing => "failing",
            State::Unresolved => "unresolved",
            State::Next => "next",
        }
    }

    fn symbol(self) -> &'static str {
        match self {
            State::Waiting => "!",
            State::Failing => "x",
            State::Unresolved => "?",
            State::Next => ">",
        }
    }

    fn colour(self) -> Color {
        match self {
            State::Waiting => Color::Yellow,
            State::Failing => Color::Red,
            State::Unresolved => Color::Magenta,
            State::Next => Color::Cyan,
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
}

impl Row {
    fn new(state: State, text: String) -> Row {
        Row {
            state,
            text,
            detail: Vec::new(),
            children: Vec::new(),
        }
    }
}

/// What one read of the record gave a view: its rows, or a notice in their
/// place where there is nothing to show them from.
struct Snapshot {
    rows: Vec<Row>,
    notice: Option<String>,
    read: Instant,
    took: Duration,
}

/// The binary this view runs, with its path and version, as the footer and
/// the empty record's notice name it (REQ-5602).
fn binary() -> String {
    let path = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "paw".to_string());
    match profile::unit_version() {
        version if version.is_empty() => format!("{path}, version unknown"),
        version => format!("{path}, version {version}"),
    }
}

/// The rows of `view`, read from the record of `repository`, or the notice
/// that says why there are none.
fn read(view: &str, repository: &Path) -> Result<Vec<Row>, String> {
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
    Ok(match view {
        _ => attention(&record, repository, &root),
    })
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
        let place = position(record, doc);
        if place.starts_with("closed:") {
            continue;
        }
        let mut row = Row::new(
            State::Next,
            format!("{} {}: {place}", bare(doc.id()), title(doc)),
        );
        row.detail = vec![doc.shown.clone()];
        rows.push(row);
    }
    rows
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
    Read(Snapshot),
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
    let git = repository.join(".git");
    if git.is_dir() {
        let _ = watcher.watch(&git, RecursiveMode::NonRecursive);
        let _ = watcher.watch(&git.join("refs"), RecursiveMode::Recursive);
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
            let (rows, notice) = match read(view, &repository) {
                Ok(rows) => (rows, None),
                Err(notice) => (Vec::new(), Some(notice)),
            };
            let snapshot = Snapshot {
                rows,
                notice,
                read: Instant::now(),
                took: start.elapsed(),
            };
            if tell.send(Message::Read(snapshot)).is_err() {
                return;
            }
            trigger.wait(polling.then_some(POLL));
        }
    });
}

/// Where a person stands in a view: a list, or the detail Enter opened.
enum Level {
    List { rows: Vec<Row>, selected: usize },
    Detail { lines: Vec<String>, scroll: usize },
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
}

impl Screen {
    fn style(&self, state: State) -> Style {
        if self.colour {
            Style::default().fg(state.colour())
        } else {
            Style::default()
        }
    }

    fn take(&mut self, snapshot: Snapshot) {
        let rows = snapshot.rows.clone();
        match self.stack.first_mut() {
            Some(Level::List {
                rows: old,
                selected,
            }) => {
                *selected = (*selected).min(rows.len().saturating_sub(1));
                *old = rows;
            }
            _ => self.stack = vec![Level::List { rows, selected: 0 }],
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
            return false;
        }
        match code {
            KeyCode::Char('q') => return true,
            KeyCode::Char('?') => self.help = !self.help,
            KeyCode::Char('/') => {
                self.typing = true;
                self.filter = Some(String::new());
            }
            KeyCode::Char('j') | KeyCode::Down => self.step(1),
            KeyCode::Char('k') | KeyCode::Up => self.step(-1),
            KeyCode::Enter | KeyCode::Char('l') | KeyCode::Right => self.open(),
            KeyCode::Esc | KeyCode::Char('h') | KeyCode::Left => {
                if self.help {
                    self.help = false;
                } else if self.stack.len() > 1 {
                    self.stack.pop();
                } else {
                    self.filter = None;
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
            Some(Level::List { rows, selected }) => {
                let count = rows
                    .iter()
                    .filter(|row| wanted.is_empty() || row.text.to_lowercase().contains(&wanted))
                    .count();
                if count > 0 {
                    *selected = (*selected as isize + by).clamp(0, count as isize - 1) as usize;
                }
            }
            Some(Level::Detail { lines, scroll }) => {
                *scroll = (*scroll as isize + by).clamp(0, lines.len().saturating_sub(1) as isize)
                    as usize;
            }
            None => {}
        }
    }

    fn open(&mut self) {
        let Some(Level::List { rows, selected }) = self.stack.last() else {
            return;
        };
        let visible = self.visible(rows);
        let Some(row) = visible.get(*selected).copied().cloned() else {
            return;
        };
        if !row.children.is_empty() {
            self.filter = None;
            self.stack.push(Level::List {
                rows: row.children,
                selected: 0,
            });
        } else if !row.detail.is_empty() {
            self.stack.push(Level::Detail {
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
            frame.render_widget(Paragraph::new(KEYS.join("\n")), body);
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
            Some(Level::List { rows, selected }) => {
                let visible = self.visible(rows);
                if visible.is_empty() {
                    frame.render_widget(Paragraph::new("nothing to show"), body);
                    return;
                }
                let height = body.height as usize;
                let first = selected.saturating_sub(height.saturating_sub(1));
                let lines: Vec<Line> = visible
                    .iter()
                    .enumerate()
                    .skip(first)
                    .take(height)
                    .map(|(i, row)| {
                        let marker = if i == *selected { "> " } else { "  " };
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
            Some(Level::Detail { lines, scroll }) => {
                let text: Vec<Line> = lines
                    .iter()
                    .skip(*scroll)
                    .map(|l| Line::from(l.as_str()))
                    .collect();
                frame.render_widget(Paragraph::new(text), body);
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
                Message::Read(snapshot) => screen.take(snapshot),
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
