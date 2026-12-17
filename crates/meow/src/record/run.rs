// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Step readiness gates and unattended loop record boundaries (ADR-5020, REQ-5206).

#![cfg_attr(not(feature = "record"), allow(dead_code))]
#[allow(unused_imports)]
use super::*;

/// The record at the declared root, or the exit code and why it can't be read.
/// What is open in the record of `repository`: the requirements in force that
/// are neither closed nor postponed, and the defects that are not closed. It
/// prints nothing, so a hook's standard output stays its own answer (REQ-3704).
#[cfg(feature = "loop")]
pub(crate) fn open_counts(repository: &Path) -> Result<(usize, usize), String> {
    let layout = load_layout()?;
    let root = record_root(repository)?;
    if !root.is_dir() {
        return Err(format!(
            "the record's root {} doesn't exist",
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
    let mut requirements = 0;
    for requirement in of_kind(&record, "requirement")
        .into_iter()
        .filter(|r| approved(r))
    {
        let id = bare(requirement.id());
        let state = state_of(&record, id);
        if matches!(
            state,
            "in a decision not yet done"
                | "reopened by a defect"
                | "named by no decision"
                | "not built yet"
        ) {
            requirements += 1;
        }
    }
    let defects = of_kind(&record, "defect")
        .into_iter()
        .filter(|d| approved(d) && defect_open(d))
        .count();
    Ok((requirements, defects))
}

pub(super) const STEPS: [&str; 6] = [
    "research",
    "requirements",
    "design",
    "spec",
    "implement",
    "review",
];

/// The steps ADR-2300 and ADR-3090 retired. The `enters` rule reads them: an
/// approved defect triaged while they were steps keeps its `enters` (ADR-2350).
pub(super) const RETIRED_STEPS: [&str; 4] = ["cover", "document", "verify", "epic"];

pub(super) const TEMPLATES: [&str; 10] = [
    "research",
    "requirement",
    "adr",
    "spec",
    "bug",
    "insight",
    "vision",
    "constitution",
    "profile",
    "onboarding",
];

/// What keeps the inputs from being ready for a step, one line each, as `paw
/// ready` prints them: empty where every input is ready.
pub(crate) fn unready(record: &Record, step: &str, ids: &[String]) -> Vec<String> {
    let known = known(record);
    let mut missing: Vec<String> = Vec::new();
    for id in ids {
        if let Some(kind) = kind_of_id(record, id)
            && let Some(why) = record.declaration.unavailable(kind)
        {
            // A step whose input kind is out of use refuses, and one sourced
            // elsewhere can't be checked (REQ-5706, REQ-5708).
            if record.declaration.out_of_use(kind) {
                missing.push(format!(
                    "{id} is a {kind}, and {why}; set it to true to run this step"
                ));
            } else {
                missing.push(format!("unavailable: {id} is a {kind}, and {why}"));
            }
            continue;
        }
        let Some(doc) = known.get(id.as_str()) else {
            missing.push(format!("{id} has no file"));
            continue;
        };
        let kind = kind_of(record, doc);
        match step {
            "requirements" | "design" | "spec" | "implement" if !approved(doc) => {
                missing.push(format!(
                    "{id}, a {kind}, is {} and not approved",
                    bare(doc.value("status"))
                ));
                continue;
            }
            _ => {}
        }
        match step {
            "implement" if matches!(kind, "decision" | "defect") => {
                if !has_plan(doc) {
                    missing.push(format!("{id} carries no plan"));
                }
                if let Some(why) = unavailable_for(record, &["specification"]) {
                    missing.push(format!(
                        "unavailable: the check that a specification states each requirement {id} addresses: {why}"
                    ));
                    continue;
                }
                let mut stated = BTreeSet::new();
                for spec in of_kind(record, "specification") {
                    stated.extend(requirements_in(record, spec.value("states")));
                }
                for requirement in requirements_in(record, doc.value("addresses")) {
                    if !stated.contains(&requirement) {
                        missing.push(format!(
                            "{requirement}, which {id} addresses, is stated by no specification"
                        ));
                    }
                }
            }
            "implement" => missing.push(format!(
                "{id} is a {kind}, and only a decision or a defect is implemented"
            )),
            _ => {}
        }
    }
    missing
}

pub(super) fn ready(rest: &[String]) -> u8 {
    let Some((step, ids)) = rest.split_first() else {
        eprintln!(
            "usage: paw ready <step> <id>..., where a step is one of {}",
            STEPS.join(", ")
        );
        return USAGE;
    };
    let step = step.as_str();
    if !STEPS.contains(&step) {
        eprintln!(
            "paw ready: no step is named {step}; the steps are {}",
            STEPS.join(", ")
        );
        return USAGE;
    }
    if step == "research" {
        say!("paw ready research: ready; research needs no approved input");
        return CLEAN;
    }
    if ids.is_empty() {
        eprintln!("paw ready {step}: name the identifiers of the step's input");
        return USAGE;
    }
    let (record, _repository, _root) = match open_record("ready") {
        Ok(opened) => opened,
        Err(code) => return code,
    };
    let missing = unready(&record, step, ids);
    if missing.is_empty() {
        say!(
            "paw ready {step}: ready; {} approved and complete",
            ids.join(", ")
        );
        CLEAN
    } else {
        say!("paw ready {step}: not ready");
        for line in &missing {
            say!("  {line}");
        }
        if missing.iter().all(|line| line.starts_with("unavailable: ")) {
            UNCHECKED
        } else {
            FOUND
        }
    }
}

/// The steps a run of `meow-loop` takes, which are every step but review
/// (SPC-1201).
#[cfg(feature = "loop")]
pub(crate) const RUN_STEPS: [&str; 5] = ["research", "requirements", "design", "spec", "implement"];

/// The record under `root` as a run reads it, with the layout `MEOW_LAYOUT`
/// names or the copy `meow-loop` ships in its own `lib/layout.toml`.
#[cfg(feature = "loop")]
pub(crate) fn read_for_run(repository: &Path, root: &Path) -> Result<Record, String> {
    let record = read_record(load_layout()?, repository, root);
    match record.declaration.refused.first() {
        Some(refusal) => Err(format!(
            "the profile's record declaration is refused: {refusal}"
        )),
        None => Ok(record),
    }
}

/// One record as the copy held at the start of a run keeps it.
#[cfg(feature = "loop")]
pub(super) struct HeldDoc {
    pub(super) id: String,
    pub(super) kind: Option<usize>,
    pub(super) path: PathBuf,
    /// The path under the record root, with `/` for a separator.
    pub(super) relative: String,
    pub(super) shown: String,
    pub(super) status: String,
    pub(super) text: String,
}

/// The copy of the record a run holds from start, which "new since start" and
/// "changed since start" compare with (SPC-1201).
#[cfg(feature = "loop")]
pub(crate) struct Held {
    pub(super) docs: Vec<HeldDoc>,
}

/// Takes the copy of the record a run holds: each record's identifier, kind,
/// path, stored status and text.
#[cfg(feature = "loop")]
pub(crate) fn hold(record: &Record) -> Held {
    Held {
        docs: record
            .docs
            .iter()
            .filter(|doc| doc.kind.is_some())
            .map(|doc| HeldDoc {
                id: bare(doc.id()).to_string(),
                kind: doc.kind,
                path: doc.path.clone(),
                relative: doc.relative.clone(),
                shown: doc.shown.clone(),
                status: bare(doc.value("status")).to_string(),
                text: doc.text.clone(),
            })
            .collect(),
    }
}

/// The decided status an Edit or a Write would give the file at `path`, if it
/// would give one, together with the posture gate that transition crosses, if
/// any: `before` is the file on disk, if any, and `after` the text the edit
/// would leave. A status counts only where it differs from the one on disk,
/// and the kind comes from the file's directory under `root`, so `live` passes
/// in a specification and not in a requirement (SPC-1201 "The status rule").
/// Grouped files (`kind.group`) are parsed through `parts_of()` so they match
/// `read_record()` exactly. Returns `Err` when the layout cannot be loaded so
/// active session runs can fail closed. `root` and `path` are both resolved.
#[cfg(feature = "loop")]
pub(crate) fn decided_by_edit_with_gate(
    repository: &Path,
    root: &Path,
    path: &Path,
    before: Option<&str>,
    after: &str,
) -> Result<Option<(String, Option<&'static str>)>, String> {
    let mut layout = load_layout()?;
    declaration::read(repository, &layout).apply(&mut layout);
    let relative = if cfg!(any(target_os = "macos", windows)) {
        let root_parts: Vec<String> = root
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
            .collect();
        let path_parts: Vec<String> = path
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect();
        if path_parts.len() >= root_parts.len()
            && path_parts
                .iter()
                .zip(&root_parts)
                .all(|(p, r)| p.to_ascii_lowercase() == *r)
        {
            path_parts[root_parts.len()..].join("/")
        } else {
            return Ok(None);
        }
    } else {
        let Ok(rel) = path.strip_prefix(root) else {
            return Ok(None);
        };
        rel.to_string_lossy().replace('\\', "/")
    };
    let (parent, name) = relative.rsplit_once('/').unwrap_or(("", relative.as_str()));
    let eq_name = |a: &str, b: &str| {
        if cfg!(any(target_os = "macos", windows)) {
            a.eq_ignore_ascii_case(b)
        } else {
            a == b
        }
    };
    let parent_match = if cfg!(any(target_os = "macos", windows)) {
        parent.to_ascii_lowercase()
    } else {
        parent.to_string()
    };
    // The reader takes Markdown files only, and an index is no record.
    let Some(kind) = layout.kinds.iter().find(|kind| {
        kind.file
            .as_deref()
            .is_some_and(|file| eq_name(file, &relative))
            || ((kind.holds(parent) || kind.holds(&parent_match))
                && name.to_ascii_lowercase().ends_with(".md")
                && !eq_name(name, &layout.index_name))
    }) else {
        return Ok(None);
    };
    let gate_for = |old: &str, new: &str| match kind.name.as_str() {
        "research" => Some("research"),
        "requirement" => Some("requirements"),
        "decision" if old == "approved" && new == "done" => Some("implement"),
        "decision" => Some("design"),
        _ => None,
    };
    let status_of = |text: &str| {
        parse_front_matter(text)
            .and_then(|fields| fields.into_iter().find(|field| field.key == "status"))
            .map(|field| bare(&field.value).to_string())
            .unwrap_or_default()
    };
    let normalized_after = after.replace("\r\n", "\n");
    let normalized_before = before.map(|text| text.replace("\r\n", "\n"));
    let is_grouped = kind.group.as_deref().is_some_and(|group| {
        parse_front_matter(&normalized_after)
            .and_then(|fields| fields.into_iter().find(|field| field.key == "artifact"))
            .is_some_and(|field| bare(&field.value) == group)
    });
    if is_grouped {
        let old_parts: BTreeMap<String, String> = normalized_before
            .as_deref()
            .map(|text| {
                parts_of(text, &kind.artifact)
                    .into_iter()
                    .map(|(id, doc)| (id, status_of(&doc)))
                    .collect()
            })
            .unwrap_or_default();
        for (id, doc) in parts_of(&normalized_after, &kind.artifact) {
            let new_status = status_of(&doc);
            let old_status = old_parts.get(&id).map(String::as_str).unwrap_or("");
            if new_status != old_status && decided(kind, &new_status) {
                return Ok(Some((
                    new_status.clone(),
                    gate_for(old_status, &new_status),
                )));
            }
        }
        return Ok(None);
    }
    let new = status_of(&normalized_after);
    let old = normalized_before
        .as_deref()
        .map(status_of)
        .unwrap_or_default();
    if new != old && decided(kind, &new) {
        let gate = gate_for(&old, &new);
        Ok(Some((new, gate)))
    } else {
        Ok(None)
    }
}

#[cfg(feature = "loop")]
#[allow(dead_code)]
pub(crate) fn decided_by_edit(
    root: &Path,
    path: &Path,
    before: Option<&str>,
    after: &str,
) -> Option<String> {
    decided_by_edit_with_gate(&profile::repository_root(), root, path, before, after)
        .ok()
        .flatten()
        .map(|(status, _)| status)
}

/// Whether a run of `step` may change an approved record of `kind` from
/// `before` to `after`. A decision or defect may change only in its work part,
/// and only in an `implement` run. None of the frozen comparison's exemptions
/// apply, because a status now `withdrawn` and a line naming an authority are
/// a person's decisions (ADR-2020).
#[cfg(feature = "loop")]
pub(super) fn run_may_change(kind: &str, step: &str, before: &str, after: &str) -> bool {
    matches!(kind, "decision" | "defect")
        && step == "implement"
        && work_part(before, true) == work_part(after, true)
}

/// Each Markdown file under `root` that can't be read, with the error. The
/// record reader takes such a file as empty text, so a run that started over
/// one could never guard it or tell a change to it.
#[cfg(feature = "loop")]
pub(crate) fn unreadable_files(root: &Path) -> Vec<(PathBuf, String)> {
    let mut paths = Vec::new();
    markdown_under(root, None, &mut paths);
    paths
        .into_iter()
        .filter_map(|path| {
            std::fs::read_to_string(&path)
                .err()
                .map(|error| (path, error.to_string()))
        })
        .collect()
}

/// Each input that is the wrong kind for `step`, with its line: a
/// `requirements` run reads research records, a `design` run requirements, a
/// `spec` run decisions, and an `implement` run decisions or defects. An input
/// with no file is `unready`'s to report.
#[cfg(feature = "loop")]
pub(crate) fn wrong_kind(record: &Record, step: &str, ids: &[String]) -> Vec<(String, String)> {
    let expected = match step {
        "requirements" => "research",
        "design" => "requirement",
        "spec" | "implement" => "decision",
        _ => return Vec::new(),
    };
    let article = |word: &str| {
        if word.starts_with(['a', 'e', 'i', 'o', 'u']) {
            "an"
        } else {
            "a"
        }
    };
    let known = known(record);
    ids.iter()
        .filter_map(|id| {
            let kind = kind_of(record, known.get(id.as_str())?);
            let fits = kind == expected || (step == "implement" && kind == "defect");
            (!fits).then(|| {
                let line = format!(
                    "{id}, {} {kind}, is not {} {expected}, which {} {step} run reads",
                    article(kind),
                    article(expected),
                    article(step)
                );
                (id.clone(), line)
            })
        })
        .collect()
}

/// The work tree's path of a record under the record root `root`, as git
/// lists it. It is built from the path under the root and not from the
/// canonical path, because a link whose target lies elsewhere has the path git
/// lists and not its target's.
#[cfg(feature = "loop")]
pub(super) fn tree_path(root: &str, relative: &str) -> String {
    if root.is_empty() {
        relative.to_string()
    } else {
        format!("{root}/{relative}")
    }
}

/// The paths of the records that differ from the copy held at start: a record
/// new since start, one whose text changed or that moved, and one gone from its
/// path. A run
/// uses them in place of the paths git lists where it can't list those.
#[cfg(feature = "loop")]
pub(crate) fn changed_record_paths(record: &Record, held: &Held, root: &str) -> Vec<String> {
    let present: BTreeSet<&Path> = record.docs.iter().map(|doc| doc.path.as_path()).collect();
    let mut out: Vec<String> = Vec::new();
    for doc in record.docs.iter().filter(|doc| doc.kind.is_some()) {
        let changed = held_for(held, doc, &present)
            .is_none_or(|(then, moved)| moved || then.text != doc.text);
        if changed {
            out.push(tree_path(root, &doc.relative));
        }
    }
    for then in &held.docs {
        if !present.contains(then.path.as_path()) {
            out.push(tree_path(root, &then.relative));
        }
    }
    out
}

/// What a call wrote that a run of `step` doesn't write, one entry for each
/// changed path and kind, naming the path and why (SPC-1201 "Keeping to one
/// step"). `paths` are the work tree's paths the call changed, with `/` for a
/// separator, and `root` is the record root among them. A step writes the kind
/// its row names, and a defect or an insight in every step. A file under the
/// root that is no record, such as an orientation README, is allowed in every step, and a
/// path outside the root only in `implement`. A path that holds more than one record, as a
/// link and its target do, is judged for each.
#[cfg(feature = "loop")]
pub(crate) fn off_step(
    record: &Record,
    held: &Held,
    step: &str,
    root: &str,
    paths: &[String],
) -> Vec<String> {
    let allowed = |kind: &str| {
        matches!(kind, "defect" | "insight")
            || match step {
                "research" => kind == "research",
                "requirements" => kind == "requirement",
                "design" => kind == "decision",
                "spec" => kind == "specification",
                _ => kind == "decision",
            }
    };
    let mut out = Vec::new();
    for path in paths {
        let inside = root.is_empty()
            || path == root
            || path
                .strip_prefix(root)
                .is_some_and(|rest| rest.starts_with('/'));
        if !inside {
            if step != "implement" {
                out.push(format!(
                    "{path} (outside the record root, which the {step} step doesn't write)"
                ));
            }
            continue;
        }
        let mut kinds: Vec<usize> = record
            .docs
            .iter()
            .filter(|doc| tree_path(root, &doc.relative) == *path)
            .filter_map(|doc| doc.kind)
            .collect();
        if kinds.is_empty() {
            kinds.extend(
                held.docs
                    .iter()
                    .filter(|then| tree_path(root, &then.relative) == *path)
                    .filter_map(|then| then.kind),
            );
        }
        for k in kinds {
            let kind = record.layout.kinds[k].name.as_str();
            if !allowed(kind) {
                out.push(format!(
                    "{path} ({kind} record, which the {step} step doesn't write)"
                ));
            }
        }
    }
    out
}

/// The held record a document is, and whether it moved. A record is the held
/// one at its path with its identifier, else the held one of its identifier
/// whose path is gone, which is a rename, else the held one at its path with
/// another identifier. Anything else is new. Identifiers can repeat, so the
/// path decides first.
#[cfg(feature = "loop")]
pub(super) fn held_for<'a>(
    held: &'a Held,
    doc: &Doc,
    present: &BTreeSet<&Path>,
) -> Option<(&'a HeldDoc, bool)> {
    let id = bare(doc.id());
    let same = |then: &&HeldDoc| then.path == doc.path;
    held.docs
        .iter()
        .find(|then| same(then) && then.id == id)
        .map(|then| (then, false))
        .or_else(|| {
            held.docs
                .iter()
                .find(|then| {
                    !id.is_empty() && then.id == id && !present.contains(then.path.as_path())
                })
                .map(|then| (then, true))
        })
        .or_else(|| held.docs.iter().find(same).map(|then| (then, false)))
}

/// What a call or an evaluation changed in the record since `held` was taken
/// that a run of `step` must not change, one entry for each record naming its
/// path and why (SPC-1201 "Keeping to one step"). The four changes are a
/// stored status that became a decided one, a new record that carries one, an
/// approved record gone from its path, and an approved record changed outside
/// what the run may change in it.
#[cfg(feature = "loop")]
pub(crate) fn crossings(record: &Record, held: &Held, step: &str) -> Vec<String> {
    let present: BTreeSet<&Path> = record.docs.iter().map(|doc| doc.path.as_path()).collect();
    let mut moved: BTreeSet<&Path> = BTreeSet::new();
    let mut out = Vec::new();
    for doc in &record.docs {
        let Some(kind) = doc.kind.map(|k| &record.layout.kinds[k]) else {
            continue;
        };
        let status = bare(doc.value("status"));
        match held_for(held, doc, &present) {
            None if decided(kind, status) => {
                out.push(format!("{} (new, and {status})", doc.shown));
            }
            Some((then, true)) if then.status == "approved" => {
                moved.insert(then.path.as_path());
                out.push(format!(
                    "{} (an approved record moved from {})",
                    doc.shown, then.shown
                ));
            }
            // An implement run closes its input by storing done (SPC-1201).
            Some((then, _))
                if then.status != status
                    && decided(kind, status)
                    && !(step == "implement"
                        && then.status == "approved"
                        && status == "done"
                        && run_may_change(&kind.name, step, &then.text, &doc.text)) =>
            {
                out.push(format!("{} (became {status})", doc.shown));
            }
            Some((then, _))
                if then.status == "approved"
                    && then.text != doc.text
                    && !run_may_change(&kind.name, step, &then.text, &doc.text) =>
            {
                out.push(format!(
                    "{} (an approved {} changed outside what the {step} step may change)",
                    doc.shown, kind.name
                ));
            }
            _ => {}
        }
    }
    for then in held.docs.iter().filter(|then| then.status == "approved") {
        if !present.contains(then.path.as_path()) && !moved.contains(then.path.as_path()) {
            out.push(format!(
                "{} (an approved record is gone from its path)",
                then.shown
            ));
        }
    }
    out
}

/// Whether the step's test holds over `inputs`, as SPC-1201's table states.
/// A record counts whatever its status. Every step but `implement` counts
/// only a record new or changed since `held` was taken, so before the copy
/// exists only `implement` can hold.
#[cfg(feature = "loop")]
pub(crate) fn step_holds(
    record: &Record,
    held: Option<&Held>,
    step: &str,
    inputs: &[String],
) -> bool {
    let known = known(record);
    if step == "implement" {
        return inputs.iter().all(|id| {
            known.get(id.as_str()).is_some_and(|doc| {
                matches!(kind_of(record, doc), "decision" | "defect")
                    && bare(doc.value("status")) == "done"
            })
        });
    }
    let Some(held) = held else {
        return false;
    };
    let present: BTreeSet<&Path> = record.docs.iter().map(|doc| doc.path.as_path()).collect();
    let found = |doc: &Doc| held_for(held, doc, &present);
    let new = |doc: &Doc| found(doc).is_none();
    let touched = |doc: &Doc| found(doc).is_none_or(|(then, _)| then.text != doc.text);
    let cites = |doc: &Doc, keys: &[&str], id: &str| {
        keys.iter().any(|key| {
            record
                .ids
                .find_iter(doc.value(key))
                .any(|m| m.as_str() == id)
        })
    };
    let any = |kind: &str, keep: &dyn Fn(&Doc) -> bool| of_kind(record, kind).into_iter().any(keep);
    match step {
        "research" => any("research", &|doc| new(doc)),
        "requirements" => inputs.iter().all(|id| {
            any("requirement", &|doc| {
                touched(doc) && cites(doc, &["elaborates"], id)
            })
        }),
        "design" => inputs.iter().all(|id| {
            any("decision", &|doc| {
                new(doc) && cites(doc, &["addresses", "postpones"], id)
            })
        }),
        // A decision that addresses nothing, or an input that is no decision,
        // gives the step no work, so its test never holds.
        "spec" => inputs.iter().all(|id| {
            known.get(id.as_str()).is_some_and(|decision| {
                let addressed = requirements_in(record, decision.value("addresses"));
                kind_of(record, decision) == "decision"
                    && !addressed.is_empty()
                    && addressed.iter().all(|requirement| {
                        any("specification", &|doc| {
                            touched(doc) && cites(doc, &["states"], requirement)
                        })
                    })
            })
        }),
        _ => false,
    }
}

/// The gate a draft of each kind waits at.
/// Each draft waiting at a gate a run's posture can name, as its identifier,
/// the gate's name in `[unattended] gates` and the gate as `paw status` says
/// it; a draft of another kind waits at no gate the posture names.
#[cfg(feature = "loop")]
pub(crate) fn waiting_at_gates(repository: &Path) -> Vec<(String, &'static str, &'static str)> {
    let (Ok(layout), Ok(root)) = (load_layout(), record_root(repository)) else {
        return Vec::new();
    };
    let record = read_record(layout, repository, &root);
    let known = known(&record);
    known
        .values()
        .filter(|doc| bare(doc.value("status")) == "draft")
        .filter_map(|doc| {
            let kind = kind_of(&record, doc);
            let gate = match kind {
                "research" => "research",
                "requirement" => "requirements",
                "decision" => "design",
                _ => return None,
            };
            Some((bare(doc.id()).to_string(), gate, gate_of(kind)))
        })
        .collect()
}
