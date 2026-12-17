// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Read-only record query commands: status, template, show, brief, index, new, count, find (ADR-5020, REQ-5206).

#![cfg_attr(not(feature = "record"), allow(dead_code))]
#[allow(unused_imports)]
use super::*;

/// Each requirement an approved decision postpones and no record has taken up,
/// with the condition that would end the postponement, which is the first
/// line of the decision's What would reverse it (REQ-3622).
pub(super) fn postponements(record: &Record, known: &BTreeMap<String, &Doc>) -> Vec<String> {
    let mut out = Vec::new();
    let mut decisions: Vec<&Doc> = of_kind(record, "decision")
        .into_iter()
        .filter(|d| approved(d))
        .collect();
    decisions.sort_by_key(|d| bare(d.id()).to_string());
    let item = Regex::new(r"^(?:[-*+]|\d+\.) +").expect("list item pattern");
    for decision in decisions {
        // The first paragraph or bullet, joined across its wrapped lines.
        let mut words: Vec<&str> = Vec::new();
        for (_, line) in section_lines(decision, "What would reverse it") {
            let line = line.trim();
            let starts = line.is_empty() || item.is_match(line) || line.starts_with('#');
            if starts && !words.is_empty() {
                break;
            }
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            words.push(item.find(line).map_or(line, |m| &line[m.end()..]));
        }
        let condition = if words.is_empty() {
            "no condition stated".to_string()
        } else {
            words.join(" ")
        };
        for requirement in requirements_in(record, decision.value("postpones")) {
            let still = known.get(requirement.as_str()).is_some_and(|r| approved(r))
                && requirement_state(
                    &closing_records(record, &requirement),
                    Some(bare(decision.id())),
                    &violated_by(record, &requirement),
                ) == "postponed";
            if still {
                out.push(format!(
                    "{requirement} by {}, until: {condition}",
                    bare(decision.id())
                ));
            }
        }
    }
    out
}

