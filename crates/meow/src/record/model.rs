// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Record document types, markdown parsing and relation helpers (ADR-5020, REQ-5206).

#![cfg_attr(not(feature = "record"), allow(dead_code))]
#[allow(unused_imports)]
use super::*;

pub(super) struct Field {
    pub(super) key: String,
    pub(super) value: String,
    pub(super) line: usize,
}

pub(super) struct Doc {
    pub(super) path: PathBuf,
    /// The path under the record's root, or empty for a file outside it.
    pub(super) relative: String,
    pub(super) shown: String,
    pub(super) text: String,
    pub(super) fields: Option<Vec<Field>>,
    pub(super) kind: Option<usize>,
    pub(super) is_index: bool,
    /// The identifier of a section in a grouped file, which this document is,
    /// with `text` holding the section as a record of its own (ADR-4950).
    pub(super) part: Option<String>,
}

impl Doc {
    pub(super) fn field(&self, key: &str) -> Option<&Field> {
        self.fields.as_ref()?.iter().find(|f| f.key == key)
    }

    pub(super) fn value(&self, key: &str) -> &str {
        self.field(key).map(|f| f.value.as_str()).unwrap_or("")
    }

    pub(super) fn id(&self) -> &str {
        self.value("id")
    }
}

pub(super) struct Finding {
    pub(super) shown: String,
    pub(super) line: Option<usize>,
    pub(super) message: String,
}

impl Finding {
    pub(super) fn at(doc: &Doc, line: Option<usize>, message: String) -> Finding {
        Finding {
            shown: doc.shown.clone(),
            line,
            message,
        }
    }
}

pub(crate) struct Record {
    pub(super) layout: Layout,
    /// What is wrong with the kinds the profile declares, reported by the
    /// front matter check (REQ-0668).
    pub(super) declarations: Vec<Finding>,
    pub(super) docs: Vec<Doc>,
    pub(super) repository: PathBuf,
    pub(super) root: PathBuf,
    pub(super) within: String,
    pub(super) outside: std::sync::OnceLock<Vec<Doc>>,
    pub(super) ids: Regex,
    /// The kinds the profile declares, resolved against the layout (SPC-1410).
    pub(super) declaration: declaration::Declaration,
}

impl Record {
    /// Markdown files outside the record root, loaded lazily only by checks
    /// and commands that inspect the rest of the repository (BUG-1840).
    pub(super) fn outside(&self) -> &[Doc] {
        self.outside.get_or_init(|| {
            let root_canonical = self
                .root
                .canonicalize()
                .unwrap_or_else(|_| self.root.clone());
            let mut others = Vec::new();
            markdown_under(&self.repository, Some(&root_canonical), &mut others);
            others
                .into_iter()
                .filter(|p| {
                    !p.canonicalize()
                        .map(|c| c.starts_with(&root_canonical))
                        .unwrap_or(false)
                })
                .map(|p| read_doc(p, &self.repository))
                .collect()
        })
    }
}

/// The kind an identifier's prefix names, where one does.
pub(super) fn kind_of_id<'a>(record: &'a Record, id: &str) -> Option<&'a str> {
    let prefix = id.split_once('-')?.0;
    record
        .layout
        .kinds
        .iter()
        .find(|k| k.prefix.as_deref() == Some(prefix))
        .map(|k| k.name.as_str())
}

/// Whether a defect is still open. It closes by storing `done` (REQ-3678).
pub(super) fn defect_open(defect: &Doc) -> bool {
    matches!(bare(defect.value("status")), "draft" | "approved")
}

/// The fence a line opens or closes: its mark and the length of its run. An
/// opening line is a run of three or more backticks or tildes, indented at
/// most three spaces, followed at most by an info string, which for backticks
/// holds no backtick. A prose line that starts with an inline span, such as
/// three backticks round a word, isn't one.
pub(super) fn fence_of(line: &str) -> Option<(char, usize, bool)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    let rest = line.trim_start_matches(' ');
    let mark = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let run = rest.chars().take_while(|c| *c == mark).count();
    let after = &rest[run..];
    if indent > 3 || run < 3 || (mark == '`' && after.contains('`')) {
        return None;
    }
    Some((mark, run, after.trim().is_empty()))
}

/// Each line of a text with whether it sits in front matter or fenced code,
/// and the level-two heading it opens where it opens one. A fence closes on a
/// bare run of its own mark at least as long as the one that opened it.
pub(super) fn outline(text: &str) -> Vec<(&str, bool, bool, Option<&str>)> {
    let mut out = Vec::new();
    let (mut rules, mut fence): (u8, Option<(char, usize)>) = (0, None);
    let front = text.starts_with("---\n") || text.starts_with("---\r\n");
    for line in text.lines() {
        let bare = line.trim_end();
        if front && rules < 2 && bare == "---" {
            rules += 1;
            out.push((line, true, false, None));
            continue;
        }
        if front && rules == 1 {
            out.push((line, true, false, None));
            continue;
        }
        match (fence, fence_of(bare)) {
            (None, Some((mark, run, _))) => {
                fence = Some((mark, run));
                out.push((line, false, true, None));
            }
            (Some((open, length)), Some((mark, run, true))) if open == mark && run >= length => {
                fence = None;
                out.push((line, false, true, None));
            }
            (Some(_), _) => out.push((line, false, true, None)),
            (None, None) => out.push((line, false, false, bare.strip_prefix("## ").map(str::trim))),
        }
    }
    out
}

/// Whether a front matter line continues the field above it: indented, or an
/// item of a block list.
pub(super) fn continues(line: &str) -> bool {
    line.starts_with(' ')
        || line.starts_with('\t')
        || line == "-"
        || line.starts_with("- ")
        || line.starts_with("-\t")
}

