// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Layout schema and record-root loading (ADR-5020, REQ-5206).

#![cfg_attr(not(feature = "record"), allow(dead_code))]
#[allow(unused_imports)]
use super::*;

pub(crate) struct Kind {
    pub(crate) name: String,
    pub(crate) artifact: String,
    pub(crate) prefix: Option<String>,
    pub(crate) dir: Option<String>,
    pub(crate) file: Option<String>,
    pub(crate) fields: Vec<String>,
    /// Fields the kind may carry and no check requires (ADR-2630).
    pub(crate) optional_fields: Vec<String>,
    pub(crate) statuses: Vec<String>,
    pub(crate) sections: Vec<String>,
    pub(crate) draft_sections: Vec<String>,
    pub(crate) first_section: Option<String>,
    pub(crate) required_values: Vec<String>,
    pub(crate) forbidden_fields: Vec<String>,
    pub(crate) rules: Vec<String>,
    pub(crate) draft_rules: Vec<String>,
    /// The kinds this one wins over where two artifacts disagree. Only a
    /// kind the repository declares carries any (REQ-0667).
    pub(crate) outranks: Vec<String>,
    /// A retired kind, read and cited and never written (ADR-3090).
    pub(crate) archived: bool,
    /// The `artifact` of a file that holds several of the kind, one a section
    /// headed by its identifier (ADR-4950).
    pub(crate) group: Option<String>,
    /// The area folders inside `dir`, each holding this kind only (SPC-1410).
    pub(crate) areas: Vec<String>,
}

impl Kind {
    /// Whether a file whose directory under the record's root is `parent` is
    /// one of this kind's: in its directory or in one of its area folders.
    pub(crate) fn holds(&self, parent: &str) -> bool {
        let Some(dir) = self.dir.as_deref() else {
            return false;
        };
        parent == dir
            || self.areas.iter().any(|area| {
                parent.strip_prefix(dir).and_then(|r| r.strip_prefix('/')) == Some(area)
            })
    }
}

pub(crate) struct Layout {
    pub(crate) fields: Vec<String>,
    pub(crate) relations: Vec<String>,
    pub(crate) index_name: String,
    pub(crate) kinds: Vec<Kind>,
    pub(crate) retired_fields: BTreeMap<String, String>,
    pub(crate) retired_statuses: BTreeMap<String, String>,
    pub(crate) retired_sections: BTreeMap<String, String>,
    /// Phrases that name an earlier version, which a specification doesn't carry.
    pub(crate) history_phrases: Vec<String>,
}

/// Where the layout is: `MEOW_LAYOUT`, or `lib/layout.toml` in the unit this
/// binary ships in.
pub(super) fn layout_path() -> Result<PathBuf, String> {
    match std::env::var_os("MEOW_LAYOUT") {
        Some(path) => Ok(PathBuf::from(path)),
        None => {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            // The binary sits at <unit>/bin/<target>/paw.
            let unit = exe.parent().and_then(Path::parent).and_then(Path::parent);
            Ok(unit
                .ok_or("the binary is not inside a unit")?
                .join("lib")
                .join("layout.toml"))
        }
    }
}

/// The layout from `MEOW_LAYOUT`, or from the unit this binary ships in.
pub(crate) fn load_layout() -> Result<Layout, String> {
    let path = layout_path()?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let data: toml::Table = text
        .parse()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let strings = |table: &toml::Table, key: &str| -> Vec<String> {
        table
            .get(key)
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    let string = |table: &toml::Table, key: &str| {
        table.get(key).and_then(|v| v.as_str()).map(str::to_string)
    };
    let mut kinds = Vec::new();
    for entry in data
        .get("kind")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
    {
        let Some(table) = entry.as_table() else {
            continue;
        };
        kinds.push(Kind {
            name: string(table, "name").unwrap_or_default(),
            artifact: string(table, "artifact").unwrap_or_default(),
            prefix: string(table, "prefix"),
            dir: string(table, "dir"),
            file: string(table, "file"),
            fields: strings(table, "fields"),
            optional_fields: strings(table, "optional_fields"),
            statuses: strings(table, "statuses"),
            sections: strings(table, "sections"),
            draft_sections: strings(table, "draft_sections"),
            first_section: string(table, "first_section"),
            required_values: strings(table, "required_values"),
            forbidden_fields: strings(table, "forbidden_fields"),
            rules: strings(table, "rules"),
            draft_rules: strings(table, "draft_rules"),
            outranks: Vec::new(),
            archived: table
                .get("archived")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            group: string(table, "group"),
            areas: Vec::new(),
        });
    }
    let retired = |key: &str| -> BTreeMap<String, String> {
        data.get("retired")
            .and_then(|r| r.get(key))
            .and_then(|t| t.as_table())
            .map(|t| {
                t.iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
                    .collect()
            })
            .unwrap_or_default()
    };
    Ok(Layout {
        fields: strings(&data, "fields"),
        relations: strings(&data, "relations"),
        index_name: string(&data, "index_name").unwrap_or_else(|| "README.md".into()),
        kinds,
        retired_fields: retired("fields"),
        retired_statuses: retired("statuses"),
        retired_sections: retired("sections"),
        history_phrases: strings(&data, "history_phrases"),
    })
}

pub(super) fn record_root(repository: &Path) -> Result<PathBuf, String> {
    Ok(repository.join(declared_root(repository)?))
}

/// The record's root from an already-read profile, or `project`.
pub(super) fn declared_root_from(parsed: &Profile) -> Result<String, String> {
    let declared = match parsed {
        Profile::Parsed(data, _) => data
            .get("record")
            .and_then(|r| r.as_table())
            .and_then(|r| r.get("root"))
            .and_then(|r| r.as_str())
            .map(str::to_string),
        Profile::Unparseable(reason) => return Err(format!("the profile can't be read: {reason}")),
        Profile::Absent => None,
    };
    Ok(declared.unwrap_or_else(|| "project".into()))
}

/// The record's root as the profile declares it, `[record] root`, or
/// `project`.
pub(crate) fn declared_root(repository: &Path) -> Result<String, String> {
    declared_root_from(&profile::read(repository))
}