pub(super) fn status(rest: &[String]) -> u8 {
    let (waiting_only, brief, agy_hook) = match rest {
        [] => (false, false, false),
        [flag] if flag == "--waiting" => (true, false, false),
        [a, b]
            if (a == "--waiting" && b == "--agy-hook")
                || (a == "--agy-hook" && b == "--waiting") =>
        {
            (true, false, true)
        }
        [flag] if flag == "--brief" => (false, true, false),
        _ => {
            eprintln!("usage: paw status [--waiting [--agy-hook] | --brief]");
            return USAGE;
        }
    };
    if waiting_only {
        // Run at the start of every session, so it says nothing unless
        // something waits: a repository with no record pays nothing.
        let repository = if agy_hook {
            let event = crate::hook::read_event();
            let dir = crate::hook::cwd(&event);
            profile::repository_root_from(&dir)
        } else {
            profile::repository_root()
        };
        let (Ok(layout), Ok(root)) = (load_layout(), record_root(&repository)) else {
            if agy_hook {
                println!("{{}}");
            }
            return CLEAN;
        };
        if !root.is_dir() {
            if agy_hook {
                println!("{{}}");
            }
            return CLEAN;
        }
        let record = read_record(layout, &repository, &root);
        let known = known(&record);
        let drafts: Vec<&&Doc> = known
            .values()
            .filter(|doc| bare(doc.value("status")) == "draft")
            .collect();
        if !drafts.is_empty() {
            let mut lines = vec!["Waiting for approval in this repository's record:".to_string()];
            for doc in &drafts {
                let kind = kind_of(&record, doc);
                lines.push(format!(
                    "  {} {kind}, at {}: {}",
                    bare(doc.id()),
                    gate_of(kind),
                    title(doc)
                ));
            }
            if agy_hook {
                crate::hook::agy_inject_system_message(&lines.join("\n"));
            } else {
                for line in &lines {
                    say!("{line}");
                }
            }
        } else if agy_hook {
            println!("{{}}");
        }
        return CLEAN;
    }
    let (record, _repository, root) = match open_record("status") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    if !under_version_control(&root) {
        say!(
            "The record is local to this machine: {} is under no version control.",
            root.display()
        );
        say!();
    }
    let known = known(&record);
    let drafts: Vec<&&Doc> = known
        .values()
        .filter(|doc| bare(doc.value("status")) == "draft")
        .collect();
    say!("Waiting for approval");
    if drafts.is_empty() {
        say!("  nothing");
    }
    for doc in &drafts {
        let kind = kind_of(&record, doc);
        say!(
            "  {} {kind}, draft at {}: {}",
            bare(doc.id()),
            gate_of(kind),
            title(doc)
        );
    }
    // A section that reads a kind out of use or sourced elsewhere says so
    // in place of a count that would read as complete (REQ-5708).
    let mut unavailable = false;
    let mut blocked = |kinds: &[&str]| match unavailable_for(&record, kinds) {
        Some(why) => {
            say!("  unavailable: {why}");
            unavailable = true;
            true
        }
        None => false,
    };
    say!();
    say!("Decisions");
    let decisions_blocked = blocked(&["decision"]);
    let mut decisions: Vec<&Doc> = of_kind(&record, "decision")
        .into_iter()
        .filter(|d| approved(d))
        .collect();
    decisions.sort_by_key(|d| bare(d.id()).to_string());
    if decisions.is_empty() && !decisions_blocked {
        say!("  none approved");
    }
    let mut closed = 0;
    for decision in decisions {
        let place = position(&record, decision);
        if brief && place.starts_with("closed:") {
            closed += 1;
            continue;
        }
        say!("  {} {}", bare(decision.id()), title(decision));
        say!("    {place}");
    }
    if brief && closed > 0 {
        say!("  {closed} closed, listed by `paw status`");
    }
    say!();
    say!("Defects");
    let defects_blocked = blocked(&["defect"]);
    let open: Vec<&Doc> = of_kind(&record, "defect")
        .into_iter()
        .filter(|d| bare(d.value("status")) == "approved")
        .collect();
    if open.is_empty() && !defects_blocked {
        say!("  none open");
    }
    for defect in open {
        let id = bare(defect.id());
        say!("  {id} {}", title(defect));
        match bare(defect.value("enters")) {
            "implement" | "" if has_plan(defect) => say!("    next: implement {id}"),
            "implement" | "" => say!("    waiting: {id} carries no plan"),
            step => say!("    enters at {step}"),
        }
    }
    say!();
    say!("Requirements");
    let states = [
        "closed",
        "in a decision not yet done",
        "reopened by a defect",
        "postponed",
        "not built yet",
        "named by no decision",
    ];
    let mut tally = [0usize; 6];
    let in_force: Vec<&Doc> = of_kind(&record, "requirement")
        .into_iter()
        .filter(|r| approved(r))
        .collect();
    for requirement in &in_force {
        let id = bare(requirement.id());
        let state = state_of(&record, id);
        tally[states.iter().position(|s| *s == state).unwrap_or(5)] += 1;
    }
    let parts: Vec<String> = states
        .iter()
        .zip(tally)
        .map(|(s, n)| format!("{n} {s}"))
        .collect();
    if blocked(&["requirement", "decision", "specification", "defect"]) {
    } else if in_force.is_empty() {
        say!("  none in force, so coverage is zero, not complete");
    } else {
        say!("  {} in force: {}", in_force.len(), parts.join(", "));
        verification_share(&in_force);
        let closed_mechanical: Vec<&&Doc> = in_force
            .iter()
            .filter(|r| {
                bare(r.value("verification")) != "judgement"
                    && state_of(&record, bare(r.id())) == "closed"
            })
            .collect();
        if !closed_mechanical.is_empty() {
            let linked = closed_mechanical
                .iter()
                .filter(|r| test_links(r).is_some_and(|t| !t.is_empty()))
                .count();
            let without = closed_mechanical.len() - linked;
            say!(
                "  tests linked: {linked} of {} closed requirements ({without} without linked tests)",
                closed_mechanical.len()
            );
        }
    }
    say!();
    say!("Postponed");
    let postponements = postponements(&record, &known);
    if blocked(&["requirement", "decision"]) {
    } else if postponements.is_empty() {
        say!("  nothing");
    } else if brief {
        // One requirement can be postponed by two decisions, so count each once.
        let count = postponements
            .iter()
            .filter_map(|line| line.split_whitespace().next())
            .collect::<BTreeSet<_>>()
            .len();
        let noun = if count == 1 {
            "requirement"
        } else {
            "requirements"
        };
        say!("  {count} {noun}, listed by `paw status`");
    } else {
        for line in postponements {
            say!("  {line}");
        }
    }
    say!();
    say!("Only a new record can fix");
    let fixes = frozen_findings(&record, &known);
    if fixes.is_empty() {
        say!("  nothing");
    }
    for line in fixes {
        // A frozen finding's line lists every citation, which only the full
        // status needs: the brief one keeps what comes before the list.
        match line.split_once(": ") {
            Some((head, _)) if brief => say!("  {head}, listed by `paw status`"),
            _ => say!("  {line}"),
        }
    }
    if unavailable { UNCHECKED } else { CLEAN }
}

/// How the requirements in force are verified, and the share resting on
/// evaluation or judgement rather than a mechanical check (REQ-0161).
pub(super) fn verification_share(in_force: &[&Doc]) {
    let kinds = ["static", "behavioural", "evaluation", "judgement"];
    let mut tally = [0usize; 4];
    let (mut agent, mut person, mut unstated) = (0, 0, 0);
    for requirement in in_force {
        let verification = bare(requirement.value("verification"));
        match kinds.iter().position(|k| *k == verification) {
            Some(i) => tally[i] += 1,
            None => unstated += 1,
        }
        if verification == "judgement" {
            match bare(requirement.value("verifier")) {
                "agent" => agent += 1,
                "person" => person += 1,
                _ => {}
            }
        }
    }
    let mut parts: Vec<String> = kinds
        .iter()
        .zip(tally)
        .map(|(k, n)| format!("{n} {k}"))
        .collect();
    if unstated > 0 {
        parts.push(format!("{unstated} unstated"));
    }
    // Requirements approved before a judgement had to name its verifier name none.
    let unnamed = tally[3] - agent - person;
    let named = if unnamed > 0 {
        format!(", {unnamed} naming none")
    } else {
        String::new()
    };
    say!(
        "  by verification: {} ({agent} by an agent, {person} by a person{named})",
        parts.join(", ")
    );
    say!(
        "  {} of {} rest on evaluation or judgement, not on a mechanical check",
        tally[2] + tally[3],
        in_force.len()
    );
}

