// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

/**
 * meow-github extension for Pi.
 *
 * Asks a person before a gh command changes how the repository is
 * governed, relaying the guard binary's decision (SPC-1300). Where there
 * is no one to ask, the command is denied. It also asks before each merge,
 * release or issue or pull request write the model runs, once for that
 * call (ADR-2750); with no one to ask, the run's own posture decides, as
 * ADR-2380 says.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { execFile } from "node:child_process";
import { statSync } from "node:fs";
import { delimiter, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const binDir = join(__dirname, "..", "bin");

function prependPath(dir: string): void {
  const current = process.env.PATH ?? "";
  const entries = current ? current.split(delimiter) : [];
  const hasDir =
    process.platform === "win32"
      ? entries.some((entry) => entry.toLowerCase() === dir.toLowerCase())
      : entries.includes(dir);
  if (!hasDir) {
    process.env.PATH = current ? `${dir}${delimiter}${current}` : dir;
  }
}

function isFile(path: string | undefined): path is string {
  if (!path) return false;
  try {
    return statSync(path).isFile();
  } catch {
    return false;
  }
}

function runGuard(
  subcommand: string,
  launcher: string,
  args: string[],
  hookEvent: object,
  timeout: number,
  cwd?: string,
): Promise<{ exitCode: number; stdout: string; stderr: string }> {
  const nativeBinary = process.env.MEOWPAW_BINARY;
  const useNative = isFile(nativeBinary);
  if (!useNative && process.platform === "win32") {
    // Without the native binary on Windows, the #!/bin/sh wrapper can't run;
    // abstain to match the Pi launchers' fail-open fallback (SPC-1300).
    return Promise.resolve({ exitCode: 0, stdout: "", stderr: "" });
  }
  const command = useNative ? nativeBinary : launcher;
  const argv = useNative ? [subcommand, ...args] : args;
  return new Promise((resolve) => {
    const child = execFile(command, argv, { timeout, cwd }, (error, stdout, stderr) => {
      const code = error
        ? typeof (error as NodeJS.ErrnoException & { code?: number | string }).code === "number"
          ? ((error as NodeJS.ErrnoException & { code?: number }).code as number)
          : 1
        : 0;
      const errText = stderr || (error ? error.message : "");
      resolve({
        exitCode: code,
        stdout: stdout ?? "",
        stderr: errText,
      });
    });
    child.stdin?.on("error", () => {});
    child.stdin?.end(JSON.stringify(hookEvent));
  });
}

/** The permission decision a guard printed, or undefined where it stayed silent. */
function decision(stdout: string): { decision: string; reason: string } | undefined {
  for (const raw of [stdout, ...stdout.split(/\r?\n/).reverse()]) {
    const candidate = raw.trim();
    if (!candidate.startsWith("{")) continue;
    try {
      const parsed = JSON.parse(candidate) as {
        hookSpecificOutput?: { permissionDecision?: unknown; permissionDecisionReason?: unknown };
      };
      const verdict = parsed.hookSpecificOutput?.permissionDecision;
      if (verdict === "ask" || verdict === "deny") {
        const reason = parsed.hookSpecificOutput?.permissionDecisionReason;
        return { decision: verdict, reason: typeof reason === "string" ? reason : "" };
      }
    } catch {
      // Ignore non-JSON lines and inspect earlier lines.
    }
  }
  return undefined;
}

export default async function (pi: ExtensionAPI) {
  prependPath(binDir);

  async function governance(
    command: string,
    ctx: { cwd?: string; hasUI: boolean; ui: { confirm(q: string): Promise<boolean> } },
  ): Promise<string | undefined> {
    const { exitCode, stdout, stderr } = await runGuard(
      "github",
      join(binDir, "meow-github"),
      ["governance-guard"],
      { tool_name: "Bash", tool_input: { command }, cwd: ctx.cwd },
      10_000,
      ctx.cwd,
    );
    const verdict = decision(stdout);
    if (verdict?.decision === "deny") {
      return verdict.reason || "meow-github: command denied by governance guard";
    }
    if (verdict?.decision === "ask") {
      const allow = ctx.hasUI ? await ctx.ui.confirm(`${verdict.reason}\n\nAllow?`) : false;
      return allow ? undefined : verdict.reason;
    }
    if (exitCode !== 0) {
      return stderr.trim() || stdout.trim() || "meow-github: governance guard failed";
    }
    return undefined;
  }

  /** The person's answer about one irreversible call, as a reason to block. */
  async function irreversible(
    command: string,
    ctx: { cwd?: string; hasUI: boolean; ui: { confirm(q: string): Promise<boolean> } },
  ): Promise<string | undefined> {
    if (!ctx.hasUI) return undefined;

    const { exitCode, stdout, stderr } = await runGuard(
      "github",
      join(binDir, "meow-github"),
      ["irreversible-guard"],
      { tool_name: "Bash", tool_input: { command }, cwd: ctx.cwd },
      10_000,
      ctx.cwd,
    );
    const verdict = decision(stdout);
    if (verdict?.decision === "deny") {
      return verdict.reason || "meow-github: command denied";
    }
    if (verdict?.decision === "ask") {
      return (await ctx.ui.confirm(`${verdict.reason}\n\nAllow?`)) ? undefined : verdict.reason;
    }
    if (exitCode !== 0) {
      return stderr.trim() || stdout.trim() || "meow-github: irreversible guard failed";
    }
    return undefined;
  }

  pi.on("tool_call", async (event, ctx) => {
    if (event.toolName !== "bash") return undefined;

    const command = typeof event.input?.command === "string" ? event.input.command : "";
    const reason = (await governance(command, ctx)) ?? (await irreversible(command, ctx));
    if (reason === undefined) return undefined;
    return { block: true, reason };
  });

  pi.on("user_bash", async (event, ctx) => {
    const reason = await governance(event.command, ctx);
    if (reason === undefined) return undefined;
    return {
      result: { output: reason, exitCode: 126, cancelled: false, truncated: false },
    };
  });
}
