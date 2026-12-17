// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! `meow-csharp`: where a work tree holds a .NET solution or project, the SDK
//! it pins, the `[stages]` table its configuration binds, and the settings
//! that decide whether its lint means anything (SPC-1360).
//!
//! It reads the files git tracks and the SDK directories under the `dotnet`
//! root, and starts no .NET tool (SPC-1190).

use crate::detect::{self, Marker};
use crate::pack::{self, Binding, Candidate, Pin};
use crate::profile::{self, Profile};
use std::collections::BTreeSet;
use std::path::PathBuf;

const UNIT: &str = "meow-csharp";
const UNRESOLVED: u8 = 3;
const FOUND: u8 = 1;
const NOT_DETECTED: &str = "unresolved: not a C# repository";
const SOLUTIONS: [&str; 2] = [".slnx", ".sln"];
/// The packages whose reference, or whose name with a further `.<part>`,
/// makes a test project.
const TEST_PACKAGES: [&str; 4] = ["Microsoft.NET.Test.Sdk", "xunit", "NUnit", "MSTest"];
/// What `check` reads, named in its clean report (REQ-2432).
const SETTINGS: [&str; 3] = ["Nullable", "TreatWarningsAsErrors", "AnalysisLevel"];

/// What each subcommand determines, what a person reads in its place, and its
/// kinds of line (SPC-1080).
pub(crate) const HELP: [crate::help::Entry; 3] = [
    crate::help::Entry {
        name: "status",
        determines: "where this repository holds a .NET solution or project, and the SDK, target, runner, formatter and analysis level each uses",
        by_hand: "list the tracked .sln, .slnx, .slnf and .csproj files, then read global.json, Directory.Build.props and .csharpierrc beside them",
        lines: "meow-csharp profile: unknown key: unresolved: scope: marker: sdk: test formatter: analysis target:",
        json: "",
    },
    crate::help::Entry {
        name: "bind",
        determines: "the `[stages]` lines that bind each stage to the dotnet command the repository's configuration names",
        by_hand: "restore explicitly, pass --no-restore and one --artifacts-path outside the tree to each dotnet command, and bind lint only where TreatWarningsAsErrors is set",
        lines: "meow-csharp unresolved: # [stages] format lint check test build",
        json: "",
    },
    crate::help::Entry {
        name: "check",
        determines: "whether Nullable, TreatWarningsAsErrors and AnalysisLevel are set where the compiler reads them",
        by_hand: "read Directory.Build.props and each project file for the three settings",
        lines: "meow-csharp profile: unknown key: unresolved: <path> no",
        json: "",
    },
];

pub fn main(args: &[String]) -> u8 {
    if let Some(code) = crate::help::answer(UNIT, &HELP, args) {
        return code;
    }
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["status"] => status(),
        ["bind"] => bind(),
        ["check"] => check(),
        _ => {
            eprintln!("usage: {UNIT} status | bind | check");
            2
        }
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn is_solution(name: &str) -> bool {
    SOLUTIONS.iter().any(|ext| name.ends_with(ext)) || name.ends_with(".slnf")
}

/// Whether `directory` lies inside `other`, or is it.
fn within(directory: &str, other: &str) -> bool {
    other == "." || directory == other || directory.starts_with(&format!("{other}/"))
}

/// Each tracked solution, and each tracked project under no directory holding
/// a solution, which that solution covers (REQ-2340, REQ-3048). It reads
/// paths alone, so no tool starts.
pub(crate) fn markers(tracked: &BTreeSet<String>) -> Vec<Marker> {
    let solutions: Vec<String> = tracked
        .iter()
        .filter(|path| is_solution(file_name(path)))
        .map(|path| detect::directory_of(path))
        .collect();
    tracked
        .iter()
        .filter(|path| {
            let name = file_name(path);
            is_solution(name)
                || (name.ends_with(".csproj")
                    && !solutions
                        .iter()
                        .any(|s| within(&detect::directory_of(path), s)))
        })
        .map(|path| Marker {
            file: path.clone(),
            directory: detect::directory_of(path),
        })
        .collect()
}

/// The work tree: its root, the files git tracks and the profile.
struct Tree {
    root: PathBuf,
    tracked: BTreeSet<String>,
    profile: Profile,
}

impl Tree {
    fn read() -> Tree {
        let root = profile::repository_root();
        let root = std::fs::canonicalize(&root).unwrap_or(root);
        let tracked = detect::tracked(&root);
        let profile = profile::read(&root);
        Tree {
            root,
            tracked,
            profile,
        }
    }

    fn text(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.root.join(path)).ok()
    }

    fn json(&self, path: &str) -> Option<serde_json::Value> {
        serde_json::from_str(&pack::plain_json(&self.text(path)?)).ok()
    }

    fn declared(&self, stage: &str) -> bool {
        let Profile::Parsed(table, _) = &self.profile else {
            return false;
        };
        profile::stages(table)
            .and_then(toml::Value::as_table)
            .is_some_and(|stages| stages.contains_key(stage))
    }
}

