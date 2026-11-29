// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { describe, expect, it } from "vitest";

import { type Schedule, type ScheduledTask } from "../../generated/ops";
import { type ExportInput, type Palette } from "./export";
import { buildRows } from "./model";
import { PAGE_MM, pageCount, pageGrid, pdfPages, placePages } from "./pdf";

const status = { id: "s1", name: "To do", category: "todo" as const };
const bar = (n: number): ScheduledTask => {
  const day = String(1 + (n % 28)).padStart(2, "0");
  return {
    blocked: false,
    closed: false,
    dependents: 0,
    depth: 0,
    id: `id-${String(n)}`,
    key: `TM-${String(n)}`,
    overdue: false,
    progress_percent: 0,
    project: "TM",
    shape: "bar",
    start_date: `2026-11-${day}`,
    due_date: `2026-11-${day}`,
    status,
    title: `Task ${String(n)}`,
    version: 1,
  };
};

/** Two hundred tasks over November 2026. */
const schedule: Schedule = {
  today: "2026-11-05",
  range: { start: "2026-11-01", end: "2026-11-28" },
  tasks: Array.from({ length: 200 }, (_, n) => bar(n + 1)),
  unscheduled: [],
  unscheduled_total: 0,
  dependencies: [],
  problems: [],
  calendar: { work_days: ["mon", "tue", "wed", "thu", "fri"] },
};

const colours = Object.fromEntries(["surface", "sunken", "border", "fg", "muted", "accent", "bar", "progress", "today", "warning", "danger", "milestone", "overdueBar", "startBar"].map((name) => [name, `var-${name}`])) as unknown as Palette;

const input: ExportInput = {
  schedule,
  rows: buildRows(schedule.tasks, [], new Set()).rows,
  zoom: "day",
  rtl: false,
  weekStart: 1,
  weekend: new Set([0, 6]),
  holidays: new Set(["2026-11-11"]),
  palette: colours,
  font: "sans-serif",
  text: {
    title: "Plan",
    columns: { key: "Key", title: "Title", start: "Start", due: "Due", progress: "%" },
    cell: (cell) => cell.first.slice(8),
    day: (day) => day,
    percent: (share) => `${String(Math.round(share * 100))}%`,
    group: () => "group",
    note: () => undefined,
  },
};

describe("the chart as PDF pages", () => {
  it("fits on one page, or runs across time and down the rows with the table on every page", () => {
    const fit = pdfPages(input, "a4", "fit", () => "");
    expect(fit).toHaveLength(1);
    expect(fit[0]?.width).toBe(PAGE_MM.a4.width);

    const grid = pageGrid("a4", "day");
    expect(grid.rows).toBeGreaterThan(10);
    expect(grid.days).toBeGreaterThan(7);
    const pages = pdfPages(input, "a4", "pages", (page, count) => `Plan · ${String(page)}/${String(count)}`);
    expect(pages.length).toBe(pageCount(schedule, input.rows.length, "day", "a4"));
    expect(pages.length).toBe(Math.ceil(200 / grid.rows) * Math.ceil(34 / grid.days));
    // Each page names itself, and repeats the table's header and its own tasks.
    expect(pages[0]?.svg).toContain(`Plan · 1/${String(pages.length)}`);
    expect(pages[1]?.svg).toContain("Key");
    expect(pages[1]?.svg).toContain("Task 1<");
    expect(pages.at(-1)?.svg).toContain("Task 200<");
    // Letter paper is wider and shorter: other cuts.
    expect(pageCount(schedule, 200, "day", "letter")).toBeGreaterThan(0);
  });

  it("puts the pages in a print sheet of inline SVG, and takes them away", () => {
    const pages = pdfPages(input, "letter", "pages", () => "Plan");
    const remove = placePages(pages, "letter");
    const sheet = document.querySelector("div[data-gantt-print]");
    expect(sheet?.querySelectorAll("section")).toHaveLength(pages.length);
    expect([...(sheet?.querySelectorAll("section") ?? [])].every((section) => section.firstElementChild?.localName === "svg")).toBe(true);
    expect(document.head.querySelector("style[data-gantt-print]")?.textContent).toContain("size: letter landscape");
    remove();
    expect(document.querySelector("[data-gantt-print]")).toBeNull();
  });
});
