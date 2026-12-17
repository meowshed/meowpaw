// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Check a repository's record where the repository declares it.
//!
//! SPC-1070 states the behaviour. The record's root comes from `[record] root`
//! in the profile, or is `project/` (REQ-0520, REQ-0521), and the layout of
//! each kind comes from the unit's `lib/layout.toml`. Six checks read the
//! record and none writes a file (REQ-0137): front matter with each kind's
//! status vocabulary (REQ-0573, REQ-0590), identifiers, relations (REQ-0656),
//! coverage (REQ-0246), shape (REQ-0145) and rules.

use crate::profile::{self, Profile};

/// Prints a line, and stops quietly when the reader has gone, as `head` does,
/// because a closed pipe isn't a failure of the program.
macro_rules! say {
    () => {{
        use std::io::Write;
        if writeln!(std::io::stdout()).is_err() {
            std::process::exit(0);
        }
    }};
    ($($t:tt)*) => {{
        use std::io::Write;
        if writeln!(std::io::stdout(), $($t)*).is_err() {
            std::process::exit(0);
        }
    }};
}
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

mod check;
#[cfg(feature = "dash")]
mod dash;
pub(crate) mod declaration;
mod layout;
mod model;
mod mutate;
mod query;
mod reset;
mod route;
mod run;
mod upgrade;

#[allow(unused_imports)]
use self::{check::*, layout::*, model::*, mutate::*, query::*, run::*};

#[cfg(any(feature = "github", feature = "interface", feature = "loop"))]
pub(crate) use self::layout::{Layout, declared_root, load_layout};
#[cfg(feature = "loop")]
pub(crate) use self::model::Record;
#[cfg(feature = "loop")]
pub(crate) use self::run::{
    Held, RUN_STEPS, changed_record_paths, crossings, decided_by_edit_with_gate, hold, off_step,
    open_counts, read_for_run, step_holds, unreadable_files, unready, waiting_at_gates, wrong_kind,
};

const CHECKS: [&str; 6] = [
    "front-matter",
    "identifiers",
    "relations",
    "coverage",
    "shape",
    "rules",
];

/// What every command says of a record in the form ADR-3090 retired.
const OLD_FORM: &str =
    "the record holds epics or tasks, a form SPC-1070 states is retired; run paw upgrade";

const CLEAN: u8 = 0;

const FOUND: u8 = 1;

const USAGE: u8 = 2;

const UNCHECKED: u8 = 3;

/// Directories no walk enters: tooling, build output, the harness's own
/// templates, whose placeholders are not citations, and evaluation cases, whose
/// sample records name identifiers that don't exist on purpose.
const SKIP: [&str; 5] = ["node_modules", "target", "templates", "_archive", "evals"];

/// One subcommand: what it determines, what a person reads to reach the same
/// answer by hand, and the first word of each kind of line it prints
/// (SPC-1080, REQ-1176, REQ-1184). A subcommand is dispatched through this
/// table only, so one can't be added without all three.
pub(crate) struct Command {
    pub(crate) name: &'static str,
    pub(crate) run: fn(&[String]) -> u8,
    pub(crate) determines: &'static str,
    pub(crate) by_hand: &'static str,
    /// Whitespace-separated. A word in angle brackets stands for a kind of
    /// word: `<id>` an identifier, `<count>` a number, anything else any word.
    pub(crate) lines: &'static str,
}

