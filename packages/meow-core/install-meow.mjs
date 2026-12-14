// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

/**
 * Downloads the paw executable from the meow-full release.
 *
 * The paw executable is built once with every subcommand for six platforms and
 * published as the meow-full release; every meowpaw Pi package's installer
 * downloads the same archive, because a package bundles several units and
 * one unit's own release carries only its unit's feature (ADR-2790). This
 * script extracts the binary for the current machine and places it at
 * bin/<cpu>-<system>/paw, which is where the shell wrappers look for it.
 * Where the download or verification fails, the wrappers report each check as
 * unrun and let the command through, so a failed download breaks nothing.
 */

import { createHash } from "node:crypto";
import { createReadStream, createWriteStream, existsSync, mkdirSync, renameSync, rmSync, unlinkSync } from "node:fs";
import { chmod } from "node:fs/promises";
import { get } from "node:https";
import { arch, platform } from "node:os";
import { dirname, join } from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const RELEASE_BASE = "https://github.com/meowshed/meowpaw/releases/download";
const RELEASE_API = "https://api.github.com/repos/meowshed/meowpaw/releases/tags";
const VERSION = "0.1.0";
const MAX_REDIRECTS = 5;
const TIMEOUT_MS = 60_000;
const ALLOWED_HOSTS = new Set([
  "github.com",
  "api.github.com",
  "objects.githubusercontent.com",
  "release-assets.githubusercontent.com",
  "github-releases.githubusercontent.com",
]);

function targetTriple() {
  const os = platform();
  const rawArch = arch();
  const cpu =
    rawArch === "arm64" || rawArch === "aarch64" ? "aarch64"
    : rawArch === "x64" || rawArch === "x86_64" ? "x86_64"
    : null;
  const system =
    os === "darwin" ? "apple-darwin"
    : os === "linux" ? "unknown-linux-musl"
    : os === "win32" ? "pc-windows-msvc"
    : null;
  if (!cpu || !system) {
    console.warn(`meowpaw: unsupported platform ${os}/${rawArch}; skipping binary download`);
    process.exit(0);
  }
  return { triple: `${cpu}-${system}`, isWindows: os === "win32" };
}

function assertAllowedUrl(rawUrl) {
  const parsed = new URL(rawUrl);
  if (parsed.protocol !== "https:") {
    throw new Error(`refused non-HTTPS URL: ${parsed.protocol}`);
  }
  if (!ALLOWED_HOSTS.has(parsed.hostname)) {
    throw new Error(`refused untrusted host: ${parsed.hostname}`);
  }
  return parsed.toString();
}

function download(url, dest) {
  return new Promise((resolve, reject) => {
    mkdirSync(dirname(dest), { recursive: true });
    let settled = false;
    let activeFile = null;
    const fail = (err) => {
      if (settled) return;
      settled = true;
      const stream = activeFile;
      activeFile = null;
      if (stream && !stream.closed) {
        stream.once("close", () => reject(err));
        stream.destroy();
      } else {
        reject(err);
      }
    };
    const follow = (currentUrl, redirectsLeft) => {
      let safeUrl;
      try {
        safeUrl = assertAllowedUrl(currentUrl);
      } catch (err) {
        fail(err);
        return;
      }
      const req = get(safeUrl, { headers: { "User-Agent": "meowpaw-installer" }, timeout: TIMEOUT_MS }, (res) => {
        if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location) {
          res.resume();
          if (redirectsLeft <= 0) {
            fail(new Error(`too many redirects for ${url}`));
            return;
          }
          let next;
          try {
            next = new URL(res.headers.location, safeUrl).toString();
          } catch (err) {
            fail(err);
            return;
          }
          follow(next, redirectsLeft - 1);
          return;
        }
        if (res.statusCode !== 200) {
          res.resume();
          fail(new Error(`HTTP ${res.statusCode} for ${safeUrl}`));
          return;
        }
        const file = createWriteStream(dest);
        activeFile = file;
        res.on("error", fail);
        file.on("error", (err) => {
          res.destroy();
          fail(err);
        });
        res.pipe(file);
        file.on("finish", () => {
          file.close((err) => {
            activeFile = null;
            if (err) fail(err);
            else if (!settled) {
              settled = true;
              resolve();
            }
          });
        });
      });
      req.on("timeout", () => {
        req.destroy(new Error(`request timed out after ${TIMEOUT_MS}ms for ${safeUrl}`));
      });
      req.on("error", fail);
    };
    follow(url, MAX_REDIRECTS);
  });
}

