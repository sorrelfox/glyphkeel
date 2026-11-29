// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { invoke } from "@tauri-apps/api/core";

import { type WebKind } from "../generated/ops";
import { inApp } from "../ipc/files";
import { OpFailure, toCallError } from "./transport";

/** The template used when none is set, as the engine's. */
export const DEFAULT_TEMPLATE = "{type}/{key}-{slug}";
/** The longest slug of a title, in characters. */
const SLUG_MAX = 40;
const PLACEHOLDERS = ["key", "type", "slug", "project", "number"] as const;

/** Letters that don't decompose into ASCII but have a usual spelling in it. */
const SPELLED: Readonly<Record<string, string>> = { ß: "ss", æ: "ae", œ: "oe", ø: "o", đ: "d", ð: "d", ł: "l", þ: "th", ı: "i" };

/** The blocks of combining marks that decomposed accents are made of. */
function isCombiningMark(code: number): boolean {
  return (
    (code >= 0x0300 && code <= 0x036f) ||
    (code >= 0x1ab0 && code <= 0x1aff) ||
    (code >= 0x1dc0 && code <= 0x1dff) ||
    (code >= 0x20d0 && code <= 0x20ff) ||
    (code >= 0xfe20 && code <= 0xfe2f)
  );
}

/** Whether `template` can be used: known placeholders only, closed, and `{key}` among them. */
export function templateOk(template: string): boolean {
  if (Array.from(template).length > 200) {
    return false;
  }
  let hasKey = false;
  let rest = template;
  for (;;) {
    const open = rest.indexOf("{");
    if (open < 0) {
      break;
    }
    const after = rest.slice(open + 1);
    const close = after.indexOf("}");
    if (close < 0) {
      return false;
    }
    const name = after.slice(0, close);
    if (!(PLACEHOLDERS as readonly string[]).includes(name)) {
      return false;
    }
    hasKey ||= name === "key";
    rest = after.slice(close + 1);
  }
  return hasKey;
}

/** `text` as a lower-case ASCII slug of at most `max` characters, as the engine makes it. */
export function slug(text: string, max: number = SLUG_MAX): string {
  let ascii = "";
  for (const c of text.toLowerCase().normalize("NFKD")) {
    const code = c.codePointAt(0) ?? 0;
    if (code < 0x80) {
      ascii += c;
    } else if (SPELLED[c] !== undefined) {
      ascii += SPELLED[c];
    } else if (!isCombiningMark(code)) {
      ascii += " ";
    }
  }
  let out = "";
  let gap = false;
  for (const c of ascii) {
    if (/[a-z0-9]/i.test(c)) {
      if (gap && out !== "") {
        out += "-";
      }
      gap = false;
      out += c.toLowerCase();
    } else {
      gap = true;
    }
  }
  if (out.length > max) {
    let cut = out.slice(0, max);
    const at = cut.lastIndexOf("-");
    if (at >= max / 2) {
      cut = cut.slice(0, at);
    }
    return cut.replace(/-+$/u, "");
  }
  return out;
}

/** `name` within git's rules for branch names, as the engine keeps it. */
export function sanitizeRef(name: string): string {
  let text = "";
  for (const c of name) {
    const code = c.codePointAt(0) ?? 0;
    const bad = code < 0x20 || (code >= 0x7f && code <= 0x9f) || /\s/u.test(c) || "~^:?*[\\".includes(c);
    text += bad ? "-" : c;
  }
  while (text.includes("..")) {
    text = text.replaceAll("..", ".");
  }
  text = text.replaceAll("@{", "-");
  const parts: string[] = [];
  for (const part of text.split("/")) {
    let p = part.replace(/-{2,}/gu, "-");
    for (;;) {
      const before = p.length;
      p = p.replace(/^[.-]+|[.-]+$/gu, "");
      while (p.endsWith(".lock")) {
        p = p.slice(0, -".lock".length);
      }
      if (p.length === before) {
        break;
      }
    }
    if (p !== "") {
      parts.push(p);
    }
  }
  const joined = parts.join("/");
  return joined === "@" ? "" : joined;
}

/** The branch name `template` gives a task, exactly as the engine and `glyphkeel start` make it. */
export function branchName(template: string | undefined, task: { key: string; type: string; title: string }): string {
  const chosen = template !== undefined && templateOk(template) ? template : DEFAULT_TEMPLATE;
  const dash = task.key.lastIndexOf("-");
  const project = dash < 0 ? task.key : task.key.slice(0, dash);
  const number = dash < 0 ? "" : task.key.slice(dash + 1);
  const out = chosen.replace(/\{(key|type|slug|project|number)\}/gu, (_, name: string) => {
    switch (name) {
      case "key":
        return task.key;
      case "type":
        return slug(task.type);
      case "slug":
        return slug(task.title);
      case "project":
        return project;
      default:
        return number;
    }
  });
  const clean = sanitizeRef(out);
  return clean === "" ? sanitizeRef(task.key) : clean;
}

async function command<T>(name: string, args: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(name, args);
  } catch (error: unknown) {
    throw new OpFailure(name, toCallError(error));
  }
}

/** Whether the app can show its native folder chooser and file manager (not in a plain browser). */
export function canPickFolders(): boolean {
  return inApp();
}

/**
 * Lets the person choose a repository's folder in the native chooser and
 * links it to `project`, or moves link `repository` there. `false` when the
 * person cancelled. The page never names the folder.
 */
export async function chooseRepository(project: string, repository?: string): Promise<boolean> {
  return (await command<unknown>("choose_repository", { project, repository: repository ?? null })) !== null;
}

/** Opens a linked repository's folder in the desktop's file manager. */
export function openRepositoryFolder(project: string, repository: string): Promise<void> {
  return command<undefined>("open_repository_folder", { project, repository });
}

/** The kind of host an address most likely is, for a suggested web home; the person can change it. */
export function guessKind(base: string): WebKind {
  const host = /^https?:\/\/([^/:]+)/iu.exec(base)?.[1]?.toLowerCase() ?? "";
  if (host === "github.com") return "github";
  if (host === "gitlab.com" || host.startsWith("gitlab.")) return "gitlab";
  if (host.startsWith("gitea.") || host === "gitea.com") return "gitea";
  return "forgejo";
}