/// What `check` leaves to `status` because the artifact is approved and
/// frozen: a rejected provider under it, a citation of a target revised or
/// retired since, and an artifact nothing connects (REQ-0143, ADR-1470).
pub(super) fn frozen_findings(record: &Record, known: &BTreeMap<String, &Doc>) -> Vec<String> {
    let mut out = Vec::new();
    let mut under_rejected: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut suspected = Vec::new();
    let mut cited = BTreeSet::new();
    let mut citing = BTreeSet::new();
    for doc in known.values() {
        for key in &record.layout.relations {
            if let Some(field) = doc.field(key) {
                for found in record
                    .ids
                    .find_iter(&field.value)
                    .filter(|m| known.contains_key(m.as_str()))
                {
                    cited.insert(found.as_str().to_string());
                    citing.insert(bare(doc.id()).to_string());
                }
            }
        }
        if !approved(doc) {
            continue;
        }
        for (path, provider) in providers(record, known, doc) {
            if bare(provider.value("status")) == "rejected" {
                under_rejected
                    .entry(path.last().cloned().unwrap_or_default())
                    .or_default()
                    .insert(bare(doc.id()).to_string());
            }
        }
        for (field, id, _) in suspects(record, known, doc) {
            suspected.push(format!("{} {} {id}", bare(doc.id()), field.key));
        }
    }
    for (provider, under) in under_rejected {
        let noun = if under.len() == 1 {
            "artifact"
        } else {
            "artifacts"
        };
        out.push(format!(
            "{provider}, rejected, under {} approved {noun}: {}",
            under.len(),
            under.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    if !suspected.is_empty() {
        let noun = if suspected.len() == 1 {
            "citation"
        } else {
            "citations"
        };
        out.push(format!(
            "{} suspect {noun} in approved artifacts: {}",
            suspected.len(),
            suspected.join(", ")
        ));
    }
    let alone: Vec<&str> = known
        .iter()
        .filter(|(id, doc)| {
            matches!(bare(doc.value("status")), "approved" | "live")
                && !cited.contains(*id)
                && !citing.contains(*id)
        })
        .map(|(id, _)| id.as_str())
        .collect();
    if !alone.is_empty() {
        out.push(format!(
            "unconnected, citing nothing and cited by nothing: {}",
            alone.join(", ")
        ));
    }
    out
}

pub(super) fn template(rest: &[String]) -> u8 {
    let [kind] = rest else {
        eprintln!(
            "usage: paw template <kind>, where a kind is one of {}",
            TEMPLATES.join(", ")
        );
        return USAGE;
    };
    if !TEMPLATES.contains(&kind.as_str()) {
        eprintln!(
            "paw template: no kind is named {kind}; the kinds are {}",
            TEMPLATES.join(", ")
        );
        return USAGE;
    }
    // The profile is configuration, and configuration the harness owns is TOML.
    let file = if kind == "profile" {
        "profile.toml".to_string()
    } else {
        format!("{kind}.md")
    };
    let repository = profile::repository_root();
    let own = repository.join(".meowpaw").join("templates").join(&file);
    if own.is_file() {
        say!("{}", own.display());
        return CLEAN;
    }
    let unit = match layout_path() {
        Ok(path) => path
            .parent()
            .and_then(Path::parent)
            // The launcher names the layout through `bin/..`, and the path a
            // person reads should name the unit directly.
            .map(|u| {
                u.canonicalize()
                    .unwrap_or(u.to_path_buf())
                    .join("templates")
                    .join(&file)
            }),
        Err(reason) => {
            say!("paw template: no template was found: {reason}");
            return UNCHECKED;
        }
    };
    match unit {
        Some(path) if path.is_file() => {
            say!("{}", path.display());
            CLEAN
        }
        Some(path) => {
            say!(
                "paw template: the unit has no template for {kind} at {}",
                path.display()
            );
            FOUND
        }
        None => {
            say!("paw template: no template was found for {kind}");
            UNCHECKED
        }
    }
}

pub(super) fn show(rest: &[String]) -> u8 {
    let [id] = rest else {
        eprintln!("usage: paw show <id>");
        return USAGE;
    };
    let (record, repository, _) = match open_record("show") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    let (lines, code) = show_lines(&record, &repository, id);
    for line in lines {
        say!("{line}");
    }
    code
}

/// What `paw show <id>` prints, one entry a line, and its exit status, so a
/// view shows the same text (SPC-1400).
pub(crate) fn show_lines(record: &Record, repository: &Path, id: &str) -> (Vec<String>, u8) {
    let mut lines: Vec<String> = Vec::new();
    macro_rules! out {
        () => {
            lines.push(String::new())
        };
        ($($t:tt)*) => {
            lines.push(format!($($t)*))
        };
    }
    let known = known(record);
    let mut unavailable = false;
    if let Some(kind) = kind_of_id(record, id)
        && let Some(why) = record.declaration.unavailable(kind)
    {
        out!("paw show: {id} is a {kind}, and {why}");
        return (lines, UNCHECKED);
    }
    let Some(doc) = known.get(id) else {
        // A deleted artifact resolves to its deletion (ADR-4950).
        if let Some((path, commit)) = deleted_at(repository, id) {
            out!(
                "paw show: {id} was deleted; git history holds it at {path}, before commit {commit}"
            );
            return (lines, CLEAN);
        }
        out!("paw show: {id} resolves to nothing in the record");
        return (lines, FOUND);
    };
    out!(
        "{id} {}, {}: {}",
        kind_of(record, doc),
        bare(doc.value("status")),
        doc.shown
    );
    let heading = title(doc);
    if heading != id {
        out!("{heading}");
    }
    let normalized_text = doc.text.replace("\r\n", "\n");
    let first = normalized_text
        .split("\n\n")
        .find(|p| !(p.starts_with("---") || p.trim_start().starts_with('#') || p.trim().is_empty()))
        .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
        .unwrap_or_default();
    if !first.is_empty() {
        out!("{first}");
    }
    out!();
    out!("Names");
    let mut named = false;
    for key in &record.layout.relations {
        if let Some(field) = doc.field(key) {
            let ids: Vec<String> = record
                .ids
                .find_iter(&field.value)
                .map(|m| {
                    let marked = known
                        .get(m.as_str())
                        .filter(|_| key != "supersedes")
                        .and_then(|target| suspect(record, doc, target));
                    match marked {
                        Some(why) if why.starts_with("revised") => {
                            format!("{} (suspect: {why}, after this record)", m.as_str())
                        }
                        Some(why) => format!("{} (suspect: {why})", m.as_str()),
                        None => m.as_str().to_string(),
                    }
                })
                .collect();
            if !ids.is_empty() {
                out!("  {key}: {}", ids.join(", "));
                named = true;
            }
        }
    }
    if !named {
        out!("  nothing");
    }
    if kind_of(record, doc) == "requirement" {
        out!();
        out!("State");
        match unavailable_for(record, &["decision", "specification", "defect"]) {
            Some(why) => {
                out!("  unavailable: {why}");
                unavailable = true;
            }
            None => {
                let records = closing_records(record, id);
                let by = postponed_by(record, id);
                let violated = violated_by(record, id);
                match (
                    requirement_state(&records, by.as_deref(), &violated),
                    stated(record, id),
                ) {
                    ("postponed", _) => out!("  postponed by {}", by.unwrap_or_default()),
                    ("reopened by a defect", _) => {
                        out!("  open, violated by {}", violated.join(", "))
                    }
                    ("closed", _) => out!("  closed"),
                    ("named by no decision", Stated::Built(spec)) => {
                        out!("  built, stated by {spec}")
                    }
                    ("named by no decision", Stated::Unbuilt(spec)) => {
                        out!("  open, not built yet in {spec}")
                    }
                    (state, _) => out!("  open, {state}"),
                }
                for (name, mark) in &records {
                    let done = if *mark == 'x' { "done" } else { "open" };
                    out!("  {name} {done}");
                }
            }
        }
        if let Some(tests) = test_links(doc)
            && !tests.is_empty()
        {
            out!();
            out!("Tests");
            for entry in tests {
                out!("  {entry}");
            }
        }
    }
    out!();
    out!("Cited by");
    let mut cited: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for other in &record.docs {
        if other.shown == doc.shown {
            continue;
        }
        let mut in_field = false;
        for key in &record.layout.relations {
            if let Some(field) = other.field(key)
                && record.ids.find_iter(&field.value).any(|m| m.as_str() == id)
            {
                let who = if bare(other.id()).is_empty() {
                    other.shown.clone()
                } else {
                    bare(other.id()).to_string()
                };
                cited.entry(key.clone()).or_default().insert(who);
                in_field = true;
            }
        }
        if !in_field && record.ids.find_iter(&other.text).any(|m| m.as_str() == id) {
            cited
                .entry("body".into())
                .or_default()
                .insert(other.shown.clone());
        }
    }
    if cited.is_empty() {
        out!("  nothing");
    }
    for key in record
        .layout
        .relations
        .iter()
        .map(String::as_str)
        .chain(std::iter::once("body"))
    {
        if let Some(who) = cited.get(key) {
            out!(
                "  {key}: {}",
                who.iter().cloned().collect::<Vec<_>>().join(", ")
            );
        }
    }
    (lines, if unavailable { UNCHECKED } else { CLEAN })
}

/// The agent a brief names where `--agent` names none: the platform's own
/// agent, which the implement step dispatches because no unit ships an
/// implementer (TSK-4945).
pub(super) const BRIEF_AGENT: &str = "general-purpose";

/// What a delegated agent reports, as ADR-1710 and ADR-2730 state it.
pub(super) const BRIEF_REPORT: &str =
    "Report on your first line `outcome:` and one of DONE, DONE_WITH_CONCERNS,
NEEDS_CONTEXT or BLOCKED. Below it, name the test that closes each planned
outcome, each stage you ran with its command and exit status, and each file
you changed. If a tool call is denied, end with `outcome: BLOCKED`, naming the
tool and what it was called on, and make no other call for it.

A pull request carrying this work names the record, RECORD, and the command
that prints this brief, `paw brief RECORD`, and names no agent, model or vendor.";

pub(super) fn brief(rest: &[String]) -> u8 {
    let (id, agent) = match rest {
        [id] => (id, BRIEF_AGENT),
        [id, flag, agent] if flag == "--agent" && !agent.is_empty() => (id, agent.as_str()),
        _ => {
            eprintln!("usage: paw brief <record> [--agent <unit>:<agent>]");
            return USAGE;
        }
    };
    let (record, _, _) = match open_record("brief") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    let known = known(&record);
    let Some(doc) = known.get(id.as_str()) else {
        say!("paw brief: {id} resolves to nothing in the record");
        return FOUND;
    };
    let kind = kind_of(&record, doc);
    if !matches!(kind, "decision" | "defect") {
        say!("paw brief: {id} is a {kind}, and only a decision or a defect has a brief");
        return FOUND;
    }
    say!("agent: {agent}");
    say!("record: {id}, a {kind}");
    say!();

    say!("# What to build");
    say!();
    quote(&format!("{id}, its title and opening: {}", doc.shown), &{
        let opening = under_title(doc, false);
        format!("{}\n\n{opening}", title(doc))
            .trim_end()
            .to_string()
    });
    if kind == "decision" {
        quote(&format!("{id}, Decision"), &section_text(doc, "Decision"));
    } else {
        quote(
            &format!("{id}, What it should do, and why"),
            &section_text(doc, "What it should do, and why"),
        );
    }
    quote(&format!("{id}, Plan"), &section_text(doc, "Plan"));

    say!("# Constraints");
    say!();
    let names = doc.value(if kind == "decision" {
        "addresses"
    } else {
        "violates"
    });
    let named: Vec<String> = record
        .ids
        .find_iter(names)
        .map(|m| m.as_str().to_string())
        .collect();
    for requirement in &named {
        match known.get(requirement.as_str()) {
            Some(cited) => quote(
                &format!("{requirement}: {}", cited.shown),
                &under_title(cited, true),
            ),
            None => say!("from {requirement}, which resolves to nothing in the record"),
        }
    }
    quote(
        &format!("{id}, How I will know it was realised"),
        &section_text(doc, "How I will know it was realised"),
    );
    quote(
        &format!("{id}, What this does not settle"),
        &section_text(doc, "What this does not settle"),
    );

    say!("# Interfaces");
    say!();
    for spec in of_kind(&record, "specification") {
        let stated: Vec<&str> = record
            .ids
            .find_iter(spec.value("states"))
            .map(|m| m.as_str())
            .filter(|r| named.iter().any(|c| c == r))
            .collect();
        if !stated.is_empty() {
            say!(
                "spec: {} states {}: {}",
                bare(spec.id()),
                stated.join(", "),
                spec.shown
            );
        }
    }
    say!();

    say!("# Report back");
    say!();
    quote(
        "the method, SPC-1090 \"Delegated work\"",
        &BRIEF_REPORT.replace("RECORD", id),
    );
    CLEAN
}

/// A kind by its name, its artifact word or its prefix, such as `decision`,
/// `adr` or `ADR`.
pub(super) fn kind_named(record: &Record, word: &str) -> Option<usize> {
    record.layout.kinds.iter().position(|k| {
        k.name == word
            || k.artifact == word
            || k.prefix
                .as_deref()
                .is_some_and(|p| p.eq_ignore_ascii_case(word))
    })
}

/// Whether `kind` has an on-demand index: non-archived and carrying a prefix
/// (ADR-5000, REQ-5418).
pub(super) fn indexable(kind: &Kind) -> bool {
    !kind.archived && kind.prefix.is_some()
}

/// What an artifact concluded, in one line: a requirement's statement, a
/// research record's summary, and otherwise its title.
pub(super) fn conclusion(record: &Record, doc: &Doc) -> String {
    let kind = kind_of(record, doc);
    let paragraph = |text: &str| -> String {
        text.split("\n\n")
            .map(str::trim)
            .find(|p| {
                !p.is_empty()
                    && !p.starts_with('#')
                    && !p.starts_with("---")
                    && !p.starts_with("<!--")
            })
            .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
            .unwrap_or_default()
    };
    let normalized_doc = doc.text.replace("\r\n", "\n");
    let text = match kind {
        "requirement" => paragraph(normalized_doc.splitn(3, "\n---\n").last().unwrap_or("")),
        "research" => {
            let summary: Vec<&str> = section_lines(doc, "Summary")
                .into_iter()
                .map(|(_, l)| l)
                .collect();
            let first = paragraph(&summary.join("\n"));
            first
                .split_inclusive(". ")
                .next()
                .unwrap_or(&first)
                .trim()
                .to_string()
        }
        _ => title(doc),
    };
    text.replace("**", "").replace('|', "\\|")
}

/// Orders living documents so each follows every document of the same kind it
/// cites, breaking ties by identifier (REQ-0525). Any cycle members are placed
/// at the end in identifier order so no document is omitted.
pub(super) fn reading_order<'a>(docs: &[&'a Doc], prefix: &str) -> Vec<&'a Doc> {
    let own = Regex::new(&format!(r"\b{prefix}-\d{{4}}\b")).expect("identifier pattern");
    let mut by_id: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (idx, doc) in docs.iter().enumerate() {
        by_id.entry(bare(doc.id())).or_default().push(idx);
    }
    let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); docs.len()];
    let mut in_degree: Vec<usize> = vec![0; docs.len()];
    for (u, doc) in docs.iter().enumerate() {
        let id = bare(doc.id());
        let unfenced = without_fences(&doc.text);
        let cited: BTreeSet<&str> = own
            .find_iter(&unfenced)
            .map(|m| m.as_str())
            .filter(|c| *c != id)
            .collect();
        for c in cited {
            if let Some(targets) = by_id.get(c) {
                for &v in targets {
                    if v != u {
                        dependents[v].push(u);
                        in_degree[u] += 1;
                    }
                }
            }
        }
    }
    let mut ready: BTreeSet<(&str, usize)> = BTreeSet::new();
    for (u, &deg) in in_degree.iter().enumerate() {
        if deg == 0 {
            ready.insert((bare(docs[u].id()), u));
        }
    }
    let mut ordered = Vec::with_capacity(docs.len());
    let mut placed = vec![false; docs.len()];
    while let Some((_, u)) = ready.pop_first() {
        placed[u] = true;
        ordered.push(docs[u]);
        for &w in &dependents[u] {
            in_degree[w] -= 1;
            if in_degree[w] == 0 {
                ready.insert((bare(docs[w].id()), w));
            }
        }
    }
    for (u, doc) in docs.iter().enumerate() {
        if !placed[u] {
            ordered.push(*doc);
        }
    }
    ordered
}