/// One directory a marker activates, as the pack read it.
struct Site {
    directory: String,
    /// What `status` prints for the directory.
    report: Vec<String>,
    /// A pinned SDK that isn't installed, which stops the stages from running
    /// as bound (REQ-2428).
    blocked: Option<String>,
    stages: Vec<Binding>,
    findings: Vec<String>,
}

/// The directory's one solution, then its one filter, then its one project,
/// or both names where a level holds two.
fn target(names: &[&str]) -> Result<String, String> {
    let levels: [&dyn Fn(&str) -> bool; 3] = [
        &|n| SOLUTIONS.iter().any(|ext| n.ends_with(ext)),
        &|n| n.ends_with(".slnf"),
        &|n| n.ends_with(".csproj"),
    ];
    for level in levels {
        let found: Vec<&str> = names.iter().copied().filter(|n| level(n)).collect();
        match found.as_slice() {
            [] => continue,
            [one] => return Ok(one.to_string()),
            several => return Err(several.join(" and ")),
        }
    }
    Err("no solution or project".into())
}

/// An SDK version as (major, minor, feature band, patch).
fn sdk_version(text: &str) -> Option<(u32, u32, u32, u32)> {
    let text = text.split('-').next()?;
    let mut parts = text.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let third: u32 = parts.next()?.parse().ok()?;
    Some((major, minor, third / 100, third % 100))
}

/// Whether `installed` satisfies the pin under `roll`, as the muxer's
/// matching rules state (SPC-1360).
fn satisfies(pin: (u32, u32, u32, u32), roll: &str, installed: (u32, u32, u32, u32)) -> bool {
    let (major, minor, band, _) = pin;
    match roll {
        "disable" => installed == pin,
        "feature" | "latestFeature" => {
            installed.0 == major && installed.1 == minor && installed >= pin
        }
        "minor" | "latestMinor" => installed.0 == major && installed >= pin,
        "major" | "latestMajor" => installed >= pin,
        _ => {
            installed.0 == major && installed.1 == minor && installed.2 == band && installed >= pin
        }
    }
}

/// The SDKs installed under the `dotnet` root: `$DOTNET_ROOT`, or the
/// directory of the `dotnet` on `PATH` with links resolved.
fn installed() -> Vec<String> {
    let exe = if cfg!(windows) {
        "dotnet.exe"
    } else {
        "dotnet"
    };
    let root = std::env::var_os("DOTNET_ROOT")
        .map(PathBuf::from)
        .or_else(|| {
            let path = std::env::var_os("PATH")?;
            std::env::split_paths(&path)
                .map(|dir| dir.join(exe))
                .find(|candidate| candidate.is_file())
                .and_then(|found| std::fs::canonicalize(found).ok())
                .and_then(|found| found.parent().map(PathBuf::from))
        });
    let mut versions: Vec<String> = root
        .and_then(|root| std::fs::read_dir(root.join("sdk")).ok())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| sdk_version(name).is_some())
        .collect();
    versions.sort_by_key(|v| sdk_version(v));
    versions
}

/// One element of an MSBuild file: its name, its attributes and its text,
/// with the text of the elements inside it left out.
struct Element {
    name: String,
    attributes: Vec<(String, String)>,
    text: String,
}

