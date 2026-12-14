// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

/**
 * meow-loop extension for Pi.
 *
 * Holds a run inside its own step and its own state: a run starts from the
 * session through the runner's `prompt` subcommand (REQ-4616), every other
 * submitted input reaches the same subcommand so the person's next prompt
 * ends the run `cancelled`, the settle boundary asks the runner's `stop`
 * subcommand and continues once with the frozen prompt it names, and the
 * guards deny the Bash command that would start a run and the write that
 * would touch a run's files (SPC-1300).
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { execFile } from "node:child_process";
import { existsSync } from "node:fs";
import { delimiter, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));
const packageRoot = join(__dirname, "..");
const binDir = join(packageRoot, "bin");

function prependPath(dir: string): void {
  const current = process.env.PATH ?? "";
  const entries = current ? current.split(delimiter) : [];
  if (!entries.includes(dir)) {
    process.env.PATH = current ? `${dir}${delimiter}${current}` : dir;
  }
}

function runRunner(
  args: string[],
  event: object,
  timeout: number,
  cwd?: string,
): Promise<{ exitCode: number; stdout: string; stderr: string }> {
  const nativeBinary = process.env.MEOWPAW_BINARY;
  const useNative = Boolean(nativeBinary && existsSync(nativeBinary));
  const command = useNative ? (nativeBinary as string) : join(binDir, "meow-loop");
  const argv = useNative ? ["loop", ...args] : args;
  const env = {
    ...process.env,
    MEOW_LOOP_UNIT: process.env.MEOW_LOOP_UNIT || packageRoot,
    MEOW_LAYOUT: process.env.MEOW_LAYOUT || join(packageRoot, "lib", "layout.toml"),
  };
  return new Promise((resolve) => {
    const child = execFile(command, argv, { timeout, cwd, env }, (error, stdout, stderr) => {
      const code = error
        ? typeof (error as NodeJS.ErrnoException & { code?: number | string }).code === "number"
          ? ((error as NodeJS.ErrnoException & { code?: number }).code as number)
          : 1
        : 0;
      resolve({
        exitCode: code,
        stdout: stdout ?? "",
        stderr: stderr ?? "",
      });
    });
    child.stdin?.end(JSON.stringify(event));
  });
}

/** The permission decision a guard printed, or undefined where it stayed silent. */
function decision(stdout: string): { decision: string; reason: string } | undefined {
  for (const candidate of [stdout.trim(), ...stdout.trim().split(/\r?\n/).reverse()]) {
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

/** The JSON the runner's subcommands answer with, or its plain text. */
function said(stdout: string): {
  systemMessage?: string;
  additionalContext?: string;
  decision?: string;
  reason?: string;
} {
  try {
    const parsed = JSON.parse(stdout.trim()) as {
      systemMessage?: string;
      additionalContext?: string;
      hookSpecificOutput?: { additionalContext?: string };
      decision?: string;
      reason?: string;
    };
    return {
      systemMessage: parsed.systemMessage,
      additionalContext: parsed.additionalContext ?? parsed.hookSpecificOutput?.additionalContext,
      decision: parsed.decision,
      reason: parsed.reason,
    };
  } catch {
    return { systemMessage: stdout.trim() || undefined };
  }
}

function filePathOf(event: { input?: { file_path?: unknown; path?: unknown } }): string | undefined {
  const filePath = event.input?.file_path ?? event.input?.path;
  return typeof filePath === "string" ? filePath : undefined;
}

export default async function (pi: ExtensionAPI) {
  prependPath(binDir);

  const sessionId = (ctx: { sessionManager?: { getSessionId?: () => string } }) =>
    ctx.sessionManager?.getSessionId?.() ?? "";

  // The person starts a run by typing the command (REQ-0894): the runner's
  // `prompt` subcommand writes the run's files and names the first
  // iteration, which goes into the session as a user message.
  pi.registerCommand("meow-loop:run", {
    description:
      "Start a run in this session: it repeats the method's chain until the record holds no open work or a bound is reached",
    handler: async (args, ctx) => {
      const prompt = `/meow-loop:run${args ? ` ${args}` : ""}`;
      const { stdout } = await runRunner(
        ["prompt"],
        {
          hook_event_name: "UserPromptSubmit",
          prompt,
          session_id: sessionId(ctx),
          cwd: ctx.cwd,
        },
        30_000,
        ctx.cwd,
      );
      const answer = said(stdout);
      if (answer.additionalContext) {
        if (answer.systemMessage && ctx.hasUI) ctx.ui.notify(answer.systemMessage, "info");
        pi.sendUserMessage(answer.additionalContext);
        return;
      }
      if (ctx.hasUI) {
        ctx.ui.notify(answer.systemMessage ?? "meow-loop: the runner answered nothing", "warning");
      }
    },
  });

  // Any other submitted input reaches the runner, so the person's next
  // prompt ends an active run `cancelled` the way the hook does on Claude
  // Code. The extension's own messages never reach it, or a run's first
  // context would cancel the run it started.
  pi.on("input", async (event, ctx) => {
    if (event.source === "extension") return { action: "continue" };
    await runRunner(
      ["prompt"],
      {
        hook_event_name: "UserPromptSubmit",
        prompt: event.text,
        session_id: sessionId(ctx),
        cwd: ctx.cwd,
      },
      30_000,
      ctx.cwd,
    );
    return { action: "continue" };
  });

  // The settle boundary is where the Stop hook decides on Claude Code: the
  // runner logs the iteration, and its `block` answer carries the frozen
  // prompt, which goes in as one message and continues the session once.
  pi.on("agent_before_settle", async (event, ctx) => {
    if (event.outcome === "aborted") return undefined;
    const { stdout } = await runRunner(
      ["stop"],
      {
        hook_event_name: "Stop",
        session_id: sessionId(ctx),
        cwd: ctx.cwd,
        stop_hook_active: true,
      },
      60_000,
      ctx.cwd,
    );
    const answer = said(stdout);
    if (answer.decision === "block" && answer.reason) {
      return {
        entries: [
          { type: "custom_message", customType: "meow-loop-run", content: answer.reason, display: true },
        ],
        continue: true,
      };
    }
    if (answer.systemMessage && ctx.hasUI) ctx.ui.notify(answer.systemMessage, "info");
    return undefined;
  });

  pi.on("tool_call", async (event, ctx) => {
    let reason: string | undefined;

    if (event.toolName === "bash") {
      const command = typeof event.input?.command === "string" ? event.input.command : "";
      const { stdout } = await runRunner(
        ["guard"],
        { tool_name: "Bash", tool_input: { command }, session_id: sessionId(ctx), cwd: ctx.cwd },
        10_000,
        ctx.cwd,
      );
      const denied = decision(stdout);
      if (denied?.decision === "deny") reason = denied.reason;
    } else if (event.toolName === "edit" || event.toolName === "write") {
      const filePath = filePathOf(event);
      if (filePath !== undefined) {
        const input = (event.input ?? {}) as Record<string, unknown>;
        const toolName = event.toolName === "edit" ? "Edit" : "Write";
        const { stdout } = await runRunner(
          ["guard"],
          {
            tool_name: toolName,
            tool_input: {
              ...input,
              file_path: filePath,
            },
            session_id: sessionId(ctx),
            cwd: ctx.cwd,
          },
          10_000,
          ctx.cwd,
        );
        const denied = decision(stdout);
        if (denied?.decision === "deny") reason = denied.reason;
      }
    }

    if (reason === undefined) return undefined;
    return { block: true, reason };
  });

  pi.on("user_bash", async (event, ctx) => {
    const { stdout } = await runRunner(
      ["guard"],
      { tool_name: "Bash", tool_input: { command: event.command }, cwd: ctx.cwd },
      10_000,
      ctx.cwd,
    );
    const denied = decision(stdout);
    if (denied?.decision !== "deny") return undefined;
    return {
      result: { output: denied.reason, exitCode: 126, cancelled: false, truncated: false },
    };
  });
}