/// The computed index of a kind, rendered on demand from the record tree
/// (ADR-5000, REQ-5418).
pub(super) fn generate_index(record: &Record, k: usize) -> Option<String> {
    let kind = &record.layout.kinds[k];
    if !indexable(kind) {
        return None;
    }
    let mut docs: Vec<&Doc> = record
        .docs
        .iter()
        .filter(|d| d.kind == Some(k) && !d.is_index && !bare(d.id()).is_empty())
        .collect();
    docs.sort_by(|a, b| bare(a.id()).cmp(bare(b.id())));
    if kind.statuses.iter().any(|s| s == "live")
        && let Some(prefix) = kind.prefix.as_deref()
    {
        docs = reading_order(&docs, prefix);
    }
    let mut out = String::new();
    if docs.is_empty() {
        out.push_str(&format!("{} in all.\n", count(0, &kind.name)));
        return Some(out);
    }
    let mut statuses: BTreeMap<String, usize> = BTreeMap::new();
    for doc in &docs {
        *statuses
            .entry(bare(doc.value("status")).to_string())
            .or_default() += 1;
    }
    let counted: Vec<String> = statuses.iter().map(|(s, n)| format!("{n} {s}")).collect();
    out.push_str(&format!(
        "{} in all: {}.\n\n",
        count(docs.len(), &kind.name),
        counted.join(", ")
    ));
    // A grouped kind lists its statements by topic with no padding, so the
    // index grows with what it lists and not with its longest line (ADR-4950).
    if kind.group.is_some() {
        let mut topics: BTreeMap<String, Vec<&Doc>> = BTreeMap::new();
        for doc in &docs {
            topics
                .entry(bare(doc.value("topic")).to_string())
                .or_default()
                .push(doc);
        }
        for (topic, listed) in &topics {
            out.push_str(&format!("## {topic}\n\n"));
            for doc in listed {
                let id = bare(doc.id());
                let anchor = match &doc.part {
                    Some(part) => format!("#{}", part.to_lowercase()),
                    None => String::new(),
                };
                let status = bare(doc.value("status"));
                let marked = if status == "approved" {
                    String::new()
                } else {
                    format!(" ({status})")
                };
                out.push_str(&format!(
                    "- [{id}]({}{anchor}): {}{marked}\n",
                    doc.relative,
                    conclusion(record, doc).replace("\\|", "|")
                ));
            }
            out.push('\n');
        }
        out.push_str(&amendments(&docs));
        return Some(out);
    }
    let header = [
        "Identifier".to_string(),
        format!(
            "What it {}",
            if kind.name == "requirement" {
                "requires"
            } else {
                "concluded"
            }
        ),
        "Status".to_string(),
    ];
    let rows: Vec<[String; 3]> = docs
        .iter()
        .map(|doc| {
            let id = bare(doc.id());
            [
                format!("[{id}]({})", doc.relative),
                conclusion(record, doc),
                bare(doc.value("status")).to_string(),
            ]
        })
        .collect();
    out.push_str(&aligned_table(&header, &rows));
    out.push_str(&amendments(&docs));
    let topical = docs.iter().any(|d| d.field("topic").is_some());
    if docs.len() > 36 && topical {
        let mut topics: BTreeMap<String, Vec<&str>> = BTreeMap::new();
        for doc in &docs {
            topics
                .entry(bare(doc.value("topic")).to_string())
                .or_default()
                .push(bare(doc.id()));
        }
        out.push_str("\nBy topic:\n\n");
        for (topic, ids) in &topics {
            out.push_str(&format!("- {topic}: {}\n", ids.join(", ")));
        }
    }
    Some(out)
}

