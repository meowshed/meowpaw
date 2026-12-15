// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! `paw reset`: the mechanical part of a reset (ADR-4950, ADR-4960). With no
//! mapping it writes one, an outcome for every artifact the record holds at a
//! commit, and once the mapping exists it deletes what the mapping doesn't keep.
//!
//! SPC-1070 "Deletion and the reset" states the behaviour. With no flag it
//! reports and writes nothing, and a run with nothing left to delete says so.

use super::*;

/// The outcome a record starts with in a new mapping: kept, or dropped with
/// the reason a reader of the mapping needs.
fn default_outcome(kind: &str, status: &str) -> String {
    let open = matches!(status, "draft" | "approved");
    match kind {
        "specification" | "vision" => "kept".into(),
        "requirement" if open => "kept".into(),
        "requirement" => "dropped: withdrawn before the reset".into(),
        "decision" if open => "kept".into(),
        "decision" => {
            "dropped: its outcome is stated in the specifications; git history keeps it".into()
        }
        "defect" if open => "kept".into(),
        "defect" if status == "withdrawn" => "dropped: withdrawn".into(),
        "defect" => "dropped: done, and the test its Closed by names guards the fix".into(),
        "research" => "dropped: research behind the requirements; git history keeps it".into(),
        "epic" | "task" => "dropped: a retired kind; git history keeps it".into(),
        "insight" => "dropped: insights are not kept through the reset".into(),
        _ => "kept".into(),
    }
}

/// One line for every artifact with an identifier, in identifier order.
fn default_rows(record: &Record) -> Vec<String> {
    let mut rows: Vec<(String, String)> = record
        .docs
        .iter()
        .filter(|d| !d.is_index && !bare(d.id()).is_empty())
        .filter_map(|d| {
            let kind = d.kind.map(|k| &record.layout.kinds[k])?;
            kind.prefix.as_ref()?;
            let id = bare(d.id()).to_string();
            Some((
                id.clone(),
                format!(
                    "- {id}: {}",
                    default_outcome(&kind.name, bare(d.value("status")))
                ),
            ))
        })
        .collect();
    rows.sort();
    rows.dedup_by(|a, b| a.0 == b.0);
    rows.into_iter().map(|(_, row)| row).collect()
}

/// Each identifier the mapping doesn't keep.
fn removed(text: &str) -> Vec<String> {
    static ROW: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^- ([A-Z][A-Z0-9]*-\d{4}): (\w+)").expect("mapping row pattern")
    });
    text.lines()
        .filter_map(|line| ROW.captures(line))
        .filter(|c| &c[2] != "kept")
        .map(|c| c[1].to_string())
        .collect()
}

fn git(repository: &Path, args: &[&str]) -> Option<String> {
    profile::reading_git()
        .args(args)
        .current_dir(repository)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// `paw reset [--write]`: writes the mapping where none exists, and deletes
/// what it doesn't keep where one does.
pub(super) fn reset(rest: &[String]) -> u8 {
    let write = match rest {
        [] => false,
        [flag] if flag == "--write" => true,
        _ => {
            eprintln!("usage: paw reset [--write]");
            return USAGE;
        }
    };
    let (record, repository, root) = match open_record("reset") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    let Some(file) = record
        .layout
        .kinds
        .iter()
        .find(|k| k.name == "mapping")
        .and_then(|k| k.file.clone())
    else {
        say!("paw reset: the layout declares no mapping, so nothing was done");
        return FOUND;
    };
    let mapping = root.join(&file);
    let text = match std::fs::read_to_string(&mapping) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return write_mapping(&record, &repository, &mapping, &file, write);
        }
        Err(e) => {
            say!("paw reset: {}: {e}", mapping.display());
            return FOUND;
        }
    };
    let gone = removed(&text);
    let targets: Vec<&Doc> = record
        .docs
        .iter()
        .filter(|d| !d.is_index && gone.iter().any(|id| id == bare(d.id())))
        .collect();
    if targets.is_empty() {
        say!("paw reset: nothing left to delete; {file} keeps every artifact the record holds");
        return CLEAN;
    }
    let verb = if write { "deleted" } else { "would delete" };
    for doc in &targets {
        say!("  {verb} {} ({})", bare(doc.id()), doc.shown);
    }
    if !write {
        say!(
            "paw reset: would delete {}; run paw reset --write to delete",
            count(targets.len(), "artifact")
        );
        return CLEAN;
    }
    // Sections first, each file rewritten once, then whole files.
    let mut sections: BTreeMap<&Path, Vec<&str>> = BTreeMap::new();
    let mut whole_files: Vec<&Doc> = Vec::new();
    for doc in &targets {
        match &doc.part {
            Some(id) => sections.entry(doc.path.as_path()).or_default().push(id),
            None => whole_files.push(*doc),
        }
    }
    for (path, ids) in sections {
        let mut text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) => {
                say!("paw reset: {}: {e}", path.display());
                return FOUND;
            }
        };
        for id in ids {
            text = without_part(&text, id);
        }
        if let Err(reason) = write_text(path, &text) {
            say!("paw reset: {reason}");
            return FOUND;
        }
    }
    for doc in whole_files {
        if let Err(e) = std::fs::remove_file(&doc.path) {
            say!("paw reset: {}: {e}", doc.shown);
            return FOUND;
        }
    }
    say!(
        "paw reset: deleted {}; git history holds each",
        count(targets.len(), "artifact")
    );
    CLEAN
}

/// Prints the mapping a reset starts from, and with `--write` writes it,
/// naming as its base the commit whose record it read.
fn write_mapping(
    record: &Record,
    repository: &Path,
    mapping: &Path,
    file: &str,
    write: bool,
) -> u8 {
    let rows = default_rows(record);
    if !write {
        for row in &rows {
            say!("{row}");
        }
        say!(
            "paw reset: would write {file} with {}",
            count(rows.len(), "outcome")
        );
        return CLEAN;
    }
    let within = declared_root(repository).unwrap_or_default();
    let changed = git(repository, &["status", "--porcelain", "--", &within]);
    let Some(changed) = changed else {
        say!(
            "paw reset: git can't read the record, so the mapping has no base; nothing was written"
        );
        return FOUND;
    };
    if !changed.trim().is_empty() {
        say!(
            "paw reset: the record holds changes no commit has, and the mapping's base is a commit; commit them, then run it again"
        );
        return FOUND;
    }
    let Some(base) = git(repository, &["rev-parse", "HEAD"]) else {
        say!("paw reset: git names no commit, so the mapping has no base; nothing was written");
        return FOUND;
    };
    let text = format!(
        "---\nid: reset\nartifact: mapping\nstatus: live\nrevised: {}\nbase: {}\n---\n\n# The reset\n\nOne outcome for every artifact the record held at the base: kept, merged\ninto a requirement that replaces it, moved to the specification that states\nwhat it decided, or dropped with the reason. `paw check` reports an artifact\nthis list gives no outcome, and `paw reset --write` deletes each one it doesn't\nkeep. Git history holds every artifact that isn't kept.\n\n{}\n",
        today(),
        base.trim(),
        rows.join("\n")
    );
    if let Err(reason) = write_text(mapping, &text) {
        say!("paw reset: {reason}");
        return FOUND;
    }
    say!(
        "paw reset: wrote {file} with {}; consolidate the record, then run paw reset --write to delete",
        count(rows.len(), "outcome")
    );
    CLEAN
}
