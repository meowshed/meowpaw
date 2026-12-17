// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Record state transitions and atomic writes: approve, withdraw, done (ADR-5020, REQ-5206).

#![cfg_attr(not(feature = "record"), allow(dead_code))]
#[allow(unused_imports)]
use super::*;

/// The text with the value of one front matter field replaced, and every other
/// line, a trailing comment on that line included, as it was (REQ-4602).
pub(super) fn with_field(text: &str, key: &str, value: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len() + 16);
    let mut opened = false;
    let mut inside = false;
    let mut replaced = false;
    for line in text.split_inclusive('\n') {
        let content = line.trim_end_matches(['\n', '\r']);
        if !opened {
            opened = content == "---";
            inside = opened;
            out.push_str(line);
            continue;
        }
        if inside && content == "---" {
            inside = false;
            out.push_str(line);
            continue;
        }
        let continued = line.starts_with(' ') || line.starts_with('\t');
        if inside
            && !replaced
            && !continued
            && let Some((name, rest)) = content.split_once(':')
            && name.trim() == key
        {
            let comment = rest.find(" #").map(|at| &rest[at..]).unwrap_or("");
            out.push_str(&format!(
                "{key}: {value}{comment}{}",
                &line[content.len()..]
            ));
            replaced = true;
            continue;
        }
        out.push_str(line);
    }
    replaced.then_some(out)
}

/// A file written beside itself and renamed into place, so an interrupted
/// write leaves the old text or the new and never half of either.
pub(super) fn write_text(path: &Path, text: &str) -> Result<(), String> {
    let temporary = path.with_extension("md.meow-tmp");
    std::fs::write(&temporary, text)
        .and_then(|_| std::fs::rename(&temporary, path))
        .map_err(|e| {
            let _ = std::fs::remove_file(&temporary);
            format!("{}: {e}", path.display())
        })
}