/// The line naming each artifact an amendment changed and the record that
/// amended it, or nothing where none was.
pub(super) fn amendments(docs: &[&Doc]) -> String {
    let amended = Regex::new(r"\*\*Amended by ((?:ADR|BUG|EPC)-\d{4})").expect("amendment pattern");
    let found: Vec<String> = docs
        .iter()
        .filter_map(|doc| {
            let by: Vec<&str> = amended
                .captures_iter(&doc.text)
                .filter_map(|c| c.get(1))
                .map(|m| m.as_str())
                .collect();
            (!by.is_empty()).then(|| format!("{} by {}", bare(doc.id()), by.join(" and ")))
        })
        .collect();
    if found.is_empty() {
        String::new()
    } else {
        format!("\nAmended: {}.\n", found.join("; "))
    }
}

/// A table padded as the Markdown formatter leaves it, each column as wide as
/// its widest cell.
pub(super) fn aligned_table(header: &[String; 3], rows: &[[String; 3]]) -> String {
    let mut widths: [usize; 3] = std::array::from_fn(|i| header[i].chars().count().max(3));
    for row in rows {
        for (width, cell) in widths.iter_mut().zip(row) {
            *width = (*width).max(cell.chars().count());
        }
    }
    let line = |cells: [&str; 3]| {
        let padded: Vec<String> = cells
            .iter()
            .zip(widths)
            .map(|(cell, width)| format!("{cell}{}", " ".repeat(width - cell.chars().count())))
            .collect();
        format!("| {} |\n", padded.join(" | "))
    };
    let mut out = line([&header[0], &header[1], &header[2]]);
    let rules = widths.map(|width| "-".repeat(width));
    out.push_str(&line([&rules[0], &rules[1], &rules[2]]));
    for row in rows {
        out.push_str(&line([&row[0], &row[1], &row[2]]));
    }
    out
}

