// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Project an approved decision or defect onto one GitHub issue (ADR-3090).
//!
//! SPC-1080 states the behaviour. The record owns the issue's title and
//! body, and the mapping lives on the record: `issue:` names the issue and
//! `projected:` the fingerprint of what was written, so a replay finds nothing
//! to do and the mapping survives losing the tracker. The fingerprint is the
//! first twelve hex digits of the SHA-256 of the title, a newline and the body,
//! which `shasum -a 256` reproduces by hand. Every call goes through the
//! request layer, and a throttle stops the run where it is met (ADR-1810).
//! The issues a run created are read back in one listing after its last
//! create, and a run that stops says what it projected, what it created and
//! couldn't read back, and what it left (REQ-2572).

use super::name_repository;
use super::request::{Failure, Layer};
use crate::profile::{self, Profile};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub(super) const CLEAN: u8 = 0;
pub(super) const FOUND: u8 = 1;
pub(super) const UNREAD: u8 = 3;

pub(super) struct Record {
    pub(super) path: PathBuf,
    pub(super) text: String,
}

impl Record {
    pub(super) fn field(&self, key: &str) -> String {
        front_matter(&self.text)
            .iter()
            .find(|l| l.starts_with(&format!("{key}:")))
            .map(|l| {
                l[key.len() + 1..]
                    .split('#')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string()
            })
            .unwrap_or_default()
    }

    pub(super) fn title(&self) -> String {
        self.text
            .lines()
            .find(|l| l.starts_with("# "))
            .map(|l| l[2..].trim().to_string())
            .unwrap_or_default()
    }

    /// The requirement identifiers in `key`, which may run over several lines.
    fn requirements(&self, key: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut inside = false;
        for line in front_matter(&self.text) {
            if line.starts_with(&format!("{key}:")) {
                inside = true;
            } else if !line.starts_with(' ') && !line.starts_with(']') && line.contains(':') {
                inside = false;
            }
            if inside {
                for word in line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
                    if word.len() == 8 && word.starts_with("REQ-") {
                        out.push(word.to_string());
                    }
                }
            }
        }
        out
    }

    /// A section's text with its line breaks, for a body a reader follows.
    fn section_text(&self, name: &str) -> String {
        let mut out: Vec<&str> = Vec::new();
        let mut inside = false;
        for line in self.text.lines() {
            if let Some(heading) = line.strip_prefix("## ") {
                inside = heading.trim() == name;
                continue;
            }
            if inside {
                out.push(line);
            }
        }
        out.join("\n").trim().to_string()
    }
}

fn front_matter(text: &str) -> Vec<&str> {
    let mut lines = text.lines();
    if lines.next() != Some("---") {
        return Vec::new();
    }
    lines.take_while(|l| *l != "---").collect()
}

pub(super) fn records(dir: &Path, prefix: &str) -> Vec<Record> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<Record> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(prefix) && n.ends_with(".md"))
        })
        .filter_map(|path| {
            std::fs::read_to_string(&path)
                .ok()
                .map(|text| Record { path, text })
        })
        .collect();
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

/// The folders under the record's root that hold `kind`, as `paw` resolves
/// the profile (REQ-5730): the layout's directory where the profile declares
/// none, and the usual one where no layout reaches this binary, as in a
/// repository with `meow-github` and no `meow-flow`.
pub(super) fn folders(table: &toml::Table, kind: &str) -> Vec<String> {
    let layout = crate::record::load_layout().ok();
    crate::record::declaration::resolve_with(Some(table), |name| {
        layout
            .as_ref()
            .and_then(|l| l.kinds.iter().find(|k| k.name == name))
            .and_then(|k| k.dir.clone())
            .unwrap_or_else(|| {
                match name {
                    "decision" => "adrs",
                    "defect" => "bugs",
                    _ => "",
                }
                .to_string()
            })
    })
    .folders(kind)
}