/// The identifiers a list names as prose: `A`, `A and B`, `A, B and C`.
pub(super) fn named_list(ids: &[String]) -> String {
    match ids {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

/// `paw approve <id>...`: moves each draft to `approved` where the checks
/// report nothing about it, and writes nothing otherwise (ADR-2880).
pub(super) fn approve(rest: &[String]) -> u8 {
    if rest.is_empty() {
        eprintln!("usage: paw approve <id>...");
        return USAGE;
    }
    let (record, repository, root) = match open_record("approve") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    let known = known(&record);
    let mut targets: Vec<&Doc> = Vec::new();
    for id in rest {
        if let Some(kind) = kind_of_id(&record, id)
            && let Some(reason) = record.declaration.unavailable(kind)
        {
            say!("unavailable: {reason}");
            return UNCHECKED;
        }
        match known.get(id.as_str()) {
            None => {
                say!("paw approve: {id} names no record");
                return FOUND;
            }
            Some(doc) if bare(doc.value("status")) != "draft" => {
                say!(
                    "paw approve: {id} is {}, not a draft",
                    bare(doc.value("status"))
                );
                return FOUND;
            }
            Some(doc) => targets.push(doc),
        }
    }
    let mut found = 0;
    let mut unavailable = false;
    for check in CHECKS {
        if let Some(why) = unavailable_for(&record, check_needs(check)) {
            say!("unavailable: {check}: {why}");
            unavailable = true;
            continue;
        }
        for finding in run_check(check, &record, &root, &repository) {
            if targets.iter().any(|doc| doc.shown == finding.shown) {
                match finding.line {
                    Some(line) => say!("{}:{}: {}", finding.shown, line, finding.message),
                    None => say!("{}: {}", finding.shown, finding.message),
                }
                found += 1;
            }
        }
    }
    if found > 0 {
        say!(
            "paw approve: {found} finding{} about what you asked to approve; nothing was changed",
            if found == 1 { "" } else { "s" }
        );
        return FOUND;
    }
    if unavailable {
        say!("paw approve: a check couldn't run; nothing was changed");
        return UNCHECKED;
    }
    for doc in &targets {
        let changed = match &doc.part {
            Some(id) => std::fs::read_to_string(&doc.path)
                .ok()
                .and_then(|whole| with_part_field(&whole, id, "status", "approved")),
            None => with_field(&doc.text, "status", "approved"),
        };
        let Some(text) = changed else {
            say!(
                "paw approve: {} carries no status line to change",
                doc.shown
            );
            return FOUND;
        };
        if let Err(reason) = write_text(&doc.path, &text) {
            say!("paw approve: {reason}");
            return FOUND;
        }
        say!("paw approve: {} is approved", bare(doc.id()));
    }
    CLEAN
}

/// `paw withdraw <requirement> --by <decision> --replaced-by <id>...`: writes
/// the tombstone and the status of a requirement (ADR-2880).
pub(super) fn withdraw(rest: &[String]) -> u8 {
    let usage = "usage: paw withdraw <requirement> --by <decision> --replaced-by <id>...";
    let [id, by_flag, by, replaced_flag, replaced @ ..] = rest else {
        eprintln!("{usage}");
        return USAGE;
    };
    if by_flag != "--by" || replaced_flag != "--replaced-by" || replaced.is_empty() {
        eprintln!("{usage}");
        return USAGE;
    }
    let (record, _, _) = match open_record("withdraw") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    let known = known(&record);
    let Some(doc) = known.get(id.as_str()) else {
        say!("paw withdraw: {id} names no record");
        return FOUND;
    };
    if kind_of(&record, doc) != "requirement" || !approved(doc) {
        say!("paw withdraw: {id} is not an approved requirement");
        return FOUND;
    }
    match known.get(by.as_str()) {
        Some(d) if kind_of(&record, d) == "decision" => {}
        _ => {
            say!("paw withdraw: {by} is not a decision in the record");
            return FOUND;
        }
    }
    for other in replaced {
        if !known.contains_key(other.as_str()) || other == id {
            say!("paw withdraw: {other} names no record other than {id}");
            return FOUND;
        }
    }
    // A grouped requirement is deleted, and the decision that ends it names it,
    // because git history keeps what it said (ADR-4950).
    if let Some(part) = &doc.part {
        let Ok(whole) = std::fs::read_to_string(&doc.path) else {
            say!("paw withdraw: {} can't be read", doc.shown);
            return FOUND;
        };
        if let Err(reason) = write_text(&doc.path, &without_part(&whole, part)) {
            say!("paw withdraw: {reason}");
            return FOUND;
        }
        say!(
            "paw withdraw: {id} is deleted, replaced by {}; {by} names it",
            named_list(replaced)
        );
        return CLEAN;
    }
    // The statement a tombstone quotes: the first paragraph after the heading,
    // leaving out the comment line templates carry.
    let normalized_withdraw = doc.text.replace("\r\n", "\n");
    let heading = format!("\n# {id}");
    let Some(at) = normalized_withdraw.find(&heading) else {
        say!("paw withdraw: {} has no heading `# {id}`", doc.shown);
        return FOUND;
    };
    let after = &normalized_withdraw[at + heading.len()..];
    let after = after.split_once('\n').map(|(_, rest)| rest).unwrap_or("");
    let statement: Vec<&str> = after
        .lines()
        .skip_while(|l| l.trim().is_empty() || l.trim_start().starts_with("<!--"))
        .take_while(|l| !l.trim().is_empty())
        .collect();
    let mut quoted = statement.join("\n");
    if let Some(first) = quoted.chars().next() {
        quoted = format!("{}{}", first.to_lowercase(), &quoted[first.len_utf8()..]);
    }
    let head = &normalized_withdraw[..at + heading.len()];
    let body = format!(
        "{head}\n\n**Withdrawn. Replaced by {}.**\n\nIt read: {quoted}\n\nWithdrawn by {by}.\n",
        named_list(replaced)
    );
    let Some(text) =
        with_field(&body, "status", "withdrawn").and_then(|t| with_field(&t, "revised", &today()))
    else {
        say!(
            "paw withdraw: {} carries no status or revised line",
            doc.shown
        );
        return FOUND;
    };
    if let Err(reason) = write_text(&doc.path, &text) {
        say!("paw withdraw: {reason}");
        return FOUND;
    }
    say!(
        "paw withdraw: {id} is withdrawn, replaced by {}",
        named_list(replaced)
    );
    CLEAN
}

/// `paw done <record> --pr <number>`: stores `done` in an approved decision or
/// defect and names the pull request that completes it (REQ-3678).
pub(super) fn done(rest: &[String]) -> u8 {
    let usage = "usage: paw done <record> --pr <number>";
    let [id, flag, number] = rest else {
        eprintln!("{usage}");
        return USAGE;
    };
    if flag != "--pr" || number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
        eprintln!("{usage}");
        return USAGE;
    }
    let (record, _, _) = match open_record("done") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    let known_now = known(&record);
    let Some(doc) = known_now.get(id.as_str()) else {
        say!("paw done: {id} names no record");
        return FOUND;
    };
    let kind = kind_of(&record, doc);
    if !matches!(kind, "decision" | "defect") {
        say!("paw done: {id} is a {kind}, and only a decision or a defect is closed");
        return FOUND;
    }
    match bare(doc.value("status")) {
        "approved" => {}
        other => {
            say!("paw done: {id} is {other}, and only an approved record is closed");
            return FOUND;
        }
    }
    if kind == "decision"
        && !requirements_in(&record, doc.value("addresses")).is_empty()
        && !has_plan(doc)
    {
        say!("paw done: {id} carries no plan");
        return FOUND;
    }
    let first = section_lines(doc, "Closed by")
        .into_iter()
        .map(|(_, line)| line.trim())
        .find(|line| !line.is_empty())
        .unwrap_or("");
    if kind == "defect"
        && (first.is_empty() || first.starts_with("Not") || first.starts_with("Open"))
    {
        say!("paw done: {id}'s Closed by doesn't name the check that closed it");
        return FOUND;
    }
    let text = with_field(&doc.text, "status", "done").and_then(|text| {
        with_field(&text, "pr", number).or_else(|| upgrade::with_added_field(&text, "pr", number))
    });
    let Some(text) = text else {
        say!("paw done: {} carries no status line to change", doc.shown);
        return FOUND;
    };
    if let Err(reason) = write_text(&doc.path, &text) {
        say!("paw done: {reason}");
        return FOUND;
    }
    say!("paw done: {id} is done in pull request {number}");
    CLEAN
}