impl Element {
    fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// `text` with the five predefined XML entities and character references
/// replaced.
fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let Some(end) = rest[at..].find(';') else {
            out.push_str(&rest[at..]);
            return out;
        };
        let entity = &rest[at + 1..at + end];
        let decoded = match entity {
            "lt" => Some('<'),
            "gt" => Some('>'),
            "amp" => Some('&'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => entity
                .strip_prefix("#x")
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| entity.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match decoded {
            Some(c) => out.push(c),
            None => out.push_str(&rest[at..at + end + 1]),
        }
        rest = &rest[at + end + 1..];
    }
    out.push_str(rest);
    out
}

/// Finds the closing `>` of an XML tag starting with `<`, ignoring `>` inside
/// single- or double-quoted attribute values.
fn find_tag_end(rest: &str) -> Option<usize> {
    let mut quote: Option<u8> = None;
    for (i, &b) in rest.as_bytes().iter().enumerate().skip(1) {
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'>' => return Some(i),
            None => {}
        }
    }
    None
}

/// Each element of an MSBuild file in document order, read as XML, so a
/// comment, a processing instruction or a name inside a value is never taken
/// for an element (REQ-2424). It reads what MSBuild files use and returns
/// what it read up to the first tag that isn't well formed.
fn xml(text: &str) -> Vec<Element> {
    let mut elements: Vec<Element> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    let mut rest = text;
    let add_text = |elements: &mut Vec<Element>, open: &[usize], piece: &str| {
        if let Some(&at) = open.last() {
            elements[at].text.push_str(piece);
        }
    };
    while let Some(at) = rest.find('<') {
        add_text(&mut elements, &open, &unescape(&rest[..at]));
        rest = &rest[at..];
        if let Some(body) = rest.strip_prefix("<![CDATA[") {
            let Some(end) = body.find("]]>") else { break };
            add_text(&mut elements, &open, &body[..end]);
            rest = &body[end + 3..];
            continue;
        }
        let skipped = [("<!--", "-->"), ("<?", "?>")]
            .into_iter()
            .find(|(start, _)| rest.starts_with(start));
        if let Some((_, stop)) = skipped {
            let Some(end) = rest.find(stop) else { break };
            rest = &rest[end + stop.len()..];
            continue;
        }
        let Some(end) = find_tag_end(rest) else { break };
        let tag = &rest[1..end];
        rest = &rest[end + 1..];
        if tag.starts_with('!') {
            continue;
        }
        if tag.starts_with('/') {
            open.pop();
            continue;
        }
        let empty = tag.ends_with('/');
        let tag = tag.trim_end_matches('/');
        let name_end = tag.find(char::is_whitespace).unwrap_or(tag.len());
        let mut attributes = Vec::new();
        let mut attrs = &tag[name_end..];
        while let Some(eq) = attrs.find('=') {
            let key = attrs[..eq].trim().to_string();
            let value = attrs[eq + 1..].trim_start();
            let Some(quote) = value.chars().next().filter(|c| *c == '"' || *c == '\'') else {
                break;
            };
            let Some(stop) = value[1..].find(quote) else {
                break;
            };
            attributes.push((key, unescape(&value[1..stop + 1])));
            attrs = &value[stop + 2..];
        }
        elements.push(Element {
            name: tag[..name_end].to_string(),
            attributes,
            text: String::new(),
        });
        if !empty {
            open.push(elements.len() - 1);
        }
    }
    elements
}

/// Each value of the MSBuild property `name` the file defines, trimmed, in
/// the order it defines them.
fn elements(text: &str, name: &str) -> Vec<String> {
    xml(text)
        .into_iter()
        .filter(|element| element.name == name)
        .map(|element| element.text.trim().to_string())
        .collect()
}

/// Whether a project file is a test project: its SDK is MSTest's, it
/// references a test framework's package or it sets `IsTestProject`.
fn is_test_project(text: &str) -> bool {
    xml(text).iter().any(|element| match element.name.as_str() {
        "Project" => element
            .attribute("Sdk")
            .is_some_and(|sdk| sdk.starts_with("MSTest")),
        "PackageReference" => element.attribute("Include").is_some_and(|package| {
            TEST_PACKAGES
                .iter()
                .any(|known| package == *known || package.starts_with(&format!("{known}.")))
        }),
        "IsTestProject" => element.text.trim().eq_ignore_ascii_case("true"),
        _ => false,
    })
}

