#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

"""Writes each unit's launcher and Pi extension from one template (REQ-4624, REQ-4510).

A unit's launcher and its package's launcher share one skeleton per host, and
the facts that differ per unit (its subcommand, the comment saying what the
launcher does without a binary, the lines it runs before the binary, and the
fallback it prints) are declared in `tools/launchers.toml`. A package extension
that only puts the launcher on PATH is the same file for every unit, so it has
no facts. The generator lives in `tools/` because a unit's file may not run a
path outside its own directory and the kernel may not name a unit.

    python3 tools/generate_launchers.py          # write the files
    python3 tools/generate_launchers.py --check  # fail naming each file that differs
"""

import os
import stat
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FACTS = Path(__file__).resolve().parent / "launchers.toml"

HEAD_TOP = """#!/bin/sh
# SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
# SPDX-License-Identifier: Apache-2.0

# Runs this unit's binary of the native tool for this machine (SPC-1080).
@COMMENT@

case $0 in
*/*) here=${0%/*} ;;
*) here=$(command -v "$0") && here=${here%/*} ;;
esac
"""

PROBE = """system='' cpu='' exe=''
case $(uname -s 2>/dev/null) in
Darwin) system=apple-darwin ;;
Linux) system=unknown-linux-musl ;;
MINGW* | MSYS* | CYGWIN*) system=pc-windows-msvc exe=.exe ;;
esac
case $(uname -m 2>/dev/null) in
arm64 | aarch64) cpu=aarch64 ;;
x86_64 | amd64) cpu=x86_64 ;;
esac
binary="$here/$cpu-$system/paw$exe"
"""

CLAUDE_CACHE_READ = """# The path found on an earlier run, kept under the data directory the platform
# gives this unit (REQ-4510), so a guarded call neither probes the machine nor
# walks the core unit's data directory again. A cache that is missing,
# unreadable, written for another place or another PATH (the tools it probes
# with), superseded by a checkout build or a meow-root update, or naming a
# binary that is gone means resolve again.
binary='' cache='' beside='' core_file='' root='' core_github_source=''
resolved_now='' cached_claude_sig='' cached_claude_ver=''
if [ -n "${CLAUDE_PLUGIN_DATA:-}" ]; then
  cache="$CLAUDE_PLUGIN_DATA/binary-@NAME@"
  if [ -r "$cache" ]; then
    if {
      IFS= read -r cached_here &&
        IFS= read -r cached_path &&
        IFS= read -r cached_binary &&
        IFS= read -r cached_beside &&
        IFS= read -r cached_core &&
        IFS= read -r cached_root &&
        IFS= read -r cached_claude_sig &&
        IFS= read -r cached_claude_ver
    } <"$cache" 2>/dev/null; then
      if [ "$cached_here" = "$here" ] && [ "$cached_path" = "$PATH" ] && [ -f "$cached_binary" ]; then
        stale=''
        if [ -n "$cached_beside" ] && [ "$cached_binary" != "$cached_beside" ] && [ -f "$cached_beside" ]; then
          stale=1
        elif [ -n "$cached_core" ] && [ -r "$cached_core" ]; then
          IFS= read -r current_root <"$cached_core" 2>/dev/null
          [ "$current_root" = "$cached_root" ] || stale=1
        fi
        if [ -z "$stale" ]; then
          binary=$cached_binary
          beside=$cached_beside
          core_file=$cached_core
          root=$cached_root
        fi
      fi
    else
      cached_claude_sig='' cached_claude_ver=''
    fi
  fi
fi
if [ -z "$binary" ]; then
"""

CLAUDE_CACHE_WRITE = """  if [ -z "$system" ] || [ -z "$cpu" ] || [ ! -f "$binary" ]; then
    binary=''
    # The core unit's own bin/, where $root points, carries no binary at all
    # where a marketplace added with source github installed it, because that
    # source ships none of the six platforms. Naming the install command would
    # tell the person to run what already ran, so the reason names the cause
    # and the marketplace that does carry one instead (REQ-5200, ADR-3080).
    if [ -n "$root" ]; then
      core_github_source=1
      for target in "$root"/bin/*-*-*/; do
        if [ -d "$target" ]; then
          core_github_source=''
          break
        fi
      done
    fi
  else
    resolved_now=1
  fi
fi
"""

