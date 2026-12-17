// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! The method's views, run in a real terminal: a pseudo-terminal this test
//! opens, reads and resizes (ADR-4980, SPC-1400 "The method's views").

#![cfg(all(feature = "dash", unix))]

use std::io::Read;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A scratch directory of its own, removed when the test ends.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "meow-dash-{name}-{}-{stamp}-{n}",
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

fn write(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn record(kind: &str, id: &str, status: &str, fields: &str, sections: &[&str]) -> String {
    let mut out = format!(
        "---\nid: {id}\nartifact: {kind}\nstatus: {status}\nrevised: 2026-01-01\n{fields}---\n\n# A title for {id}\n\n"
    );
    for section in sections {
        out.push_str(&format!("## {section}\n\nText.\n\n"));
    }
    out
}

const DECISION: [&str; 7] = [
    "Decision",
    "Why",
    "Alternatives",
    "What it costs",
    "What would reverse it",
    "Consequences",
    "Plan",
];

/// A record with one requirement topic of two requirements, one decision and
/// one specification, in a git repository of its own.
fn fixture(name: &str) -> Dir {
    let dir = Dir::new(name);
    let done = Command::new("git")
        .args(["init", "-q", "--template="])
        .current_dir(&dir.0)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(done.status.success(), "git init failed: {done:?}");
    write(
        &dir.0,
        ".meowpaw/profile.toml",
        "[record]\nroot = \"project\"\n",
    );
    let root = dir.0.join("project");
    write(
        &root,
        "specs/SPC-0001-a-part.md",
        &record(
            "spec",
            "SPC-0001",
            "live",
            "states: [REQ-0001, REQ-0002]\n",
            &["Scope"],
        ),
    );
    write(
        &root,
        "requirements/storage.md",
        "---\nartifact: requirements\ntopic: storage\nrevised: 2026-01-01\n---\n\n# Storage\n\n\
## REQ-0001\n\n- status: approved\n- revised: 2026-01-01\n- class: functional\n- verification: static\n\nThe store MUST keep each version.\n\n\
## REQ-0002\n\n- status: approved\n- revised: 2026-01-01\n- class: functional\n- verification: static\n\nThe store MUST name each version.\n",
    );
    write(
        &root,
        "adrs/ADR-0010-a-choice.md",
        &record(
            "adr",
            "ADR-0010",
            "approved",
            "addresses: [REQ-0001]\n",
            &DECISION,
        ),
    );
    dir
}

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_paw")
}

fn layout() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/meow-flow/lib/layout.toml")
}

fn nonzero(n: u16) -> std::num::NonZeroU16 {
    std::num::NonZeroU16::new(n).unwrap()
}

fn winsize(rows: u16, cols: u16) -> libc::winsize {
    libc::winsize {
        ws_row: rows,
        ws_col: cols,
        ws_xpixel: 0,
        ws_ypixel: 0,
    }
}

/// A view running in a pseudo-terminal, with everything it wrote kept as raw
/// bytes and as the screen a terminal would show.
struct View {
    master: OwnedFd,
    slave: OwnedFd,
    child: Child,
    screen: Arc<Mutex<vt100::Parser>>,
    raw: Arc<Mutex<Vec<u8>>>,
    /// The slave's terminal settings before the view started.
    before: libc::termios,
}