/// The MSBuild files that set one project's properties, in the order MSBuild
/// evaluates them: the nearest `Directory.Build.props` alone, since MSBuild
/// stops at the first it finds upward, then the project, then the nearest
/// `Directory.Build.targets`, imported after the project body. With no
/// project, the two files nearest `directory`.
fn evaluation(tree: &Tree, directory: &str, project: Option<&str>) -> Vec<String> {
    let from = project.map_or_else(|| directory.to_string(), detect::directory_of);
    let nearest =
        |name: &str| detect::nearest(&tree.tracked, &from, name).and_then(|path| tree.text(&path));
    nearest("Directory.Build.props")
        .into_iter()
        .chain(project.and_then(|path| tree.text(path)))
        .chain(nearest("Directory.Build.targets"))
        .collect()
}

/// The value MSBuild gives `name` across `texts` in evaluation order: the
/// last definition, because a later one overrides an earlier one.
fn property(texts: &[String], name: &str) -> Option<String> {
    texts
        .iter()
        .flat_map(|text| elements(text, name))
        .next_back()
}

/// Each project's evaluation under `directory`, or the directory's own where
/// it holds no project.
fn evaluations(tree: &Tree, directory: &str) -> Vec<Vec<String>> {
    let projects: Vec<&str> = detect::under(&tree.tracked, directory)
        .into_iter()
        .filter(|path| path.ends_with(".csproj"))
        .collect();
    if projects.is_empty() {
        return vec![evaluation(tree, directory, None)];
    }
    projects
        .into_iter()
        .map(|project| evaluation(tree, directory, Some(project)))
        .collect()
}

/// The CSharpier configuration the directory, a directory under it or one
/// above it commits.
fn csharpier(tree: &Tree, directory: &str) -> Option<String> {
    let configured = |path: &str| {
        let name = file_name(path);
        name.starts_with(".csharpierrc")
            || name == "csharpier.yaml"
            || ((path == ".config/dotnet-tools.json"
                || path.ends_with("/.config/dotnet-tools.json"))
                && tree.json(path).is_some_and(|tools| {
                    tools
                        .get("tools")
                        .and_then(serde_json::Value::as_object)
                        .is_some_and(|tools| tools.contains_key("csharpier"))
                }))
    };
    let above = detect::ancestors(directory);
    detect::under(&tree.tracked, directory)
        .into_iter()
        .find(|path| configured(path))
        .or_else(|| {
            tree.tracked.iter().map(String::as_str).find(|path| {
                above.iter().skip(1).any(|up| {
                    detect::directory_of(path) == *up
                        || *path == detect::join(up, ".config/dotnet-tools.json")
                }) && configured(path)
            })
        })
        .map(str::to_string)
}