pub(crate) const COMMANDS: [Command; 20] = [
    Command {
        name: "check",
        run: check,
        determines: "whether the record meets each rule its layout declares",
        by_hand: "read each artifact's front matter and required sections against `lib/layout.toml`, follow each cited identifier to the file that carries it, and for `frozen` compare each approved record with `git show <rev>:<path>`",
        lines: "front-matter: identifiers: relations: coverage: shape: rules: frozen: the <path> paw",
    },
    Command {
        name: "status",
        run: status,
        determines: "where each approved decision stands in the chain, as the record says",
        by_hand: "list every artifact whose `status:` is draft, then for each approved decision read its `status:` and whether it carries a `## Plan`, list each open defect, count each requirement's state from the decisions that address it and the archived tasks that `closes:` it, with `--waiting` list the drafts alone, and with `--brief` count the closed decisions, the postponements and the frozen findings in place of listing them",
        lines: "Waiting Decisions Defects Requirements Postponed Only The nothing none <id> <count> waiting: next: closed: postponing: by unconnected, unavailable: paw",
    },
    Command {
        name: "ready",
        run: ready,
        determines: "whether the input a step names is approved and complete",
        by_hand: "read each named artifact's `status:`, and for `implement` that a decision or defect carries a `## Plan` and that a decision's requirements are in a specification's `states:`",
        lines: "paw <id> unavailable:",
    },
    Command {
        name: "template",
        run: template,
        determines: "which template is in force for a kind",
        by_hand: "look for the kind's file in `.meowpaw/templates/`, then in the unit's `templates/` directory",
        lines: "<path> paw",
    },
    Command {
        name: "show",
        run: show,
        determines: "what one artifact says, what it names and what cites it",
        by_hand: "open the artifact's file, read its front matter relations, and search the record for its identifier to find what cites it",
        lines: "<id> vision <text> Names State Cited <relation>: body: nothing open, closed built, postponed unavailable: paw",
    },
    Command {
        name: "brief",
        run: brief,
        determines: "the brief a delegated agent gets for one decision or defect, from the record, its plan and the requirements it names; `--agent <unit>:<agent>` names the agent definition it is written for, and without it the brief names `general-purpose`, the platform's agent the implement step dispatches",
        by_hand: "copy the record's opening, its Decision or What it should do, its Plan and How I will know it was realised, the body of each requirement it names, and the specifications that state them, word for word",
        lines: "agent: record: # from spec: <fence> paw",
    },
    Command {
        name: "index",
        run: index_command,
        determines: "the computed index of one artifact kind, or every non-archived kind with a prefix",
        by_hand: "list each kind's directory and write one row for each file from its front matter and its conclusion, ordering living kinds by citation",
        lines: "# <count> | Amended: By - ## unavailable: paw",
    },
    Command {
        name: "new",
        run: new_identifier,
        determines: "the next free identifier of a kind",
        by_hand: "search the whole repository for each `PREFIX-NNNN` of the kind, and take the next multiple of ten above the highest found, or the next one for research and insight",
        lines: "<id> paw",
    },
    Command {
        name: "find",
        run: find,
        determines: "which artifacts carry the words, by identifier, title and conclusion",
        by_hand: "search each artifact's identifier, heading and conclusion, which is the title or for a requirement its statement, for the words, ranked by how many words match",
        lines: "exhaustive: vision <id> artifacts paw",
    },
    Command {
        name: "count",
        run: count_record,
        determines: "how many artifacts of each kind the record holds, by status",
        by_hand: "list each kind's directory and read each file's `status:`",
        lines: "<kind>: identifiers:",
    },
    Command {
        name: "approve",
        run: approve,
        determines: "whether a draft passes the checks, and sets it approved where it does",
        by_hand: "run `paw check` and read what it reports about the draft, then change its `status:` to approved",
        lines: "paw <path> unavailable:",
    },
    Command {
        name: "withdraw",
        run: withdraw,
        determines: "that an approved requirement is withdrawn by a named decision",
        by_hand: "change the requirement's `status:` to withdrawn and its `revised:` to today, and name the decision and the replacement in its body",
        lines: "paw",
    },
    Command {
        name: "done",
        run: done,
        determines: "that an approved decision or defect is done in a pull request",
        by_hand: "read that a decision carries its `## Plan` or a defect's Closed by names its check, then change its `status:` to done and add `pr:` with the pull request",
        lines: "paw",
    },
    Command {
        name: "upgrade",
        run: upgrade::upgrade,
        determines: "what moving the record to the current form would change, and with `--write` changes it",
        by_hand: "move `epics/` and `tasks/` under `archive/`, store done on each decision and defect whose tasks are all finished, add each open task to its live authority's `## Plan` with `folded-into:` on the task, and remove epic from the profile's gates",
        lines: "paw would archived folded stored removed needs",
    },
    Command {
        name: "reset",
        run: reset::reset,
        determines: "what a reset of the record would map and delete, and with `--write` writes the mapping where none exists or deletes what it doesn't keep",
        by_hand: "list every artifact with its status and give each an outcome in `reset.md` with the commit you read as `base`, then delete each artifact whose line isn't `kept`",
        lines: "- paw would deleted",
    },
    Command {
        name: "record",
        run: declaration::record,
        determines: "which record kinds the repository keeps, where each comes from, where its files sit and where it is mirrored, each value declared or a default",
        by_hand: "read `[sources]` and each `[record.<kind>]` table in `.meowpaw/profile.toml`, and take each key it leaves out from the kind's directory in `lib/layout.toml`, in use and sourced from files",
        lines: "<kind>: enabled: source: dir: areas: select: mirrors: connection: paw",
    },
    Command {
        name: "dash",
        run: dash_command,
        determines: "one live, read-only view of the method in this terminal: `attention`, `chain` or `requirements`",
        by_hand: "run `paw status`, `paw ready implement <id>` for each open decision and defect, and `paw check`, read what each prints, and run them again whenever the record or git's refs change",
        lines: "paw",
    },
    Command {
        name: "onboarding",
        run: onboarding,
        determines: "what an approved onboarding report placed, and removes it",
        by_hand: "check the report is approved and each migrated or superseded destination exists, then delete each file whose outcome is migrated, superseded or discarded",
        lines: "paw before: removed after: <path>",
    },
    Command {
        name: "route-prompt",
        run: route::route_prompt,
        determines: "resets the per-session route-guard turn state when a prompt is submitted",
        by_hand: "note the current transcript position and whether the prompt opens with `/meow-flow:` or `/meow-loop:`",
        lines: "paw",
    },
    Command {
        name: "route-guard",
        run: route::route_guard,
        determines: "whether visible assistant text in the current turn carries the five-field route report before a Bash, Edit, Write or NotebookEdit call",
        by_hand: "check that the assistant wrote `size:`, `shape:`, `reason:`, `ambiguous:` and `override words:` as visible text since the turn began",
        lines: "{\"hookSpecificOutput\": paw",
    },
];