/// The retired section a heading names: the name itself, or the name
/// followed by more words, as in "Verified, and closed with a criterion
/// unmet".
pub(super) fn retired_section<'a>(layout: &'a Layout, heading: &str) -> Option<(&'a str, &'a str)> {
    layout.retired_sections.iter().find_map(|(name, why)| {
        let rest = heading.strip_prefix(name.as_str())?;
        let next = rest.chars().next();
        (next.is_none() || next.is_some_and(|c| !c.is_alphanumeric()))
            .then_some((name.as_str(), why.as_str()))
    })
}

/// A record's text without what may change after approval: the named
/// sections, each read from its first heading to the next, and the named
/// front matter fields with their continuation lines. Fenced code is text,
/// never a heading.
pub(super) fn frozen_text(text: &str, sections: &[&str], fields: &[&str]) -> String {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let (mut open, mut skipping) = (false, false);
    for (line, front, _, heading) in outline(text) {
        if front {
            if !continues(line) {
                let key = line.split(':').next().unwrap_or("");
                skipping = fields.contains(&key);
            }
            if skipping {
                continue;
            }
        } else if let Some(heading) = heading {
            // Only the first section of a name is free, so a second one
            // added to hold new text is part of what is frozen.
            open = sections.contains(&heading) && seen.insert(heading.to_string());
        }
        if !open {
            out.push(line);
        }
    }
    out.join("\n")
}

/// A decision's or defect's text without what may change before it is done:
/// its plan, the marks a defect kept, what closed it, the tracker's mapping,
/// its pull request, its revision date and, where it closes, its status
/// (REQ-3676).
pub(super) fn work_part(text: &str, closing: bool) -> String {
    let fields: &[&str] = if closing {
        &["status", "issue", "projected", "tracked", "pr", "revised"]
    } else {
        &["issue", "projected", "tracked", "pr", "revised"]
    };
    frozen_text(text, &["Plan", "Tasks", "Closed by"], fields)
        .trim_end()
        .to_string()
}

/// The fields and sections the layout retired that a record carries.
pub(super) fn retired_in(layout: &Layout, text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (line, front, _, heading) in outline(text) {
        let key = line.split(':').next().unwrap_or("");
        if front && !continues(line) && layout.retired_fields.contains_key(key) {
            out.insert(key.to_string());
        }
        if let Some((name, _)) = heading.and_then(|h| retired_section(layout, h)) {
            out.insert(name.to_string());
        }
    }
    out
}

/// A record's text without the named retired fields and sections, and without
/// its revision date, which a migration moves. A removed section takes the
/// blank lines round it, and nothing else in the text moves.
pub(super) fn without_retired(layout: &Layout, text: &str, gone: &BTreeSet<String>) -> String {
    let mut out: Vec<&str> = Vec::new();
    let (mut retired, mut skipping) = (false, false);
    for (line, front, _, heading) in outline(text) {
        if front {
            if !continues(line) {
                let key = line.split(':').next().unwrap_or("");
                skipping = gone.contains(key) || key == "revised";
            }
            if skipping {
                continue;
            }
        } else if let Some(heading) = heading {
            let was = retired;
            retired = retired_section(layout, heading).is_some_and(|(name, _)| gone.contains(name));
            if retired || was {
                while out.last().is_some_and(|l| l.trim().is_empty()) {
                    out.pop();
                }
                if !retired {
                    out.push("");
                }
            }
        }
        if !retired {
            out.push(line.trim_end_matches('\r'));
        }
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    out.join("\n")
}

pub(super) fn markdown_under(dir: &Path, leave_out: Option<&Path>, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if name.starts_with('.') || SKIP.contains(&name) || Some(path.as_path()) == leave_out {
                continue;
            }
            markdown_under(&path, leave_out, out);
        } else if name.ends_with(".md") {
            out.push(path);
        }
    }
}

/// A top-level key starts a field; an indented line or YAML block-list item
/// continues its value, as a flowed or block list does. Handles LF and CRLF
/// line endings (BUG-1840).
pub(super) fn parse_front_matter(text: &str) -> Option<Vec<Field>> {
    let mut lines = text.lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    let mut fields: Vec<Field> = Vec::new();
    let mut closed = false;
    for (i, line) in lines.enumerate() {
        if line.trim_end() == "---" {
            closed = true;
            break;
        }
        let continued = line.starts_with(' ')
            || line.starts_with('\t')
            || line.starts_with("- ")
            || line.starts_with("-\t")
            || line.trim() == "-";
        match (continued, line.split_once(':')) {
            (false, Some((key, value))) => fields.push(Field {
                key: key.trim().to_string(),
                value: value.trim().to_string(),
                line: i + 2,
            }),
            _ => {
                if let Some(last) = fields.last_mut() {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        if !last.value.is_empty() {
                            last.value
                                .push(if last.key == "tests" { '\n' } else { ' ' });
                        }
                        last.value.push_str(trimmed);
                    }
                }
            }
        }
    }
    closed.then_some(fields)
}

pub(super) fn shown(path: &Path, repository: &Path) -> String {
    let repository = repository
        .canonicalize()
        .unwrap_or_else(|_| repository.to_path_buf());
    let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    match path.strip_prefix(&repository) {
        Ok(relative) => relative.display().to_string(),
        Err(_) => path.display().to_string(),
    }
}

pub(super) fn read_doc(path: PathBuf, repository: &Path) -> Doc {
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let fields = parse_front_matter(&text);
    let shown = shown(&path, repository);
    Doc {
        path,
        relative: String::new(),
        shown,
        text,
        fields,
        kind: None,
        is_index: false,
        part: None,
    }
}

