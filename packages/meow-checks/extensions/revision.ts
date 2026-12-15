// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

/**
 * Advances the revision counter after each bash, edit or write call, as the
 * unit's `PostToolUse` and `PostToolUseFailure` hooks do on Claude Code
 * (REQ-4104, REQ-2728). Pi runs `tool_result` for a call that failed as well
 * as one that passed, and a failed call can still have changed the tree. The
 * handler changes no result and blocks nothing.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { execFile } from "node:child_process";
import { statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const launcher = join(__dirname, "..", "bin", "meow-checks");
const CHANGING = new Set(["bash", "edit", "write"]);

function isFile(path: string | undefined): path is string {
  if (!path) return false;
  try {
    return statSync(path).isFile();
  } catch {
    return false;
  }
}

export default function (pi: ExtensionAPI) {
  pi.on("tool_result", async (event, ctx) => {
    if (!CHANGING.has(event.toolName)) return undefined;
    const nativeBinary = process.env.MEOWPAW_BINARY;
    const useNative = isFile(nativeBinary);
    if (!useNative && process.platform === "win32") return undefined;
    const args = ["revision"];
    const command = useNative ? nativeBinary : launcher;
    const argv = useNative ? ["verbs", ...args] : args;
    await new Promise<void>((resolve) => {
      const child = execFile(command, argv, { cwd: ctx.cwd, timeout: 10_000 }, () => resolve());
      child.stdin?.on("error", () => {});
      child.stdin?.end("{}");
    });
    return undefined;
  });
}