/// Each record of `kind` under `base`, the record's root, whose file name
/// starts with `prefix`, from every folder the kind sits in.
pub(super) fn records_of(
    base: &Path,
    table: &toml::Table,
    kind: &str,
    prefix: &str,
) -> Vec<Record> {
    let mut out: Vec<Record> = folders(table, kind)
        .iter()
        .flat_map(|folder| records(&base.join(folder), prefix))
        .collect();
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

pub fn fingerprint(title: &str, body: &str) -> String {
    let digest = Sha256::digest(format!("{title}\n{body}").as_bytes());
    digest.iter().take(6).map(|b| format!("{b:02x}")).collect()
}

/// What the record says its issue holds: its title, and its body without the
/// marker, which names the fingerprint and so can't be part of it.
pub(super) fn projection(record: &Record) -> (String, String) {
    let id = record.field("id");
    let title = format!("{id}: {}", record.title());
    let names = if record.field("artifact") == "adr" {
        record.requirements("addresses")
    } else {
        record.requirements("violates")
    };
    let mut body = format!("The work of {id}.");
    if !names.is_empty() {
        body.push_str(&format!("\n\nNames {}.", names.join(", ")));
    }
    let plan = record.section_text("Plan");
    if !plan.is_empty() {
        body.push_str(&format!("\n\n## Plan\n\n{plan}"));
    }
    (title, body)
}

pub(super) fn marker(id: &str, fingerprint: &str) -> String {
    format!("<!-- meow-github: projected from {id} at {fingerprint} -->")
}

/// Writes `issue:`, `projected:` and `tracked:` into the record's front matter.
pub(super) fn record_mapping(
    task: &Record,
    number: u64,
    fingerprint: &str,
    tracked: &str,
) -> std::io::Result<()> {
    let mut out = Vec::new();
    let mut in_front = false;
    let mut fences = 0;
    for line in task.text.lines() {
        if line == "---" {
            fences += 1;
            in_front = fences == 1;
            // A record written without the optional fields gets them here, or a
            // replay finds no mapping and opens a second issue (BUG-1210).
            if fences == 2 && !out.iter().any(|l: &String| l.starts_with("issue:")) {
                out.push(format!("issue: {number}"));
            }
            if fences == 2 && !out.iter().any(|l: &String| l.starts_with("projected:")) {
                out.push(format!("projected: {fingerprint}"));
                out.push(format!("tracked: {tracked}"));
            }
        } else if in_front && line.starts_with("issue:") {
            out.push(format!("issue: {number}"));
            continue;
        } else if in_front && line.starts_with("projected:") {
            out.push(format!("projected: {fingerprint}"));
            out.push(format!("tracked: {tracked}"));
            continue;
        } else if in_front && line.starts_with("tracked:") {
            // Written after `projected:`, so an older line is dropped here.
            continue;
        }
        out.push(line.to_string());
    }
    if fences < 2 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "record has no closing front matter delimiter",
        ));
    }
    let mut text = out.join("\n");
    if task.text.ends_with('\n') {
        text.push('\n');
    }
    std::fs::write(&task.path, text)
}

pub(super) fn same(a: &str, b: &str) -> bool {
    a.replace("\r\n", "\n").trim_end() == b.replace("\r\n", "\n").trim_end()
}

/// The tracker side's fingerprint: the title, the body without its marker and
/// the issue's state, which the mapping carries as `tracked:` beside the record
/// side's `projected:` (REQ-4704, ADR-2890).
pub(super) fn tracker_fingerprint(title: &str, body: &str, closed: bool) -> String {
    let state = if closed { "closed" } else { "open" };
    fingerprint(title, &format!("{body}\n{state}"))
}

/// What the tracker holds now: the title, the body without its marker and
/// whether the issue is closed.
pub(super) struct Tracker {
    pub(super) title: String,
    pub(super) body: String,
    pub(super) closed: bool,
}

impl Tracker {
    /// The fingerprint of the title and body alone, as `projected:` carries it.
    pub(super) fn text_fingerprint(&self) -> String {
        fingerprint(&self.title, &self.body)
    }

    pub(super) fn fingerprint(&self) -> String {
        tracker_fingerprint(&self.title, &self.body, self.closed)
    }
}

