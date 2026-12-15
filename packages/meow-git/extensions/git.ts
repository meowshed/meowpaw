// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

/**
 * meow-git extension for Pi.
 *
 * Holds the commit and push guards over every git command the model runs,
 * relaying the guard binary's verdict (SPC-1300), and asks the person before
 * each push the model runs, once for that push (ADR-2750). With no one to
 * ask, the run's own posture decides, as ADR-2380 says.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { execFile } from "node:child_process";
import { statSync } from "node:fs";
import { createRequire } from "node:module";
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

/**
 * The scm launcher of the installed `@meowshed/meow-scm` package, found the
 * way Node resolves a package, so no path leaves this package's root
 * (REQ-4130); undefined where that package isn't installed. The git binary
 * reads it from MEOW_SCM (skipped on Windows where #!/bin/sh cannot execute).
 */
function scmLauncher(): string | undefined {
  if (process.platform === "win32") return undefined;
  try {
    const manifest = createRequire(import.meta.url).resolve("@meowshed/meow-scm/package.json");
    return join(dirname(manifest), "bin", "meow-scm");
  } catch {
    return undefined;
  }
}

function runGuard(
  launcher: string,
  args: string[],
  hookEvent: object,
  timeout: number,
  cwd?: string,
): Promise<{ exitCode: number; stdout: string; stderr: string }> {
  const nativeBinary = process.env.MEOWPAW_BINARY;
  const useNative = isFile(nativeBinary);
  if (!useNative && process.platform === "win32") {
    return Promise.resolve({ exitCode: 0, stdout: "", stderr: "" });
  }
  const command = useNative ? nativeBinary : launcher;
  const argv = useNative ? ["git", ...args] : args;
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

/** Broad pre-filter delegating global flag and shell parsing to `paw git`. */
const GIT_PATTERN = /\bgit(?:\.exe)?\b/i;

/** Whether the guard printed an `ask` or `deny`, and its reason. */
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
  const scm = scmLauncher();
  if (isFile(scm)) {
    process.env.MEOW_SCM = scm;
  }

  pi.on("tool_call", async (event, ctx) => {
    if (event.toolName !== "bash") return undefined;

    const command = typeof event.input?.command === "string" ? event.input.command : "";
    let reason: string | undefined;

    if (GIT_PATTERN.test(command)) {
      const { exitCode, stderr, stdout } = await runGuard(
        join(binDir, "meow-git"),
        ["commit-guard"],
        { tool_name: "Bash", tool_input: { command }, cwd: ctx.cwd },
        30_000,
        ctx.cwd,
      );
      if (exitCode !== 0) {
        reason = stderr.trim() || stdout.trim() || "Commit blocked by meow-git";
      }
    }

    if (reason === undefined && GIT_PATTERN.test(command)) {
      const { exitCode, stderr, stdout } = await runGuard(
        join(binDir, "meow-git"),
        ["push-guard"],
        { tool_name: "Bash", tool_input: { command }, cwd: ctx.cwd },
        120_000,
        ctx.cwd,
      );
      if (exitCode !== 0) {
        reason = stderr.trim() || stdout.trim() || "Push blocked by meow-git";
      }
    }

    // Each push asks the person once, and an answer approves no other push.
    if (reason === undefined && ctx.hasUI) {
      const { exitCode, stdout, stderr } = await runGuard(
        join(binDir, "meow-git"),
        ["irreversible-guard"],
        { tool_name: "Bash", tool_input: { command }, cwd: ctx.cwd },
        10_000,
        ctx.cwd,
      );
      const verdict = decision(stdout);
      if (verdict?.decision === "deny") {
        reason = verdict.reason || "meow-git: push denied";
      } else if (verdict?.decision === "ask") {
        const question = verdict.reason || "meow-git: a push publishes commits outside the repository";
        if (!(await ctx.ui.confirm(`${question}\n\nAllow?`))) {
          reason = question;
        }
      } else if (exitCode !== 0) {
        reason = stderr.trim() || stdout.trim() || "meow-git: irreversible guard failed";
      }
    }

    if (reason === undefined) return undefined;
    return { block: true, reason };
  });

  // A command the person types with ! in front of it.
  pi.on("user_bash", async (event, ctx) => {
    let reason: string | undefined;

    if (GIT_PATTERN.test(event.command)) {
      const { exitCode, stderr, stdout } = await runGuard(
        join(binDir, "meow-git"),
        ["commit-guard"],
        { tool_name: "Bash", tool_input: { command: event.command }, cwd: ctx.cwd },
        30_000,
        ctx.cwd,
      );
      if (exitCode !== 0) {
        reason = stderr.trim() || stdout.trim() || "Commit blocked by meow-git";
      }
    }

    if (reason === undefined && GIT_PATTERN.test(event.command)) {
      const { exitCode, stderr, stdout } = await runGuard(
        join(binDir, "meow-git"),
        ["push-guard"],
        { tool_name: "Bash", tool_input: { command: event.command }, cwd: ctx.cwd },
        120_000,
        ctx.cwd,
      );
      if (exitCode !== 0) {
        reason = stderr.trim() || stdout.trim() || "Push blocked by meow-git";
      }
    }

    if (reason === undefined) return undefined;
    return {
      result: { output: reason, exitCode: 126, cancelled: false, truncated: false },
    };
  });
}