function fetchJson(url) {
  return new Promise((resolve, reject) => {
    let settled = false;
    const fail = (err) => {
      if (settled) return;
      settled = true;
      reject(err);
    };
    const follow = (currentUrl, redirectsLeft) => {
      let safeUrl;
      try {
        safeUrl = assertAllowedUrl(currentUrl);
      } catch (err) {
        fail(err);
        return;
      }
      const req = get(
        safeUrl,
        { headers: { "User-Agent": "meowpaw-installer", Accept: "application/vnd.github+json" }, timeout: TIMEOUT_MS },
        (res) => {
          if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location) {
            res.resume();
            if (redirectsLeft <= 0) {
              fail(new Error(`too many redirects for ${url}`));
              return;
            }
            let next;
            try {
              next = new URL(res.headers.location, safeUrl).toString();
            } catch (err) {
              fail(err);
              return;
            }
            follow(next, redirectsLeft - 1);
            return;
          }
          let body = "";
          res.setEncoding("utf-8");
          res.on("data", (chunk) => { body += chunk; });
          res.on("error", fail);
          res.on("end", () => {
            if (res.statusCode !== 200) {
              fail(new Error(`HTTP ${res.statusCode} reading ${safeUrl}`));
              return;
            }
            try {
              const parsed = JSON.parse(body);
              if (!settled) {
                settled = true;
                resolve(parsed);
              }
            } catch (err) {
              fail(err);
            }
          });
        },
      );
      req.on("timeout", () => req.destroy(new Error(`request timed out after ${TIMEOUT_MS}ms for ${safeUrl}`)));
      req.on("error", fail);
    };
    follow(url, MAX_REDIRECTS);
  });
}

async function fetchExpectedSha256(version) {
  const pinned = process.env.MEOWPAW_ARCHIVE_SHA256?.trim().toLowerCase();
  if (pinned) {
    if (!/^[0-9a-f]{64}$/.test(pinned)) {
      throw new Error("MEOWPAW_ARCHIVE_SHA256 is not a 64-character hex digest");
    }
    return pinned;
  }
  const release = await fetchJson(`${RELEASE_API}/meow-full-v${version}`);
  const notes = String(release.body ?? "");
  const match = notes.match(/SHA-256:\s*`([0-9a-f]{64})`/i);
  if (!match) {
    throw new Error(`release meow-full-v${version} notes contain no SHA-256 digest`);
  }
  return match[1].toLowerCase();
}

function sha256File(filePath) {
  return new Promise((resolve, reject) => {
    const hash = createHash("sha256");
    const stream = createReadStream(filePath);
    stream.on("data", (chunk) => hash.update(chunk));
    stream.on("error", reject);
    stream.on("end", () => resolve(hash.digest("hex")));
  });
}

async function main() {
  const { triple, isWindows } = targetTriple();
  const scriptDir = dirname(fileURLToPath(import.meta.url));
  const binDir = join(scriptDir, "bin", triple);
  const exe = isWindows ? "paw.exe" : "paw";
  const dest = join(binDir, exe);

  if (existsSync(dest)) process.exit(0);

  const archiveUrl = `${RELEASE_BASE}/meow-full-v${VERSION}/meow-full-${VERSION}.zip`;
  const tmp = join(scriptDir, "bin", `.tmp-${triple}-${process.pid}-${Date.now()}.zip`);
  console.log(`meowpaw: downloading the paw executable for ${triple} from meow-full v${VERSION}`);

  try {
    const expectedSha = await fetchExpectedSha256(VERSION);
    await download(archiveUrl, tmp);
    const actualSha = await sha256File(tmp);
    if (actualSha !== expectedSha) {
      throw new Error(`SHA-256 mismatch: expected ${expectedSha}, got ${actualSha}`);
    }
    mkdirSync(binDir, { recursive: true });
    if (isWindows) {
      const inner = join(binDir, `extract-${process.pid}-${Date.now()}`);
      try {
        execFileSync(
          "powershell",
          [
            "-NoProfile",
            "-Command",
            "Expand-Archive -LiteralPath $env:MEOW_ARCHIVE -DestinationPath $env:MEOW_EXTRACT -Force",
          ],
          { stdio: "pipe", env: { ...process.env, MEOW_ARCHIVE: tmp, MEOW_EXTRACT: inner } },
        );
        renameSync(join(inner, `paw-${triple}.exe`), dest);
      } finally {
        try {
          rmSync(inner, { recursive: true, force: true, maxRetries: 3, retryDelay: 100 });
        } catch {
          /* transient Windows file lock */
        }
      }
    } else {
      execFileSync("unzip", ["-jo", tmp, `paw-${triple}`, "-d", binDir], { stdio: "pipe" });
      // The archive names each binary with its target triple; the wrappers
      // look for a plain paw.
      renameSync(join(binDir, `paw-${triple}`), dest);
      await chmod(dest, 0o755);
    }
    if (platform() === "darwin") {
      // The binary was built under Linux, so it carries no signature, and
      // macOS kills an unsigned arm64 binary on sight. An ad-hoc signature
      // is all it needs to run.
      try {
        execFileSync("codesign", ["--force", "--sign", "-", dest], { stdio: "pipe" });
      } catch {
        console.warn("meowpaw: codesign was not found; the binary may not run");
      }
    }
  } finally {
    try { unlinkSync(tmp); } catch { /* the download may have failed */ }
  }
}

main().catch((e) => {
  console.warn(`meowpaw: binary download failed (${e.message}); the shell wrappers will report unrun`);
  process.exit(0);
});
