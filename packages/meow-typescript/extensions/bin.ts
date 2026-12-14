// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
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
