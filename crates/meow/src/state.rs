// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Shared run-state directory resolution outside the repository (ADR-5020,
//! REQ-2960, REQ-5202).
//!
//! Every unit that stores run state outside the working tree resolves the base
//! directory through this module so `MEOWPAW_STATE=off`, `MEOWPAW_STATE_DIR`,
//! `XDG_STATE_HOME`, `LOCALAPPDATA` (Windows) and `HOME/.local/state` behave
//! identically across every subcommand. This module performs zero writes.

#![allow(dead_code)]

use std::path::PathBuf;

/// Whether `MEOWPAW_STATE=off` forbids every write outside the repository (REQ-2960).
pub(crate) fn is_off() -> bool {
    std::env::var("MEOWPAW_STATE").is_ok_and(|v| v == "off")
}

/// Human-readable reason why no run-state directory is available.
pub(crate) fn no_state_reason() -> &'static str {
    if is_off() {
        "state writing is off (MEOWPAW_STATE=off)"
    } else {
        "no state directory: set XDG_STATE_HOME, MEOWPAW_STATE_DIR or HOME"
    }
}

/// Base directory holding all meowpaw run state outside the repository.
pub(crate) fn root() -> Result<PathBuf, &'static str> {
    if is_off() {
        return Err("state writing is off (MEOWPAW_STATE=off)");
    }
    let set = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(moved) = set("MEOWPAW_STATE_DIR") {
        return Ok(moved);
    }
    let base = set("XDG_STATE_HOME")
        .or_else(|| {
            if cfg!(windows) {
                set("LOCALAPPDATA")
            } else {
                set("HOME").map(|home| home.join(".local").join("state"))
            }
        })
        .ok_or("no state directory: set XDG_STATE_HOME, MEOWPAW_STATE_DIR or HOME")?;
    Ok(base.join("meowpaw"))
}

/// Named subdirectory beneath the run-state root (e.g. `evidence`, `runs`, `route`, `packs`).
pub(crate) fn subdir(name: &str) -> Result<PathBuf, &'static str> {
    Ok(root()?.join(name))
}