/// Validates that `issue` is a positive ASCII decimal issue number before
/// interpolating it into a GitHub API path (REQ-2576, REQ-4002).
pub(super) fn valid_issue(issue: &str) -> Result<u64, Failure> {
    if issue.is_empty() || !issue.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Failure::Failed(format!(
            "issue `{issue}` isn't a positive issue number"
        )));
    }
    issue
        .parse::<u64>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| Failure::Failed(format!("issue `{issue}` isn't a positive issue number")))
}

/// Reads the issue through the layer.
pub(super) fn read_tracker(
    layer: &mut Layer,
    repository: &str,
    issue: &str,
) -> Result<Tracker, Failure> {
    let number = valid_issue(issue)?;
    let read = layer.get_mapped(&format!("repos/{repository}/issues/{number}"))?;
    let lacks = || Failure::Failed("the issue lacks the field `title`".to_string());
    let title = read
        .get("title")
        .and_then(Value::as_str)
        .ok_or_else(lacks)?;
    let body = read
        .get("body")
        .and_then(Value::as_str)
        .unwrap_or("")
        .replace("\r\n", "\n");
    let body = body
        .rsplit_once("\n\n<!-- meow-github:")
        .map(|(b, _)| b.to_string())
        .unwrap_or(body);
    let closed = read.get("state").and_then(Value::as_str) == Some("closed");
    Ok(Tracker {
        title: title.to_string(),
        body,
        closed,
    })
}

/// Prints why a call gave nothing, after `context`, with a refusal's line on a
/// line of its own so that it reads as GitHub's answer and not as the record's.
pub(super) fn report(context: &str, failure: &Failure) {
    match failure {
        Failure::Refused(line) | Failure::Rejected(line) => {
            println!("{line}");
            println!("{context}");
        }
        other => println!("{context}: {other}"),
    }
}

/// Prints the line of a throttle, a ceiling or a rejected credential, and says
/// the run sends nothing after it.
pub(super) fn halt(failure: &Failure) {
    println!("{failure}");
    let what = match failure {
        Failure::Rejected(_) => "the rejected credential",
        _ => "the throttle",
    };
    println!("meow-github project: stopped at {what} above, sending nothing more");
}

/// An issue this run created, until the listing or a read by number reads it
/// back.
struct Created {
    id: String,
    number: u64,
    /// The issue's `updated_at` as the create's answer stated it.
    updated: Option<String>,
    title: String,
    body: String,
    print: String,
}

/// What the run did with each record it can name, for the `partial:` line.
#[derive(Default)]
struct Outcome {
    /// The records whose issue was updated, found unchanged, or created and read
    /// back matching the record.
    projected: Vec<String>,
    /// The records whose issue was created and not read back, each with why.
    unread: Vec<String>,
    /// Whether the run stopped before it visited every record.
    stopped: bool,
    /// Whether it stopped at a throttle, a ceiling or a rejected credential,
    /// after which it sends nothing more, the listing included.
    throttled: bool,
}

impl Outcome {
    /// Puts a created issue's record under `projected`, as read back as written.
    fn confirm(&mut self, c: Created) {
        println!(
            "{}: projected to issue #{} at {}, read back",
            c.id, c.number, c.print
        );
        self.projected.push(c.id);
    }

    /// Puts each created issue's record under `created, not read back`, with why.
    fn leave(&mut self, created: &[Created], why: &str) {
        for c in created {
            self.unread
                .push(format!("{} (issue #{}, {why})", c.id, c.number));
        }
    }

    /// The `partial:` line: every record of `tasks` under one of three groups.
    fn partial(&self, tasks: &[Record]) -> String {
        let left: Vec<String> = tasks
            .iter()
            .map(|t| t.field("id"))
            .filter(|id| {
                !self.projected.contains(id)
                    && !self.unread.iter().any(|u| u.split(' ').next() == Some(id))
            })
            .collect();
        let group = |items: &[String]| {
            if items.is_empty() {
                "none".to_string()
            } else {
                items.join(", ")
            }
        };
        format!(
            "partial: projected {}; created, not read back {}; not projected {}",
            group(&self.projected),
            group(&self.unread),
            group(&left)
        )
    }
}

