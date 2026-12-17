// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Record consistency checks, frozen history checks and onboarding removal (ADR-5020, REQ-5206).

#![cfg_attr(not(feature = "record"), allow(dead_code))]
#[allow(unused_imports)]
use super::*;

pub(super) fn check(rest: &[String]) -> u8 {
    if rest.first().map(String::as_str) == Some("frozen") {
        return check_frozen(&rest[1..]);
    }
    if rest.len() > 1 {
        eprintln!("usage: paw check [{}]", CHECKS.join(" | "));
        return USAGE;
    }
    let chosen: Vec<&str> = match rest.first() {
        Some(name) if CHECKS.contains(&name.as_str()) => vec![name.as_str()],
        Some(name) => {
            eprintln!(
                "paw check: no check is named {name}; the checks are {}",
                CHECKS.join(", ")
            );
            return USAGE;
        }
        None => CHECKS.to_vec(),
    };
    let (record, repository, root) = match open_record("check") {
        Ok(opened) => opened,
        Err(code) => return code,
    };

    let mut total = 0;
    let mut unavailable = false;
    for check in chosen {
        if let Some(why) = unavailable_for(&record, check_needs(check)) {
            say!("{check}: unavailable: {why}");
            unavailable = true;
            continue;
        }
        let mut findings = run_check(check, &record, &root, &repository);
        findings
            .sort_by(|a, b| (&a.shown, a.line, &a.message).cmp(&(&b.shown, b.line, &b.message)));
        for finding in &findings {
            match finding.line {
                Some(line) => say!("{}:{}: {}", finding.shown, line, finding.message),
                None => say!("{}: {}", finding.shown, finding.message),
            }
        }
        if check == "coverage" {
            // Nothing required and nothing missing look the same to a count of
            // findings, so the coverage itself is stated (REQ-3098).
            let in_force: Vec<&Doc> = of_kind(&record, "requirement")
                .into_iter()
                .filter(|r| approved(r))
                .collect();
            let landed = in_force
                .iter()
                .filter(|r| !closing_records(&record, bare(r.id())).is_empty())
                .count();
            let zero = if in_force.is_empty() {
                "; an empty record's coverage is zero, not complete"
            } else {
                ""
            };
            say!(
                "coverage: {landed} of {} requirements in force land in a record{zero}",
                in_force.len()
            );
        }
        say!(
            "{check}: {} finding{}",
            findings.len(),
            if findings.len() == 1 { "" } else { "s" }
        );
        total += findings.len();
    }
    constitution_length(&repository);
    if total > 0 {
        FOUND
    } else if unavailable {
        UNCHECKED
    } else {
        CLEAN
    }
}

/// The kinds a check reads beyond each file in front of it, so a kind out of
/// use or sourced elsewhere leaves it unable to run (REQ-5708).
pub(super) fn check_needs(check: &str) -> &'static [&'static str] {
    match check {
        "coverage" => &["requirement", "specification", "decision"],
        "relations" => &profile::DECLARED_KINDS,
        _ => &[],
    }
}

/// Why something reading `kinds` can't run: the first of them that can't be
/// read from this repository's files, with the key that decides it.
pub(super) fn unavailable_for(record: &Record, kinds: &[&str]) -> Option<String> {
    kinds
        .iter()
        .find_map(|kind| record.declaration.unavailable(kind))
}

/// The constitution's target length in lines (SPC-1220 "Its length").
pub(super) const CONSTITUTION_TARGET: usize = 200;

/// Prints advice, counted as no finding, when `CLAUDE.md` at the repository's
/// root is over its target (REQ-2734).
pub(super) fn constitution_length(repository: &Path) {
    let path = repository.join("CLAUDE.md");
    if !path.exists() {
        return;
    }
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            let lines = text.lines().count();
            if lines > CONSTITUTION_TARGET {
                say!(
                    "CLAUDE.md: over its target of {CONSTITUTION_TARGET} lines at {lines}; cut it"
                );
            }
        }
        Err(e) => say!("CLAUDE.md: couldn't count the constitution: {e}"),
    }
}

/// Records approved at a base revision and changed since, outside what their
/// kind may change (ADR-1170).
pub(super) fn run_check(
    check: &str,
    record: &Record,
    root: &Path,
    repository: &Path,
) -> Vec<Finding> {
    match check {
        "front-matter" => front_matter(record),
        "identifiers" => identifiers(record),
        "relations" => relations(record),
        "coverage" => {
            let mut findings = coverage(record);
            findings.extend(placement(record, root, repository));
            findings
        }
        "shape" => shape(record),
        _ => rules(record),
    }
}

/// Whether the record's root is kept by version control: inside a work tree
/// and not ignored by it.
pub(super) fn under_version_control(root: &Path) -> bool {
    let git = |args: &[&str]| {
        profile::reading_git()
            .args(args)
            .current_dir(root)
            .output()
            .ok()
    };
    let inside = git(&["rev-parse", "--is-inside-work-tree"]).is_some_and(|o| o.status.success());
    let ignored = git(&["check-ignore", "-q", "."]).is_some_and(|o| o.status.success());
    inside && !ignored
}

/// Each record that closes a requirement or still works on it: an approved or
/// done decision addressing it, and a done archived task closing it
/// (REQ-3680), each with its mark, `x` done and anything else open.
pub(super) fn closing_records(record: &Record, id: &str) -> Vec<(String, char)> {
    let mut out = Vec::new();
    for decision in of_kind(record, "decision") {
        if !approved(decision) || !requirements_in(record, decision.value("addresses")).contains(id)
        {
            continue;
        }
        let mark = if bare(decision.value("status")) == "done" {
            'x'
        } else {
            ' '
        };
        out.push((bare(decision.id()).to_string(), mark));
    }
    for task in of_kind(record, "task") {
        if bare(task.value("status")) == "done"
            && requirements_in(record, task.value("closes")).contains(id)
        {
            out.push((bare(task.id()).to_string(), 'x'));
        }
    }
    out.sort();
    out
}

/// The open defects naming a requirement in `violates`.
pub(super) fn violated_by(record: &Record, id: &str) -> Vec<String> {
    of_kind(record, "defect")
        .into_iter()
        .filter(|d| {
            d.value("violates").contains(id)
                && requirements_in(record, d.value("violates")).contains(id)
        })
        .filter(|d| defect_open(d))
        .map(|d| bare(d.id()).to_string())
        .collect()
}

/// A requirement's observed state (REQ-0584), derived from the records that
/// name it and the defects that violate it, with nothing after closed
/// (REQ-3602, REQ-3610, REQ-3680). A decision closes a postponed requirement
/// only where it came after the decision that postponed it.
pub(super) fn requirement_state(
    records: &[(String, char)],
    postponed: Option<&str>,
    violated: &[String],
) -> &'static str {
    if !violated.is_empty() {
        "reopened by a defect"
    } else if records.iter().any(|(_, mark)| *mark != 'x') {
        "in a decision not yet done"
    } else if records
        .iter()
        .any(|(id, _)| postponed.is_none_or(|by| !id.starts_with("ADR-") || id.as_str() > by))
    {
        "closed"
    } else if postponed.is_some() {
        "postponed"
    } else {
        "named by no decision"
    }
}

/// The approved decision that postpones a requirement, if one does (ADR-1330).
pub(super) fn postponed_by(record: &Record, id: &str) -> Option<String> {
    of_kind(record, "decision")
        .into_iter()
        .filter(|d| approved(d))
        .filter(|d| requirements_in(record, d.value("postpones")).contains(id))
        .map(|d| bare(d.id()).to_string())
        .min()
}