/// `paw dash`, where the build carries the views' feature (SPC-1400).
fn dash_command(rest: &[String]) -> u8 {
    #[cfg(feature = "dash")]
    {
        dash::main(rest)
    }
    #[cfg(not(feature = "dash"))]
    {
        let _ = rest;
        say!("paw dash: this build of paw carries no views; the core unit's build does");
        UNCHECKED
    }
}

fn print_help(command: &Command) {
    say!("paw {}: {}", command.name, command.determines);
    say!("by hand: {}", command.by_hand);
    say!("lines: {}", command.lines);
}

pub fn main(args: &[String]) -> u8 {
    let (verb, rest) = match args.split_first() {
        Some((verb, rest)) => (verb.as_str(), rest),
        None => ("", &[][..]),
    };
    if verb == "--help" {
        for command in &COMMANDS {
            say!("paw {}: {}", command.name, command.determines);
        }
        return CLEAN;
    }
    match COMMANDS.iter().find(|command| command.name == verb) {
        Some(command) if rest.first().map(String::as_str) == Some("--help") => {
            print_help(command);
            CLEAN
        }
        Some(command) => (command.run)(rest),
        None => {
            eprintln!(
                "usage: paw check [{} | frozen [--base <rev>]] | status | ready <step> <id>... | template <kind> | show <id> | brief <record> [--agent <unit>:<agent>] | index [<kind>] | new <kind> [--topic <topic>] | find <word>... | count | approve <id>... | withdraw <id> --by <id> --replaced-by <id>... | done <record> --pr <number> | upgrade [--write] | record | dash <view> | onboarding remove; paw <subcommand> --help names what a person reads in its place",
                CHECKS.join(" | ")
            );
            USAGE
        }
    }
}

/// Prints the profile's state and its unknown keys on standard error, because
/// standard output is what a step reads, such as a template or an identifier
/// (SPC-1080).
fn report_profile(repository: &Path) {
    for line in profile::report(&profile::read(repository)) {
        eprintln!("{line}");
    }
}

fn open_record(verb: &str) -> Result<(Record, PathBuf, PathBuf), u8> {
    let repository = profile::repository_root();
    let parsed_profile = profile::read(&repository);
    for line in profile::report(&parsed_profile) {
        eprintln!("{line}");
    }
    let layout = match load_layout() {
        Ok(layout) => layout,
        Err(reason) => {
            say!("paw {verb}: the record was not checked: {reason}");
            return Err(UNCHECKED);
        }
    };
    let within = match declared_root_from(&parsed_profile) {
        Ok(within) => within,
        Err(reason) => {
            say!("paw {verb}: {reason}");
            return Err(FOUND);
        }
    };
    let root = repository.join(&within);
    if !root.is_dir() {
        say!(
            "paw {verb}: the record's root {} doesn't exist; nothing was checked",
            root.display()
        );
        return Err(FOUND);
    }
    if !matches!(verb, "upgrade" | "count") && upgrade::old_form(&root) {
        say!("paw {verb}: {OLD_FORM}");
        return Err(FOUND);
    }
    let record = read_record_with_profile(layout, &repository, &root, &within, &parsed_profile);
    if !record.declaration.refused.is_empty() {
        for refusal in &record.declaration.refused {
            say!("paw {verb}: refused: {refusal}");
        }
        return Err(FOUND);
    }
    Ok((record, repository, root))
}