/// Whether `at` is a UTC time as GitHub writes one, `2026-09-30T17:47:50Z`, so
/// it can go into a listing's address as it stands and compares as a string.
fn is_utc(at: &str) -> bool {
    let shape = "0000-00-00T00:00:00Z";
    at.len() == shape.len()
        && at.bytes().zip(shape.bytes()).all(|(a, s)| {
            if s == b'0' {
                a.is_ascii_digit()
            } else {
                a == s
            }
        })
}

/// Every issue GitHub lists as written since the earliest issue the run
/// created, or since the run began where no create stated a time, read in one
/// uncached listing, every page of it.
fn read_back(
    layer: &mut Layer,
    repository: &str,
    created: &[Created],
) -> Result<Vec<Value>, Failure> {
    // The issues' own time, so an issue GitHub wrote a second before it
    // answered still falls inside the listing; the first response's `Date`
    // only where no create's answer states one (ADR-2320).
    let earliest = created.iter().filter_map(|c| c.updated.clone()).min();
    let Some(began) = earliest.or_else(|| layer.began()) else {
        return Err(Failure::Failed(
            "no response stated a `Date` to list from".to_string(),
        ));
    };
    let mut next = Some(format!(
        "repos/{repository}/issues?state=all&since={began}&per_page=100"
    ));
    let mut issues = Vec::new();
    while let Some(page) = next {
        let (body, following) = layer.page(&page, false)?;
        match body {
            Value::Array(page) => issues.extend(page),
            _ => return Err(Failure::Failed("a page isn't a list".to_string())),
        }
        next = following;
    }
    Ok(issues)
}

