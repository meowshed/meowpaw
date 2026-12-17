#!/usr/bin/env node
// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

// Syntax-check every JavaScript (.mjs) and TypeScript (.ts) file under
// packages/ using Node's built-in parser and TypeScript type stripping.

import { readdirSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { stripTypeScriptTypes } from "node:module";
import { extname, join, relative, resolve } from "node:path";

const SKIP = new Set(["node_modules", ".git", "bin"]);
const root = resolve(process.argv[2] ?? process.cwd());
const packagesDir = join(root, "packages");

function collect(dir, found) {
  let entries;
  try {
    entries = readdirSync(dir, { withFileTypes: true });
  } catch {
    return;
  }
  for (const entry of entries.sort((a, b) => a.name.localeCompare(b.name))) {
    if (SKIP.has(entry.name)) continue;
    const full = join(dir, entry.name);
    if (entry.isDirectory()) {
      collect(full, found);
    } else if (entry.isFile()) {
      const ext = extname(entry.name);
      if (ext === ".mjs" || ext === ".ts") {
        found.push(full);
      }
    }
  }
}

const files = [];
collect(packagesDir, files);

if (files.length === 0) {
  console.error(`no .mjs or .ts files found under ${relative(root, packagesDir) || "packages"}`);
  process.exit(1);
}

let failures = 0;

for (const file of files) {
  const shown = relative(root, file);
  const ext = extname(file);
  if (ext === ".mjs") {
    const res = spawnSync(process.execPath, ["--check", file], { encoding: "utf8" });
    if (res.status !== 0) {
      failures += 1;
      console.error(`${shown}: syntax error\n${(res.stderr || res.stdout || "").trim()}`);
    }
  } else {
    let stripped;
    try {
      const source = readFileSync(file, "utf8");
      stripped = stripTypeScriptTypes(source, { mode: "strip" });
    } catch (err) {
      failures += 1;
      console.error(`${shown}: ${err.message}`);
      continue;
    }
    const res = spawnSync(process.execPath, ["--input-type=module", "--check"], {
      input: stripped,
      encoding: "utf8",
    });
    if (res.status !== 0) {
      failures += 1;
      console.error(`${shown}: syntax error\n${(res.stderr || res.stdout || "").trim()}`);
    }
  }
}

console.log(`${files.length} Pi script files, ${failures} syntax failures`);
process.exit(failures > 0 ? 1 : 0);