impl View {
    fn start(dir: &Path, view: &str, env: &[(&str, &str)], rows: u16, cols: u16) -> View {
        let (mut master, mut slave) = (0, 0);
        let mut size = winsize(rows, cols);
        let opened = unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                // A pointer, because macOS takes it mutable and Linux constant.
                std::ptr::addr_of_mut!(size),
            )
        };
        assert_eq!(opened, 0, "openpty failed");
        let master = unsafe { OwnedFd::from_raw_fd(master) };
        let slave = unsafe { OwnedFd::from_raw_fd(slave) };
        let mut before: libc::termios = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe { libc::tcgetattr(slave.as_raw_fd(), &mut before) },
            0
        );
        let mut command = Command::new(binary());
        command
            .args(["record", "dash", view])
            .current_dir(dir)
            .env("MEOW_LAYOUT", layout())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("TERM", "xterm-256color")
            .env_remove("NO_COLOR")
            .stdin(Stdio::from(slave.try_clone().unwrap()))
            .stdout(Stdio::from(slave.try_clone().unwrap()))
            .stderr(Stdio::from(slave.try_clone().unwrap()));
        for (key, value) in env {
            command.env(key, value);
        }
        unsafe {
            command.pre_exec(|| {
                // Start a new session without acquiring the PTY slave as the
                // controlling terminal (no TIOCSCTTY). That detaches from any
                // parent `/dev/tty` so `crossterm` reads our PTY slave via
                // stdin/stdout instead of the caller's terminal, while child
                // exit never revokes the PTY slave so `tcgetattr` still reads
                // its restored termios settings.
                libc::setsid();
                Ok(())
            });
        }
        let child = command.spawn().unwrap();
        let screen = Arc::new(Mutex::new(vt100::Parser::new(
            nonzero(rows),
            nonzero(cols),
            0,
        )));
        let raw = Arc::new(Mutex::new(Vec::new()));
        let mut reader = std::fs::File::from(master.try_clone().unwrap());
        let (to_screen, to_raw) = (screen.clone(), raw.clone());
        std::thread::spawn(move || {
            let mut buffer = [0u8; 8192];
            while let Ok(n) = reader.read(&mut buffer) {
                if n == 0 {
                    break;
                }
                to_screen.lock().unwrap().process(&buffer[..n]);
                to_raw.lock().unwrap().extend_from_slice(&buffer[..n]);
            }
        });
        View {
            master,
            slave,
            child,
            screen,
            raw,
            before,
        }
    }

    fn contents(&self) -> String {
        self.screen.lock().unwrap().screen().contents()
    }

    /// Waits up to ten seconds for the screen to satisfy `test`, and returns
    /// what it showed last.
    fn wait_for(&self, what: &str, test: impl Fn(&str) -> bool) -> String {
        self.wait_within(what, Duration::from_secs(10), test)
    }

    /// Waits up to `limit` for the screen to satisfy `test`.
    fn wait_within(&self, what: &str, limit: Duration, test: impl Fn(&str) -> bool) -> String {
        let start = Instant::now();
        loop {
            let shown = self.contents();
            if test(&shown) {
                return shown;
            }
            assert!(
                start.elapsed() < limit,
                "the screen never showed {what}:\n{shown}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn shows(&self, text: &str) -> String {
        self.wait_for(text, |s| s.contains(text))
    }

    fn keys(&self, bytes: &[u8]) {
        let written =
            unsafe { libc::write(self.master.as_raw_fd(), bytes.as_ptr().cast(), bytes.len()) };
        assert_eq!(written, bytes.len() as isize);
    }

    fn resize(&self, rows: u16, cols: u16) {
        let size = winsize(rows, cols);
        self.screen
            .lock()
            .unwrap()
            .set_size(nonzero(rows), nonzero(cols));
        assert_eq!(
            unsafe { libc::ioctl(self.master.as_raw_fd(), libc::TIOCSWINSZ, &size) },
            0
        );
        // The kernel tells only a terminal's own session of a resize.
        self.signal(libc::SIGWINCH);
    }

    fn signal(&self, signal: i32) {
        assert_eq!(unsafe { libc::kill(self.child.id() as i32, signal) }, 0);
    }

    /// Waits for the view to exit, and returns its exit status.
    fn exited(&mut self) -> std::process::ExitStatus {
        let start = Instant::now();
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                // Let the reader take the last bytes.
                std::thread::sleep(Duration::from_millis(200));
                return status;
            }
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "the view didn't exit"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Whether the terminal is as the view found it: the same line settings,
    /// so out of raw mode, and the alternate screen left after it was taken.
    fn restored(&self) -> bool {
        let mut after: libc::termios = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe { libc::tcgetattr(self.slave.as_raw_fd(), &mut after) },
            0
        );
        let raw = self.raw.lock().unwrap();
        let text = String::from_utf8_lossy(&raw);
        let entered = text.rfind("\x1b[?1049h");
        let left = text.rfind("\x1b[?1049l");
        after.c_lflag == self.before.c_lflag
            && after.c_iflag == self.before.c_iflag
            && entered.is_some()
            && left > entered
    }
}