/// Reads the created issues back, in one listing and then by number for each
/// the listing left out, and sorts each record into `outcome`. The listing runs
/// after a failed write or a refusal, and not after a throttle, a ceiling or a
/// rejected credential, because a request sent while throttled risks the
/// integration and one sent with a rejected credential counts towards
/// GitHub's lockout.
fn settle(layer: &mut Layer, repository: &str, created: Vec<Created>, outcome: &mut Outcome) {
    if created.is_empty() {
        return;
    }
    if outcome.throttled {
        return outcome.leave(&created, "no listing ran");
    }
    let listed = match read_back(layer, repository, &created) {
        Ok(listed) => listed,
        Err(stop @ (Failure::Throttled(_) | Failure::Rejected(_))) => {
            halt(&stop);
            outcome.throttled = true;
            outcome.stopped = true;
            let why = match stop {
                Failure::Rejected(_) => "the listing's credential was rejected",
                _ => "the listing was throttled",
            };
            return outcome.leave(&created, why);
        }
        Err(e) => {
            report(
                "meow-github project: the created issues couldn't be read back",
                &e,
            );
            return outcome.leave(&created, "the listing couldn't be read");
        }
    };
    let text = |issue: &Value, name: &str| {
        issue
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    let written = |issue: &Value, c: &Created| {
        same(&text(issue, "title"), &c.title) && same(&text(issue, "body"), &c.body)
    };
    let mut missing = Vec::new();
    for c in created {
        let found = listed
            .iter()
            .find(|i| i.get("number").and_then(Value::as_u64) == Some(c.number));
        match found {
            Some(issue) if written(issue, &c) => outcome.confirm(c),
            Some(_) => outcome.leave(&[c], "reads differently from what was written"),
            None => missing.push(c),
        }
    }
    // The listing can lag a create by seconds, so an issue it left out is read
    // by its number before it is reported (ADR-2340).
    let mut missing = missing.into_iter();
    while let Some(c) = missing.next() {
        let endpoint = format!("repos/{repository}/issues/{}", c.number);
        match layer.get_mapped(&endpoint) {
            Ok(issue) if written(&issue, &c) => outcome.confirm(c),
            Ok(_) => outcome.leave(&[c], "reads differently from what was written"),
            // A 401 stops the reads as a throttle does, because a rejected
            // credential sent again counts towards GitHub's lockout.
            Err(stop @ (Failure::Throttled(_) | Failure::Rejected(_))) => {
                halt(&stop);
                outcome.throttled = true;
                outcome.stopped = true;
                let left: Vec<Created> = std::iter::once(c).chain(missing).collect();
                return outcome.leave(&left, "no read ran");
            }
            Err(e) => {
                report(
                    &format!("{}: issue #{} couldn't be read back", c.id, c.number),
                    &e,
                );
                outcome.leave(&[c], "couldn't be read");
            }
        }
    }
}

pub fn run(layer: &mut Layer, target_id: &str, repository: Option<&str>, check: bool) -> u8 {
    let root = profile::repository_root();
    let read = profile::read(&root);
    for line in profile::report(&read) {
        println!("meow-github project: {line}");
    }
    let table = match read {
        Profile::Parsed(table, _) => table,
        _ => toml::Table::new(),
    };
    // A repository declares its tracker, and one that declares none is fully
    // served by the method without it (REQ-1351, REQ-1380).
    let tracker = table
        .get("tracker")
        .and_then(|t| t.get("kind"))
        .and_then(|k| k.as_str())
        .unwrap_or("");
    if tracker != "github" {
        let declared = if tracker.is_empty() {
            "declares no tracker".to_string()
        } else {
            format!("declares the tracker {tracker}")
        };
        println!(
            "meow-github project: {} {declared}, so nothing is projected; declare `[tracker] kind = \"github\"` to project onto GitHub",
            profile::PROFILE
        );
        return UNREAD;
    }
    let record_root = table
        .get("record")
        .and_then(|r| r.get("root"))
        .and_then(|r| r.as_str())
        .unwrap_or("project")
        .to_string();
    let base = root.join(record_root);
    let kind = if target_id.starts_with("ADR-") {
        "decision"
    } else if target_id.starts_with("BUG-") {
        "defect"
    } else {
        println!(
            "meow-github project: {target_id} is no decision or defect, and only those map to an issue"
        );
        return FOUND;
    };
    let tasks = records_of(&base, &table, kind, &format!("{target_id}-"));
    let Some(authoriser) = tasks.first() else {
        println!(
            "meow-github project: {target_id} resolves to no {kind} under {}",
            base.display()
        );
        return FOUND;
    };
    if !matches!(authoriser.field("status").as_str(), "approved" | "done") {
        println!(
            "meow-github project: {target_id} is {}, and it is projected only once it is approved",
            authoriser.field("status")
        );
        return FOUND;
    }
    let done = authoriser.field("status") == "done";
    let mut outcome = Outcome::default();
    // A run that can't name its repository visits nothing, so it is partial too.
    let repository = match name_repository(layer, repository) {
        Ok(name) => name,
        Err(e) => {
            match e {
                stop @ (Failure::Throttled(_) | Failure::Rejected(_)) => halt(&stop),
                e => report("meow-github project: nothing projected", &e),
            }
            if !tasks.is_empty() {
                println!("{}", outcome.partial(&tasks));
            }
            return UNREAD;
        }
    };
    let mut worst = CLEAN;
    let mut created: Vec<Created> = Vec::new();
    for task in &tasks {
        let id = task.field("id");
        let (title, body) = projection(task);
        let print = fingerprint(&title, &body);
        let issue = task.field("issue");
        if !issue.is_empty() {
            let projected = task.field("projected");
            if projected.is_empty() {
                println!(
                    "{id}: mapped to issue #{issue} by hand, with no fingerprint; left as it is"
                );
                continue;
            }
            // The issue is read each run and its fingerprint compared with the
            // stored `projected` one, which says which side changed (REQ-4704).
            let remote = match read_tracker(layer, &repository, &issue) {
                Ok(state) => state,
                Err(stop @ (Failure::Throttled(_) | Failure::Rejected(_))) => {
                    halt(&stop);
                    (outcome.stopped, outcome.throttled) = (true, true);
                    break;
                }
                Err(e) => {
                    report(&format!("{id}: issue #{issue} couldn't be read"), &e);
                    worst = worst.max(UNREAD);
                    continue;
                }
            };
            let (on_tracker, closed) = (remote.text_fingerprint(), remote.closed);
            if closed && !done {
                println!(
                    "{id}: issue #{issue} is closed on GitHub while the {kind} isn't done; the record decides when it is done, so this is reported, not reconciled"
                );
                worst = worst.max(FOUND);
            }
            if on_tracker != projected {
                println!(
                    "{id}: issue #{issue} was edited on GitHub since it was projected at {projected}; the record owns its title and body, and it is left as it is"
                );
                worst = worst.max(FOUND);
            } else if projected == print {
                // An older mapping carries the record side only; the next run
                // adds the tracker side and changes nothing else (REQ-4704).
                if task.field("tracked").is_empty()
                    && !check
                    && let Ok(n) = issue.parse::<u64>()
                {
                    let _ = record_mapping(task, n, &print, &remote.fingerprint());
                }
                println!("{id}: unchanged, issue #{issue} at {print}");
                outcome.projected.push(id);
            } else if check {
                println!(
                    "{id}: changed since it was projected at {projected}; issue #{issue} would be updated to {print}"
                );
            } else {
                let full = format!("{body}\n\n{}", marker(&id, &print));
                let endpoint = format!("repos/{repository}/issues/{issue}");
                match layer.update_issue(&repository, &issue, &[("title", &title), ("body", &full)])
                {
                    Ok(_) => match issue.parse::<u64>().ok().map(|n| {
                        record_mapping(task, n, &print, &tracker_fingerprint(&title, &body, closed))
                    }) {
                        Some(Ok(())) => {
                            println!(
                                "{id}: changed since {projected}, issue #{issue} updated to {print}"
                            );
                            outcome.projected.push(id);
                        }
                        _ => {
                            println!(
                                "{id}: issue #{issue} updated, and the mapping couldn't be written to {}",
                                task.path.display()
                            );
                            // The issue was updated, which is what projected means.
                            outcome.projected.push(id);
                            worst = worst.max(FOUND);
                        }
                    },
                    Err(stop @ (Failure::Throttled(_) | Failure::Rejected(_))) => {
                        halt(&stop);
                        (outcome.stopped, outcome.throttled) = (true, true);
                        break;
                    }
                    Err(e) => {
                        report(&format!("{id}: issue #{issue} not updated: {endpoint}"), &e);
                        worst = worst.max(UNREAD);
                    }
                }
            }
            continue;
        }
        if check {
            println!("{id}: not projected yet");
            continue;
        }
        let full = format!("{body}\n\n{}", marker(&id, &print));
        let endpoint = format!("repos/{repository}/issues");
        let answer = match layer.create_issue(&repository, &[("title", &title), ("body", &full)]) {
            Ok(answer) => answer,
            Err(stop @ (Failure::Throttled(_) | Failure::Rejected(_))) => {
                halt(&stop);
                (outcome.stopped, outcome.throttled) = (true, true);
                break;
            }
            Err(e) => {
                report(&format!("{id}: not projected: {endpoint}"), &e);
                outcome.stopped = true;
                break;
            }
        };
        let Some(number) = answer.get("number").and_then(Value::as_u64) else {
            println!("{id}: GitHub's reply to {endpoint} lacks the field `number`");
            outcome.stopped = true;
            break;
        };
        if let Err(e) = record_mapping(
            task,
            number,
            &print,
            &tracker_fingerprint(&title, &body, false),
        ) {
            println!(
                "{id}: issue #{number} created, and the mapping couldn't be written to {}: {e}",
                task.path.display()
            );
            outcome.unread.push(format!(
                "{id} (issue #{number}, the record doesn't name it)"
            ));
            outcome.stopped = true;
            break;
        }
        println!("{id}: created issue #{number}");
        let updated = answer
            .get("updated_at")
            .and_then(Value::as_str)
            .filter(|at| is_utc(at))
            .map(str::to_string);
        created.push(Created {
            id,
            number,
            updated,
            title,
            body: full,
            print,
        });
    }
    settle(layer, &repository, created, &mut outcome);
    if outcome.stopped || !outcome.unread.is_empty() {
        println!("{}", outcome.partial(&tasks));
        return UNREAD;
    }
    worst
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A record root under the system's temporary directory, holding a file
    /// for each `(folder, name)` pair.
    fn record_root(case: &str, files: &[(&str, &str)]) -> PathBuf {
        let base = std::env::temp_dir().join(format!("meow-github-{case}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        for (folder, name) in files {
            let dir = base.join(folder);
            std::fs::create_dir_all(&dir).expect("create a folder");
            std::fs::write(dir.join(name), "---\nstatus: approved\n---\n").expect("write a record");
        }
        base
    }

    fn found(base: &Path, table: &toml::Table, kind: &str, prefix: &str) -> Vec<String> {
        records_of(base, table, kind, prefix)
            .iter()
            .map(|r| {
                r.path
                    .strip_prefix(base)
                    .expect("a record under the root")
                    .display()
                    .to_string()
            })
            .collect()
    }

    #[test]
    fn a_kind_is_read_from_its_declared_directory_and_areas() {
        let base = record_root(
            "declared",
            &[
                ("adrs", "ADR-0001-left-behind.md"),
                ("decisions", "ADR-0002-moved.md"),
                ("decisions/core", "ADR-0003-in-an-area.md"),
            ],
        );
        let table: toml::Table = "[record.decision]\ndir = \"decisions\"\nareas = [\"core\"]\n"
            .parse()
            .unwrap();
        assert_eq!(
            found(&base, &table, "decision", "ADR-"),
            [
                "decisions/ADR-0002-moved.md",
                "decisions/core/ADR-0003-in-an-area.md"
            ]
        );
        assert_eq!(
            found(&base, &table, "decision", "ADR-0003-"),
            ["decisions/core/ADR-0003-in-an-area.md"]
        );
    }

    #[test]
    fn an_undeclared_kind_is_read_from_its_usual_directory() {
        let base = record_root(
            "undeclared",
            &[("adrs", "ADR-0001-a.md"), ("bugs", "BUG-0001-b.md")],
        );
        let table = toml::Table::new();
        assert_eq!(
            found(&base, &table, "decision", "ADR-"),
            ["adrs/ADR-0001-a.md"]
        );
        assert_eq!(
            found(&base, &table, "defect", "BUG-"),
            ["bugs/BUG-0001-b.md"]
        );
    }

    #[test]
    fn a_kind_out_of_use_has_no_records() {
        let base = record_root("disabled", &[("bugs", "BUG-0001-b.md")]);
        let table: toml::Table = "[record.defect]\nenabled = false\n".parse().unwrap();
        assert!(found(&base, &table, "defect", "BUG-").is_empty());
    }

    #[test]
    fn record_mapping_errors_without_closing_front_matter_delimiter() {
        // BUG-1870, REQ-4002, REQ-4704: missing closing `---` must return Err rather than silently succeeding.
        let path = std::env::temp_dir().join(format!("meow-map-bug1870-{}.md", std::process::id()));
        let record = Record {
            path: path.clone(),
            text: "---\nid: BUG-9999\nstatus: approved\n# Missing closing fence\n".to_string(),
        };
        let err = record_mapping(&record, 42, "abcdef012345", "abcdef012345");
        let _ = std::fs::remove_file(&path);
        assert!(err.is_err(), "unclosed front matter must return Err");
    }

    #[test]
    fn read_tracker_rejects_non_numeric_issue_before_calling_gh() {
        // BUG-1870, REQ-2576, REQ-4002: non-numeric issue identifiers must be rejected before API path interpolation.
        let mut layer = Layer::new(false);
        let result = read_tracker(&mut layer, "o/r", "../pulls/1");
        let msg = match result {
            Err(Failure::Refused(m)) | Err(Failure::Failed(m)) => m,
            _ => String::new(),
        };
        assert!(
            msg.contains("number"),
            "expected numeric validation error, got: {msg}"
        );
    }
}
