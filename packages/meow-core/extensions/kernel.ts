// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

/**
 * meowpaw kernel extension for Pi.
 *
 * This is the one extension that injects the reply shape into the system
 * prompt, and the one that puts the paw executable on PATH: the binary ships
 * with this package alone, and every other meowpaw package's launcher
 * falls back to it (REQ-4612, ADR-2810).
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { readFile } from "node:fs/promises";
import { delimiter, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const packageRoot = join(__dirname, "..");
const binDir = join(packageRoot, "bin");
const promptsDir = join(packageRoot, "prompts");

function targetTriple(): string | null {
  const cpu =
    process.arch === "arm64" || process.arch === "aarch64" ? "aarch64"
    : process.arch === "x64" || process.arch === "x86_64" ? "x86_64"
    : null;
  const system =
    process.platform === "darwin" ? "apple-darwin"
    : process.platform === "linux" ? "unknown-linux-musl"
    : process.platform === "win32" ? "pc-windows-msvc"
    : null;
  return cpu && system ? `${cpu}-${system}` : null;
}

function stripFrontMatter(text: string): string {
  return text.replace(/^---\r?\n[\s\S]*?\r?\n---(?=\r?\n|$)(?:\r?\n)*/, "");
}

function appendPath(dir: string): void {
  const current = process.env.PATH ?? "";
  const entries = current ? current.split(delimiter) : [];
  const hasDir =
    process.platform === "win32"
      ? entries.some((entry) => entry.toLowerCase() === dir.toLowerCase())
      : entries.includes(dir);
  if (!hasDir) {
    process.env.PATH = current ? `${current}${delimiter}${dir}` : dir;
  }
}

async function readPrompt(name: string): Promise<string> {
  try {
    return stripFrontMatter(await readFile(join(promptsDir, name), "utf-8")).trim();
  } catch {
    return "";
  }
}

export default async function (pi: ExtensionAPI) {
  const triple = targetTriple();
  if (triple) {
    const nativeDir = join(binDir, triple);
    const nativeBinary = join(nativeDir, process.platform === "win32" ? "paw.exe" : "paw");
    process.env.MEOWPAW_BINARY = nativeBinary;
    // Append the raw binary directory so it never shadows `meow-flow/bin/paw`,
    // which sets MEOW_LAYOUT before invoking MEOWPAW_BINARY (REQ-4612).
    appendPath(nativeDir);
  }

  // Load the bundled reply shape in the factory, so the first request
  // already holds it: print mode fires no session_start before its request.
  const replyShape = await readPrompt("reply-shape.md");

  if (!replyShape) {
    pi.on("session_start", (_event, ctx) => {
      ctx.ui?.notify?.(
        "meow-core: prompts/reply-shape.md is missing, so the reply shape was not injected",
        "warning",
      );
    });
  }

  pi.on("before_agent_start", async (event, _ctx) => {
    if (replyShape) {
      event.systemPromptOptions.promptGuidelines.push(replyShape);
    }
  });
}