/// The profile's file, as a declaration's findings name it.
const PROFILE_SHOWN: &str = ".meowpaw/profile.toml";

/// The template directory a declared kind's template sits under (REQ-0668).
const TEMPLATES_DIR: &str = ".meowpaw/templates/";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_with_an_unusual_name_is_listed_as_it_is() {
        // REQ-2522: a path git would escape reaches the check as the path it is.
        let dir = std::env::temp_dir().join(format!("meow-docs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let init = profile::reading_git()
            .current_dir(&dir)
            .args(["init", "-q"])
            .output()
            .unwrap();
        assert!(init.status.success());
        let name = "we\"ird\nnamé.md";
        std::fs::write(dir.join(name), "text\n").unwrap();
        let listed = documents(&dir.join("project"), &dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(listed, vec![name.to_string()]);
    }

    #[test]
    fn a_flowed_list_is_one_field() {
        let fields = parse_front_matter(
            "---\nid: TSK-1\ncloses:\n  [\n    REQ-0001,\n    REQ-0002,\n  ]\n---\n# T\n",
        )
        .unwrap();
        let closes = fields.iter().find(|f| f.key == "closes").unwrap();
        assert!(closes.value.contains("REQ-0001") && closes.value.contains("REQ-0002"));
        assert_eq!(closes.line, 3);
    }

    #[test]
    fn today_is_a_date() {
        assert!(
            Regex::new(r"^\d{4}-\d{2}-\d{2}$")
                .unwrap()
                .is_match(&today())
        );
    }

    /// A fixture record: a live specification stating a requirement that
    /// elaborates an approved defect, which violates a second requirement
    /// whose statuses the test sets (BUG-1640, TSK-5500).
    fn chain_fixture(first: &str, second: &str) -> (Record, std::path::PathBuf) {
        // The layout is the record's, which the repository ships beside the
        // crate, and the test names it where the binary's own copy doesn't
        // exist.
        // unsafe: a test sets the environment before the fixture reads it.
        unsafe {
            std::env::set_var(
                "MEOW_LAYOUT",
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../plugins/meow-flow/lib/layout.toml"
                ),
            );
        }
        // The statuses name the directory, because the tests run in parallel
        // in one process and share the id.
        let dir = std::env::temp_dir().join(format!(
            "meow-chain-{first}-{second}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".meowpaw")).unwrap();
        std::fs::create_dir_all(dir.join("project").join("specs")).unwrap();
        std::fs::create_dir_all(dir.join("project").join("requirements")).unwrap();
        std::fs::create_dir_all(dir.join("project").join("bugs")).unwrap();
        std::fs::write(
            dir.join(".meowpaw").join("profile.toml"),
            "[record]\nroot = \"project\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("project")
                .join("requirements")
                .join("REQ-0001-first.md"),
            format!(
                "---\nid: REQ-0001\nstatus: {first}\nelaborates: [BUG-0001]\n---\n\n# REQ-0001\n"
            ),
        )
        .unwrap();
        std::fs::write(
            dir.join("project")
                .join("requirements")
                .join("REQ-0002-second.md"),
            format!("---\nid: REQ-0002\nstatus: {second}\n---\n\n# REQ-0002\n"),
        )
        .unwrap();
        std::fs::write(
            dir.join("project").join("bugs").join("BUG-0001-broke.md"),
            "---\nid: BUG-0001\nstatus: approved\nviolates: [REQ-0002]\n---\n\n# BUG-0001\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("project").join("specs").join("SPC-0001-part.md"),
            "---\nid: SPC-0001\nstatus: live\nstates: [REQ-0001]\n---\n\n# SPC-0001\n",
        )
        .unwrap();
        let layout = load_layout().unwrap();
        let record = read_record(layout, &dir, &dir.join("project"));
        (record, dir)
    }

    /// TSK-5140, REQ-3900, REQ-3672: an approved requirement and an approved
    /// decision addressing it, the decision carrying a plan where `plan` says,
    /// each written where its flag names it, so a test asks for exactly one gap.
    fn gap_fixture(
        requirement: bool,
        decision: bool,
        plan: bool,
        postpones: bool,
    ) -> (Record, std::path::PathBuf) {
        unsafe {
            std::env::set_var(
                "MEOW_LAYOUT",
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../plugins/meow-flow/lib/layout.toml"
                ),
            );
        }
        // Tests run in parallel and two ask for the same shape, so a counter
        // keeps each directory its own.
        static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let count = COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "meow-gap-{requirement}-{decision}-{plan}-{postpones}-{}-{count}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".meowpaw")).unwrap();
        std::fs::create_dir_all(dir.join("project").join("requirements")).unwrap();
        std::fs::create_dir_all(dir.join("project").join("adrs")).unwrap();
        std::fs::write(
            dir.join(".meowpaw").join("profile.toml"),
            "[record]\nroot = \"project\"\n",
        )
        .unwrap();
        if requirement {
            std::fs::write(
                dir.join("project")
                    .join("requirements")
                    .join("REQ-0001-first.md"),
                "---\nid: REQ-0001\nstatus: approved\nrevised: 2026-01-01\n---\n\n# REQ-0001\n",
            )
            .unwrap();
        }
        if decision {
            let relation = if postpones {
                "postpones: [REQ-0001]"
            } else {
                "addresses: [REQ-0001]"
            };
            let body = if plan { "## Plan\n\n1. Do it.\n" } else { "" };
            std::fs::write(
                dir.join("project").join("adrs").join("ADR-0001-a-choice.md"),
                format!("---\nid: ADR-0001\nartifact: adr\nstatus: approved\nrevised: 2026-01-01\n{relation}\n---\n\n# 0001. A choice\n\n{body}"),
            )
            .unwrap();
        }
        let layout = load_layout().unwrap();
        let record = read_record(layout, &dir, &dir.join("project"));
        (record, dir)
    }

    #[test]
    fn an_active_requirement_without_a_provider_passes() {
        // REQ-5512: a requirement in force needs no decision addressing it.
        let (record, dir) = gap_fixture(true, false, false, false);
        let found = relations(&record);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            found
                .iter()
                .all(|f| !f.message.contains("names no approved decision")),
            "a requirement with no decision was reported: {:?}",
            found.iter().map(|f| &f.message).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_provider_clears_the_requirement() {
        // TSK-5140 criterion 1, REQ-3900: the addressing decision is the
        // provider, so no finding.
        let (record, dir) = gap_fixture(true, true, false, false);
        let found = relations(&record);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            found.iter().all(|f| !f.message.contains("REQ-3900")),
            "a provided requirement was reported: {:?}",
            found.iter().map(|f| &f.message).collect::<Vec<_>>()
        );
    }

    #[test]
    fn an_addressing_decision_without_a_plan_is_reported() {
        // REQ-3672: an approved decision that addresses a requirement holds
        // its plan.
        let (record, dir) = gap_fixture(true, true, false, false);
        let found = rules(&record);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            found
                .iter()
                .any(|f| f.message.contains("carries no ## Plan (REQ-3672)")),
            "the planless decision went unreported: {:?}",
            found.iter().map(|f| &f.message).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_plan_clears_the_decision() {
        // REQ-3672: the plan in the decision is the plan.
        let (record, dir) = gap_fixture(true, true, true, false);
        let found = rules(&record);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            found.iter().all(|f| !f.message.contains("REQ-3672")),
            "a planned decision was reported: {:?}",
            found.iter().map(|f| &f.message).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_postponing_only_decision_needs_no_plan() {
        // REQ-3672: a decision that only postpones defers the work instead of
        // authorising it, so it holds no plan.
        let (record, dir) = gap_fixture(true, true, false, true);
        let found = rules(&record);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            found.iter().all(|f| !f.message.contains("REQ-3672")),
            "a postponing decision was held to a plan: {:?}",
            found.iter().map(|f| &f.message).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_violation_behind_a_specification_is_no_provider() {
        // TSK-5500 criterion 1, REQ-0139: a defect's violates names what it
        // moved against, so a withdrawn requirement behind it flags nothing.
        let (record, dir) = chain_fixture("approved", "withdrawn");
        let known = known(&record);
        let found = chains(&record, &known);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            found.iter().all(|f| !f.message.contains("REQ-0002")),
            "the walk reached the withdrawn requirement: {:?}",
            found.iter().map(|f| &f.message).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_draft_behind_a_specification_still_reports() {
        // TSK-5500 criterion 2: the exclusion hides no draft finding.
        let (record, dir) = chain_fixture("draft", "approved");
        let known = known(&record);
        let found = chains(&record, &known);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            found.iter().any(|f| f.message.contains("a draft")),
            "the draft provider went unreported: {:?}",
            found.iter().map(|f| &f.message).collect::<Vec<_>>()
        );
    }
}