pub(super) fn check_frozen(rest: &[String]) -> u8 {
    let base = match rest {
        [] => "HEAD".to_string(),
        [flag, rev] if flag == "--base" => rev.clone(),
        _ => {
            eprintln!("usage: paw check frozen [--base <rev>]");
            return USAGE;
        }
    };
    let (record, repository, _) = match open_record("check") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    static AUTHORITY_WITH_RESET: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?:Amended|Corrected) by (?:(?:ADR|BUG|EPC)-\d{4}|the reset\b)")
            .expect("authority pattern")
    });
    static AUTHORITY_PLAIN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?:Amended|Corrected) by (?:ADR|BUG|EPC)-\d{4}").expect("authority pattern")
    });
    let authority = if resets_since(&record, &repository, &base) {
        &*AUTHORITY_WITH_RESET
    } else {
        &*AUTHORITY_PLAIN
    };
    let mut base_files: BTreeMap<String, Option<String>> = BTreeMap::new();
    let mut base_listed: Option<Vec<String>> = None;
    let git_show = |cache: &mut BTreeMap<String, Option<String>>, path: &str| -> Option<String> {
        if let Some(cached) = cache.get(path) {
            return cached.clone();
        }
        let fetched = profile::reading_git()
            .args(["show", &format!("{base}:{path}")])
            .current_dir(&repository)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
        cache.insert(path.to_string(), fetched.clone());
        fetched
    };
    let mut findings = Vec::new();
    for doc in &record.docs {
        let Some(kind) = doc.kind.map(|k| &record.layout.kinds[k]) else {
            continue;
        };
        // A living document describes the present and is rewritten freely.
        if doc.is_index
            || kind.statuses.iter().any(|s| s == "live")
            || Path::new(&doc.shown).is_absolute()
        {
            continue;
        }
        let file = doc.shown.split('#').next().unwrap_or(&doc.shown);
        // Look up the record at its current path first; if absent (or the part
        // moved between grouped files), search `base` by identifier so renaming
        // or moving an approved record cannot bypass the frozen check (BUG-1840).
        let direct = git_show(&mut base_files, file).and_then(|whole| match &doc.part {
            Some(id) => parts_of(&whole, &kind.artifact)
                .into_iter()
                .find(|(p, _)| p == id)
                .map(|(_, text)| text),
            None => Some(whole),
        });
        let before = match direct {
            Some(text) => text,
            None => {
                let id = bare(doc.id());
                if id.is_empty() || Path::new(&record.within).is_absolute() {
                    continue;
                }
                let listed = base_listed.get_or_insert_with(|| {
                    profile::reading_git()
                        .args(["ls-tree", "-r", "--name-only", &base, "--", &record.within])
                        .current_dir(&repository)
                        .output()
                        .ok()
                        .filter(|o| o.status.success())
                        .map(|o| {
                            String::from_utf8_lossy(&o.stdout)
                                .lines()
                                .map(str::to_string)
                                .collect()
                        })
                        .unwrap_or_default()
                });
                let within_prefix = format!("{}/", record.within.trim_end_matches('/'));
                let kind_holds_candidate = |candidate: &str| {
                    let rel = candidate.strip_prefix(&within_prefix).unwrap_or(candidate);
                    let parent = rel.rsplit_once('/').map(|(p, _)| p).unwrap_or("");
                    kind.holds(parent)
                };
                let prefix = format!("{id}-");
                let standalone_hit = listed
                    .iter()
                    .find(|candidate| {
                        candidate.as_str() != file
                            && candidate.rsplit('/').next().is_some_and(|name| {
                                name.starts_with(&prefix) && name.ends_with(".md")
                            })
                    })
                    .and_then(|candidate| git_show(&mut base_files, candidate));
                let found = if let Some(text) = standalone_hit {
                    Some(text)
                } else {
                    let mut hit = None;
                    for candidate in listed.iter() {
                        if candidate == file
                            || !candidate.ends_with(".md")
                            || !kind_holds_candidate(candidate)
                        {
                            continue;
                        }
                        if let Some(whole) = git_show(&mut base_files, candidate)
                            && let Some((_, text)) = parts_of(&whole, &kind.artifact)
                                .into_iter()
                                .find(|(p, _)| p == id)
                        {
                            hit = Some(text);
                            break;
                        }
                    }
                    hit
                };
                match found {
                    Some(text) => text,
                    None => continue,
                }
            }
        };
        if before == doc.text {
            continue;
        }
        let old = Doc {
            path: doc.path.clone(),
            relative: doc.relative.clone(),
            shown: doc.shown.clone(),
            fields: parse_front_matter(&before),
            text: before.clone(),
            kind: doc.kind,
            is_index: false,
            part: doc.part.clone(),
        };
        let was_done = bare(old.value("status")) == "done";
        if bare(old.value("status")) != "approved" && !was_done {
            continue;
        }
        if matches!(bare(doc.value("status")), "withdrawn" | "superseded") {
            continue;
        }
        let was: BTreeSet<&str> = before.lines().collect();
        if doc
            .text
            .lines()
            .any(|line| !was.contains(line) && authority.is_match(line))
        {
            continue;
        }
        // Removing a field or a section the record retired is a change of
        // format and not of what was approved (ADR-2300). Only what the new
        // text no longer carries is set aside, so text added or changed under
        // a retired heading is a change like any other, and a record that
        // never carried one is compared as it is.
        let carried = retired_in(&record.layout, &before);
        let gone: BTreeSet<String> = carried
            .difference(&retired_in(&record.layout, &doc.text))
            .cloned()
            .collect();
        let (before, after) = if gone.is_empty() {
            (before.clone(), doc.text.clone())
        } else {
            let pair = (
                without_retired(&record.layout, &before, &gone),
                without_retired(&record.layout, &doc.text, &gone),
            );
            if pair.0 == pair.1 {
                continue;
            }
            pair
        };
        let closing = bare(doc.value("status")) == "done";
        let mapping = ["issue", "projected", "tracked", "revised"];
        let req_tests = ["tests", "revised"];
        let allowed = match kind.name.as_str() {
            "decision" | "defect" => {
                if was_done {
                    frozen_text(&before, &[], &mapping) == frozen_text(&after, &[], &mapping)
                } else {
                    work_part(&before, closing) == work_part(&after, closing)
                }
            }
            "requirement" => {
                // `revised` alone is still a frozen change (REQ-4308); it may
                // move only when `tests` itself changed.
                let tests_changed = frozen_text(&before, &[], &["revised"])
                    != frozen_text(&after, &[], &["revised"]);
                tests_changed
                    && frozen_text(&before, &[], &req_tests) == frozen_text(&after, &[], &req_tests)
            }
            _ => false,
        };
        if !allowed {
            findings.push(format!(
                "{}: approved at {base}, and changed since without a line naming its authority; a change to an approved record invalidates its approval",
                doc.shown
            ));
        }
    }
    findings.extend(deleted_since(&record, &repository, &base));
    findings.extend(hash_citations(&record, &repository, &base));
    findings.sort();
    for finding in &findings {
        say!("{finding}");
    }
    say!(
        "frozen: {} finding{}",
        findings.len(),
        if findings.len() == 1 { "" } else { "s" }
    );
    if findings.is_empty() { CLEAN } else { FOUND }
}

/// Each file under `within` that differs from the base or that git doesn't
/// track yet, as the path the record shows it by.
pub(super) fn changed_since(repository: &Path, base: &str, within: &str) -> BTreeSet<String> {
    let mut changed = BTreeSet::new();
    for args in [
        vec!["diff", "--name-only", base, "--", within],
        vec!["ls-files", "--others", "--exclude-standard", "--", within],
    ] {
        let listed = profile::reading_git()
            .args(&args)
            .current_dir(repository)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        changed.extend(listed.lines().map(str::to_string));
    }
    changed
}

/// Whether the change since `base` writes the reset's mapping, which makes
/// the reset the authority for what it amends and deletes (REQ-5510).
pub(super) fn resets_since(record: &Record, repository: &Path, base: &str) -> bool {
    let changed = changed_since(repository, base, &record.within);
    record
        .docs
        .iter()
        .any(|d| kind_of(record, d) == "mapping" && changed.contains(&d.shown))
}

/// Each record approved or done at the base whose identifier no file in the
/// working tree carries, because deleting an approved record is the largest
/// change to it (BUG-1760, REQ-0398). A record that moved keeps its identifier,
/// so it isn't reported here.
pub(super) fn deleted_since(record: &Record, repository: &Path, base: &str) -> Vec<String> {
    let within = record.within.as_str();
    if Path::new(within).is_absolute() {
        return Vec::new();
    }
    let git = |args: &[&str]| {
        profile::reading_git()
            .args(args)
            .current_dir(repository)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    };
    let Some(listed) = git(&["ls-tree", "-r", "--name-only", base, "--", within]) else {
        return Vec::new();
    };
    let carried: BTreeSet<&str> = record.docs.iter().map(|d| bare(d.id())).collect();
    let present: BTreeSet<&str> = record
        .docs
        .iter()
        .map(|d| d.shown.split('#').next().unwrap_or(&d.shown))
        .collect();
    // A deletion a decision or the reset's mapping names in the same change has
    // its authority, so it passes (REQ-5510).
    let changed = changed_since(repository, base, within);
    let authorised: BTreeSet<String> = record
        .docs
        .iter()
        .filter(|d| changed.contains(&d.shown))
        .filter(|d| matches!(kind_of(record, d), "decision" | "mapping"))
        .flat_map(|d| {
            record
                .ids
                .find_iter(&d.text)
                .map(|m| m.as_str().to_string())
        })
        .collect();
    static NAMED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[A-Z][A-Z0-9]*-\d{4}-").expect("named file pattern"));
    let prefix = format!("{}/", within.trim_end_matches('/'));
    let mut findings = Vec::new();
    for shown in listed.lines() {
        let Some(relative) = shown.strip_prefix(&prefix) else {
            continue;
        };
        let name = relative.rsplit('/').next().unwrap_or(relative);
        if !name.ends_with(".md") || name == record.layout.index_name {
            continue;
        }
        if NAMED.is_match(name) && present.contains(shown) {
            continue;
        }
        let parent = relative.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
        let Some(kind) = record
            .layout
            .kinds
            .iter()
            .find(|kind| kind.file.as_deref() == Some(relative) || kind.holds(parent))
        else {
            continue;
        };
        if kind.statuses.iter().any(|s| s == "live") {
            continue;
        }
        let Some(text) = git(&["show", &format!("{base}:{shown}")]) else {
            continue;
        };
        let grouped = kind.group.as_deref().is_some_and(|g| {
            parse_front_matter(&text)
                .unwrap_or_default()
                .iter()
                .any(|f| f.key == "artifact" && bare(&f.value) == g)
        });
        let records: Vec<(String, String)> = if grouped {
            parts_of(&text, &kind.artifact)
                .into_iter()
                .map(|(id, part)| (format!("{shown}#{id}"), part))
                .collect()
        } else if present.contains(shown) {
            continue;
        } else {
            vec![(shown.to_string(), text)]
        };
        for (where_, text) in records {
            let fields = parse_front_matter(&text).unwrap_or_default();
            let value = |key: &str| {
                fields
                    .iter()
                    .find(|f| f.key == key)
                    .map(|f| bare(&f.value).to_string())
                    .unwrap_or_default()
            };
            let id = value("id");
            if matches!(value("status").as_str(), "approved" | "done")
                && !carried.contains(id.as_str())
                && !authorised.contains(&id)
            {
                findings.push(format!(
                    "{where_}: approved at {base}, and deleted since; deleting an approved record invalidates its approval"
                ));
            }
        }
    }
    findings
}

