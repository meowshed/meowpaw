// SPDX-FileCopyrightText: 2026 Andrew Vasilyev <me@retran.me>
// SPDX-License-Identifier: Apache-2.0

/**
 * meow-flow extension for Pi.
 *
 * Reports what waits at a gate when a session starts, registers a command
 * for each method step and driver, each sending its skill into the session,
 * and registers the researcher, whose nested call drafts the research
 * record's body from the material the step gathers (REQ-3526). The route
 * needs no dispatch: the session classifies under the route skill (ADR-2930).
 */

import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { execFile } from "node:child_process";
import { statSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { delimiter, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { Type } from "typebox";
import { answerWith, pickModels, responseText } from "../lib/models.mjs";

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

function stripFrontMatter(text: string): string {
  return text.replace(/^---\r?\n[\s\S]*?\r?\n---(?=\r?\n|$)(?:\r?\n)*/, "");
}

function runBinary(
  launcher: string,
  args: string[],
  timeout: number,
  cwd?: string,
): Promise<{ exitCode: number; stdout: string; stderr: string }> {
  const nativeBinary = process.env.MEOWPAW_BINARY;
  const useNative = isFile(nativeBinary);
  if (!useNative && process.platform === "win32") {
    return Promise.resolve({ exitCode: 0, stdout: "", stderr: "" });
  }
  const command = useNative ? nativeBinary : launcher;
  const argv = useNative ? ["record", ...args] : args;
  const env = {
    ...process.env,
    MEOW_LAYOUT: process.env.MEOW_LAYOUT || join(packageRoot, "lib", "layout.toml"),
  };
  return new Promise((resolve) => {
    execFile(command, argv, { timeout, cwd, env }, (error, stdout, stderr) => {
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
  });
}

function runHook(
  launcher: string,
  args: string[],
  event: object,
  timeout: number,
  cwd?: string,
): Promise<{ exitCode: number; stdout: string; stderr: string }> {
  const nativeBinary = process.env.MEOWPAW_BINARY;
  const useNative = isFile(nativeBinary);
  if (!useNative && process.platform === "win32") {
    return Promise.resolve({ exitCode: 0, stdout: "", stderr: "" });
  }
  const command = useNative ? nativeBinary : launcher;
  const argv = useNative ? ["record", ...args] : args;
  const env = {
    ...process.env,
    MEOW_LAYOUT: process.env.MEOW_LAYOUT || join(packageRoot, "lib", "layout.toml"),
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
    child.stdin?.end(JSON.stringify(event));
  });
}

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

function currentTurnAssistantTexts(ctx: ExtensionContext): string[] | undefined {
  const manager = (ctx as { sessionManager?: { getBranch?: () => unknown[] } }).sessionManager;
  if (!manager || typeof manager.getBranch !== "function") {
    return undefined;
  }
  const branch = manager.getBranch();
  if (!Array.isArray(branch)) {
    return undefined;
  }
  const texts: string[] = [];
  for (const entry of branch) {
    if (!entry || typeof entry !== "object") continue;
    const item = entry as {
      type?: string;
      message?: { role?: string; content?: unknown };
    };
    const msg = item.type === "message" ? item.message : undefined;
    if (!msg) continue;
    if (msg.role === "user") {
      const content = msg.content;
      const isHuman =
        (typeof content === "string" && content.trim().length > 0) ||
        (Array.isArray(content) &&
          content.some(
            (part) =>
              part &&
              typeof part === "object" &&
              (part as { type?: unknown }).type !== "tool_result",
          ));
      if (isHuman) {
        texts.length = 0;
      }
      continue;
    }
    if (msg.role === "assistant") {
      const content = msg.content;
      if (typeof content === "string" && content.length > 0) {
        texts.push(content);
      } else if (Array.isArray(content)) {
        for (const part of content) {
          if (
            part &&
            typeof part === "object" &&
            (part as { type?: unknown }).type === "text" &&
            typeof (part as { text?: unknown }).text === "string"
          ) {
            const text = (part as { text: string }).text;
            if (text.length > 0) texts.push(text);
          }
        }
      }
    }
  }
  return texts;
}

async function readBundled(relative: string): Promise<string> {
  try {
    return await readFile(join(packageRoot, relative), "utf-8");
  } catch {
    return "";
  }
}

/** Run one nested model call on the cheap tier, or name the model that failed. */
async function nestedCall(
  ctx: Pick<ExtensionContext, "modelRegistry" | "model">,
  systemPrompt: string,
  userPrompt: string,
): Promise<{ ok: true; text: string } | { ok: false; reason: string }> {
  const models = await ctx.modelRegistry.getAvailableOfType("chat");
  return answerWith(
    pickModels(models, ctx.model, process.env.MEOW_NESTED_MODEL ?? "glm-5.3-flash"),
    async (model) => {
      const message = await ctx.modelRegistry.completeSimple(model, {
        systemPrompt,
        messages: [{ role: "user", content: userPrompt }],
      });
      const text = responseText(message);
      if (!text.ok) throw new Error(text.reason);
      return text.text;
    },
  );
}

export default async function (pi: ExtensionAPI) {
  // The skills call the bundled wrapper by name.
  prependPath(binDir);

  // The reply shape here feeds only the researcher's nested model call,
  // because a nested call runs its own prompt and never sees the kernel's
  // injection (REQ-4112).
  const replyShape = stripFrontMatter(await readBundled("prompts/reply-shape.md")).trim();
  const researchTemplate = await readBundled("templates/research.md");
  let waitingLoaded = false;
  let waitingContext = "";
  let waitingInjected = false;
  let lastPrompt = "";

  async function loadWaiting(cwd?: string): Promise<string> {
    const { exitCode, stdout } = await runBinary(join(binDir, "paw"), ["status", "--waiting"], 30_000, cwd);
    waitingLoaded = true;
    waitingContext = exitCode === 0 ? stdout.trim() : "";
    return waitingContext;
  }

  // Report what waits at a gate when a session starts, notifying the UI and
  // injecting it into the first turn's model context (REQ-4104).
  pi.on("session_start", async (_event, ctx) => {
    waitingInjected = false;
    const trimmed = await loadWaiting(ctx.cwd);
    if (trimmed && ctx.hasUI) {
      ctx.ui.notify(trimmed, "info");
    }
  });

  // Also load lazily in print mode where `session_start` does not fire.
  pi.on("before_agent_start", async (event, ctx) => {
    if (!waitingLoaded) {
      await loadWaiting(ctx.cwd);
    }
    if (waitingContext && !waitingInjected) {
      waitingInjected = true;
      event.systemPromptOptions.promptGuidelines.push(waitingContext);
    }
  });

  // Reset per-session route-guard turn state when a person submits a prompt (ADR-5010).
  pi.on("input", async (event, ctx) => {
    if (event.source === "extension") {
      return { action: "continue" as const };
    }
    lastPrompt = event.text ?? "";
    const sessionId = ctx.sessionManager?.getSessionId?.() ?? "";
    await runHook(
      join(binDir, "paw"),
      ["route-prompt"],
      {
        hook_event_name: "UserPromptSubmit",
        session_id: sessionId,
        prompt: lastPrompt,
        cwd: ctx.cwd,
      },
      10_000,
      ctx.cwd,
    );
    return { action: "continue" as const };
  });

  // Enforce the visible five-field route report before bash, edit or write (ADR-5010).
  pi.on("tool_call", async (event, ctx) => {
    const tool = event.toolName;
    if (tool !== "bash" && tool !== "edit" && tool !== "write") {
      return undefined;
    }
    const assistantTexts = currentTurnAssistantTexts(ctx);
    if (assistantTexts === undefined) {
      return undefined;
    }
    const sessionId = ctx.sessionManager?.getSessionId?.() ?? "";
    const toolName = tool === "bash" ? "Bash" : tool === "edit" ? "Edit" : "Write";
    const { exitCode, stdout, stderr } = await runHook(
      join(binDir, "paw"),
      ["route-guard"],
      {
        hook_event_name: "PreToolUse",
        session_id: sessionId,
        tool_name: toolName,
        prompt: lastPrompt,
        assistant_texts: assistantTexts,
        cwd: ctx.cwd,
      },
      10_000,
      ctx.cwd,
    );
    const verdict = decision(stdout);
    if (verdict?.decision === "deny") {
      return { block: true, reason: verdict.reason || "meow-flow: route report required before tool use" };
    }
    if (exitCode === 2) {
      return { block: true, reason: stderr.trim() || "meow-flow: route-guard denied the tool call" };
    }
    return undefined;
  });

  // The researcher: the research step gathers the material, this call drafts
  // the record's body from it, and the session writes the artifact and runs
  // the checks (REQ-3526). A nested call reads nothing, so the material
  // carries everything the draft rests on.
  pi.registerTool({
    name: "meow-research",
    label: "Researcher",
    description:
      "Drafts a research record's body from the question and material the research step passes, reading nothing; the session writes the artifact, runs the checks and stops at the gate.",
    parameters: Type.Object({
      question: Type.String({ description: "The research question" }),
      material: Type.String({
        description:
          "The material gathered: the record template, the searches with their results, and the text of every source the draft may cite",
      }),
    }),
    execute: async (args, ctx) => {
      if (!replyShape || !researchTemplate || !ctx.modelRegistry) {
        return {
          content:
            "Researcher unavailable: the reply shape, the template or the model registry is not loaded",
          details: undefined,
        };
      }
      const draft = await nestedCall(
        ctx,
        replyShape,
        [
          "You are a researcher drafting one record of a method's record.",
          "Write the record's body from the material alone: one finding per",
          "claim, each with its source and the date you read it; a method",
          "section recording what was read, run and searched; at least three",
          "options compared where the question admits them, with the case",
          "against the one you lead with; and numbered conclusions, each an",
          "obligation that follows from a finding. Drop any claim the material",
          "doesn't carry, and cite no requirement.",
          "",
          "The record template:",
          "",
          researchTemplate,
          "",
          `The question: ${args.question}`,
          "",
          "The material:",
          "",
          args.material,
        ].join("\n"),
      );
      return { content: draft.ok ? draft.text : draft.reason, details: undefined };
    },
  });

  // One command per step and driver, each sending its skill into the
  // session, because a notification reaches only the person (REQ-4122).
  const commands: ReadonlyArray<readonly [string, string, string]> = [
    ["meow-flow:research", "Run the research step", "method"],
    ["meow-flow:requirements", "Run the requirements step", "method"],
    ["meow-flow:design", "Run the design step", "method"],
    ["meow-flow:spec", "Run the spec step", "method"],
    ["meow-flow:implement", "Run the implement step", "method"],
    ["meow-flow:review", "Run the review step", "method"],
    ["meow-flow:run", "Drive the method to the next approval gate", "run"],
    ["meow-flow:init", "Initialise a repository with a profile and constitution", "init"],
    ["meow-flow:onboard", "Bring a repository's existing documents into the record", "onboard"],
    ["meow-flow:upgrade", "Move a repository's record from epics and tasks to one record per pull request", "upgrade"],
    ["meow-flow:reset", "Reset the record to its specifications, consolidated requirements and open defects", "reset"],
  ];

  for (const [name, description, skill] of commands) {
    pi.registerCommand(name, {
      description,
      handler: async (args, ctx) => {
        const file = join(packageRoot, "skills", skill, "SKILL.md");
        let body: string;
        try {
          body = await readFile(file, "utf-8");
        } catch {
          if (ctx.hasUI) {
            ctx.ui.notify(`meow-flow: ${file} is missing, so /${name} loads nothing`, "warning");
          }
          return;
        }
        const sessionId = ctx.sessionManager?.getSessionId?.() ?? "";
        lastPrompt = `/${name}${args ? ` ${args}` : ""}`;
        await runHook(
          join(binDir, "paw"),
          ["route-prompt"],
          {
            hook_event_name: "UserPromptSubmit",
            session_id: sessionId,
            prompt: lastPrompt,
            cwd: ctx.cwd,
          },
          10_000,
          ctx.cwd,
        );
        pi.sendUserMessage(
          `${body}\n\nYou are running this skill from the /${name} command. Its arguments, as the person typed them: ${args || "(none)"}. Carry out the skill's instructions now.`,
        );
      },
    });
  }
}