fn site(tree: &Tree, directory: &str) -> Site {
    let mut site = Site {
        directory: directory.to_string(),
        report: Vec::new(),
        blocked: None,
        stages: Vec::new(),
        findings: Vec::new(),
    };
    let names = detect::names_in(&tree.tracked, directory);
    // One directory per work tree and directory, outside the tree (REQ-2442).
    let out = format!("\"{}\"", pack::outside_text(UNIT, directory));
    let artifacts = format!("--artifacts-path {out}");

    let global = detect::nearest(&tree.tracked, directory, "global.json");
    let settings = global.as_deref().and_then(|p| tree.json(p));
    let setting = |pointer: &str| {
        settings
            .as_ref()
            .and_then(|g| g.pointer(pointer))
            .and_then(serde_json::Value::as_str)
    };
    let runner = setting("/test/runner").unwrap_or("VSTest");
    match (setting("/sdk/version"), global.as_deref()) {
        (Some(pinned), Some(file)) => {
            let roll = setting("/sdk/rollForward").unwrap_or("patch");
            let installed = installed();
            let listed = if installed.is_empty() {
                "none found".to_string()
            } else {
                installed.join(", ")
            };
            site.report.push(format!(
                "sdk: {pinned} pinned in {file}, rollForward {roll}, installed: {listed}"
            ));
            let allow_prerelease = settings
                .as_ref()
                .and_then(|g| g.pointer("/sdk/allowPrerelease"))
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(true);
            let pin_prerelease = pinned.contains('-');
            let met = sdk_version(pinned).is_some_and(|pin| {
                installed.iter().any(|candidate| {
                    let is_pre = candidate.contains('-');
                    if is_pre && !allow_prerelease && !pin_prerelease {
                        return false;
                    }
                    if roll == "disable" && (is_pre || pin_prerelease) {
                        return candidate == pinned;
                    }
                    let Some(v) = sdk_version(candidate) else {
                        return false;
                    };
                    if is_pre && !pin_prerelease && v == pin {
                        // A pre-release sorts below its matching stable release.
                        return false;
                    }
                    satisfies(pin, roll, v)
                })
            });
            if !met {
                let pin = Pin {
                    tool: "dotnet".into(),
                    pinned: pinned.into(),
                    declared_by: file.into(),
                };
                let have = (!installed.is_empty()).then(|| installed.join(", "));
                site.blocked = Some(match pin.against(have.as_deref()) {
                    Ok(line) | Err(line) => line,
                });
            }
        }
        _ => site
            .report
            .push("sdk: not pinned, dotnet runs the newest SDK installed".into()),
    }
    site.report.push(format!("test runner: {runner}"));

    // A setting holds for the directory where every project's evaluation
    // gives it.
    let projects = evaluations(tree, directory);
    let every = |name: &str, value: &str| {
        projects
            .iter()
            .all(|texts| property(texts, name).is_some_and(|v| v.eq_ignore_ascii_case(value)))
    };
    let strict = every("TreatWarningsAsErrors", "true");
    let nullable = every("Nullable", "enable");
    let levels: Option<BTreeSet<String>> = projects
        .iter()
        .map(|texts| property(texts, "AnalysisLevel"))
        .collect();
    let level = levels.map(|levels| levels.into_iter().collect::<Vec<_>>().join(" and "));
    let formatter = csharpier(tree, directory);
    site.report.push(match &formatter {
        Some(file) => format!("formatter: CSharpier, configured in {file}"),
        None => "formatter: none configured".into(),
    });
    site.report.push(match &level {
        Some(level) => format!("analysis level: {level}"),
        None => "analysis level: not set, the SDK's default applies".into(),
    });
    if !nullable {
        site.findings.push("Nullable isn't enabled".into());
    }
    if !strict {
        site.findings.push("TreatWarningsAsErrors isn't set".into());
    }
    if level.is_none() {
        site.findings
            .push("AnalysisLevel isn't set, the SDK's default applies".into());
    }
    let tests = detect::under(&tree.tracked, directory)
        .into_iter()
        .filter(|path| path.ends_with(".csproj"))
        .filter_map(|path| tree.text(path))
        .any(|text| is_test_project(&text));

    let format = pack::choose(
        "format",
        &[Candidate::new(
            "csharpier",
            "dotnet csharpier check .",
            formatter.into_iter().collect(),
        )],
        ".csharpierrc*, csharpier.yaml and csharpier in .config/dotnet-tools.json; dotnet format restores into obj/ beside each project and takes no --artifacts-path, so this pack binds it nowhere",
    );
    let target = match target(&names) {
        Ok(target) => target,
        Err(both) => {
            site.report
                .push(format!("target: none, {both} both qualify"));
            let why =
                format!("{both} both qualify, and the pack never picks one; declare the stage");
            site.stages = vec![format];
            for stage in &pack::STAGES[1..] {
                site.stages.push(Binding::unbound(stage, &why));
            }
            return site;
        }
    };
    site.report.push(format!("target: {target}"));
    let quoted_target = pack::sh_quote(&target);
    let restore = format!("dotnet restore {quoted_target} {artifacts}");
    let compile = format!("dotnet build {quoted_target} --no-restore {artifacts}");
    let lint = if strict {
        Binding::bound("lint", "dotnet", &compile).after(&restore)
    } else {
        Binding::unbound(
            "lint",
            "TreatWarningsAsErrors isn't set, so the compiler fails on no analyser finding, and this pack turns on no strictness the repository didn't ask for",
        )
    };
    let check = Binding::bound("check", "dotnet", &compile)
        .after(&restore)
        .note(&match &level {
            Some(level) => format!("lint and check run at AnalysisLevel {level}"),
            None => "lint and check run at the SDK's default AnalysisLevel".into(),
        });
    let results = format!("--results-directory {}/test\"", out.trim_end_matches('"'));
    let test = if !tests {
        Binding::unbound(
            "test",
            "looked for a project referencing Microsoft.NET.Test.Sdk, xunit, NUnit or MSTest, or setting IsTestProject",
        )
    } else if runner == "Microsoft.Testing.Platform" {
        let kind = if target.ends_with(".csproj") {
            "--project"
        } else {
            "--solution"
        };
        Binding::bound(
            "test",
            "dotnet",
            &format!("dotnet test {kind} {quoted_target} --no-restore {artifacts} {results} -- --report-trx"),
        )
        .after(&restore)
        .note("test under Microsoft.Testing.Platform takes --artifacts-path from .NET 11, and --report-trx needs Microsoft.Testing.Extensions.TrxReport")
    } else {
        Binding::bound(
            "test",
            "dotnet",
            &format!("dotnet test {quoted_target} --no-restore {artifacts} --logger trx {results}"),
        )
        .after(&restore)
    };
    let build = Binding::bound(
        "build",
        "dotnet",
        &format!("dotnet build {quoted_target} --no-restore -c Release {artifacts}"),
    )
    .after(&restore);
    site.stages = vec![format, lint, check, test, build];
    site
}

