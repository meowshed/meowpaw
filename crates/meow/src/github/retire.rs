// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Close the open issue of each decision or defect deleted from the record
//! since a base (ADR-4950, REQ-5532).
//!
//! An open issue reads as work still to do, and its record no longer exists to
//! say otherwise. The base is read through git, because the deleted record is
//! no longer in the working tree. Each write sets the notice and the state in
//! one call, as `upgrade` does, so a repeated run skips what is already closed.

use super::name_repository;
use super::project::{CLEAN, Record, UNREAD, folders, halt, read_tracker, records_of, report};
use super::request::{Failure, Layer};
use crate::profile::{self, Profile};
use std::path::{Path, PathBuf};

/// The kinds whose issues a deletion retires, by name and prefix.
const KINDS: [(&str, &str); 2] = [("decision", "ADR-"), ("defect", "BUG-")];

/// Each decision and defect at `base` that carries an issue and that no file
/// in the working tree carries any more, as its identifier and its issue.
fn deleted(
    root: &Path,
    table: &toml::Table,
    record_root: &str,
    base: &str,
) -> Result<Vec<(String, String)>, String> {
    let git = |args: &[&str]| {
        profile::reading_git()
            .args(args)
            .current_dir(root)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    };
    let mut out = Vec::new();
    let held = root.join(record_root);
    for (kind, prefix) in KINDS {
        let listed = folders(table, kind)
            .iter()
            .map(|folder| {
                let within = format!("{record_root}/{folder}");
                git(&[
                    "ls-tree",
                    "-z",
                    "--name-only",
                    base,
                    "--",
                    &format!("{within}/"),
                ])
                .ok_or_else(|| format!("{within} can't be read from git at {base}"))
            })
            .collect::<Result<Vec<_>, _>>()?
            .concat();
        for path in listed.split('\0').filter(|p| !p.is_empty()) {
            let name = path.rsplit('/').next().unwrap_or(path);
            if !name.starts_with(prefix) || !name.ends_with(".md") {
                continue;
            }
            let id: String = name.splitn(3, '-').take(2).collect::<Vec<_>>().join("-");
            if !records_of(&held, table, kind, &format!("{id}-")).is_empty() {
                continue;
            }
            let text = git(&["show", &format!("{base}:{path}")])
                .ok_or_else(|| format!("{path} can't be read from git at {base}"))?;
            let issue = Record {
                path: PathBuf::from(path),
                text,
            }
            .field("issue");
            if !issue.is_empty() {
                out.push((id, issue));
            }
        }
    }
    Ok(out)
}

pub fn run(layer: &mut Layer, base: &str, repository: Option<&str>, check: bool) -> u8 {
    let root = profile::repository_root();
    let read = profile::read(&root);
    for line in profile::report(&read) {
        println!("meow-github retire: {line}");
    }
    let table = match read {
        Profile::Parsed(table, _) => table,
        _ => toml::Table::new(),
    };
    let tracker = table
        .get("tracker")
        .and_then(|t| t.get("kind"))
        .and_then(|k| k.as_str())
        .unwrap_or("");
    if tracker != "github" {
        println!(
            "meow-github retire: {} declares no GitHub tracker, so nothing is retired; declare `[tracker] kind = \"github\"`",
            profile::PROFILE
        );
        return UNREAD;
    }
    let record_root = table
        .get("record")
        .and_then(|r| r.get("root"))
        .and_then(|r| r.as_str())
        .unwrap_or("project");
    let gone = match deleted(&root, &table, record_root, base) {
        Ok(gone) => gone,
        Err(e) => {
            println!("meow-github retire: unread: {e}; name a revision git holds");
            return UNREAD;
        }
    };
    if gone.is_empty() {
        println!(
            "meow-github retire: no decision or defect with an issue was deleted since {base}"
        );
        return CLEAN;
    }
    let repository = match name_repository(layer, repository) {
        Ok(name) => name,
        Err(e) => {
            match e {
                stop @ (Failure::Throttled(_) | Failure::Rejected(_)) => halt(&stop),
                e => report("meow-github retire: nothing retired", &e),
            }
            return UNREAD;
        }
    };
    let mut worst = CLEAN;
    let verb = if check { "would close" } else { "closed" };
    for (id, issue) in gone {
        let remote = match read_tracker(layer, &repository, &issue) {
            Ok(remote) => remote,
            Err(stop @ (Failure::Throttled(_) | Failure::Rejected(_))) => {
                halt(&stop);
                return UNREAD;
            }
            Err(e) => {
                report(&format!("{id}: issue #{issue} couldn't be read"), &e);
                worst = worst.max(UNREAD);
                continue;
            }
        };
        if remote.closed {
            continue;
        }
        if check {
            println!("{id}: {verb} issue #{issue} as not_planned");
            continue;
        }
        let body = format!("{id} was deleted from the record.\n\n{}", remote.body);
        let fields = [
            ("body", body.as_str()),
            ("state", "closed"),
            ("state_reason", "not_planned"),
        ];
        match layer.update_issue(&repository, &issue, &fields) {
            Ok(_) => println!("{id}: {verb} issue #{issue} as not_planned"),
            Err(stop @ (Failure::Throttled(_) | Failure::Rejected(_))) => {
                halt(&stop);
                return UNREAD;
            }
            Err(e) => {
                report(&format!("{id}: issue #{issue} not closed"), &e);
                worst = worst.max(UNREAD);
            }
        }
    }
    worst
}