impl Drop for View {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// REQ-5602: the footer names the binary the view ran, with its path and its
/// version.
#[test]
fn the_footer_names_the_binary_it_ran() {
    let dir = fixture("footer");
    let view = View::start(&dir.0, "attention", &[], 30, 220);
    view.shows(binary());
    view.shows("version");
}

/// ADR-4980 outcome 6, REQ-5604: a record that holds no artifact is said to
/// be empty, naming the binary, and never shown as nothing to do.
#[test]
fn an_empty_record_is_said_to_be_empty() {
    let dir = Dir::new("empty");
    std::fs::create_dir_all(dir.0.join("project")).unwrap();
    write(
        &dir.0,
        ".meowpaw/profile.toml",
        "[record]\nroot = \"project\"\n",
    );
    let view = View::start(&dir.0, "attention", &[], 30, 220);
    let shown = view.shows("holds no artifact");
    let words = shown.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        words.contains(&format!("holds no artifact, as {}", binary())),
        "{shown}"
    );
}

/// REQ-5622: a missing record root is named, with the key that sets it and
/// the command that checks it.
#[test]
fn a_missing_record_root_names_what_would_produce_it() {
    let dir = Dir::new("missing");
    write(
        &dir.0,
        ".meowpaw/profile.toml",
        "[record]\nroot = \"nowhere\"\n",
    );
    let view = View::start(&dir.0, "attention", &[], 30, 220);
    let shown = view.shows("doesn't exist");
    assert!(
        shown.contains("[record] root") && shown.contains("paw check"),
        "{shown}"
    );
}

/// REQ-5600, SPC-1400 "When a view redraws": a file written under the record
/// root shows in the view without a key being pressed.
#[test]
fn a_change_under_the_record_root_redraws_the_view() {
    let dir = fixture("refresh");
    let view = View::start(&dir.0, "attention", &[], 30, 220);
    view.shows("ADR-0010");
    write(
        &dir.0.join("project"),
        "adrs/ADR-0020-a-draft.md",
        &record(
            "adr",
            "ADR-0020",
            "draft",
            "addresses: [REQ-0002]\n",
            &DECISION,
        ),
    );
    view.shows("ADR-0020");
}

/// ADR-4980 outcome 4, REQ-5630: SIGTERM, SIGINT and SIGHUP each leave the
/// terminal out of raw mode and off the alternate screen.
#[test]
fn each_signal_leaves_the_terminal_as_the_view_found_it() {
    let dir = fixture("signals");
    for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
        let mut view = View::start(&dir.0, "attention", &[], 30, 120);
        view.shows("ADR-0010");
        view.signal(signal);
        let status = view.exited();
        assert!(
            view.restored(),
            "signal {signal} left the terminal changed ({status:?})"
        );
    }
}

/// REQ-5630: quitting with `q` leaves the terminal as the view found it.
#[test]
fn quitting_leaves_the_terminal_as_the_view_found_it() {
    let dir = fixture("quit");
    let mut view = View::start(&dir.0, "attention", &[], 30, 120);
    view.shows("ADR-0010");
    view.keys(b"q");
    let status = view.exited();
    assert!(status.success(), "{status:?}");
    assert!(view.restored());
}

/// ADR-4980 outcome 5, REQ-5626, REQ-5628: below the minimum size the view
/// shows one line saying so, and back above it the full view again.
#[test]
fn a_terminal_too_small_shows_one_line_until_it_grows() {
    let dir = fixture("resize");
    let view = View::start(&dir.0, "attention", &[], 30, 120);
    view.shows("ADR-0010");
    view.resize(5, 40);
    let shown = view.shows("too small");
    assert_eq!(
        shown.lines().filter(|l| !l.trim().is_empty()).count(),
        1,
        "{shown}"
    );
    view.resize(30, 120);
    view.wait_for("the full view", |s| {
        s.contains("ADR-0010") && !s.contains("too small")
    });
}

/// The fixture with a draft decision waiting for approval.
fn with_draft(name: &str) -> Dir {
    let dir = fixture(name);
    write(
        &dir.0.join("project"),
        "adrs/ADR-0020-a-draft.md",
        &record(
            "adr",
            "ADR-0020",
            "draft",
            "addresses: [REQ-0002]\n",
            &DECISION,
        ),
    );
    dir
}

/// The lines of the list under the heading, without blank ones and without
/// the footer.
fn listed(shown: &str) -> Vec<String> {
    shown
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty() && !l.contains(binary()))
        .map(|l| l.trim().to_string())
        .collect()
}