/// Each directory a marker activates, with the marker files found there.
fn sites(tree: &Tree) -> Vec<(Site, Vec<String>)> {
    detect::by_directory(&markers(&tree.tracked))
        .into_iter()
        .map(|(directory, files)| (site(tree, &directory), files))
        .collect()
}

fn status() -> u8 {
    println!("{UNIT} status");
    let tree = Tree::read();
    let sites = sites(&tree);
    if sites.is_empty() {
        println!("{NOT_DETECTED}");
        return UNRESOLVED;
    }
    for line in profile::report(&tree.profile) {
        println!("{line}");
    }
    if let Profile::Unparseable(message) = &tree.profile {
        println!("unresolved: the profile doesn't parse: {message}");
        return UNRESOLVED;
    }
    let parts = detect::parts(&tree.root);
    let mut code = 0;
    for (site, files) in &sites {
        println!("{}", detect::scope(&parts, &site.directory));
        for file in files {
            println!("marker: {file}");
        }
        for line in &site.report {
            println!("{line}");
        }
        if let Some(reason) = &site.blocked {
            println!("unresolved: {reason}");
            code = UNRESOLVED;
        }
    }
    code
}

/// A `[stages]` table bound from what the repository committed, never from
/// what is installed, and printed, never written (ADR-1900).
fn bind() -> u8 {
    let tree = Tree::read();
    let sites = sites(&tree);
    if sites.is_empty() {
        println!("{UNIT} bind");
        println!("{NOT_DETECTED}");
        return UNRESOLVED;
    }
    // What `bind` prints is pasted into the profile, so the state goes to
    // standard error.
    for line in profile::report(&tree.profile) {
        eprintln!("{line}");
    }
    if let Profile::Unparseable(message) = &tree.profile {
        println!("{UNIT} bind");
        println!("unresolved: the profile doesn't parse: {message}");
        return UNRESOLVED;
    }
    println!("# {UNIT} bind: paste what follows into .meowpaw/profile.toml");
    let mut code = 0;
    for (site, _) in &sites {
        if let Some(reason) = &site.blocked {
            println!("# unresolved: in {}, {reason}", site.directory);
            code = UNRESOLVED;
        }
    }
    println!("[stages]");
    let stages: Vec<(String, Vec<Binding>)> = sites
        .into_iter()
        .map(|(site, _)| (site.directory, site.stages))
        .collect();
    for binding in pack::across(&stages) {
        if !tree.declared(&binding.stage) {
            binding.lines().iter().for_each(|line| println!("{line}"));
        }
    }
    code
}