/// The kinds `[record.kinds.<name>]` declares, each held to every general
/// obligation a built-in kind carries, and a finding for each declaration that
/// lacks a fact or names a thing that doesn't exist. A kind whose prefix is
/// unusable is left out, because no file can be told to belong to it
/// (REQ-0666, REQ-0668, REQ-0670).
/// Whether `raw` is a safe single relative path inside `base` (no absolute
/// prefix, no `..`, not a symlink, and canonical path stays inside `base`).
pub(super) fn contained_in(base: &Path, raw: &str) -> Option<PathBuf> {
    use std::path::Component;
    if raw.is_empty() {
        return None;
    }
    let rel = Path::new(raw);
    if rel.is_absolute()
        || rel.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return None;
    }
    let joined = base.join(rel);
    if std::fs::read_link(&joined).is_ok() {
        return None;
    }
    let base_canon = base.canonicalize().ok()?;
    let target_canon = joined.canonicalize().ok()?;
    target_canon
        .starts_with(&base_canon)
        .then_some(target_canon)
}

pub(super) fn declared_kinds(
    repository: &Path,
    layout: &Layout,
    parsed: &Profile,
) -> (Vec<Kind>, Vec<Finding>) {
    let mut kinds: Vec<Kind> = Vec::new();
    let mut findings = Vec::new();
    let Profile::Parsed(data, _) = parsed else {
        return (kinds, findings);
    };
    let Some(declared) = data
        .get("record")
        .and_then(|r| r.get("kinds"))
        .and_then(|k| k.as_table())
    else {
        return (kinds, findings);
    };
    static PREFIX_SHAPE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[A-Z][A-Z0-9]*$").expect("prefix pattern"));
    static KIND_NAME: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[a-z][a-z0-9-]*$").expect("kind name pattern"));
    let finding = |message: String| Finding {
        shown: PROFILE_SHOWN.into(),
        line: None,
        message,
    };
    let mut outranks: Vec<(String, Vec<String>)> = Vec::new();
    for (name, declaration) in declared {
        if !KIND_NAME.is_match(name) {
            findings.push(finding(format!(
                "the kind {name} has an invalid name; use lowercase letters, digits and hyphens"
            )));
            continue;
        }
        let Some(declaration) = declaration.as_table() else {
            findings.push(finding(format!(
                "the kind {name} is not a table; declare it as [record.kinds.{name}]"
            )));
            continue;
        };
        if layout.kinds.iter().any(|k| &k.name == name) {
            findings.push(finding(format!(
                "the kind {name} is the name of a kind the harness ships, and a declaration can't redefine it"
            )));
            continue;
        }
        let text = |key: &str| declaration.get(key).and_then(|v| v.as_str());
        let lifetime = match text("lifetime") {
            Some("record") => Some("record"),
            Some("living") => Some("living"),
            Some(other) => {
                findings.push(finding(format!(
                    "the kind {name} declares lifetime {other}, where a kind is record or living"
                )));
                None
            }
            None => {
                findings.push(finding(format!(
                    "the kind {name} declares no lifetime; state record or living"
                )));
                None
            }
        };
        match text("template") {
            None => findings.push(finding(format!(
                "the kind {name} declares no template; state a path under {TEMPLATES_DIR}"
            ))),
            Some(template) => {
                let normalized = template.replace('\\', "/");
                let under = normalized.strip_prefix(TEMPLATES_DIR);
                let safe_rel = under.is_some_and(|rest| {
                    !rest.is_empty()
                        && Path::new(rest)
                            .components()
                            .all(|c| matches!(c, std::path::Component::Normal(_)))
                });
                if !safe_rel {
                    findings.push(finding(format!(
                        "the kind {name} declares the template {template}, which is not a path under {TEMPLATES_DIR}"
                    )));
                } else {
                    let templates_root = repository.join(TEMPLATES_DIR.trim_end_matches('/'));
                    let rest = under.unwrap_or_default();
                    let target = templates_root.join(rest);
                    if !target.is_file() {
                        findings.push(finding(format!(
                            "the kind {name} declares the template {template}, which doesn't exist"
                        )));
                    } else if contained_in(&templates_root, rest).is_none() {
                        findings.push(finding(format!(
                            "the kind {name} declares the template {template}, which is not a path under {TEMPLATES_DIR}"
                        )));
                    }
                }
            }
        }
        let list: Vec<String> = declaration
            .get("outranks")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        outranks.push((name.clone(), list));
        let Some(prefix) = text("prefix") else {
            findings.push(finding(format!(
                "the kind {name} declares no prefix; state the identifier's prefix"
            )));
            continue;
        };
        if !PREFIX_SHAPE.is_match(prefix) {
            findings.push(finding(format!(
                "the kind {name} declares the prefix {prefix}, which is not capital letters and digits"
            )));
            continue;
        }
        let taken = layout
            .kinds
            .iter()
            .chain(&kinds)
            .find(|k| k.prefix.as_deref() == Some(prefix));
        if let Some(other) = taken {
            findings.push(finding(format!(
                "the kind {name} declares the prefix {prefix}, which the kind {} already uses",
                other.name
            )));
            continue;
        }
        let statuses: &[&str] = if lifetime == Some("living") {
            &["live"]
        } else {
            &["draft", "approved", "withdrawn", "rejected", "superseded"]
        };
        kinds.push(Kind {
            name: name.clone(),
            artifact: name.clone(),
            prefix: Some(prefix.to_string()),
            dir: Some(name.clone()),
            file: None,
            fields: Vec::new(),
            optional_fields: Vec::new(),
            statuses: statuses.iter().map(|s| s.to_string()).collect(),
            sections: Vec::new(),
            draft_sections: Vec::new(),
            first_section: None,
            required_values: Vec::new(),
            forbidden_fields: Vec::new(),
            rules: Vec::new(),
            draft_rules: Vec::new(),
            outranks: Vec::new(),
            archived: false,
            group: None,
            areas: Vec::new(),
        });
    }
    for (name, list) in outranks {
        for entry in &list {
            let known = layout.kinds.iter().any(|k| &k.name == entry)
                || declared.contains_key(entry.as_str());
            if !known || *entry == name {
                findings.push(finding(format!(
                    "the kind {name} outranks {entry}, which names no other kind"
                )));
            }
        }
        if let Some(kind) = kinds.iter_mut().find(|k| k.name == name) {
            kind.outranks = list;
        }
    }
    (kinds, findings)
}