/// ADR-4980 outcome 1, REQ-5606, REQ-5610: a draft is listed first, with the
/// command that approves it, and nothing above it.
#[test]
fn attention_lists_a_draft_first_with_its_approval() {
    let dir = with_draft("attention");
    let view = View::start(&dir.0, "attention", &[], 30, 160);
    let shown = view.shows("paw approve ADR-0020");
    let rows = listed(&shown);
    assert!(
        rows.first().is_some_and(|r| r.contains("ADR-0020")
            && r.contains("waiting")
            && r.contains("paw approve ADR-0020")),
        "{shown}"
    );
    assert!(
        rows.iter().skip(1).all(|r| !r.contains("waiting")),
        "{shown}"
    );
}

/// SPC-1400 "What each view shows": the chain lists each open decision with
/// the step it stands at, its next step and what `paw ready` says, the
/// waiting ones first.
#[test]
fn the_chain_lists_each_open_record_with_its_step() {
    let dir = with_draft("chain");
    let view = View::start(&dir.0, "chain", &[], 30, 160);
    let shown = view.shows("ADR-0010");
    let rows = listed(&shown);
    let draft = rows.iter().position(|r| r.contains("ADR-0020")).unwrap();
    let open = rows.iter().position(|r| r.contains("ADR-0010")).unwrap();
    assert!(draft < open, "{shown}");
    assert!(rows[open].contains("implement"), "{shown}");
    assert!(rows[open].contains("paw ready"), "{shown}");
}

/// REQ-5654, SPC-1400: requirements are grouped by topic, Enter on a topic
/// lists its requirements with their states, and Enter on a requirement shows
/// what `paw show` prints for it.
#[test]
fn the_requirements_view_groups_by_topic_and_opens_each() {
    let dir = fixture("requirements");
    let view = View::start(&dir.0, "requirements", &[], 30, 160);
    let shown = view.shows("storage");
    assert!(shown.contains("2 in force"), "{shown}");
    view.keys(b"\r");
    view.shows("REQ-0002");
    view.keys(b"j\r");
    view.shows("REQ-0002 requirement, approved");
    view.keys(b"h");
    view.shows("REQ-0001");
}

/// REQ-4312, SPC-1400: the requirements view shows per-topic linked-test counts
/// for closed non-judgement requirements and opens a requirement's `Tests` section.
#[test]
fn the_requirements_view_shows_linked_test_counts_and_tests_section() {
    let dir = fixture("requirements-tests");
    let _ = std::fs::remove_dir_all(dir.0.join("project/adrs"));
    std::fs::create_dir_all(dir.0.join("tests")).unwrap();
    std::fs::write(dir.0.join("tests/suite.txt"), "case_alpha\n").unwrap();
    std::fs::write(
        dir.0.join("project/requirements/storage.md"),
        "\
---
artifact: requirements
topic: storage
revised: 2026-12-17
---

# Storage

## REQ-0001

- class: functional
- status: approved
- revised: 2026-12-17
- verification: behavioural
- elaborates: SPC-0001
- tests: [tests/suite.txt#case_alpha]

The store MUST persist records.

## REQ-0002

- class: functional
- status: approved
- revised: 2026-12-17
- verification: static
- elaborates: SPC-0001

The store MUST validate records.
",
    )
    .unwrap();
    std::fs::write(
        dir.0.join("project/specs/SPC-0001-storage.md"),
        "---\nid: SPC-0001\nartifact: spec\nstatus: live\nrevised: 2026-12-17\nstates: [REQ-0001, REQ-0002]\n---\n\n# Storage\n\n## Scope\n\nScope.\n\n## Boundary\n\nBoundary.\n\n## Behaviour\n\nBehaviour.\n\n## Failure paths\n\nFailures.\n",
    )
    .unwrap();
    let view = View::start(&dir.0, "requirements", &[], 30, 180);
    let shown = view.shows("1/2 tests linked");
    assert!(shown.contains("storage:"), "{shown}");
    view.keys(b"\r");
    view.shows("REQ-0001");
    view.keys(b"\r");
    let detail = view.shows("tests/suite.txt#case_alpha");
    assert!(detail.contains("Tests"), "{detail}");
}

/// ADR-4980 outcome 2: on this repository the topics' counts add up to the
/// `in force` figure `paw status` prints.
#[test]
fn the_topics_add_up_to_what_status_counts() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let status = Command::new(binary())
        .args(["record", "status"])
        .current_dir(&repository)
        .env("MEOW_LAYOUT", layout())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&status.stdout);
    let figure: usize = text
        .lines()
        .find_map(|l| {
            l.trim()
                .split_once(" in force:")
                .map(|(n, _)| n.to_string())
        })
        .expect("status printed no in force figure")
        .parse()
        .unwrap();
    let view = View::start(&repository, "requirements", &[], 120, 200);
    let shown = view.wait_within("the topics", Duration::from_secs(120), |s| {
        s.contains(", read ") && s.matches(" in force").count() > 10
    });
    let sum: usize = shown
        .lines()
        .filter_map(|l| l.split_once(" in force").map(|(head, _)| head))
        .filter_map(|head| head.rsplit(' ').next()?.parse::<usize>().ok())
        .sum();
    assert_eq!(sum, figure, "{shown}");

    if let Some((status_linked, status_closed)) = text.lines().find_map(|l| {
        let rest = l.trim().strip_prefix("tests linked: ")?;
        let (linked, tail) = rest.split_once(" of ")?;
        let (closed, _) = tail.split_once(" closed requirements")?;
        Some((linked.parse::<usize>().ok()?, closed.parse::<usize>().ok()?))
    }) {
        let (dash_linked, dash_closed) = shown
            .lines()
            .filter_map(|l| {
                let (head, _) = l.split_once(" tests linked")?;
                let pair = head.rsplit(' ').next()?;
                let (linked, closed) = pair.split_once('/')?;
                Some((linked.parse::<usize>().ok()?, closed.parse::<usize>().ok()?))
            })
            .fold((0usize, 0usize), |(al, ac), (l, c)| (al + l, ac + c));
        assert_eq!(dash_linked, status_linked, "{shown}");
        assert_eq!(dash_closed, status_closed, "{shown}");
    }
}