pub(super) fn index_command(rest: &[String]) -> u8 {
    let word = match rest {
        [] => None,
        [word] if !word.starts_with('-') => Some(word.as_str()),
        _ => {
            eprintln!("usage: paw index [<kind>]");
            return USAGE;
        }
    };
    let (record, _, _) = match open_record("index") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    if let Some(word) = word {
        let Some(k) = kind_named(&record, word) else {
            let kinds: Vec<&str> = record
                .layout
                .kinds
                .iter()
                .filter(|k| indexable(k))
                .map(|k| k.name.as_str())
                .collect();
            eprintln!(
                "paw index: no kind is named {word}; the kinds with an index are {}",
                kinds.join(", ")
            );
            return USAGE;
        };
        let kind = &record.layout.kinds[k];
        if let Some(reason) = record.declaration.unavailable(&kind.name) {
            say!("unavailable: {reason}");
            return UNCHECKED;
        }
        let Some(block) = generate_index(&record, k) else {
            say!("paw index: kind {} has no index", kind.name);
            return FOUND;
        };
        print!("{block}");
        return CLEAN;
    }
    let mut printed = false;
    let mut any_unavailable = false;
    let indexable_kinds: Vec<usize> = record
        .layout
        .kinds
        .iter()
        .enumerate()
        .filter(|(_, kind)| indexable(kind))
        .map(|(k, _)| k)
        .collect();
    let any_docs = indexable_kinds.iter().any(|&k| {
        record
            .declaration
            .unavailable(&record.layout.kinds[k].name)
            .is_none()
            && record
                .docs
                .iter()
                .any(|d| d.kind == Some(k) && !d.is_index && !bare(d.id()).is_empty())
    });
    for k in indexable_kinds {
        let kind = &record.layout.kinds[k];
        if let Some(reason) = record.declaration.unavailable(&kind.name) {
            if printed {
                say!();
            }
            say!("# {}", kind.name);
            say!();
            say!("unavailable: {reason}");
            printed = true;
            any_unavailable = true;
            continue;
        }
        let has_docs = record
            .docs
            .iter()
            .any(|d| d.kind == Some(k) && !d.is_index && !bare(d.id()).is_empty());
        if any_docs && !has_docs {
            continue;
        }
        if let Some(block) = generate_index(&record, k) {
            if printed {
                say!();
            }
            say!("# {}", kind.name);
            say!();
            print!("{block}");
            printed = true;
        }
    }
    if any_unavailable { UNCHECKED } else { CLEAN }
}

