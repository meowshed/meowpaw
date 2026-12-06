// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! The record a repository declares kind by kind: whether each kind is in
//! use, where it comes from, where its files sit and where it is mirrored,
//! resolved against the layout's defaults (SPC-1410, ADR-4970).

use super::{CLEAN, FOUND, Layout};
use crate::profile::{self, DECLARED_KINDS, Profile};

/// Whether a value came from the profile or from the layout's default.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Origin {
    Default,
    Declared,
}

impl Origin {
    fn word(self) -> &'static str {
        match self {
            Origin::Default => "default",
            Origin::Declared => "declared",
        }
    }
}

pub(crate) struct Setting<T> {
    pub(crate) value: T,
    pub(crate) origin: Origin,
}

/// One kind as the profile declares it, each value resolved.
pub(crate) struct Declared {
    pub(crate) name: &'static str,
    pub(crate) enabled: Setting<bool>,
    pub(crate) source: Setting<String>,
    pub(crate) dir: Setting<String>,
    pub(crate) areas: Setting<Vec<String>>,
    /// The `select` table's keys and values, in the order the profile gives.
    pub(crate) select: Vec<(String, String)>,
    /// The connections the kind is mirrored to.
    pub(crate) mirrors: Vec<String>,
}

pub(crate) struct Declaration {
    /// Each connection under `[sources]`, with its kind.
    pub(crate) connections: Vec<(String, String)>,
    pub(crate) kinds: Vec<Declared>,
    /// Each key the chain can't run with, and why (SPC-1410 "What `paw`
    /// refuses").
    pub(crate) refused: Vec<String>,
}

/// The source that means this repository's record root.
pub(crate) const FILES: &str = "files";

/// The kinds of connection, each of which can create an artifact, update it,
/// keep its metadata and name each of its versions (SPC-1410).
const CONNECTION_KINDS: [&str; 4] = ["repository", "jira", "confluence", "github"];

/// The kinds the method writes, which only a source that keeps them may hold
/// (REQ-5734).
const WRITTEN: [&str; 3] = ["research", "decision", "defect"];

/// Whether `area` names a folder inside its kind's directory: relative, and
/// never climbing out.
fn inside(area: &str) -> bool {
    !area.is_empty()
        && std::path::Path::new(area)
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
}

/// Each key of `kind` the chain can't run with, and why (SPC-1410 "What `paw`
/// refuses").
fn refusals(kind: &Declared, connections: &[(String, String)]) -> Vec<String> {
    let name = kind.name;
    let mut out = Vec::new();
    if name == "decision" && !kind.enabled.value {
        out.push(
            "record.decision.enabled: decisions can't be out of use while design and the steps after it are, because the plan the implement step follows lives in a decision, and no profile key takes those steps out of use"
                .to_string(),
        );
    }
    let source = kind.source.value.as_str();
    if source != FILES {
        match connections.iter().find(|(n, _)| n == source) {
            None => out.push(format!(
                "record.{name}.source: names {source}, which no [sources.{source}] declares"
            )),
            Some((_, of)) if WRITTEN.contains(&name) && !CONNECTION_KINDS.contains(&of.as_str()) => {
                out.push(format!(
                    "record.{name}.source: names {source}, a connection of kind {of}, which can't be shown to create, update, keep the metadata of and name each version of the {name} records the method writes"
                ))
            }
            Some(_) => {}
        }
    }
    for area in kind.areas.value.iter().filter(|a| !inside(a)) {
        out.push(format!(
            "record.{name}.areas: {area} sits outside the kind's directory {}",
            kind.dir.value
        ));
    }
    for mirror in &kind.mirrors {
        if !connections.iter().any(|(n, _)| n == mirror) {
            out.push(format!(
                "record.{name}.mirror.{mirror}: names {mirror}, which no [sources.{mirror}] declares"
            ));
        }
    }
    out
}

fn strings(value: &toml::Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|v| v.as_str().map(str::to_string))
        .collect()
}

/// The declaration in `table`, the profile, with each kind's directory taken
/// from `layout` where the profile names none. A profile with no `[sources]`
/// and no `[record.<kind>]` table resolves to the layout unchanged.
pub(crate) fn resolve(table: Option<&toml::Table>, layout: &Layout) -> Declaration {
    resolve_with(table, |name| {
        layout
            .kinds
            .iter()
            .find(|k| k.name == name)
            .and_then(|k| k.dir.clone())
            .unwrap_or_default()
    })
}