CLAUDE_FIND = """  # Loaded in place from a checkout, the core unit sits beside this one, and
  # its build wins, because a check of a checkout measures that checkout
  # (REQ-2928). An installed unit has nothing there, and finds the shared binary
  # through the core unit's data directory, which the platform documents and
  # the core unit's session start writes (REQ-4504). The unit's own build beside
  # it is the fallback.
  root='' core_file=''
  beside="$here/../../meow-core/bin/$cpu-$system/paw$exe"
  if [ -f "$beside" ]; then
    binary=$beside
  else
    data=${CLAUDE_PLUGIN_DATA:+${CLAUDE_PLUGIN_DATA%/*}}
    for core in "${data:-$HOME/.claude/plugins/data}"/meow-core-*/meow-root; do
      [ -f "$core" ] || continue
      IFS= read -r root <"$core" 2>/dev/null
      if [ -n "$root" ] && [ -f "$root/bin/$cpu-$system/paw$exe" ]; then
        binary="$root/bin/$cpu-$system/paw$exe"
        core_file=$core
        break
      fi
    done
  fi
"""

CLAUDE_PLATFORM = r"""# The platform version this unit was tested on, from its requires.toml
# (REQ-1738): on an older one the launcher stops here without running the
# binary, because the unit's behaviour was never seen on it. The version the
# platform reports comes from `claude --version`, cached under the unit's data
# directory alongside the binary path (REQ-2716, REQ-4510).
required='' claude_sig='' reported='' cache_dirty=''
if [ -r "$here/../requires.toml" ]; then
  while IFS= read -r line || [ -n "$line" ]; do
    case $line in
    claude_code=*\"*\"* | claude_code[[:blank:]]*=*\"*\"*)
      rest=${line#*\"}
      required=${rest%%\"*}
      break
      ;;
    esac
  done <"$here/../requires.toml"
fi
if [ -n "$required" ]; then
  claude_bin=$(command -v claude 2>/dev/null || true)
  if [ -n "$claude_bin" ]; then
    claude_sig="$claude_bin|$(ls -dlLi "$claude_bin" 2>/dev/null || true)"
  fi
  if [ -n "$claude_sig" ] && [ "$claude_sig" = "$cached_claude_sig" ] && [ -n "$cached_claude_ver" ]; then
    reported=$cached_claude_ver
  else
    raw_ver=$(claude --version 2>/dev/null || true)
    ver=${raw_ver%%[!0-9.]*}
    case $ver in
    [0-9]*.[0-9]*.[0-9]*)
      o1=${ver%%.*}
      vrest=${ver#*.}
      o2=${vrest%%.*}
      o3=${vrest#*.}
      o3=${o3%%.*}
      case "$o1$o2$o3" in
      '' | *[!0-9]*) reported='' ;;
      *)
        if [ -n "$o1" ] && [ -n "$o2" ] && [ -n "$o3" ]; then
          reported="$o1.$o2.$o3"
          [ -n "$claude_sig" ] && cache_dirty=1
        fi
        ;;
      esac
      ;;
    esac
  fi
  if [ -z "$reported" ]; then
    echo "paw: the platform's version is unknown, and this unit was tested on claude $required; it runs anyway" >&2
  else
    o1=${reported%%.*}
    orest=${reported#*.}
    o2=${orest%%.*}
    o3=${orest#*.}
    n1=${required%%.*}
    nrest=${required#*.}
    n2=${nrest%%.*}
    n3=${nrest#*.}
    n3=${n3%%[!0-9]*}
    if [ "${o1:-0}" -lt "${n1:-0}" ] || { [ "${o1:-0}" -eq "${n1:-0}" ] && [ "${o2:-0}" -lt "${n2:-0}" ]; } ||
      { [ "${o1:-0}" -eq "${n1:-0}" ] && [ "${o2:-0}" -eq "${n2:-0}" ] && [ "${o3:-0}" -lt "${n3:-0}" ]; }; then
      echo "paw: the platform reports claude $reported, and this unit was tested on claude $required, so it stops: install claude $required or later" >&2
@GUARD_STOP@      exit 3
    fi
  fi
fi
"""

CLAUDE_RUN = r"""if [ -n "$binary" ] && { [ -x "$binary" ] || chmod +x "$binary" 2>/dev/null; } && [ -x "$binary" ]; then
  if [ -n "$cache" ] && { [ -n "$resolved_now" ] || [ -n "$cache_dirty" ]; }; then
    tmp_cache="$cache.tmp.$$"
    if { mkdir -p "$CLAUDE_PLUGIN_DATA" && printf '%s\n%s\n%s\n%s\n%s\n%s\n%s\n%s\n' \
      "$here" "$PATH" "$binary" "$beside" "$core_file" "$root" "$claude_sig" "$reported" >"$tmp_cache" &&
      mv -f "$tmp_cache" "$cache"; } 2>/dev/null; then
      :
    else
      rm -f "$tmp_cache" 2>/dev/null
    fi
  fi
@PROLOGUE@  exec "$binary" @SUBCOMMAND@ "$@"
fi

"""