/// The next identifier to allocate for a kind (ADR-1180): a requirement's
/// next free number above its topic's highest, stepping by two, a new topic a
/// block a hundred above the highest, research the next number, and every other
/// kind the next block of ten. No identifier any file carries, or any file name
/// git has seen under the record's root on any branch, is given again.
pub(super) fn new_identifier(rest: &[String]) -> u8 {
    let (word, topic) = match rest {
        [word] => (word, None),
        [word, flag, topic] if flag == "--topic" => (word, Some(topic.as_str())),
        _ => {
            eprintln!("usage: paw new <kind> [--topic <topic>]");
            return USAGE;
        }
    };
    let (record, repository, _) = match open_record("new") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    if kind_named(&record, word).is_some_and(|k| record.layout.kinds[k].archived) {
        say!("paw new: the {word} is retired (SPC-1070); a decision or a defect carries its plan");
        return FOUND;
    }
    let Some(k) = kind_named(&record, word).filter(|&k| record.layout.kinds[k].prefix.is_some())
    else {
        let kinds: Vec<&str> = record
            .layout
            .kinds
            .iter()
            .filter(|k| k.prefix.is_some())
            .map(|k| k.name.as_str())
            .collect();
        eprintln!(
            "paw new: no numbered kind is named {word}; the kinds are {}",
            kinds.join(", ")
        );
        return USAGE;
    };
    let kind = &record.layout.kinds[k];
    let prefix = kind.prefix.clone().unwrap_or_default();
    let number = Regex::new(&format!(r"\b{prefix}-(\d{{4}})\b")).expect("identifier pattern");
    // Taken: every identifier of the kind that any file names, withdrawn ones
    // and citations of missing ones included, because a cited number is spent.
    let mut taken = BTreeSet::new();
    for doc in record.docs.iter().chain(record.outside()) {
        for c in number.captures_iter(&doc.text) {
            if let Ok(n) = c[1].parse::<u32>() {
                taken.insert(n);
            }
        }
        if let Some(c) = doc
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| number.captures(n))
            && let Ok(n) = c[1].parse::<u32>()
        {
            taken.insert(n);
        }
    }
    taken.extend(
        history_ids(&repository)
            .iter()
            .filter_map(|id| number.captures(id).and_then(|c| c[1].parse::<u32>().ok())),
    );
    let highest = taken.iter().max().copied().unwrap_or(0);
    let (mut next, step) = if kind.name == "requirement" {
        let Some(topic) = topic else {
            eprintln!(
                "paw new: a requirement is allocated in its topic's block; name it with --topic"
            );
            return USAGE;
        };
        let in_topic: Vec<u32> = of_kind(&record, "requirement")
            .iter()
            .filter(|d| bare(d.value("topic")) == topic)
            .filter_map(|d| {
                bare(d.id())
                    .strip_prefix(&format!("{prefix}-"))
                    .and_then(|n| n.parse().ok())
            })
            .collect();
        match in_topic.iter().max() {
            Some(top) => (top + 2, 2),
            None => ((highest / 100 + 1) * 100, 2),
        }
    } else if kind.name == "research" || kind.name == "insight" {
        // Nothing is written later between two of these, so they need no gaps.
        (highest + 1, 1)
    } else {
        ((highest / 10 + 1) * 10, 10)
    };
    while taken.contains(&next) {
        next += step;
    }
    if next > 9999 {
        say!("paw new: the {} block is full", kind.name);
        return FOUND;
    }
    say!("{prefix}-{next:04}");
    CLEAN
}