/// Lines added since the base that cite a commit hash as the revision a check
/// ran at. A squash rebuilds the commit, so the hash stops resolving on the
/// trunk, and the pull request that carried the change is what a record cites
/// (REQ-3176). Only added lines are read, so a record keeps what it said.
pub(super) fn hash_citations(record: &Record, repository: &Path, base: &str) -> Vec<String> {
    static CITED: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:at|revision)\s+`?([0-9a-f]{7,40})`?(?:[^0-9A-Za-z]|$)")
            .expect("citation pattern")
    });
    let changed = if Path::new(&record.within).is_absolute() {
        None
    } else {
        Some(changed_since(repository, base, &record.within))
    };
    let mut base_files: BTreeMap<String, String> = BTreeMap::new();
    let mut out = Vec::new();
    for doc in &record.docs {
        let Some(kind) = doc.kind.map(|k| &record.layout.kinds[k]) else {
            continue;
        };
        if doc.is_index
            || kind.archived
            || kind.statuses.iter().any(|s| s == "live")
            || Path::new(&doc.shown).is_absolute()
        {
            continue;
        }
        let file = doc.shown.split('#').next().unwrap_or(&doc.shown);
        if let Some(ref set) = changed
            && !set.contains(file)
        {
            continue;
        }
        let whole = base_files.entry(file.to_string()).or_insert_with(|| {
            profile::reading_git()
                .args(["show", &format!("{base}:{file}")])
                .current_dir(repository)
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
                .unwrap_or_default()
        });
        let before = match &doc.part {
            Some(id) => parts_of(whole, &kind.artifact)
                .into_iter()
                .find(|(p, _)| p == id)
                .map(|(_, text)| text)
                .unwrap_or_default(),
            None => whole.clone(),
        };
        let was: BTreeSet<&str> = before.lines().collect();
        let unfenced = without_fences(&doc.text);
        for (i, line) in unfenced.lines().enumerate().skip(body_start(doc)) {
            if was.contains(line) {
                continue;
            }
            for c in CITED.captures_iter(line) {
                let hash = &c[1];
                if hash.chars().any(|ch| ch.is_ascii_digit())
                    && hash.chars().any(|ch| ch.is_ascii_alphabetic())
                {
                    out.push(format!("{}:{}: cites the commit {hash} as a revision; cite the pull request that carried it, because a squash rebuilds the commit", doc.shown, i + 1));
                }
            }
        }
    }
    out
}

/// What is wrong with the reset's mapping: an artifact the record held at the
/// mapping's `base` that it gives no outcome, and an outcome whose target isn't
/// in the record or whose drop gives no reason (ADR-4950).
pub(super) fn mapping_findings(
    record: &Record,
    doc: &Doc,
    known: &BTreeMap<String, &Doc>,
) -> Vec<Finding> {
    let mut out = Vec::new();
    let base = bare(doc.value("base")).to_string();
    let repository = &record.repository;
    let within = &record.within;
    let git = |args: &[&str]| {
        profile::reading_git()
            .args(args)
            .current_dir(repository)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    };
    let Some(listed) = git(&["ls-tree", "-r", "--name-only", &base, "--", within]) else {
        out.push(Finding::at(
            doc,
            doc.field("base").map(|f| f.line),
            format!("its base {base} can't be read from git"),
        ));
        return out;
    };
    static NAMED: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^([A-Z][A-Z0-9]*-\d{4})-[^/]*\.md$").expect("named file pattern")
    });
    let mut held: BTreeSet<String> = BTreeSet::new();
    for path in listed.lines() {
        let name = path.rsplit('/').next().unwrap_or(path);
        if let Some(c) = NAMED.captures(name) {
            held.insert(c[1].to_string());
        } else if name.ends_with(".md")
            && let Some(kind) = record.layout.kinds.iter().find(|k| {
                k.group.is_some()
                    && k.dir
                        .as_deref()
                        .is_some_and(|d| path.contains(&format!("/{d}/")))
            })
            && let Some(text) = git(&["show", &format!("{base}:{path}")])
        {
            held.extend(
                parts_of(&text, &kind.artifact)
                    .into_iter()
                    .map(|(id, _)| id),
            );
        }
    }
    static ROW: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^- ([A-Z][A-Z0-9]*-\d{4}): (kept|merged into ([A-Z][A-Z0-9]*-\d{4})|moved to ([A-Z][A-Z0-9]*-\d{4})|dropped)(?:: (.*))?$",
        )
        .expect("mapping row pattern")
    });
    let mut given: BTreeSet<String> = BTreeSet::new();
    for (i, line) in doc.text.lines().enumerate() {
        let Some(c) = ROW.captures(line) else {
            continue;
        };
        let id = c[1].to_string();
        let target = c.get(3).or(c.get(4)).map(|m| m.as_str().to_string());
        match (&c[2], target) {
            ("kept", _) if !known.contains_key(&id) => out.push(Finding::at(
                doc,
                Some(i + 1),
                format!("keeps {id}, which is not in the record"),
            )),
            ("dropped", _) if c.get(5).is_none_or(|r| r.as_str().trim().is_empty()) => out.push(
                Finding::at(doc, Some(i + 1), format!("drops {id} with no reason")),
            ),
            (outcome, Some(to)) if !known.contains_key(&to) => out.push(Finding::at(
                doc,
                Some(i + 1),
                format!(
                    "{} {id} {} {to}, which is not in the record",
                    if outcome.starts_with("merged") {
                        "merges"
                    } else {
                        "moves"
                    },
                    if outcome.starts_with("merged") {
                        "into"
                    } else {
                        "to"
                    }
                ),
            )),
            _ => {}
        }
        given.insert(id);
    }
    for id in held.difference(&given) {
        out.push(Finding::at(doc, None, format!("gives {id} no outcome")));
    }
    out
}

pub(super) fn front_matter(record: &Record) -> Vec<Finding> {
    let date = Regex::new(r"^\d{4}-\d{2}-\d{2}$").expect("date pattern");
    let today = today();
    let mut out = Vec::new();
    for found in &record.declarations {
        out.push(Finding {
            shown: found.shown.clone(),
            line: found.line,
            message: found.message.clone(),
        });
    }
    for kind in &record.layout.kinds {
        let reused = kind
            .statuses
            .iter()
            .filter(|s| record.layout.retired_statuses.contains_key(*s));
        let reused = reused.chain(
            kind.fields
                .iter()
                .filter(|f| record.layout.retired_fields.contains_key(*f)),
        );
        for name in reused {
            out.push(Finding {
                shown: "the layout".into(),
                line: None,
                message: format!("the kind {} declares {name}, a retired name", kind.name),
            });
        }
    }
    for doc in record.docs.iter().filter(|d| !d.is_index) {
        let Some(fields) = &doc.fields else {
            out.push(Finding::at(doc, None, "no front matter".into()));
            continue;
        };
        let Some(kind) = doc.kind.map(|k| &record.layout.kinds[k]) else {
            out.push(Finding::at(
                doc,
                None,
                "an artifact of no known kind".into(),
            ));
            continue;
        };
        for key in record.layout.fields.iter().chain(&kind.fields) {
            if !fields.iter().any(|f| &f.key == key) {
                out.push(Finding::at(doc, None, format!("front matter has no {key}")));
            }
        }
        for key in &kind.forbidden_fields {
            if let Some(field) = doc.field(key) {
                out.push(Finding::at(
                    doc,
                    Some(field.line),
                    format!("carries {key}, which a {} never does", kind.name),
                ));
            }
        }
        for key in &kind.required_values {
            if let Some(field) = doc.field(key) {
                let value = bare(&field.value)
                    .trim_matches(|c: char| c == '[' || c == ']' || c.is_whitespace());
                if value.is_empty() {
                    out.push(Finding::at(
                        doc,
                        Some(field.line),
                        format!("{key} is empty, and a {} must fill it", kind.name),
                    ));
                }
            }
        }
        if let Some(field) = doc.field("artifact")
            && bare(&field.value) != kind.artifact
        {
            out.push(Finding::at(
                doc,
                Some(field.line),
                format!(
                    "artifact is {}, where a {} is {}",
                    bare(&field.value),
                    kind.name,
                    kind.artifact
                ),
            ));
        }
        for field in fields {
            if let Some(why) = record.layout.retired_fields.get(&field.key) {
                out.push(Finding::at(
                    doc,
                    Some(field.line),
                    format!("carries {}, a retired field: {why}", field.key),
                ));
            }
        }
        if let Some(field) = doc.field("status") {
            let status = bare(&field.value);
            if let Some(why) = record.layout.retired_statuses.get(status) {
                out.push(Finding::at(
                    doc,
                    Some(field.line),
                    format!("status {status} is retired: {why}"),
                ));
            } else if !kind.statuses.iter().any(|s| s == status) {
                out.push(Finding::at(
                    doc,
                    Some(field.line),
                    format!(
                        "status {status} is not one a {} stores: {}",
                        kind.name,
                        kind.statuses.join(", ")
                    ),
                ));
            }
        }
        if let Some(field) = doc.field("revised") {
            let revised = bare(&field.value);
            if !date.is_match(revised) {
                out.push(Finding::at(
                    doc,
                    Some(field.line),
                    format!("revised is not a date: {revised}"),
                ));
            } else if revised > today.as_str() {
                out.push(Finding::at(
                    doc,
                    Some(field.line),
                    format!("revised is in the future: {revised}"),
                ));
            }
        }
    }
    out
}