/// The settings that decide whether the lint stage means anything, read
/// where the compiler reads them (REQ-2444). It exits 1 on any finding.
fn check() -> u8 {
    println!("{UNIT} check");
    let tree = Tree::read();
    let sites = sites(&tree);
    if sites.is_empty() {
        println!("{NOT_DETECTED}");
        return UNRESOLVED;
    }
    for line in profile::report(&tree.profile) {
        println!("{line}");
    }
    match &tree.profile {
        Profile::Absent => {
            println!("unresolved: no profile at {}", profile::PROFILE);
            return UNRESOLVED;
        }
        Profile::Unparseable(message) => {
            println!("unresolved: the profile doesn't parse: {message}");
            return UNRESOLVED;
        }
        Profile::Parsed(..) => {}
    }
    let mut found = false;
    let mut unresolved = false;
    for (site, _) in &sites {
        if let Some(reason) = &site.blocked {
            println!("unresolved: in {}, {reason}", site.directory);
            unresolved = true;
        }
        for finding in &site.findings {
            println!("{}: {finding}", site.directory);
            found = true;
        }
    }
    if found {
        return FOUND;
    }
    if unresolved {
        return UNRESOLVED;
    }
    let clean = pack::Clean {
        said: "no findings".into(),
        groups: SETTINGS.iter().map(|s| s.to_string()).collect(),
        hides_below_a_level: false,
        level: None,
    };
    match clean.line() {
        Ok(line) => println!("{line}"),
        Err(reason) => println!("unresolved: {reason}"),
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracked(paths: &[&str]) -> BTreeSet<String> {
        paths.iter().map(|p| p.to_string()).collect()
    }

    /// REQ-2340, REQ-3048: a solution at the root covers every project, and a
    /// project under no directory holding a solution activates its own.
    #[test]
    fn a_project_under_a_solution_is_no_marker_of_its_own() {
        let found = markers(&tracked(&[
            "Shop.slnx",
            "src/Shop/Shop.csproj",
            "tools/Tool/Tool.csproj",
        ]));
        let files: Vec<&str> = found.iter().map(|m| m.file.as_str()).collect();
        assert_eq!(files, ["Shop.slnx"]);
        let apart = markers(&tracked(&["shop/Shop.sln", "tools/Tool/Tool.csproj"]));
        let directories: Vec<&str> = apart.iter().map(|m| m.directory.as_str()).collect();
        assert_eq!(directories, ["shop", "tools/Tool"]);
    }

    /// REQ-2428: the pin is met as the muxer's `rollForward` policy says.
    #[test]
    fn a_pin_is_met_as_its_roll_forward_policy_says() {
        let pin = sdk_version("8.0.100").unwrap();
        let v = |text| sdk_version(text).unwrap();
        assert!(satisfies(pin, "patch", v("8.0.105")));
        assert!(!satisfies(pin, "patch", v("8.0.200")));
        assert!(satisfies(pin, "latestFeature", v("8.0.200")));
        assert!(!satisfies(pin, "latestMinor", v("9.0.100")));
        assert!(satisfies(pin, "latestMajor", v("9.0.100")));
        assert!(!satisfies(pin, "disable", v("8.0.105")));
    }

    #[test]
    fn xml_handles_greater_than_inside_attribute_values() {
        // BUG-1870, REQ-2424, REQ-2434: MSBuild Condition attributes containing `>` must not prematurely close the tag.
        let text = r#"<Project><PropertyGroup Condition="$(Count) > 0"><TreatWarningsAsErrors>True</TreatWarningsAsErrors></PropertyGroup></Project>"#;
        let elements = xml(text);
        let group = elements
            .iter()
            .find(|e| e.name == "PropertyGroup")
            .expect("PropertyGroup parsed");
        assert_eq!(group.attribute("Condition"), Some("$(Count) > 0"));
    }
}