pub(super) fn read_record(layout: Layout, repository: &Path, root: &Path) -> Record {
    let parsed = profile::read(repository);
    let within = declared_root_from(&parsed).unwrap_or_else(|_| "project".into());
    read_record_with_profile(layout, repository, root, &within, &parsed)
}

pub(super) fn read_record_with_profile(
    mut layout: Layout,
    repository: &Path,
    root: &Path,
    within: &str,
    parsed: &Profile,
) -> Record {
    let table = match parsed {
        Profile::Parsed(table, _) => Some(table),
        _ => None,
    };
    let declaration = declaration::resolve(table, &layout);
    declaration.apply(&mut layout);
    let (declared, declarations) = declared_kinds(repository, &layout, parsed);
    layout.kinds.extend(declared);
    let mut paths = Vec::new();
    markdown_under(root, None, &mut paths);
    let mut docs = Vec::new();
    for path in paths {
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let mut doc = read_doc(path.clone(), repository);
        doc.relative = relative.clone();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let parent = relative.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
        doc.is_index = name == layout.index_name;
        doc.kind = layout.kinds.iter().position(|kind| {
            kind.file.as_deref() == Some(relative.as_str()) || (kind.holds(parent) && !doc.is_index)
        });
        if let Some(k) = doc.kind
            && layout.kinds[k].group.as_deref() == Some(bare(doc.value("artifact")))
        {
            for (id, text) in parts_of(&doc.text, &layout.kinds[k].artifact) {
                docs.push(Doc {
                    path: doc.path.clone(),
                    relative: doc.relative.clone(),
                    shown: format!("{}#{id}", doc.shown),
                    fields: parse_front_matter(&text),
                    text,
                    kind: Some(k),
                    is_index: false,
                    part: Some(id),
                });
            }
            continue;
        }
        docs.push(doc);
    }

    let prefixes: Vec<&str> = layout
        .kinds
        .iter()
        .filter_map(|k| k.prefix.as_deref())
        .collect();
    let ids = Regex::new(&format!(r"\b(?:{})-\d{{4}}\b", prefixes.join("|")))
        .expect("identifier pattern");
    Record {
        layout,
        declarations,
        docs,
        repository: repository.to_path_buf(),
        root: root.to_path_buf(),
        within: within.to_string(),
        outside: std::sync::OnceLock::new(),
        ids,
        declaration,
    }
}

/// The sections of a grouped file, each a `## <id>` heading, the `- key: value`
/// lines under it (including indented continuations) and the text after them,
/// written out as a record of its own that carries the file's topic, so every
/// check reads it as it reads a file (ADR-4950, BUG-1840).
pub(super) fn parts_of(text: &str, artifact: &str) -> Vec<(String, String)> {
    static HEADING: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^## ([A-Z][A-Z0-9]*-\d{4})\s*$").expect("part heading pattern")
    });
    static FIELD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^- ([a-z][a-z0-9_-]*): ?(.*)$").expect("part field pattern"));
    let topic = parse_front_matter(text)
        .unwrap_or_default()
        .into_iter()
        .find(|f| f.key == "topic")
        .map(|f| f.value)
        .unwrap_or_default();
    let mut sections: Vec<(String, Vec<&str>)> = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    for line in text.lines() {
        if let Some((mark, len, bare)) = fence_of(line) {
            match fence {
                Some((open, open_len)) if open == mark && len >= open_len && bare => {
                    fence = None;
                }
                None => fence = Some((mark, len)),
                _ => {}
            }
            if let Some((_, lines)) = sections.last_mut() {
                lines.push(line);
            }
            continue;
        }
        if fence.is_none() {
            if let Some(c) = HEADING.captures(line) {
                sections.push((c[1].to_string(), Vec::new()));
                continue;
            }
            if line.starts_with("# ") || line.starts_with("## ") {
                sections.push((String::new(), Vec::new()));
                continue;
            }
        }
        if let Some((_, lines)) = sections.last_mut() {
            lines.push(line);
        }
    }
    sections
        .into_iter()
        .filter(|(id, _)| !id.is_empty())
        .map(|(id, lines)| {
            let mut fields = format!("---\nid: {id}\nartifact: {artifact}\ntopic: {topic}\n");
            let mut rest = lines.iter().skip_while(|l| l.trim().is_empty()).peekable();
            while let Some(c) = rest.peek().and_then(|l| FIELD.captures(l)) {
                let key = c[1].to_string();
                let mut val = c[2].trim_end().to_string();
                rest.next();
                // Indented continuation lines (e.g. Prettier wrapping a long
                // `- imposed:` line) belong to the preceding field value.
                // `tests` preserves line boundaries so per-line YAML comments
                // and block-list items parse without merging into one line.
                if key == "tests" {
                    if val.is_empty() {
                        fields.push_str(&format!("{key}:\n"));
                    } else {
                        fields.push_str(&format!("{key}: {val}\n"));
                    }
                    while let Some(next) = rest.peek() {
                        if (next.starts_with("  ") || next.starts_with('\t'))
                            && !next.trim().is_empty()
                        {
                            fields.push_str(&format!("  {}\n", next.trim()));
                            rest.next();
                        } else {
                            break;
                        }
                    }
                } else {
                    while let Some(next) = rest.peek() {
                        if (next.starts_with("  ") || next.starts_with('\t'))
                            && !next.trim().is_empty()
                        {
                            if !val.is_empty() {
                                val.push(' ');
                            }
                            val.push_str(next.trim());
                            rest.next();
                        } else {
                            break;
                        }
                    }
                    fields.push_str(&format!("{key}: {val}\n"));
                }
            }
            let body: Vec<&str> = rest.copied().collect();
            let text = format!("{fields}---\n\n# {id}\n\n{}\n", trimmed(&body));
            (id, text)
        })
        .collect()
}