pub(super) fn identifiers(record: &Record) -> Vec<Finding> {
    let mut out = Vec::new();
    // A project has one vision, wherever a second would sit (REQ-0614).
    let outside = record.outside();
    let mut visions = record
        .docs
        .iter()
        .chain(outside)
        .filter(|d| bare(d.value("artifact")) == "vision" && bare(d.id()) == "vision");
    if let Some(first) = visions.next() {
        for other in visions {
            out.push(Finding::at(
                other,
                None,
                format!("vision is also allocated to {}", first.shown),
            ));
        }
    }
    let mut seen: BTreeMap<String, &Doc> = BTreeMap::new();
    let mut name_patterns: BTreeMap<&str, Regex> = BTreeMap::new();
    for doc in &record.docs {
        let Some(kind) = doc.kind.map(|k| &record.layout.kinds[k]) else {
            continue;
        };
        let Some(prefix) = &kind.prefix else { continue };
        let name = doc.path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let named = name_patterns.entry(prefix.as_str()).or_insert_with(|| {
            Regex::new(&format!(r"^({prefix}-\d{{4}})-[a-z0-9-]+\.md$")).expect("name pattern")
        });
        // A part of a grouped file is named by its heading, so its identifier
        // is its name (ADR-4950).
        let from_part = doc.part.clone();
        let Some(from_name) = from_part.or_else(|| named.captures(name).map(|c| c[1].to_string()))
        else {
            out.push(Finding::at(
                doc,
                None,
                format!("the name doesn't have the form {prefix}-NNNN-<slug>.md"),
            ));
            continue;
        };
        let declared = bare(doc.id());
        if declared != from_name {
            let line = doc.field("id").map(|f| f.line);
            out.push(Finding::at(
                doc,
                line,
                format!(
                    "declares id {}, where its name says {from_name}",
                    if declared.is_empty() {
                        "(none)"
                    } else {
                        declared
                    }
                ),
            ));
        }
        match seen.get(&from_name) {
            Some(first) => out.push(Finding::at(
                doc,
                None,
                format!("{from_name} is also allocated to {}", first.shown),
            )),
            None => {
                seen.insert(from_name, doc);
            }
        }
    }
    // A requirement cited anywhere, and an identifier of any kind cited in the
    // prose of a living document or the repository's other Markdown, resolves
    // to an artifact or to one git history holds (ADR-4950).
    let known = known(record);
    static SPAN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"`[^`]*`").expect("code span pattern"));
    let span = &*SPAN;
    let mut unresolved: Vec<(&Doc, usize, String)> = Vec::new();
    for doc in record.docs.iter().chain(outside) {
        let mut cited = BTreeSet::new();
        for found in record
            .ids
            .find_iter(&doc.text)
            .filter(|m| m.as_str().starts_with("REQ-"))
        {
            if !known.contains_key(found.as_str()) && cited.insert(found.as_str().to_string()) {
                unresolved.push((
                    doc,
                    line_of(&doc.text, found.start()),
                    found.as_str().to_string(),
                ));
            }
        }
        if !(doc.relative.is_empty() || bare(doc.value("status")) == "live") || doc.is_index {
            continue;
        }
        let mut fenced = false;
        for (i, line) in doc.text.lines().enumerate().skip(body_start(doc)) {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
            }
            if fenced {
                continue;
            }
            let prose = span.replace_all(line, "");
            for found in record.ids.find_iter(&prose) {
                if !known.contains_key(found.as_str()) && cited.insert(found.as_str().to_string()) {
                    unresolved.push((doc, i + 1, found.as_str().to_string()));
                }
            }
        }
    }
    if !unresolved.is_empty() {
        let history = history_ids(&profile::repository_root());
        for (doc, line, id) in unresolved {
            if !history.contains(&id) {
                out.push(Finding::at(
                    doc,
                    Some(line),
                    format!("cites {id}, which has no file"),
                ));
            }
        }
    }
    out
}

pub(super) fn relations(record: &Record) -> Vec<Finding> {
    let known = known(record);
    let link = Regex::new(r"\]\((?:<([^>]+)>|([^)\s]+))").expect("link pattern");
    let span = Regex::new(r"`[^`]*`").expect("code span pattern");
    let mut out = Vec::new();
    for doc in &record.docs {
        for key in &record.layout.relations {
            let Some(field) = doc.field(key) else {
                continue;
            };
            // A relation is bare identifiers, because a link carries a path and
            // a path changes when a repository is reorganised.
            let rest = record.ids.replace_all(bare(&field.value), "");
            if rest
                .chars()
                .any(|c| !(c.is_whitespace() || c == ',' || c == '[' || c == ']'))
            {
                out.push(Finding::at(
                    doc,
                    Some(field.line),
                    format!(
                        "{key} holds more than bare identifiers: {}",
                        bare(&field.value)
                    ),
                ));
            }
            for found in record.ids.find_iter(&field.value) {
                if !known.contains_key(found.as_str()) {
                    out.push(Finding::at(
                        doc,
                        Some(field.line),
                        format!("{key} names {}, which has no file", found.as_str()),
                    ));
                }
            }
        }
        // Only a draft or a living artifact can be revised to clear a suspect
        // citation; an approved one is frozen, so `show` marks it (ADR-1470).
        if is_draft(doc) || bare(doc.value("status")) == "live" {
            for (field, id, why) in suspects(record, &known, doc) {
                let revised = bare(doc.value("revised"));
                let message = if why.starts_with("revised") {
                    format!(
                        "{} {id}, {why}, after this record's {revised}, so the citation is suspect",
                        field.key
                    )
                } else {
                    format!("{} {id} {why}, so the citation is suspect", field.key)
                };
                out.push(Finding::at(doc, Some(field.line), message));
            }
        }
        // Only a draft's body is read: an approved record may name an identifier
        // that has no file on purpose, as a defect listing what is missing does.
        if is_draft(doc) {
            let mut fenced = false;
            for (i, text) in doc.text.lines().enumerate().skip(body_start(doc)) {
                if text.trim_start().starts_with("```") {
                    fenced = !fenced;
                }
                if fenced {
                    continue;
                }
                let prose = span.replace_all(text, "");
                for found in record.ids.find_iter(&prose) {
                    if !known.contains_key(found.as_str()) {
                        out.push(Finding::at(
                            doc,
                            Some(i + 1),
                            format!("names {}, which has no file", found.as_str()),
                        ));
                    }
                }
            }
        }
        let dir = doc.path.parent().unwrap_or(Path::new("."));
        for found in link.captures_iter(&doc.text) {
            let target = found
                .get(1)
                .or(found.get(2))
                .map(|m| m.as_str())
                .unwrap_or("");
            if target.starts_with("http://")
                || target.starts_with("https://")
                || target.starts_with('#')
                || target.starts_with("mailto:")
            {
                continue;
            }
            let file = target.split('#').next().unwrap_or("");
            if !file.is_empty() && !dir.join(file).exists() {
                let line = line_of(&doc.text, found.get(0).map(|m| m.start()).unwrap_or(0));
                out.push(Finding::at(
                    doc,
                    Some(line),
                    format!("links to {target}, which doesn't exist"),
                ));
            }
        }
    }
    out.extend(order_conflicts(record));
    out
}

/// Each pair of artifacts, one of a kind that outranks the other's, that cite
/// each other and state different values for one field of their own. The
/// fields every artifact carries and the relations are left out, because they
/// describe the artifact and not what it claims. The pair is reported and
/// never settled (REQ-0667).
pub(super) fn order_conflicts(record: &Record) -> Vec<Finding> {
    let general: BTreeSet<&str> = record
        .layout
        .fields
        .iter()
        .chain(&record.layout.relations)
        .map(String::as_str)
        .collect();
    let cites = |doc: &Doc, id: &str| record.ids.find_iter(&doc.text).any(|m| m.as_str() == id);
    let mut out = Vec::new();
    for (k, kind) in record.layout.kinds.iter().enumerate() {
        for lower in &kind.outranks {
            let Some(l) = record.layout.kinds.iter().position(|x| &x.name == lower) else {
                continue;
            };
            for high in record
                .docs
                .iter()
                .filter(|d| d.kind == Some(k) && !d.is_index)
            {
                for low in record
                    .docs
                    .iter()
                    .filter(|d| d.kind == Some(l) && !d.is_index)
                {
                    let (a, b) = (bare(high.id()), bare(low.id()));
                    if a.is_empty() || b.is_empty() || !cites(high, b) || !cites(low, a) {
                        continue;
                    }
                    for field in high.fields.iter().flatten() {
                        if general.contains(field.key.as_str()) {
                            continue;
                        }
                        let Some(other) = low.field(&field.key) else {
                            continue;
                        };
                        if bare(&field.value) != bare(&other.value) {
                            out.push(Finding::at(
                                high,
                                Some(field.line),
                                format!(
                                    "{a} and {b} cite each other and state different {}: {} against {} ({} and {}); {} outranks {lower}, and neither file was changed",
                                    field.key,
                                    bare(&field.value),
                                    bare(&other.value),
                                    high.shown,
                                    low.shown,
                                    kind.name
                                ),
                            ));
                        }
                    }
                }
            }
        }
    }
    out
}

