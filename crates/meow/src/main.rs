// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! The one tool every unit's program is a subcommand of (ADR-1110).
//!
//! Each subcommand sits behind the feature of the unit that ships it, so a
//! unit's binary carries its own code and nothing of another unit's
//! (REQ-0076). SPC-1080 states the crate; each subcommand's behaviour is its
//! unit's specification.

#[cfg(any(feature = "git", feature = "github"))]
mod attended;
#[cfg(feature = "author")]
mod author;
#[cfg(feature = "csharp")]
mod csharp;
#[cfg(any(
    feature = "verbs",
    feature = "loop",
    feature = "mise",
    feature = "gotask",
    feature = "markdown",
    feature = "rust",
    feature = "go",
    feature = "python",
    feature = "typescript",
    feature = "csharp",
    feature = "lua",
    feature = "godot",
    feature = "starlark",
    feature = "scheme"
))]
mod detect;
#[cfg(feature = "git")]
mod git;
#[cfg(feature = "github")]
mod github;
#[cfg(feature = "go")]
mod go;
#[cfg(feature = "godot")]
mod godot;
#[cfg(feature = "gotask")]
mod gotask;
#[cfg(any(
    feature = "author",
    feature = "csharp",
    feature = "lua",
    feature = "git",
    feature = "github",
    feature = "go",
    feature = "godot",
    feature = "gotask",
    feature = "licence",
    feature = "loop",
    feature = "markdown",
    feature = "mise",
    feature = "prose",
    feature = "rust",
    feature = "python",
    feature = "scheme",
    feature = "scm",
    feature = "typescript",
    feature = "starlark",
    feature = "unattended",
    feature = "verbs",
))]
mod help;
#[cfg(any(
    feature = "git",
    feature = "github",
    feature = "prose",
    feature = "record",
    feature = "loop",
    feature = "unattended",
    feature = "verbs"
))]
mod hook;
#[cfg(feature = "interface")]
mod interface;
#[cfg(feature = "licence")]
mod licence;
#[cfg(feature = "lua")]
mod lua;
#[cfg(feature = "markdown")]
mod markdown;
#[cfg(feature = "mise")]
mod mise;
#[cfg(feature = "pack")]
mod pack;
#[cfg(feature = "perdir")]
mod perdir;
mod profile;
#[cfg(feature = "prose")]
mod prose;
#[cfg(feature = "python")]
mod python;
#[cfg(any(feature = "record", feature = "loop"))]
#[cfg_attr(not(feature = "record"), allow(dead_code))]
mod record;
#[cfg(feature = "loop")]
mod runloop;
#[cfg(any(feature = "mise", feature = "gotask"))]
mod runner;
#[cfg(feature = "rust")]
mod rust;
#[cfg(feature = "scheme")]
mod scheme;
#[cfg(feature = "scm")]
mod scm;
#[allow(dead_code)]
mod shell;
#[cfg(feature = "starlark")]
mod starlark;
#[cfg(any(
    feature = "verbs",
    feature = "record",
    feature = "loop",
    feature = "pack"
))]
mod state;
#[cfg(any(feature = "typescript", feature = "python"))]
mod tree;
#[cfg(feature = "typescript")]
mod typescript;
#[cfg(any(feature = "unattended", feature = "loop"))]
mod unattended;
#[cfg(any(feature = "verbs", feature = "loop"))]
#[cfg_attr(not(feature = "verbs"), allow(dead_code))]
mod verbs;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (command, rest) = match args.split_first() {
        Some((command, rest)) => (command.as_str(), rest),
        None => ("", &[][..]),
    };
    let code = match command {
        "--help" | "-h" if rest.is_empty() => {
            println!(
                "usage: paw <subcommand> ..., where this build carries: {}",
                carried().join(", ")
            );
            0
        }
        "--version" | "-V" if rest.is_empty() => {
            println!("paw {}", env!("CARGO_PKG_VERSION"));
            0
        }
        #[cfg(feature = "verbs")]
        "verbs" => verbs::main(rest),
        #[cfg(feature = "scm")]
        "scm" => scm::main(rest),
        #[cfg(feature = "git")]
        "git" => git::main(rest),
        #[cfg(feature = "record")]
        "record" => record::main(rest),
        #[cfg(feature = "github")]
        "github" => github::main(rest),
        #[cfg(feature = "interface")]
        "interface" => interface::main(rest),
        #[cfg(feature = "licence")]
        "licence" => licence::main(rest),
        #[cfg(feature = "author")]
        "author" => author::main(rest),
        #[cfg(feature = "mise")]
        "mise" => mise::main(rest),
        #[cfg(feature = "gotask")]
        "gotask" => gotask::main(rest),
        #[cfg(feature = "prose")]
        "prose" => prose::main(rest),
        #[cfg(feature = "markdown")]
        "markdown" => markdown::main(rest),
        #[cfg(feature = "rust")]
        "rust" => rust::main(rest),
        #[cfg(feature = "go")]
        "go" => go::main(rest),
        #[cfg(feature = "typescript")]
        "typescript" => typescript::main(rest),
        #[cfg(feature = "python")]
        "python" => python::main(rest),
        #[cfg(feature = "csharp")]
        "csharp" => csharp::main(rest),
        #[cfg(feature = "lua")]
        "lua" => lua::main(rest),
        #[cfg(feature = "godot")]
        "godot" => godot::main(rest),
        #[cfg(feature = "starlark")]
        "starlark" => starlark::main(rest),
        #[cfg(feature = "scheme")]
        "scheme" => scheme::main(rest),
        #[cfg(feature = "unattended")]
        "unattended" => unattended::main(rest),
        #[cfg(feature = "loop")]
        "loop" => runloop::main(rest),
        _ => {
            eprintln!(
                "usage: paw <subcommand> ..., where this build carries: {}",
                carried().join(", ")
            );
            2
        }
    };
    ExitCode::from(code)
}

/// The subcommands this binary was built with.
fn carried() -> Vec<&'static str> {
    let mut names = Vec::new();
    if cfg!(feature = "verbs") {
        names.push("verbs");
    }
    if cfg!(feature = "scm") {
        names.push("scm");
    }
    if cfg!(feature = "git") {
        names.push("git");
    }
    if cfg!(feature = "record") {
        names.push("record");
    }
    if cfg!(feature = "github") {
        names.push("github");
    }
    if cfg!(feature = "licence") {
        names.push("licence");
    }
    if cfg!(feature = "author") {
        names.push("author");
    }
    if cfg!(feature = "mise") {
        names.push("mise");
    }
    if cfg!(feature = "gotask") {
        names.push("gotask");
    }
    if cfg!(feature = "prose") {
        names.push("prose");
    }
    if cfg!(feature = "markdown") {
        names.push("markdown");
    }
    if cfg!(feature = "rust") {
        names.push("rust");
    }
    if cfg!(feature = "go") {
        names.push("go");
    }
    if cfg!(feature = "typescript") {
        names.push("typescript");
    }
    if cfg!(feature = "python") {
        names.push("python");
    }
    if cfg!(feature = "csharp") {
        names.push("csharp");
    }
    if cfg!(feature = "lua") {
        names.push("lua");
    }
    if cfg!(feature = "godot") {
        names.push("godot");
    }
    if cfg!(feature = "starlark") {
        names.push("starlark");
    }
    if cfg!(feature = "scheme") {
        names.push("scheme");
    }
    if cfg!(feature = "unattended") {
        names.push("unattended");
    }
    if cfg!(feature = "loop") {
        names.push("loop");
    }
    names
}