/// A grouped file's text with one field of one part set, or `None` where the
/// part carries no such field.
pub(super) fn with_part_field(text: &str, id: &str, key: &str, value: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len() + 16);
    let mut inside = false;
    let mut replaced = false;
    let mut skip_continuations = false;
    let mut fence: Option<(char, usize)> = None;
    let prefix = format!("- {key}:");
    let target_heading = format!("## {id}");
    for line in text.split_inclusive('\n') {
        let content = line.trim_end_matches(['\n', '\r']);
        if skip_continuations {
            if (content.starts_with("  ") || content.starts_with('\t'))
                && !content.trim().is_empty()
            {
                continue;
            }
            skip_continuations = false;
        }
        if let Some((mark, len, bare)) = fence_of(content) {
            match fence {
                Some((open, open_len)) if open == mark && len >= open_len && bare => {
                    fence = None;
                }
                None => fence = Some((mark, len)),
                _ => {}
            }
            out.push_str(line);
            continue;
        }
        if fence.is_none() && (content.starts_with("## ") || content.starts_with("# ")) {
            inside = content.trim_end() == target_heading;
        } else if fence.is_none()
            && inside
            && !replaced
            && content
                .strip_prefix(&prefix)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
        {
            out.push_str(&format!("{prefix} {value}{}", &line[content.len()..]));
            replaced = true;
            skip_continuations = true;
            continue;
        }
        out.push_str(line);
    }
    replaced.then_some(out)
}

/// A grouped file's text without one part's section.
pub(super) fn without_part(text: &str, id: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut inside = false;
    let mut fence: Option<(char, usize)> = None;
    let target_heading = format!("## {id}");
    for line in text.split_inclusive('\n') {
        let content = line.trim_end_matches(['\n', '\r']);
        if let Some((mark, len, bare)) = fence_of(content) {
            match fence {
                Some((open, open_len)) if open == mark && len >= open_len && bare => {
                    fence = None;
                }
                None => fence = Some((mark, len)),
                _ => {}
            }
        } else if fence.is_none() && (content.starts_with("## ") || content.starts_with("# ")) {
            inside = content.trim_end() == target_heading;
        }
        if !inside {
            out.push_str(line);
        }
    }
    out
}

/// Every identifier git has seen under the record's root on any branch: in a
/// file's name, and as a section of a grouped file. A deleted artifact's
/// identifier stays spent and still resolves (ADR-4950). Outside git, or with
/// the root outside the repository, none.
pub(super) fn history_ids(repository: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Ok(within) = declared_root(repository) else {
        return out;
    };
    if Path::new(&within).is_absolute() {
        return out;
    }
    static NAMED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^([A-Z][A-Z0-9]*-\d{4})-").expect("named file pattern"));
    static SECTION: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^[-+]## ([A-Z][A-Z0-9]*-\d{4})\s*$").expect("section pattern")
    });
    let git = |args: &[&str]| {
        profile::reading_git()
            .args(args)
            .current_dir(repository)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    };
    for path in git(&["log", "--all", "--format=", "--name-only", "--", &within]).lines() {
        let name = path.rsplit('/').next().unwrap_or(path);
        if let Some(c) = NAMED.captures(name) {
            out.insert(c[1].to_string());
        }
    }
    let patches = git(&[
        "log",
        "--all",
        "--format=",
        "-p",
        "-G^## [A-Z][A-Z0-9]*-[0-9]{4}",
        "--",
        &within,
    ]);
    for line in patches.lines() {
        if let Some(c) = SECTION.captures(line) {
            out.insert(c[1].to_string());
        }
    }
    out
}

/// Where git history last holds a deleted artifact: the path and the commit
/// that removed it, for a file named by its identifier or a grouped section.
pub(super) fn deleted_at(repository: &Path, id: &str) -> Option<(String, String)> {
    let within = declared_root(repository).ok()?;
    let git = |args: &[&str]| {
        profile::reading_git()
            .args(args)
            .current_dir(repository)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    };
    let mut commit = String::new();
    for line in git(&[
        "log",
        "--all",
        "--diff-filter=D",
        "--format=@%h",
        "--name-only",
        "--",
        &within,
    ])
    .lines()
    {
        if let Some(hash) = line.strip_prefix('@') {
            commit = hash.to_string();
        } else if line
            .rsplit('/')
            .next()
            .is_some_and(|n| n.starts_with(&format!("{id}-")))
        {
            return Some((line.to_string(), commit));
        }
    }
    let pattern = Regex::new(&format!("^-## {}\\s*$", regex::escape(id))).ok()?;
    let mut path = String::new();
    for line in git(&[
        "log",
        "--all",
        "--format=@%h",
        "-p",
        &format!("-G^## {id}"),
        "--",
        &within,
    ])
    .lines()
    {
        if let Some(hash) = line.strip_prefix('@') {
            commit = hash.to_string();
        } else if let Some(file) = line.strip_prefix("--- a/") {
            path = file.to_string();
        } else if pattern.is_match(line) {
            return Some((path, commit));
        }
    }
    None
}

/// What the specifications say of a requirement no decision names: built where
/// one states it outside a `Not built yet` section, not built where one lists
/// it under that section (ADR-4950).
pub(super) enum Stated {
    Built(String),
    Unbuilt(String),
    Unstated,
}

pub(super) fn stated(record: &Record, id: &str) -> Stated {
    let mut by = None;
    for spec in of_kind(record, "specification") {
        let mut level = 0;
        for line in spec.text.lines() {
            let depth = line.chars().take_while(|c| *c == '#').count();
            if depth > 0 && line[depth..].starts_with(' ') {
                if level > 0 && depth <= level {
                    level = 0;
                }
                if line[depth..].trim().eq_ignore_ascii_case("not built yet") {
                    level = depth;
                }
            } else if level > 0 && record.ids.find_iter(line).any(|m| m.as_str() == id) {
                return Stated::Unbuilt(bare(spec.id()).to_string());
            }
        }
        if by.is_none() && requirements_in(record, spec.value("states")).contains(id) {
            by = Some(bare(spec.id()).to_string());
        }
    }
    by.map_or(Stated::Unstated, Stated::Built)
}