/// Every requirement an approved or done decision addresses is stated by a
/// specification or withdrawn, and each chain is checked.
pub(super) fn coverage(record: &Record) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut stated = BTreeSet::new();
    for spec in of_kind(record, "specification") {
        stated.extend(requirements_in(record, spec.value("states")));
    }
    for requirement in of_kind(record, "requirement") {
        if bare(requirement.value("status")) == "withdrawn" {
            stated.insert(bare(requirement.id()).to_string());
        }
    }
    let known = known(record);
    for decision in of_kind(record, "decision") {
        if !approved(decision) {
            continue;
        }
        for requirement in requirements_in(record, decision.value("addresses")) {
            if !stated.contains(&requirement) {
                out.push(Finding::at(
                    decision,
                    None,
                    format!("{requirement} is stated in no specification"),
                ));
            }
        }
    }
    out.extend(chains(record, &known));
    out
}

/// An approved or living artifact resting on a draft anywhere up its chain,
/// which approving or rejecting the draft clears, and a draft or living one
/// resting on a withdrawn, superseded or rejected provider, which it can
/// still be moved off (REQ-0139). An approved one over a rejected provider only a new record
/// can clear, so `status` reports it and this doesn't.
pub(super) fn chains(record: &Record, known: &BTreeMap<String, &Doc>) -> Vec<Finding> {
    let mut out = Vec::new();
    for doc in known.values() {
        let status = bare(doc.value("status"));
        let settled = matches!(status, "approved" | "live");
        let open = matches!(status, "draft" | "live");
        if !settled && !open {
            continue;
        }
        for (path, provider) in providers(record, known, doc) {
            let theirs = bare(provider.value("status"));
            let what = match theirs {
                "draft" if settled => "a draft".to_string(),
                "withdrawn" | "superseded" | "rejected" if open => format!("which is {theirs}"),
                _ => continue,
            };
            let id = path.last().cloned().unwrap_or_default();
            out.push(Finding::at(
                doc,
                None,
                format!("rests on {id}, {what}, through {}", path.join(" -> ")),
            ));
        }
    }
    out
}

/// The documents a repository has outside its record, tracked or not ignored,
/// relative to its root.
pub(super) fn documents(root: &Path, repository: &Path) -> Vec<String> {
    let Ok(out) = profile::reading_git()
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .current_dir(repository)
        .output()
    else {
        return Vec::new();
    };
    let record = root
        .strip_prefix(repository)
        .ok()
        .map(|p| p.to_string_lossy().replace('\\', "/"));
    let text = String::from_utf8_lossy(&out.stdout);
    // NUL-separated, so a path git would escape reads as it is (REQ-2522).
    let mut paths: Vec<String> = text
        .split('\0')
        .filter(|p| !p.is_empty())
        .filter(|p| {
            [".md", ".markdown", ".txt", ".rst", ".adoc", ".org"]
                .iter()
                .any(|e| p.to_lowercase().ends_with(e))
        })
        .filter(|p| !p.starts_with(".meowpaw/"))
        .filter(|p| {
            record
                .as_deref()
                .is_none_or(|r| !r.is_empty() && !p.starts_with(&format!("{r}/")))
        })
        .map(str::to_string)
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

/// Each row of an onboarding report's Documents table: its line, the document,
/// the outcome and where it went or why.
pub(super) fn placements(report: &Doc) -> Vec<(usize, String, String, String)> {
    let mut out = Vec::new();
    for (line, text) in section_lines(report, "Documents") {
        let cells: Vec<&str> = text
            .trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if !text.trim_start().starts_with('|')
            || cells.len() < 3
            || cells[0].starts_with("---")
            || cells[0] == "Document"
        {
            continue;
        }
        out.push((
            line,
            cells[0].trim_matches('`').to_string(),
            cells[1].to_string(),
            cells[2].to_string(),
        ));
    }
    out
}

/// Removes what an approved onboarding report placed, keeping what it cites
/// (ADR-1280). It refuses before removing anything, so a refusal leaves the
/// tree as it was, and it commits nothing.
pub(super) fn onboarding(rest: &[String]) -> u8 {
    if rest.first().map(String::as_str) != Some("remove") || rest.len() != 1 {
        eprintln!("usage: paw onboarding remove");
        return USAGE;
    }
    let (record, repository, root) = match open_record("onboarding") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    let Some(report) = of_kind(&record, "onboarding").into_iter().next() else {
        say!(
            "paw onboarding remove: there is no onboarding report, so nothing is placed and nothing is removed"
        );
        return FOUND;
    };
    let status = bare(report.value("status"));
    if status != "approved" {
        say!(
            "paw onboarding remove: {} is {status}, and nothing is removed before a person approves where each document goes",
            report.shown
        );
        return FOUND;
    }
    let known = known(&record);
    let rows = placements(report);
    let mut refused = Vec::new();
    for (line, path, outcome, destination) in &rows {
        if matches!(outcome.as_str(), "migrated" | "superseded" | "discarded") {
            let safe_rel = !path.is_empty()
                && !Path::new(path).is_absolute()
                && Path::new(path).components().all(|c| {
                    matches!(
                        c,
                        std::path::Component::Normal(_) | std::path::Component::CurDir
                    )
                })
                && Path::new(path)
                    .components()
                    .any(|c| matches!(c, std::path::Component::Normal(_)));
            if !safe_rel {
                refused.push(format!(
                    "{}:{line}: {path} lies outside the repository and can't be removed",
                    report.shown
                ));
                continue;
            }
            let joined = repository.join(path);
            if joined.exists() && contained_in(&repository, path).is_none() {
                refused.push(format!(
                    "{}:{line}: {path} resolves outside the repository and can't be removed",
                    report.shown
                ));
                continue;
            }
        }
        if outcome != "migrated" && outcome != "superseded" {
            continue;
        }
        let ids: Vec<&str> = record
            .ids
            .find_iter(destination)
            .map(|m| m.as_str())
            .collect();
        let named = destination.trim_matches('`');
        let exists = if ids.is_empty() {
            contained_in(&root, named).is_some_and(|p| p.is_file())
                || contained_in(&repository, named).is_some_and(|p| p.is_file())
        } else {
            ids.iter().all(|id| known.contains_key(*id))
        };
        if !exists {
            refused.push(format!("{}:{line}: {path} is {outcome} to {destination}, which names no artifact that exists", report.shown));
        }
    }
    if !refused.is_empty() {
        for line in &refused {
            say!("{line}");
        }
        say!("paw onboarding remove: nothing was removed");
        return FOUND;
    }
    let before = documents(&root, &repository).len();
    say!("before: {}", count(before, "document"));
    for (_, path, outcome, _) in &rows {
        if !matches!(outcome.as_str(), "migrated" | "superseded" | "discarded") {
            continue;
        }
        let Some(file) = contained_in(&repository, path) else {
            continue;
        };
        if !file.is_file() {
            continue;
        }
        if let Err(e) = std::fs::remove_file(&file) {
            say!("paw onboarding remove: {path}: {e}; stopped part way");
            return FOUND;
        }
        say!("removed {path} ({outcome})");
    }
    say!(
        "after: {}",
        count(documents(&root, &repository).len(), "document")
    );
    CLEAN
}

/// Every document an onboarding report finds gets exactly one outcome, with
/// where it went or why, so nothing is deleted before it is placed (REQ-1556).
pub(super) fn placement(record: &Record, root: &Path, repository: &Path) -> Vec<Finding> {
    let Some(report) = of_kind(record, "onboarding").into_iter().next() else {
        return Vec::new();
    };
    let mut placed: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut out = Vec::new();
    for (line, path, outcome, destination) in placements(report) {
        let outcome = outcome.as_str();
        placed.entry(path.clone()).or_default().push(line);
        if !["migrated", "cited", "superseded", "discarded"].contains(&outcome) {
            out.push(Finding::at(report, Some(line), format!("gives {path} the outcome {outcome}, where an outcome is migrated, cited, superseded or discarded")));
        } else if destination.is_empty() {
            out.push(Finding::at(
                report,
                Some(line),
                format!("marks {path} {outcome} with no destination or reason"),
            ));
        }
    }
    let present = documents(root, repository);
    for path in &present {
        match placed.get(path) {
            None => out.push(Finding::at(
                report,
                None,
                format!("doesn't place {path}, a document the repository has"),
            )),
            Some(lines) if lines.len() > 1 => out.push(Finding::at(
                report,
                Some(lines[1]),
                format!("places {path} {} times", lines.len()),
            )),
            _ => {}
        }
    }
    out
}

/// Relations that name no provider: a superseded record, a postponed
/// requirement and a requirement a defect violated are what a record moves
/// away from or moved against, not what it rests on (ADR-2960).
pub(super) const NOT_PROVIDERS: [&str; 3] = ["supersedes", "postpones", "violates"];

/// Kinds that change after approval by design, a decision as its plan is
/// corrected and a defect as its plan and Closed by fill, so their date says
/// nothing about a citation and only their status does (ADR-1470).
pub(super) const CHANGE_AFTER_APPROVAL: [&str; 2] = ["decision", "defect"];

/// Each provider up a document's chain, once, with the path that reached it,
/// walked in the order the layout lists its relations (REQ-0139).
pub(super) fn providers<'a>(
    record: &Record,
    known: &BTreeMap<String, &'a Doc>,
    doc: &Doc,
) -> Vec<(Vec<String>, &'a Doc)> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::from([bare(doc.id()).to_string()]);
    let mut path = vec![bare(doc.id()).to_string()];
    walk_up(record, known, doc, &mut path, &mut seen, &mut out);
    out
}

