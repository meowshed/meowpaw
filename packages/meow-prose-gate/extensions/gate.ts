// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

/**
 * meow-prose-gate extension for Pi.
 *
 * Holds the prose gate over every publish command the model or the person
 * runs: the extension pipes the hook JSON to the gate binary and relays
 * its verdict, and the binary holds the judge itself (SPC-1300).
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { execFile } from "node:child_process";
import { statSync } from "node:fs";
import { delimiter, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const packageRoot = join(__dirname, "..");
const binDir = join(packageRoot, "bin");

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
 * Run a guard binary with the hook JSON on standard input, which is the one
 * contract every meow guard reads: exit 0 allows, exit 2 blocks with its
 * reason on standard error, and any other failure abstains (REQ-2714).
 */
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
  const argv = useNative ? ["prose", ...args] : args;
  const env = {
    ...process.env,
    MEOW_PROSE_GATE_UNIT: process.env.MEOW_PROSE_GATE_UNIT || packageRoot,
  };
  return new Promise((resolve) => {
    const child = execFile(command, argv, { timeout, cwd, env }, (error, stdout, stderr) => {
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

/** Broad pre-filter delegating flag and subcommand parsing to `paw prose check`. */
const PROSE_GATE_PATTERN = /\bgit(?:\.exe)?\b[\s\S]*\bcommit\b|\bgh(?:\.exe)?\b/i;

export default async function (pi: ExtensionAPI) {
  // The skills and this extension call the bundled wrapper by name.
  prependPath(binDir);

  /** The prose gate's verdict for one command, or undefined to pass through. */
  async function proseGate(command: string, ctx: { cwd?: string }): Promise<string | undefined> {
    if (!PROSE_GATE_PATTERN.test(command)) return undefined;

    const { exitCode, stderr, stdout } = await runGuard(
      join(binDir, "meow-prose-gate"),
      ["check"],
      { tool_name: "Bash", tool_input: { command }, cwd: ctx.cwd },
      120_000,
      ctx.cwd,
    );

    // Only exit code 2 is a prose-gate rejection; any crash or timeout abstains (REQ-2714).
    if (exitCode === 2) {
      return stderr.trim() || stdout.trim() || "Prose gate: text fails a writing rule";
    }
    return undefined;
  }

  // The model's publish commands.
  pi.on("tool_call", async (event, ctx) => {
    if (event.toolName !== "bash") return undefined;

    const command = typeof event.input?.command === "string" ? event.input.command : "";
    const reason = await proseGate(command, ctx);
    if (reason === undefined) return undefined;

    return { block: true, reason };
  });

  // A publish the person types with ! in front of it.
  pi.on("user_bash", async (event, ctx) => {
    const reason = await proseGate(event.command, ctx);
    if (reason === undefined) return undefined;

    return {
      result: { output: reason, exitCode: 126, cancelled: false, truncated: false },
    };
  });
}