/// A requirement's state, where the specifications decide it once no decision
/// names the requirement (ADR-4950).
pub(super) fn state_of(record: &Record, id: &str) -> &'static str {
    let state = requirement_state(
        &closing_records(record, id),
        postponed_by(record, id).as_deref(),
        &violated_by(record, id),
    );
    if state != "named by no decision" {
        return state;
    }
    match stated(record, id) {
        Stated::Built(_) => "closed",
        Stated::Unbuilt(_) => "not built yet",
        Stated::Unstated => state,
    }
}

pub(super) fn line_of(text: &str, offset: usize) -> usize {
    text[..offset].matches('\n').count() + 1
}

pub(super) fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Howard Hinnant's civil-from-days, so the date needs no calendar crate.
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

pub(super) fn bare(value: &str) -> &str {
    let value = value.split(" #").next().unwrap_or(value).trim();
    value.trim_matches('"').trim_matches('\'')
}

/// Strips a YAML inline comment (`#...` at line start or after whitespace,
/// outside quotes) from one line of a `tests` field, rejecting unterminated
/// quotes while leaving `#<test-name>` suffixes and mid-token apostrophes alone.
fn strip_yaml_comment_line(line: &str) -> Result<&str, String> {
    let mut quote: Option<char> = None;
    let mut prev_ws = true;
    let mut at_token_start = true;
    let mut chars = line.char_indices().peekable();
    while let Some((idx, ch)) = chars.next() {
        match quote {
            Some(q) => {
                if (q == '"' && ch == '\\')
                    || (q == '\'' && ch == '\'' && chars.peek().is_some_and(|(_, c)| *c == '\''))
                {
                    chars.next();
                } else if ch == q {
                    quote = None;
                    prev_ws = false;
                    at_token_start = false;
                }
            }
            None => {
                if (ch == '"' || ch == '\'') && at_token_start {
                    quote = Some(ch);
                    prev_ws = false;
                    at_token_start = false;
                } else if ch == '#' && prev_ws {
                    return Ok(&line[..idx]);
                } else {
                    prev_ws = ch.is_whitespace();
                    at_token_start = ch.is_whitespace() || ch == '[' || ch == ',';
                }
            }
        }
    }
    if quote.is_some() {
        return Err("malformed tests list: unterminated quote".to_string());
    }
    Ok(line)
}

/// Parses one quoted or unquoted scalar entry of a `tests` field.
fn parse_test_scalar(s: &str) -> Result<String, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err("tests list contains an empty entry".to_string());
    }
    if t.starts_with('"') || t.starts_with('\'') {
        let mut chars = t.char_indices().peekable();
        let (_, q) = chars.next().unwrap();
        let mut out = String::new();
        let mut closed = None;
        while let Some((idx, ch)) = chars.next() {
            if q == '"' && ch == '\\' {
                if let Some((_, esc)) = chars.next() {
                    out.push(esc);
                } else {
                    return Err("malformed tests list: unterminated quote".to_string());
                }
            } else if q == '\'' && ch == '\'' && chars.peek().is_some_and(|(_, c)| *c == '\'') {
                chars.next();
                out.push('\'');
            } else if ch == q {
                closed = Some(idx + ch.len_utf8());
                break;
            } else {
                out.push(ch);
            }
        }
        let Some(end) = closed else {
            return Err("malformed tests list: unterminated quote".to_string());
        };
        if !t[end..].trim().is_empty() {
            return Err("malformed tests list: unexpected text after closing quote".to_string());
        }
        let trimmed = out.trim();
        if trimmed.is_empty() {
            return Err("tests list contains an empty entry".to_string());
        }
        return Ok(trimmed.to_string());
    }
    if t.contains('[') || t.contains(']') {
        return Err("malformed tests list: unexpected bracket in entry".to_string());
    }
    if t.contains('"') {
        return Err("malformed tests list: unexpected quote in entry".to_string());
    }
    Ok(t.to_string())
}