pub(super) fn walk_up<'a>(
    record: &Record,
    known: &BTreeMap<String, &'a Doc>,
    doc: &Doc,
    path: &mut Vec<String>,
    seen: &mut BTreeSet<String>,
    out: &mut Vec<(Vec<String>, &'a Doc)>,
) {
    for key in record
        .layout
        .relations
        .iter()
        .filter(|k| !NOT_PROVIDERS.contains(&k.as_str()))
    {
        let Some(field) = doc.field(key) else {
            continue;
        };
        for found in record.ids.find_iter(&field.value) {
            let id = found.as_str();
            let Some(provider) = known.get(id).copied() else {
                continue;
            };
            if !seen.insert(id.to_string()) {
                continue;
            }
            path.push(id.to_string());
            out.push((path.clone(), provider));
            walk_up(record, known, provider, path, seen, out);
            path.pop();
        }
    }
}

/// Why a citation of `target` from `doc` is suspect, where it is: the target
/// was revised after the citing record, or, for a kind that changes after
/// approval or an orientation README, was withdrawn or superseded (REQ-0141).
pub(super) fn suspect(record: &Record, doc: &Doc, target: &Doc) -> Option<String> {
    let status = bare(target.value("status"));
    if target.is_index || CHANGE_AFTER_APPROVAL.contains(&kind_of(record, target)) {
        return matches!(status, "withdrawn" | "superseded").then(|| format!("is {status}"));
    }
    let (theirs, ours) = (bare(target.value("revised")), bare(doc.value("revised")));
    (!theirs.is_empty() && !ours.is_empty() && theirs > ours).then(|| format!("revised {theirs}"))
}

/// Each citation in a document's relations that is suspect, with the field it
/// sits in and why.
pub(super) fn suspects<'a>(
    record: &Record,
    known: &BTreeMap<String, &'a Doc>,
    doc: &'a Doc,
) -> Vec<(&'a Field, String, String)> {
    let mut out = Vec::new();
    for key in record
        .layout
        .relations
        .iter()
        .filter(|k| k.as_str() != "supersedes")
    {
        let Some(field) = doc.field(key) else {
            continue;
        };
        for found in record.ids.find_iter(&field.value) {
            if let Some(why) = known
                .get(found.as_str())
                .and_then(|target| suspect(record, doc, target))
            {
                out.push((field, found.as_str().to_string(), why));
            }
        }
    }
    out
}

pub(super) fn shape(record: &Record) -> Vec<Finding> {
    let mut out = Vec::new();
    let withdrawn: BTreeSet<&str> = of_kind(record, "requirement")
        .into_iter()
        .filter(|r| bare(r.value("status")) == "withdrawn")
        .map(|r| bare(r.id()))
        .collect();
    let mut archives = BTreeSet::new();
    for doc in &record.docs {
        // A section the record retired is reported wherever it is still
        // carried, outside fenced code, where it is an example (REQ-3652).
        if doc.kind.is_some() && !doc.is_index {
            for (i, (_, _, _, heading)) in outline(&doc.text).into_iter().enumerate() {
                if let Some((name, why)) = heading.and_then(|h| retired_section(&record.layout, h))
                {
                    out.push(Finding::at(
                        doc,
                        Some(i + 1),
                        format!("carries the section {name}, which is retired: {why}"),
                    ));
                }
            }
        }
        // A directory named for age holds material nobody reads, which neither
        // freezes nor discards it (REQ-0555).
        if let Some((dir, _)) = doc.relative.rsplit_once('/')
            && dir
                .split('/')
                .any(|part| part.to_lowercase().contains("archive"))
            && !record
                .layout
                .kinds
                .iter()
                .any(|k| k.archived && k.dir.as_deref() == Some(dir))
            && archives.insert(dir.to_string())
        {
            out.push(Finding::at(doc, None, format!("sits in {dir}, a directory named for an archive; freeze the record or discard it with a reason")));
        }
        let living = doc
            .kind
            .is_some_and(|k| record.layout.kinds[k].statuses.iter().any(|s| s == "live"));
        if living && !doc.is_index {
            let mut aside = false;
            for (i, text) in doc.text.lines().enumerate().skip(body_start(doc)) {
                if let Some(heading) = text.strip_prefix("## ") {
                    aside = heading.trim_start().starts_with("Withdrawn");
                    continue;
                }
                if aside {
                    continue;
                }
                for found in record
                    .ids
                    .find_iter(text)
                    .filter(|m| withdrawn.contains(m.as_str()))
                {
                    out.push(Finding::at(
                        doc,
                        Some(i + 1),
                        format!(
                            "cites {}, which is withdrawn, outside a Withdrawn section",
                            found.as_str()
                        ),
                    ));
                }
            }
        }
    }
    for doc in &record.docs {
        let Some(kind) = doc.kind.map(|k| &record.layout.kinds[k]) else {
            continue;
        };
        // An orientation README makes no record claims of its own.
        if doc.is_index {
            continue;
        }
        let headings: Vec<&str> = doc
            .text
            .lines()
            .filter(|l| l.starts_with("##"))
            .map(|l| l.trim_start_matches('#'))
            .filter(|l| l.starts_with(' '))
            .map(str::trim)
            .collect();
        let names = |heading: &str, section: &str| {
            heading
                .strip_prefix(section)
                .is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric()))
        };
        let drafted = if is_draft(doc) {
            kind.draft_sections.as_slice()
        } else {
            &[]
        };
        for section in kind.sections.iter().chain(drafted) {
            if !headings.iter().any(|h| names(h, section)) {
                let scope = if drafted.contains(section) {
                    "a draft "
                } else {
                    "a "
                };
                out.push(Finding::at(
                    doc,
                    None,
                    format!(
                        "has no {section} section, which {scope}{} carries",
                        kind.name
                    ),
                ));
            }
        }
        if let (Some(first), Some(opening)) = (&kind.first_section, headings.first())
            && !names(opening, first)
        {
            out.push(Finding::at(
                doc,
                None,
                format!(
                    "opens with {opening}, where a {} opens with {first}",
                    kind.name
                ),
            ));
        }
    }
    out
}