/// Each kind's artifacts by status, and the identifiers, for a migration's
/// evidence before and after: a lost artifact fails no other check (REQ-3020).
pub(super) fn count_record(rest: &[String]) -> u8 {
    if !rest.is_empty() {
        eprintln!("usage: paw count");
        return USAGE;
    }
    let (record, _, _) = match open_record("count") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    for (k, kind) in record.layout.kinds.iter().enumerate() {
        let docs: Vec<&Doc> = record
            .docs
            .iter()
            .filter(|d| d.kind == Some(k) && !d.is_index)
            .collect();
        let mut statuses: BTreeMap<&str, usize> = BTreeMap::new();
        for doc in &docs {
            *statuses.entry(bare(doc.value("status"))).or_default() += 1;
        }
        let parts: Vec<String> = statuses.iter().map(|(s, n)| format!("{n} {s}")).collect();
        let detail = if parts.is_empty() {
            String::new()
        } else {
            format!(": {}", parts.join(", "))
        };
        say!("{}: {}{detail}", kind.name, docs.len());
    }
    say!("identifiers: {}", known(&record).len());
    CLEAN
}

/// Artifacts whose identifier, title or conclusion carry the words, ranked by
/// how many they carry: identifiers and headings first, never a body
/// (ADR-1180). It reads every artifact, so it says `exhaustive`, and it
/// counts artifacts, never matching lines (ADR-2410).
pub(super) fn find(rest: &[String]) -> u8 {
    if rest.is_empty() {
        eprintln!("usage: paw find <word>...");
        return USAGE;
    }
    let (record, _, _) = match open_record("find") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    let words: Vec<String> = rest.iter().map(|w| w.to_lowercase()).collect();
    let mut hits: Vec<(usize, String, String)> = Vec::new();
    let mut read = 0;
    for doc in &record.docs {
        let id = bare(doc.id());
        if id.is_empty() || doc.is_index {
            continue;
        }
        read += 1;
        let kind = kind_of(&record, doc);
        let concluded = conclusion(&record, doc);
        // A research record's conclusion is its Summary's first sentence;
        // every other conclusion is a title or a statement.
        let named = format!("{id} {}", title(doc)).to_lowercase();
        let section = if kind == "research" && !words.iter().any(|w| named.contains(w.as_str())) {
            "Summary"
        } else {
            "front matter"
        };
        // A requirement's heading is its identifier, so its statement heads it.
        let heading = if title(doc) == id {
            concluded.clone()
        } else {
            title(doc)
        };
        let haystack = format!("{id} {heading} {concluded}").to_lowercase();
        let score = words
            .iter()
            .filter(|w| haystack.contains(w.as_str()))
            .count();
        if score > 0 {
            let line = format!(
                "{id} {kind}, {}: {heading} ({}, {section})",
                bare(doc.value("status")),
                doc.shown
            );
            hits.push((score, id.to_string(), line));
        }
    }
    hits.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    say!("exhaustive: read {read} artifacts");
    if hits.is_empty() {
        say!("paw find: nothing in the record carries {}", rest.join(" "));
        return FOUND;
    }
    for (_, _, line) in hits.iter().take(20) {
        say!("{line}");
    }
    say!("artifacts matched: {}", hits.len());
    CLEAN
}