/// Whether `bytes` hold a colour escape sequence: a foreground or background
/// colour in any of the terminal's forms.
fn coloured(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    let mut rest = text.as_ref();
    while let Some(at) = rest.find("\x1b[") {
        let tail = &rest[at + 2..];
        let end = tail
            .find(|c: char| c.is_ascii_alphabetic())
            .unwrap_or(tail.len());
        if tail[end..].starts_with('m') {
            for code in tail[..end].split(';') {
                if let Ok(n) = code.parse::<u32>()
                    && matches!(n, 30..=39 | 40..=49 | 90..=97 | 100..=107)
                    && n != 39
                    && n != 49
                {
                    return true;
                }
            }
        }
        rest = &tail[end..];
    }
    false
}

/// ADR-4980 outcome 3, REQ-5614, REQ-5616: with `NO_COLOR` set, no view
/// prints a colour, and every state still reads as a word.
#[test]
fn no_color_prints_no_colour_and_keeps_every_word() {
    let dir = with_draft("no-color");
    for (view, word) in [
        ("attention", "waiting"),
        ("chain", "waiting"),
        ("requirements", "in force"),
    ] {
        let coloured_view = View::start(&dir.0, view, &[], 30, 160);
        coloured_view.shows(word);
        std::thread::sleep(Duration::from_millis(300));
        assert!(
            coloured(&coloured_view.raw.lock().unwrap()),
            "{view} printed no colour even without NO_COLOR"
        );
        let plain = View::start(&dir.0, view, &[("NO_COLOR", "1")], 30, 160);
        plain.shows(word);
        std::thread::sleep(Duration::from_millis(300));
        assert!(
            !coloured(&plain.raw.lock().unwrap()),
            "{view} printed a colour with NO_COLOR set"
        );
    }
}

/// REQ-5658: `?` lists the keys, and `/` filters the list by text.
#[test]
fn the_keys_list_themselves_and_filter() {
    let dir = with_draft("keys");
    let view = View::start(&dir.0, "attention", &[], 30, 160);
    view.shows("ADR-0010");
    view.keys(b"?");
    view.shows("filter the list by text");
    view.keys(b"?");
    view.keys(b"/ADR-0020\r");
    view.wait_for("only the draft", |s| {
        s.contains("ADR-0020") && !listed(s).iter().any(|r| r.contains("ADR-0010"))
    });
}
