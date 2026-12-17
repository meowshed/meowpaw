// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

//! Top-level `paw --help` and `paw --version` behaviour (ADR-5020, REQ-5204).

use std::process::Command;

#[test]
fn top_level_help_and_version_exit_zero_on_stdout() {
    for flag in ["--help", "-h"] {
        let out = Command::new(env!("CARGO_BIN_EXE_paw"))
            .arg(flag)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{flag}: {out:?}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.contains("usage: paw <subcommand>"),
            "{flag}: {stdout}"
        );
        if cfg!(feature = "record") {
            assert!(stdout.contains("record"), "{flag}: {stdout}");
        }
    }
    for flag in ["--version", "-V"] {
        let out = Command::new(env!("CARGO_BIN_EXE_paw"))
            .arg(flag)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{flag}: {out:?}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.trim().starts_with("paw "),
            "{flag}: expected `paw <version>`, got {stdout:?}"
        );
    }
}

#[test]
fn missing_or_unknown_subcommand_still_exits_two_on_stderr() {
    for args in [
        &[][..],
        &["no-such-unit"][..],
        &["--help", "extra"][..],
        &["--version", "--bogus"][..],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_paw"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("usage: paw <subcommand>"), "{stderr}");
    }
}