/// The named rules a section or a field can't express (ADR-1140).
pub(super) fn rules(record: &Record) -> Vec<Finding> {
    static DATE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\d{4}-\d{2}-\d{2}").expect("date pattern"));
    static REQUIREMENT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bREQ-\d{4}\b").expect("requirement pattern"));
    // RES-0254: two keywords can't be cited by one check, "such a record" breaks
    // when its neighbour moves, and "No X MUST Y" negates a requirement.
    static KEYWORD: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:MUST|SHALL|SHOULD|MAY)(?: NOT)?\b").expect("keyword pattern")
    });
    static NEIGHBOUR: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:such an? \w+|the (?:above|previous|preceding|following) \w+|that (?:command|record|artifact|check|step|file|document|unit|requirement))\b").expect("neighbour pattern")
    });
    static NEGATED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bNo\b[^.]*?\bMUST\b(?: NOT)?").expect("negation pattern"));
    static NUMBERED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\d+\. ").expect("step pattern"));
    static DATED: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\d{4}-\d{2}-\d{2}|\b(?:January|February|March|April|May|June|July|August|September|October|November|December) \d{4}\b|\bQ[1-4] \d{4}\b").expect("date pattern")
    });
    static SENTENCES: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[^.!?]*(?:[.!?]+(?:\s|$)|$)").expect("sentence pattern"));
    static STRUCK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"~~[^~\s][^~]*~~").expect("struck pattern"));
    static INLINE_CODE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"`[^`]*`").expect("code span pattern"));
    let (
        date,
        requirement,
        keyword,
        neighbour,
        negated,
        numbered,
        dated,
        sentences,
        struck,
        inline_code,
    ) = (
        &*DATE,
        &*REQUIREMENT,
        &*KEYWORD,
        &*NEIGHBOUR,
        &*NEGATED,
        &*NUMBERED,
        &*DATED,
        &*SENTENCES,
        &*STRUCK,
        &*INLINE_CODE,
    );
    let known = known(record);
    let mut out = Vec::new();
    for doc in &record.docs {
        let Some(kind) = doc.kind.map(|k| &record.layout.kinds[k]) else {
            continue;
        };
        if doc.is_index {
            continue;
        }
        let drafted = if is_draft(doc) {
            kind.draft_rules.as_slice()
        } else {
            &[]
        };
        for rule in kind.rules.iter().chain(drafted) {
            match rule.as_str() {
                "sources-dated" => {
                    for (line, text) in section_lines(doc, "Sources") {
                        if text.starts_with("- ") && !date.is_match(text) {
                            out.push(Finding::at(
                                doc,
                                Some(line),
                                "names a source without the date it was read".into(),
                            ));
                        }
                    }
                }
                "cites-no-requirement" => {
                    let masked = without_fences(&doc.text);
                    for (i, text) in masked.lines().enumerate().skip(body_start(doc)) {
                        for found in requirement.find_iter(text) {
                            out.push(Finding::at(
                                doc,
                                Some(i + 1),
                                format!(
                                    "cites {}, and research cites no requirement",
                                    found.as_str()
                                ),
                            ));
                        }
                    }
                }
                "verification-kind" => {
                    // One of the four kinds of check, which `status` counts to report
                    // how much of the set rests on judgement (ADR-1510).
                    const KINDS: [&str; 4] = ["static", "behavioural", "evaluation", "judgement"];
                    if let Some(field) = doc.field("verification") {
                        let kind = bare(&field.value);
                        if !KINDS.contains(&kind) {
                            out.push(Finding::at(doc, Some(field.line), format!("verification {kind} is not one of static, behavioural, evaluation and judgement")));
                        }
                    }
                }
                // A requirement rests on a research record, a specification or
                // a person's instruction (ADR-4950).
                "names-ground" => {
                    let empty = |key: &str| {
                        bare(doc.value(key))
                            .trim_matches(|c: char| c == '[' || c == ']' || c.is_whitespace())
                            .is_empty()
                    };
                    if empty("elaborates") && empty("imposed") {
                        out.push(Finding::at(
                            doc,
                            None,
                            "names no ground: elaborates a research record or a specification, or imposed by a person's instruction".into(),
                        ));
                    }
                }
                // A requirement that replaces others names each, and each is gone.
                "replaced-gone" => {
                    if let Some(field) = doc.field("replaces") {
                        for found in record.ids.find_iter(&field.value) {
                            if known.contains_key(found.as_str()) {
                                out.push(Finding::at(
                                    doc,
                                    Some(field.line),
                                    format!(
                                        "replaces {}, which is still in the record",
                                        found.as_str()
                                    ),
                                ));
                            }
                        }
                    }
                }
                "mapping-complete" => out.extend(mapping_findings(record, doc, &known)),
                "judgement-verifier" => {
                    if let Some(field) = doc.field("verification")
                        && bare(&field.value) == "judgement"
                        && doc.field("verifier").is_none()
                    {
                        out.push(Finding::at(
                            doc,
                            Some(field.line),
                            "is verified by judgement and names no verifier: agent or person"
                                .into(),
                        ));
                    }
                }
                "concerns-framed" => {
                    if kind.optional_fields.iter().any(|f| f == "concerns")
                        && matches!(bare(doc.value("status")), "draft" | "approved" | "done")
                        && let Some(field) = doc.field("concerns")
                    {
                        let framed = framing_headings(record);
                        for concern in listed(&field.value) {
                            let wanted = words_of(&concern);
                            if !framed.iter().any(|heading| contains_run(heading, &wanted)) {
                                out.push(Finding::at(
                                    doc,
                                    Some(field.line),
                                    format!(
                                        "names the concern {concern}, which no specification section heading names (REQ-2254)"
                                    ),
                                ));
                            }
                        }
                    }
                }
                "alternatives-why-lost" => {
                    let header = section_lines(doc, "Alternatives")
                        .into_iter()
                        .find(|(_, text)| text.trim_start().starts_with('|'));
                    let says = header.is_some_and(|(_, text)| text.to_lowercase().contains("lost"));
                    if !says {
                        out.push(Finding::at(
                            doc,
                            header.map(|(line, _)| line),
                            "has no column saying why each alternative lost".into(),
                        ));
                    }
                }
                "one-obligation" | "stands-alone" | "no-negated-requirement" => {
                    let Some((line, text)) = statement(doc) else {
                        continue;
                    };
                    let (pattern, message) = match rule.as_str() {
                        "one-obligation" => (
                            &keyword,
                            "carries more than one keyword, where a requirement carries one obligation",
                        ),
                        "stands-alone" => (&neighbour, "leans on a neighbour"),
                        _ => (
                            &negated,
                            "negates a requirement with \"No ... MUST\", where a prohibition is MUST NOT",
                        ),
                    };
                    let hits: Vec<&str> = pattern.find_iter(&text).map(|m| m.as_str()).collect();
                    let found = if rule == "one-obligation" {
                        hits.len() > 1
                    } else {
                        !hits.is_empty()
                    };
                    if found {
                        let shown = if rule == "one-obligation" {
                            hits.join(", ")
                        } else {
                            hits[0].to_string()
                        };
                        out.push(Finding::at(doc, Some(line), format!("{message}: {shown}")));
                    }
                }
                "adoption-in-steps" => {
                    let lines = section_lines(doc, "Adoption");
                    if !lines.is_empty() && !lines.iter().any(|(_, l)| numbered.is_match(l)) {
                        out.push(Finding::at(doc, lines.first().map(|(n, _)| n - 1), "has an Adoption section with no numbered steps, where adoption is a sequence each leaving the repository working".into()));
                    }
                }
                "enters-after-triage" => {
                    // A draft defect whose triage is written names the step it enters at.
                    let triaged = section_lines(doc, "Triage")
                        .iter()
                        .any(|(_, l)| !l.trim().is_empty());
                    if triaged && bare(doc.value("enters")).is_empty() {
                        out.push(Finding::at(
                            doc,
                            None,
                            "has a Triage section and no enters: naming the step it enters at"
                                .into(),
                        ));
                    }
                }
                "enters-fits" => {
                    let enters = bare(doc.value("enters"));
                    let line = doc.field("enters").map(|f| f.line);
                    // A defect approved while cover was a step keeps the step it
                    // was triaged to (ADR-2300); a draft names a step in force.
                    let retired = RETIRED_STEPS.contains(&enters);
                    if !enters.is_empty()
                        && !STEPS.contains(&enters)
                        && !(retired && !is_draft(doc))
                    {
                        out.push(Finding::at(
                            doc,
                            line,
                            format!(
                                "enters {enters}, which is not a step; the steps are {}",
                                STEPS.join(", ")
                            ),
                        ));
                    }
                    if matches!(enters, "cover" | "implement" | "design")
                        && bare(doc.value("violates")).is_empty()
                    {
                        out.push(Finding::at(doc, line, format!("enters {enters} and names no requirement it violates, where a defect no requirement covers enters at requirements or research")));
                    }
                    if !enters.is_empty()
                        && !section_lines(doc, "Reproduction")
                            .iter()
                            .any(|(_, l)| !l.trim().is_empty())
                    {
                        out.push(Finding::at(doc, line, "is triaged with an empty Reproduction, where a defect is reproduced before it is triaged".into()));
                    }
                }
                "rejected-says-why" => {
                    if bare(doc.value("status")) == "rejected"
                        && !section_lines(doc, "Triage")
                            .iter()
                            .any(|(_, l)| !l.trim().is_empty())
                    {
                        out.push(Finding::at(doc, None, "is rejected as no defect with an empty Triage, where the reasoning is recorded".into()));
                    }
                }
                "closed-names-check" => {
                    if bare(doc.value("status")) == "done"
                        && !section_lines(doc, "Closed by")
                            .iter()
                            .any(|(_, l)| !l.trim().is_empty())
                    {
                        out.push(Finding::at(doc, None, "is done with an empty Closed by, where it names the check that stays as a regression check".into()));
                    }
                }
                "plan-where-work" => {
                    if matches!(bare(doc.value("status")), "draft" | "approved")
                        && !requirements_in(record, doc.value("addresses")).is_empty()
                        && !has_plan(doc)
                    {
                        out.push(Finding::at(
                            doc,
                            None,
                            "addresses work and carries no ## Plan (REQ-3672)".into(),
                        ));
                    }
                }
                "plan-where-implement" => {
                    if bare(doc.value("enters")) == "implement" && !has_plan(doc) {
                        out.push(Finding::at(
                            doc,
                            doc.field("enters").map(|f| f.line),
                            "enters at implement and carries no ## Plan (REQ-3674)".into(),
                        ));
                    }
                }
                "prompted-by-defect" => {
                    for id in doc
                        .value("prompted-by")
                        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                        .filter(|w| !w.is_empty())
                    {
                        if !known
                            .get(id)
                            .is_some_and(|d| matches!(kind_of(record, d), "defect" | "task"))
                        {
                            out.push(Finding::at(
                                doc,
                                doc.field("prompted-by").map(|f| f.line),
                                format!("is prompted by {id}, which is not a defect or a task"),
                            ));
                        }
                    }
                }
                "addresses-or-postpones" => {
                    let named = requirements_in(record, doc.value("addresses")).len()
                        + requirements_in(record, doc.value("postpones")).len();
                    if named == 0 {
                        out.push(Finding::at(doc, doc.field("addresses").map(|f| f.line), "addresses no requirement and postpones none, where a decision does one or both".into()));
                    }
                }
                "title-states-claim" => {
                    let line = doc
                        .text
                        .lines()
                        .position(|l| l.starts_with("# "))
                        .map(|i| i + 1);
                    let heading = title(doc);
                    let words = heading.split_whitespace().count();
                    if date.is_match(&heading) {
                        out.push(Finding::at(doc, line, "has a title carrying a date, where an insight's title states its claim".into()));
                    } else if words < 4 {
                        out.push(Finding::at(doc, line, format!("has a title of {}, where an insight's title states its claim in at least four", count(words, "word"))));
                    }
                }
                "evidence-measured" => {
                    let lines = section_lines(doc, "Evidence");
                    let measured = lines.iter().any(|(_, l)| {
                        l.chars().any(|c| c.is_ascii_digit()) || l.trim_start().starts_with("```")
                    });
                    if !lines.is_empty() && !measured {
                        out.push(Finding::at(
                            doc,
                            lines.first().map(|(n, _)| n - 1),
                            "has evidence with no number, measurement or reproducible block".into(),
                        ));
                    }
                }
                "ends-with-pattern" => {
                    let last = doc
                        .text
                        .lines()
                        .enumerate()
                        .filter(|(_, l)| l.starts_with("## "))
                        .last();
                    if let Some((i, heading)) =
                        last.filter(|(_, l)| l.trim_end() != "## The pattern")
                    {
                        out.push(Finding::at(
                            doc,
                            Some(i + 1),
                            format!(
                                "ends with {}, where an insight ends with The pattern",
                                heading.trim_start_matches("## ").trim()
                            ),
                        ));
                    }
                }
                "vision-no-date" | "vision-no-obligation" | "vision-length" => {
                    let masked = without_fences(&doc.text);
                    let start: usize = masked
                        .split_inclusive('\n')
                        .take(body_start(doc))
                        .map(str::len)
                        .sum();
                    let body = &masked[start..];
                    match rule.as_str() {
                        "vision-no-date" => {
                            for (i, text) in masked.lines().enumerate().skip(body_start(doc)) {
                                for found in dated.find_iter(text) {
                                    out.push(Finding::at(
                                        doc,
                                        Some(i + 1),
                                        format!(
                                            "carries the date {}, and a vision carries no dates",
                                            found.as_str()
                                        ),
                                    ));
                                }
                            }
                        }
                        "vision-no-obligation" => {
                            for sentence in sentences.find_iter(body) {
                                let said = sentence.as_str();
                                if let (Some(id), true) =
                                    (requirement.find(said), keyword.is_match(said))
                                {
                                    out.push(Finding::at(
                                        doc,
                                        Some(line_of(&masked, start + sentence.start())),
                                        format!("states {} as an obligation, and a vision restates no requirement", id.as_str()),
                                    ));
                                }
                            }
                        }
                        _ => {
                            let words = body.split_whitespace().count();
                            if words > VISION_WORDS {
                                out.push(Finding::at(
                                    doc,
                                    None,
                                    format!("runs to {words} words, over the {VISION_WORDS} a vision runs to"),
                                ));
                            }
                        }
                    }
                }
                "spec-no-history" => {
                    let masked = without_fences(&doc.text);
                    for (i, text) in masked.lines().enumerate().skip(body_start(doc)) {
                        // A phrase quoted in code is a mention and no use.
                        let text = &inline_code.replace_all(text, "");
                        if struck.is_match(text) {
                            out.push(Finding::at(
                                doc,
                                Some(i + 1),
                                "carries struck text, and a specification states only what the system does now".into(),
                            ));
                        }
                        if text.starts_with('#')
                            && let Some(heading) = text.trim_start_matches('#').strip_prefix(' ')
                        {
                            let heading = heading.trim();
                            let lower = heading.to_lowercase();
                            if lower.starts_with("withdrawn") || lower.contains("tombstone") {
                                out.push(Finding::at(
                                    doc,
                                    Some(i + 1),
                                    format!("carries the heading {heading}, and a specification carries no history"),
                                ));
                            }
                        }
                        let lower = text.to_lowercase();
                        for phrase in &record.layout.history_phrases {
                            if has_word(&lower, &phrase.to_lowercase()) {
                                out.push(Finding::at(
                                    doc,
                                    Some(i + 1),
                                    format!(
                                        "says \"{phrase}\", and a specification carries no history"
                                    ),
                                ));
                            }
                        }
                    }
                }
                "withdrawn-names-record" => {
                    if bare(doc.value("status")) == "withdrawn" {
                        let lines: Vec<&str> = doc.text.lines().collect();
                        let first = lines
                            .iter()
                            .position(|l| l.starts_with("# "))
                            .and_then(|h| {
                                (h + 1..lines.len()).find(|&i| !lines[i].trim().is_empty())
                            });
                        if !first.is_some_and(|i| record.ids.is_match(lines[i])) {
                            out.push(Finding::at(
                                doc,
                                first.map(|i| i + 1),
                                "is withdrawn and its first line names no record that withdrew it"
                                    .into(),
                            ));
                        }
                    }
                }
                "tests-exist" => {
                    let Some(field) = doc.field("tests") else {
                        continue;
                    };
                    if bare(doc.value("verification")) == "judgement" {
                        out.push(Finding::at(
                            doc,
                            Some(field.line),
                            "names tests on a requirement whose verification is judgement; judgement requirements are verified by review, not automated tests".into(),
                        ));
                        continue;
                    }
                    let entries = match parse_test_entries(&field.value) {
                        Ok(entries) => entries,
                        Err(reason) => {
                            out.push(Finding::at(doc, Some(field.line), reason));
                            continue;
                        }
                    };
                    if entries.is_empty() {
                        out.push(Finding::at(
                            doc,
                            Some(field.line),
                            "carries an empty tests list; omit tests when no automated check is linked".into(),
                        ));
                        continue;
                    }
                    let Ok(repo_canon) = record.repository.canonicalize() else {
                        out.push(Finding::at(
                            doc,
                            Some(field.line),
                            "could not resolve the repository root while verifying tests".into(),
                        ));
                        continue;
                    };
                    for entry in entries {
                        let (raw_path, symbol) = match entry.split_once('#') {
                            Some((p, s)) => (p, Some(s)),
                            None => (entry.as_str(), None),
                        };
                        let has_drive = raw_path.len() >= 2 && raw_path.as_bytes()[1] == b':';
                        let rel = Path::new(raw_path);
                        let has_normal = rel
                            .components()
                            .any(|c| matches!(c, std::path::Component::Normal(_)));
                        let bad_rel = raw_path.is_empty()
                            || raw_path.contains('\\')
                            || has_drive
                            || raw_path.starts_with('/')
                            || raw_path.split('/').any(|s| s == ".")
                            || rel.is_absolute()
                            || !has_normal
                            || rel.components().any(|c| {
                                matches!(
                                    c,
                                    std::path::Component::CurDir
                                        | std::path::Component::ParentDir
                                        | std::path::Component::RootDir
                                        | std::path::Component::Prefix(_)
                                )
                            });
                        if bad_rel {
                            out.push(Finding::at(
                                doc,
                                Some(field.line),
                                format!(
                                    "tests entry `{entry}` must be a repository-relative path without `.`, `..` or a leading `/`"
                                ),
                            ));
                            continue;
                        }
                        let full = record.repository.join(rel);
                        if !full.exists() {
                            out.push(Finding::at(
                                doc,
                                Some(field.line),
                                format!(
                                    "tests names `{raw_path}`, which does not exist in the repository"
                                ),
                            ));
                            continue;
                        }
                        let Ok(canon) = full.canonicalize() else {
                            out.push(Finding::at(
                                doc,
                                Some(field.line),
                                format!("tests entry `{entry}` could not be resolved"),
                            ));
                            continue;
                        };
                        if !canon.starts_with(&repo_canon) {
                            out.push(Finding::at(
                                doc,
                                Some(field.line),
                                format!("tests entry `{entry}` escapes the repository root"),
                            ));
                            continue;
                        }
                        if let Some(sym) = symbol {
                            if sym.trim().is_empty() || sym.contains('#') {
                                out.push(Finding::at(
                                    doc,
                                    Some(field.line),
                                    format!(
                                        "tests entry `{entry}` has an invalid test name after `#`"
                                    ),
                                ));
                                continue;
                            }
                            if !canon.is_file() {
                                out.push(Finding::at(
                                    doc,
                                    Some(field.line),
                                    format!(
                                        "tests names `{entry}`, where `{raw_path}` is not a file"
                                    ),
                                ));
                                continue;
                            }
                            match std::fs::read_to_string(&canon) {
                                Ok(content) => {
                                    if !content.contains(sym) {
                                        out.push(Finding::at(
                                            doc,
                                            Some(field.line),
                                            format!(
                                                "tests names `{entry}`, and `{sym}` was not found in `{raw_path}`"
                                            ),
                                        ));
                                    }
                                }
                                Err(err) if err.kind() == std::io::ErrorKind::InvalidData => {
                                    out.push(Finding::at(
                                        doc,
                                        Some(field.line),
                                        format!(
                                            "tests names `{entry}`, and `{raw_path}` could not be read as UTF-8"
                                        ),
                                    ));
                                }
                                Err(err) => {
                                    out.push(Finding::at(
                                        doc,
                                        Some(field.line),
                                        format!(
                                            "tests names `{entry}`, and `{raw_path}` could not be read: {err}"
                                        ),
                                    ));
                                }
                            }
                        }
                    }
                }
                unknown => out.push(Finding::at(
                    doc,
                    None,
                    format!("the layout names a rule, {unknown}, this program doesn't know"),
                )),
            }
        }
    }
    out
}