/// The declaration in `table`, the profile, with each kind's directory taken
/// from `default_dir` where the profile names none, for a reader that has no
/// layout to hand.
pub(crate) fn resolve_with(
    table: Option<&toml::Table>,
    default_dir: impl Fn(&str) -> String,
) -> Declaration {
    let empty = toml::Table::new();
    let table = table.unwrap_or(&empty);
    let mut refused = Vec::new();
    let mut connections = Vec::new();
    if let Some(sources) = table.get("sources").and_then(|s| s.as_table()) {
        for (name, connection) in sources {
            let kind = connection
                .get("kind")
                .and_then(|k| k.as_str())
                .unwrap_or_default();
            if kind.is_empty() {
                refused.push(format!(
                    "sources.{name}.kind: declares no kind; state {}",
                    CONNECTION_KINDS.join(", ")
                ));
            } else if !CONNECTION_KINDS.contains(&kind) {
                refused.push(format!(
                    "sources.{name}.kind: is {kind}, where a connection is one of {}",
                    CONNECTION_KINDS.join(", ")
                ));
            }
            connections.push((name.clone(), kind.to_string()));
        }
    }
    let record = table.get("record").and_then(|r| r.as_table());
    let mut kinds = Vec::new();
    for name in DECLARED_KINDS {
        let declared = record.and_then(|r| r.get(name)).and_then(|d| d.as_table());
        let get = |key: &str| declared.and_then(|d| d.get(key));
        let key = |k: &str| format!("record.{name}.{k}");
        let enabled = match get("enabled") {
            None => Setting {
                value: true,
                origin: Origin::Default,
            },
            Some(value) => match value.as_bool() {
                Some(value) => Setting {
                    value,
                    origin: Origin::Declared,
                },
                None => {
                    refused.push(format!("{}: is neither true nor false", key("enabled")));
                    Setting {
                        value: true,
                        origin: Origin::Declared,
                    }
                }
            },
        };
        let text = |k: &str, default: String, refused: &mut Vec<String>| match get(k) {
            None => Setting {
                value: default,
                origin: Origin::Default,
            },
            Some(value) => match value.as_str() {
                Some(text) => Setting {
                    value: text.to_string(),
                    origin: Origin::Declared,
                },
                None => {
                    refused.push(format!("{}: is not a string", key(k)));
                    Setting {
                        value: default,
                        origin: Origin::Declared,
                    }
                }
            },
        };
        let source = text("source", FILES.to_string(), &mut refused);
        let dir = text("dir", default_dir(name), &mut refused);
        let areas = match get("areas") {
            None => Setting {
                value: Vec::new(),
                origin: Origin::Default,
            },
            Some(value) => {
                let list = strings(value).unwrap_or_else(|| {
                    refused.push(format!("{}: is not a list of folders", key("areas")));
                    Vec::new()
                });
                Setting {
                    value: list,
                    origin: Origin::Declared,
                }
            }
        };
        let select = get("select")
            .and_then(|s| s.as_table())
            .map(|s| {
                s.iter()
                    .map(|(k, v)| {
                        let shown = v.as_str().map(str::to_string).unwrap_or(v.to_string());
                        (k.clone(), shown)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mirrors = get("mirror")
            .and_then(|m| m.as_table())
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        let declared = Declared {
            name,
            enabled,
            source,
            dir,
            areas,
            select,
            mirrors,
        };
        refused.extend(refusals(&declared, &connections));
        kinds.push(declared);
    }
    Declaration {
        connections,
        kinds,
        refused,
    }
}

impl Declaration {
    /// Why the `name` kind can't be read from this repository's files, naming
    /// the key that decides it, or `None` where it can (SPC-1410 "Steps and
    /// checks").
    pub(crate) fn unavailable(&self, name: &str) -> Option<String> {
        let kind = self.kinds.iter().find(|k| k.name == name)?;
        if !kind.enabled.value {
            return Some(format!(
                "record.{name}.enabled is false, which takes the {name} kind out of use"
            ));
        }
        let source = kind.source.value.as_str();
        (source != FILES).then(|| {
            format!(
                "record.{name}.source names {source}, and reading a {name} from a source other than this repository's files is not built yet: ADR-4970 leaves it to a later decision"
            )
        })
    }

    /// Whether the `name` kind is out of use, rather than sourced elsewhere.
    pub(crate) fn out_of_use(&self, name: &str) -> bool {
        self.kinds
            .iter()
            .any(|k| k.name == name && !k.enabled.value)
    }

    /// The folders under the record's root that hold the `name` kind's files:
    /// its directory, then each of its areas inside it, and none where the
    /// kind isn't read from this repository's files.
    pub(crate) fn folders(&self, name: &str) -> Vec<String> {
        let Some(kind) = self.kinds.iter().find(|k| k.name == name) else {
            return Vec::new();
        };
        if self.unavailable(name).is_some() {
            return Vec::new();
        }
        let dir = kind.dir.value.trim_end_matches('/');
        std::iter::once(dir.to_string())
            .chain(
                kind.areas
                    .value
                    .iter()
                    .map(|area| format!("{dir}/{}", area.trim_end_matches('/'))),
            )
            .collect()
    }

    /// Moves each kind sourced from files to the directory and the areas the
    /// profile declares, and its index with it where the index sits in that
    /// directory.
    pub(crate) fn apply(&self, layout: &mut Layout) {
        for declared in &self.kinds {
            let Some(kind) = layout.kinds.iter_mut().find(|k| k.name == declared.name) else {
                continue;
            };
            if self.unavailable(declared.name).is_some() {
                // No file here is the kind's, so none is read as one, and an
                // index in its directory indexes nothing.
                if let Some(old) = kind.dir.take()
                    && kind
                        .index
                        .as_deref()
                        .is_some_and(|index| index.starts_with(&format!("{old}/")))
                {
                    kind.index = None;
                }
                continue;
            }
            let dir = declared.dir.value.trim_end_matches('/').to_string();
            if let Some(old) = kind.dir.as_deref()
                && let Some(rest) = kind
                    .index
                    .as_deref()
                    .and_then(|index| index.strip_prefix(&format!("{old}/")))
            {
                kind.index = Some(format!("{dir}/{rest}"));
            }
            kind.dir = Some(dir);
            kind.areas = declared
                .areas
                .value
                .iter()
                .map(|area| area.trim_end_matches('/').to_string())
                .collect();
        }
    }
}

/// The declaration of the repository at `repository`, against `layout`.
pub(crate) fn read(repository: &std::path::Path, layout: &Layout) -> Declaration {
    match profile::read(repository) {
        Profile::Parsed(table, _) => resolve(Some(&table), layout),
        _ => resolve(None, layout),
    }
}

fn shown<T>(setting: &Setting<T>, value: String) -> String {
    format!("{value} ({})", setting.origin.word())
}

fn listed(items: &[String]) -> String {
    if items.is_empty() {
        "none".to_string()
    } else {
        items.join(", ")
    }
}

/// `paw record`: the declaration as `paw` resolved it, one block a kind with
/// each value marked declared or default, and each refusal.
pub(crate) fn record(rest: &[String]) -> u8 {
    if !rest.is_empty() {
        eprintln!("usage: paw record");
        return super::USAGE;
    }
    let repository = profile::repository_root();
    super::report_profile(&repository);
    let layout = match super::load_layout() {
        Ok(layout) => layout,
        Err(reason) => {
            say!("paw record: the declaration was not read: {reason}");
            return super::UNCHECKED;
        }
    };
    let declaration = read(&repository, &layout);
    for (name, kind) in &declaration.connections {
        say!("connection: {name} ({kind})");
    }
    for kind in &declaration.kinds {
        say!("{}:", kind.name);
        say!(
            "  enabled: {}",
            shown(&kind.enabled, kind.enabled.value.to_string())
        );
        say!(
            "  source: {}",
            shown(&kind.source, kind.source.value.clone())
        );
        say!("  dir: {}", shown(&kind.dir, kind.dir.value.clone()));
        say!("  areas: {}", shown(&kind.areas, listed(&kind.areas.value)));
        if !kind.select.is_empty() {
            let pairs: Vec<String> = kind
                .select
                .iter()
                .map(|(k, v)| format!("{k} = {v}"))
                .collect();
            say!("  select: {} (declared)", pairs.join(", "));
        }
        let origin = if kind.mirrors.is_empty() {
            Origin::Default
        } else {
            Origin::Declared
        };
        say!("  mirrors: {} ({})", listed(&kind.mirrors), origin.word());
    }
    for refusal in &declaration.refused {
        say!("paw record: refused: {refusal}");
    }
    if declaration.refused.is_empty() {
        CLEAN
    } else {
        FOUND
    }
}