PI_RUN_ENV = """# The core extension exports the shared executable path for this wrapper.
if [ -n "${MEOWPAW_BINARY:-}" ] && [ -f "$MEOWPAW_BINARY" ] && { [ -x "$MEOWPAW_BINARY" ] || chmod +x "$MEOWPAW_BINARY" 2>/dev/null; } && [ -x "$MEOWPAW_BINARY" ]; then
@PROLOGUE@  exec "$MEOWPAW_BINARY" @SUBCOMMAND@ "$@"
fi

"""

PI_RUN = """beside="$here/../../meow-core/bin/$cpu-$system/paw$exe"
if [ -n "$system" ] && [ -n "$cpu" ]; then
  [ -f "$beside" ] && { [ -x "$beside" ] || chmod +x "$beside" 2>/dev/null; } && [ -x "$beside" ] && binary=$beside
fi
if [ -n "$system" ] && [ -n "$cpu" ] && [ -f "$binary" ] && { [ -x "$binary" ] || chmod +x "$binary" 2>/dev/null; } && [ -x "$binary" ]; then
@PROLOGUE@  exec "$binary" @SUBCOMMAND@ "$@"
fi

"""

AGY_RUN = """if [ -n "$system" ] && [ -n "$cpu" ]; then
  found=''
  beside="$here/../../meow-core/bin/$cpu-$system/paw$exe"
  if [ -f "$beside" ] && { [ -x "$beside" ] || chmod +x "$beside" 2>/dev/null; } && [ -x "$beside" ]; then
    found=$beside
  else
    if [ -n "${PLUGIN_DATA:-}" ]; then
      data=${PLUGIN_DATA%/}
      data=${data%/*}
    else
      data="$HOME/.gemini/config/plugins/data"
    fi
    for core in "$data"/meow-core*/meow-root "$HOME/.gemini/config/plugins/data"/meow-core*/meow-root; do
      [ -f "$core" ] || continue
      IFS= read -r root <"$core" 2>/dev/null
      cand="$root/bin/$cpu-$system/paw$exe"
      if [ -n "$root" ] && [ -f "$cand" ] && { [ -x "$cand" ] || chmod +x "$cand" 2>/dev/null; } && [ -x "$cand" ]; then
        found=$cand
        break
      fi
    done
  fi
  [ -n "$found" ] && binary=$found
fi
if [ -n "$system" ] && [ -n "$cpu" ] && [ -f "$binary" ] && { [ -x "$binary" ] || chmod +x "$binary" 2>/dev/null; } && [ -x "$binary" ]; then
@PROLOGUE@  exec "$binary" @SUBCOMMAND@ "$@"
fi

"""

REASON_CLAUDE = """if [ -n "$core_github_source" ]; then
  reason="no paw executable was found for this machine, $(uname -s 2>/dev/null) on $(uname -m 2>/dev/null); this install carries no binary for any machine, which a marketplace added with source github ships none of; add https://meow.retran.me/meowpaw/marketplace.json instead"
  fix="claude plugin marketplace add https://meow.retran.me/meowpaw/marketplace.json"
else
  reason="no paw executable was found for this machine, $(uname -s 2>/dev/null) on $(uname -m 2>/dev/null); install meow-core, which ships the shared binary for macOS, Linux and Windows on arm64 and x86_64"
  fix="claude plugin install meow-core@meowpaw"
fi
"""
REASON_PI = (
    'reason="no paw executable was found for this machine, $(uname -s 2>/dev/null) on $(uname -m 2>/dev/null); '
    'install @meowshed/meow-core, which ships the shared binary for macOS, Linux and Windows on arm64 and x86_64"\n'
)
REASON_AGY = (
    'reason="no paw executable was found for this machine, $(uname -s 2>/dev/null) on $(uname -m 2>/dev/null); '
    'install meow-core or build the shared binary with crates/meow/build-units for macOS, Linux and Windows on arm64 and x86_64"\n'
)

STANDARD_TAIL = """case "$1" in
@COMMANDS@)
  echo "@NAME@ $1: @STATE@: $reason"
  exit 3
  ;;
*)
  echo "usage: @USAGE@" >&2
  exit 2
  ;;
esac
"""

EXTENSION = """// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

/**
 * Pi extension for this unit.
 *
 * Puts the package's launcher on PATH so the skills call it by name, the
 * way Claude Code does natively for a plugin's bin/. The paw executable comes
 * from the core package's install (REQ-4612).
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { delimiter, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const binDir = join(__dirname, "..", "bin");

export default function (_pi: ExtensionAPI) {
  const current = process.env.PATH ?? "";
  const entries = current ? current.split(delimiter) : [];
  const hasDir =
    process.platform === "win32"
      ? entries.some((entry) => entry.toLowerCase() === binDir.toLowerCase())
      : entries.includes(binDir);
  if (!hasDir) {
    process.env.PATH = current ? `${binDir}${delimiter}${current}` : binDir;
  }
}
"""


