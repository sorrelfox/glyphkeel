// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// Imports of other tools' exports in the in-memory engine. It reads no
// files: it knows one sample of each kind in the exports folder, and reads
// pasted Markdown checklists as the engine does in the simple cases.

import { type CsvProblem, type ToolImportInput } from "../../generated/ops";

/** The samples' names in the exports folder. */
export const SAMPLE_FILES = {
  trello: "board.json",
  todoist: "todoist.zip",
  github: "issues.json",
  markdown: "notes.md",
} as const;

export type SampleKind = keyof typeof SAMPLE_FILES;

/** One item of a sample, as the engine's readers give it. */
export interface PlannedItem {
  source: string;
  title: string;
  parent?: number;
  status?: string;
  closed?: boolean;
  labels: string[];
  due?: string;
  checklist?: [number, number];
  skipped?: boolean;
  problems?: CsvProblem[];
}

/** A sample as the engine reads it: its name, its statuses in order with their categories, and its items. */
export interface PlannedImport {
  name: string;
  statuses: { name: string; category: "todo" | "in_progress" | "done" }[];
  items: PlannedItem[];
}

const archived: CsvProblem = { severity: "warning", code: "archived", message: "Archived; it is left out.", message_id: "import-item-archived" };
const unreadDate: CsvProblem = { severity: "warning", code: "unread_date", message: "\"sometime soonish\" is no date this program reads; it is kept in the description.", message_id: "import-item-unread-date", args: { value: "sometime soonish" } };

const SAMPLES: Readonly<Record<SampleKind, PlannedImport>> = {
  trello: {
    name: "Community Garden",
    statuses: [
      { name: "To Do", category: "todo" },
      { name: "Doing", category: "in_progress" },
      { name: "Done", category: "done" },
    ],
    items: [
      { source: "abc000", title: "Order seed potatoes", status: "To Do", labels: ["Planting"], due: "2026-11-20" },
      { source: "abc001", title: "Fix the shed door", status: "To Do", labels: ["Tools"] },
      { source: "abc002", title: "Plan the spring beds", status: "Doing", labels: [], checklist: [2, 3] },
      { source: "abc003", title: "Replace the hose fitting", status: "Doing", labels: [], skipped: true, problems: [archived] },
      { source: "abc004", title: "Sow broad beans", status: "Done", closed: true, labels: ["Planting"] },
    ],
  },
  todoist: {
    name: "Home",
    statuses: [
      { name: "Kitchen", category: "todo" },
      { name: "Done", category: "done" },
    ],
    items: [
      { source: "Home, line 3", title: "Plan the week's meals", status: "Kitchen", labels: [] },
      { source: "Home, line 4", title: "Make the shopping list", parent: 0, status: "Kitchen", labels: [] },
      { source: "Home, line 5", title: "Book the boiler service", status: "Kitchen", labels: ["calls"], problems: [unreadDate] },
    ],
  },
  github: {
    name: "notekeeper",
    statuses: [
      { name: "Open", category: "todo" },
      { name: "Closed", category: "done" },
    ],
    items: [
      { source: "#1", title: "Crash when the list is empty", status: "Closed", closed: true, labels: ["bug"] },
      { source: "#2", title: "Typo in the install guide", status: "Open", labels: ["documentation"] },
      { source: "#3", title: "Add a dark theme", status: "Open", labels: ["enhancement"] },
    ],
  },
  markdown: {
    name: "notes",
    statuses: [],
    items: [],
  },
};

const BOX = /^(\s*)[-*+]\s+\[( |x|X)\]\s+(.*)$/;
const ITEM = /^(\s*)[-*+]\s+(.*)$/;
const HEADING = /^#{1,6}\s+(.*?)\s*#*$/;

/** Reads a note's checklist (or, without checkboxes, its list) into items, with nesting, `#tags`, headings as labels and `due YYYY-MM-DD`. */
export function readMarkdown(text: string): PlannedItem[] {
  const lines = text.split(/\r?\n/);
  const boxes = lines.some((line) => BOX.test(line));
  const items: PlannedItem[] = [];
  const stack: { indent: number; index: number }[] = [];
  let heading: string | undefined;
  lines.forEach((line, n) => {
    const head = HEADING.exec(line);
    if (head) {
      heading = head[1];
      stack.length = 0;
      return;
    }
    const box = BOX.exec(line);
    const plain = boxes ? null : ITEM.exec(line);
    const found = box ?? plain;
    if (!found) {
      return;
    }
    const indent = (found[1] ?? "").length;
    const body = (box ? box[3] : found[2]) ?? "";
    while (stack.length > 0 && (stack.at(-1)?.indent ?? 0) >= indent) {
      stack.pop();
    }
    const labels: string[] = heading === undefined ? [] : [heading];
    let due: string | undefined;
    const words: string[] = [];
    const parts = body.split(/\s+/);
    for (let i = 0; i < parts.length; i++) {
      const word = parts[i] ?? "";
      if (/^#\p{L}[\p{L}\p{N}_/-]*$/u.test(word)) {
        labels.push(word.slice(1));
        continue;
      }
      const next = parts[i + 1] ?? "";
      if (word.toLowerCase() === "due" && /^\d{4}-\d{2}-\d{2}$/.test(next)) {
        due = next;
        i += 1;
        continue;
      }
      words.push(word);
    }
    const parent = stack.at(-1)?.index;
    items.push({
      source: `line ${String(n + 1)}`,
      title: words.join(" ").trim(),
      labels,
      ...(parent === undefined ? {} : { parent }),
      ...(box && (box[2] ?? " ") !== " " ? { closed: true } : {}),
      ...(due === undefined ? {} : { due }),
    });
    stack.push({ indent, index: items.length - 1 });
  });
  return items;
}

/** The sample `input` names, or the pasted note; refuses any other file. */
export function planImport(kind: SampleKind, input: ToolImportInput, fail: (message: string) => never): PlannedImport {
  if (kind === "markdown" && typeof input.text === "string") {
    return { name: "Notes", statuses: [], items: readMarkdown(input.text) };
  }
  const path = input.path ?? "";
  if (path.split(/[/\\]/).at(-1) !== SAMPLE_FILES[kind]) {
    fail(`The sample workspace can import only its own file "${SAMPLE_FILES[kind]}".`);
  }
  if (kind === "markdown") {
    return { name: "notes", statuses: [], items: readMarkdown("# Errands\n\n- [ ] Book the van #move\n- [x] Tell the landlord\n- [ ] Pack the kitchen due 2026-12-10\n  - [ ] Wrap the glasses\n") };
  }
  return structuredClone(SAMPLES[kind]);
}