/// Parses a requirement's `tests` field into its entries (`<path>` or
/// `<path>#<test-name>`), preserving `#` inside entries while stripping
/// YAML comments (`#...` at line start or after whitespace) outside quotes
/// (ADR-5040, REQ-4304).
pub(super) fn parse_test_entries(raw: &str) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for line in raw.lines() {
        let stripped = strip_yaml_comment_line(line)?.trim();
        if !stripped.is_empty() {
            lines.push(stripped);
        }
    }
    if lines.is_empty() {
        return Ok(Vec::new());
    }
    if lines[0] == "-" || lines[0].starts_with("- ") || lines[0].starts_with("-\t") {
        let mut out = Vec::with_capacity(lines.len());
        for line in lines {
            let Some(rest) = line.strip_prefix('-').and_then(|r| {
                if r.is_empty() {
                    Some("")
                } else {
                    r.strip_prefix([' ', '\t'])
                }
            }) else {
                return Err(
                    "malformed tests list: block list lines must begin with `- `".to_string(),
                );
            };
            out.push(parse_test_scalar(rest)?);
        }
        return Ok(out);
    }
    let joined = lines.join(" ");
    if let Some(after_open) = joined.strip_prefix('[') {
        let mut chars = after_open.char_indices().peekable();
        let mut out = Vec::new();
        loop {
            while chars.peek().is_some_and(|(_, c)| c.is_whitespace()) {
                chars.next();
            }
            match chars.peek().copied() {
                None => return Err("malformed tests list: missing closing `]`".to_string()),
                Some((_, ']')) => {
                    let (idx, _) = chars.next().unwrap();
                    if !after_open[idx + 1..].trim().is_empty() {
                        return Err("malformed tests list: unexpected text after `]`".to_string());
                    }
                    return Ok(out);
                }
                Some((_, ',')) => {
                    return Err("tests list contains an empty entry".to_string());
                }
                Some((_, q @ ('"' | '\''))) => {
                    chars.next();
                    let mut item = String::new();
                    let mut closed = false;
                    while let Some((_, ch)) = chars.next() {
                        if q == '"' && ch == '\\' {
                            if let Some((_, esc)) = chars.next() {
                                item.push(esc);
                            } else {
                                return Err("malformed tests list: unterminated quote".to_string());
                            }
                        } else if q == '\''
                            && ch == '\''
                            && chars.peek().is_some_and(|(_, c)| *c == '\'')
                        {
                            chars.next();
                            item.push('\'');
                        } else if ch == q {
                            closed = true;
                            break;
                        } else {
                            item.push(ch);
                        }
                    }
                    if !closed {
                        return Err("malformed tests list: unterminated quote".to_string());
                    }
                    let trimmed = item.trim();
                    if trimmed.is_empty() {
                        return Err("tests list contains an empty entry".to_string());
                    }
                    out.push(trimmed.to_string());
                }
                Some(_) => {
                    let mut item = String::new();
                    while let Some(&(_, ch)) = chars.peek() {
                        if ch == ',' || ch == ']' {
                            break;
                        }
                        if ch == '[' {
                            return Err(
                                "malformed tests list: unexpected `[` inside list".to_string()
                            );
                        }
                        if ch == '"' {
                            return Err(
                                "malformed tests list: unexpected quote inside entry".to_string()
                            );
                        }
                        item.push(ch);
                        chars.next();
                    }
                    let trimmed = item.trim();
                    if trimmed.is_empty() {
                        return Err("tests list contains an empty entry".to_string());
                    }
                    out.push(trimmed.to_string());
                }
            }
            while chars.peek().is_some_and(|(_, c)| c.is_whitespace()) {
                chars.next();
            }
            match chars.peek().copied() {
                Some((_, ',')) => {
                    chars.next();
                }
                Some((_, ']')) => {}
                None => return Err("malformed tests list: missing closing `]`".to_string()),
                Some(_) => {
                    return Err("malformed tests list: expected `,` or `]`".to_string());
                }
            }
        }
    }
    if lines.len() > 1 {
        return Err(
            "malformed tests list: multiple lines require `[...]` or `- ` items".to_string(),
        );
    }
    Ok(vec![parse_test_scalar(lines[0])?])
}

/// The parsed `tests` entries of `doc`, or `None` when the field is absent.
pub(super) fn test_links(doc: &Doc) -> Option<Vec<String>> {
    let field = doc.field("tests")?;
    Some(parse_test_entries(&field.value).unwrap_or_default())
}

/// Identifier to the document that carries it, first one wins.
pub(super) fn known(record: &Record) -> BTreeMap<String, &Doc> {
    let mut out = BTreeMap::new();
    for doc in &record.docs {
        if let Some(kind) = doc.kind.map(|k| &record.layout.kinds[k])
            && kind.prefix.is_some()
            && !doc.id().is_empty()
        {
            out.entry(bare(doc.id()).to_string()).or_insert(doc);
        }
    }
    out
}

pub(super) fn of_kind<'a>(record: &'a Record, name: &str) -> Vec<&'a Doc> {
    let Some(k) = record
        .layout
        .kinds
        .iter()
        .position(|kind| kind.name == name)
    else {
        return Vec::new();
    };
    record.docs.iter().filter(|d| d.kind == Some(k)).collect()
}

/// The index of a document's first line after its front matter.
pub(super) fn body_start(doc: &Doc) -> usize {
    if !doc.text.starts_with("---") {
        return 0;
    }
    doc.text
        .lines()
        .enumerate()
        .skip(1)
        .find(|(_, l)| l.trim_end() == "---")
        .map(|(i, _)| i + 1)
        .unwrap_or(0)
}

pub(super) fn requirements_in(record: &Record, text: &str) -> BTreeSet<String> {
    record
        .ids
        .find_iter(text)
        .map(|m| m.as_str())
        .filter(|id| id.starts_with("REQ-"))
        .map(str::to_string)
        .collect()
}

pub(super) fn is_draft(doc: &Doc) -> bool {
    bare(doc.value("status")) == "draft"
}

/// The lines of a `## <name>` section, with their line numbers.
/// The entries of a front matter list written `[a, b]` or as one bare word.
pub(super) fn listed(value: &str) -> Vec<String> {
    bare(value)
        .trim_matches(|c: char| c == '[' || c == ']' || c.is_whitespace())
        .split(',')
        .map(|item| item.trim().trim_matches('"').trim_matches('\'').to_string())
        .filter(|item| !item.is_empty())
        .collect()
}

/// The lower-case words of a text, split on anything not alphanumeric.
pub(super) fn words_of(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Whether `words` occur in `heading` as a run of whole words.
pub(super) fn contains_run(heading: &[String], words: &[String]) -> bool {
    !words.is_empty() && heading.windows(words.len()).any(|run| run == words)
}

/// The words of every heading in every specification, outside a fenced block
/// (REQ-2254).
pub(super) fn framing_headings(record: &Record) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    for spec in of_kind(record, "specification") {
        let mut fenced = false;
        for line in spec.text.lines() {
            if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
                fenced = !fenced;
            } else if !fenced && line.starts_with('#') {
                out.push(words_of(line.trim_start_matches('#')));
            }
        }
    }
    out
}

pub(super) fn section_lines<'a>(doc: &'a Doc, name: &str) -> Vec<(usize, &'a str)> {
    let mut out = Vec::new();
    let mut inside = false;
    for (i, line) in doc.text.lines().enumerate() {
        if let Some(heading) = line.strip_prefix("## ") {
            inside = heading.trim() == name;
            continue;
        }
        if inside {
            out.push((i + 1, line));
        }
    }
    out
}