def host_facts(unit: dict, host: str) -> dict:
    """The unit's facts for one host: the shared table, overridden by the host's own."""
    return {**{k: v for k, v in unit.items() if k not in ("claude", "pi", "agy", "file")}, **unit.get(host, {})}


def launcher(name: str, unit: dict, host: str) -> str:
    """The launcher text for one unit on one host ("claude", "pi", or "agy"); `name` is the launcher's file name."""
    facts = host_facts(unit, host)
    comment = "\n".join("# " + line for line in facts["comment"])
    text = HEAD_TOP.replace("@COMMENT@", comment)
    prologue = facts.get("prologue", "")
    if host == "claude":
        probe = "".join(f"  {line}\n" if line else "\n" for line in PROBE.splitlines())
        guards = facts.get("guards")
        guard_stop = (
            f'      case "$1" in\n'
            f'      {guards})\n'
            f'        cat >/dev/null 2>&1\n'
            f'        exit 2\n'
            f'        ;;\n'
            f'      esac\n'
            if guards
            else ""
        )
        text += (
            CLAUDE_CACHE_READ.replace("@NAME@", name)
            + probe
            + CLAUDE_FIND
            + CLAUDE_CACHE_WRITE
            + CLAUDE_PLATFORM.replace("@GUARD_STOP@", guard_stop)
            + CLAUDE_RUN.replace("@PROLOGUE@", prologue).replace("@SUBCOMMAND@", facts["subcommand"])
        )
    elif host == "agy":
        text += (
            PI_RUN_ENV.replace("@PROLOGUE@", prologue).replace("@SUBCOMMAND@", facts["subcommand"])
            + PROBE
            + AGY_RUN.replace("@PROLOGUE@", prologue).replace("@SUBCOMMAND@", facts["subcommand"])
        )
    else:
        text += (
            PI_RUN_ENV.replace("@PROLOGUE@", prologue).replace("@SUBCOMMAND@", facts["subcommand"])
            + PROBE
            + PI_RUN.replace("@PROLOGUE@", prologue).replace("@SUBCOMMAND@", facts["subcommand"])
        )
    reason = REASON_CLAUDE if host == "claude" else (REASON_AGY if host == "agy" else REASON_PI)
    uses_fix = "$fix" in facts.get("tail", "")
    if host == "claude" and not uses_fix:
        # A unit whose tail never reads $fix leaves it set and unread, which
        # shellcheck flags as unused in that file, correctly: it is.
        reason = "\n".join(line for line in reason.splitlines() if "fix=" not in line) + "\n"
    if "tail" in facts:
        tail = facts["tail"].replace("@REASON@\n", reason).replace("@REASON@", reason.rstrip("\n"))
    else:
        tail = reason + (
            STANDARD_TAIL.replace("@COMMANDS@", facts["commands"])
            .replace("@NAME@", name)
            .replace("@STATE@", facts["state"])
            .replace("@USAGE@", facts["usage"])
        )
    return text + tail.rstrip("\n") + "\n"


def expected(root: Path = ROOT, facts: Path = FACTS) -> dict[Path, str]:
    """Every file the generator writes, keyed by its path under `root`."""
    table = tomllib.loads(facts.read_text(encoding="utf-8"))
    files: dict[Path, str] = {}
    for name, unit in table["launcher"].items():
        file = unit.get("file", name)
        files[root / "plugins" / name / "bin" / file] = launcher(file, unit, "claude")
        files[root / "packages" / name / "bin" / file] = launcher(file, unit, "pi")
        files[root / "agy" / name / "bin" / file] = launcher(file, unit, "agy")
    for name in table["extension"]["units"]:
        files[root / "packages" / name / "extensions" / "bin.ts"] = EXTENSION
    return files


def differing(root: Path = ROOT, facts: Path = FACTS) -> list[Path]:
    """The generated files whose committed text or mode differs, or that are missing."""
    out = []
    for path, text in expected(root, facts).items():
        try:
            same = path.read_text(encoding="utf-8") == text
            if same and os.name != "nt" and path.parent.name == "bin":
                mode = stat.S_IMODE(path.stat().st_mode)
                same = bool(mode & stat.S_IXUSR) and (mode & 0o002) == 0
        except OSError:
            same = False
        if not same:
            out.append(path)
    return out


def main(argv: list[str]) -> int:
    if argv == ["--check"]:
        bad = differing()
        for path in bad:
            print(f"{path.relative_to(ROOT)}: differs from what tools/generate_launchers.py writes")
        if bad:
            return 1
        print(f"{len(expected())} generated files equal their template")
        return 0
    if argv:
        print("usage: generate_launchers.py [--check]", file=sys.stderr)
        return 2
    for path, text in expected().items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        if path.parent.name == "bin":
            path.chmod(0o755)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