/// A requirement's statement: the paragraph under its heading, with its line.
pub(super) fn statement(doc: &Doc) -> Option<(usize, String)> {
    let lines: Vec<&str> = doc.text.lines().collect();
    let heading = lines.iter().position(|l| l.starts_with("# "))?;
    let start = (heading + 1..lines.len()).find(|&i| !lines[i].trim().is_empty())?;
    let end = (start..lines.len())
        .find(|&i| lines[i].trim().is_empty())
        .unwrap_or(lines.len());
    Some((start + 1, lines[start..end].join(" ")))
}

/// The most words a vision runs to (SPC-1230).
pub(super) const VISION_WORDS: usize = 2000;

/// The text with each fenced line blanked, so offsets and lines stay.
pub(super) fn without_fences(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut fence: Option<(char, usize)> = None;
    for line in text.split_inclusive('\n') {
        let content = line.trim_end_matches(['\n', '\r']);
        let is_fence = if let Some((mark, len, bare)) = fence_of(content) {
            match fence {
                Some((open, open_len)) if open == mark && len >= open_len && bare => {
                    fence = None;
                    true
                }
                None => {
                    fence = Some((mark, len));
                    true
                }
                _ => false,
            }
        } else {
            false
        };
        if is_fence || fence.is_some() {
            out.extend(line.chars().map(|c| if c == '\n' { '\n' } else { ' ' }));
        } else {
            out.push_str(line);
        }
    }
    out
}

/// Whether `phrase` occurs in `text` as whole words.
pub(super) fn has_word(text: &str, phrase: &str) -> bool {
    text.match_indices(phrase).any(|(at, found)| {
        let before = text[..at].chars().next_back();
        let after = text[at + found.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

pub(super) fn approved(doc: &Doc) -> bool {
    matches!(bare(doc.value("status")), "approved" | "done")
}

pub(super) fn kind_of<'a>(record: &'a Record, doc: &Doc) -> &'a str {
    doc.kind
        .map(|k| record.layout.kinds[k].name.as_str())
        .unwrap_or("artifact")
}

/// Whether a record carries a plan with something in it (REQ-3672).
pub(super) fn has_plan(doc: &Doc) -> bool {
    section_lines(doc, "Plan")
        .iter()
        .any(|(_, line)| !line.trim().is_empty())
}

/// Whether a stored status is a decision a person makes. It is any status but
/// `draft`, and any but `live` in a living kind, because a specification is
/// `live` from its first draft and that marks no approval. A record with no
/// status has decided nothing.
#[cfg(feature = "loop")]
pub(super) fn decided(kind: &Kind, status: &str) -> bool {
    !status.is_empty()
        && status != "draft"
        && !(status == "live" && kind.statuses.iter().any(|s| s == "live"))
}

pub(super) fn count(n: usize, noun: &str) -> String {
    if noun == "research" {
        return format!("{n} research record{}", if n == 1 { "" } else { "s" });
    }
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

pub(super) fn title(doc: &Doc) -> String {
    let heading = doc
        .text
        .lines()
        .find(|l| l.starts_with("# "))
        .unwrap_or("# ")
        .trim_start_matches("# ");
    // A decision's heading carries its number, "1130. The chain ...".
    heading
        .split_once(". ")
        .filter(|(n, _)| n.chars().all(|c| c.is_ascii_digit()))
        .map(|(_, t)| t)
        .unwrap_or(heading)
        .to_string()
}

/// Where one decision stands in the chain, and what comes next.
pub(super) fn position(record: &Record, decision: &Doc) -> String {
    let id = bare(decision.id());
    if bare(decision.value("status")) == "done" {
        return format!("closed: {id}");
    }
    let postponed = requirements_in(record, decision.value("postpones"));
    if requirements_in(record, decision.value("addresses")).is_empty() && !postponed.is_empty() {
        return format!(
            "postponing: {}, listed under Postponed",
            count(postponed.len(), "requirement")
        );
    }
    if has_plan(decision) {
        format!("next: implement {id}")
    } else {
        format!("waiting: {id} carries no plan")
    }
}

pub(super) fn gate_of(kind: &str) -> &'static str {
    match kind {
        "research" => "the research gate",
        "requirement" => "the requirements gate",
        "decision" => "the design gate",
        "defect" => "triage",
        _ => "approval",
    }
}

/// Lines with the blank ones at either end removed, joined as they stood.
pub(super) fn trimmed(lines: &[&str]) -> String {
    let start = lines.iter().position(|l| !l.trim().is_empty());
    let end = lines.iter().rposition(|l| !l.trim().is_empty());
    match (start, end) {
        (Some(start), Some(end)) => lines[start..=end].join("\n"),
        _ => String::new(),
    }
}

/// A section's text, copied as it stands.
pub(super) fn section_text(doc: &Doc, name: &str) -> String {
    let lines: Vec<&str> = section_lines(doc, name)
        .into_iter()
        .map(|(_, l)| l)
        .collect();
    trimmed(&lines)
}

/// The text under a document's title: up to its first section where `whole`
/// is false, and to its end where it is true.
pub(super) fn under_title(doc: &Doc, whole: bool) -> String {
    let lines: Vec<&str> = doc.text.lines().collect();
    let Some(heading) = lines.iter().position(|l| l.starts_with("# ")) else {
        return String::new();
    };
    let rest = &lines[heading + 1..];
    let end = if whole {
        rest.len()
    } else {
        rest.iter()
            .position(|l| l.starts_with("## "))
            .unwrap_or(rest.len())
    };
    trimmed(&rest[..end])
}

/// Prints one copy from the record inside a fence longer than any run of
/// backticks in it, so the copy reaches the agent byte for byte (REQ-0814).
pub(super) fn quote(from: &str, text: &str) {
    if text.is_empty() {
        return;
    }
    let mut longest = 0;
    let mut run = 0;
    for c in text.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let fence = "`".repeat((longest + 1).max(3));
    say!("from {from}");
    say!("{fence}text");
    say!("{text}");
    say!("{fence}");
    say!();
}
