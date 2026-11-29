// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inflateSync } from "node:zlib";

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

import { PAGE, day, gk, plain, project } from "./engine";

// The timeline of several projects on the engine: a folder's projects from
// My work, rows grouped by project under headers that fold, a link between
// projects drawn, right to left and the pseudo-locale; and the PDF export
// of a 200-task plan, checked as a file: its pages and its text.

const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"];

async function axe(page: Page) {
  const results = await new AxeBuilder({ page }).withTags(TAGS).analyze();
  expect(results.violations.map((violation) => `${violation.id}: ${violation.nodes.map((node) => node.target.join(" ")).join(", ")}`)).toEqual([]);
}

/** Two projects in folder Clients with a link between them, made once in the workspace. */
function clients() {
  const listed = gk("project", "list") as { items: { key: string }[] };
  if (listed.items.some((each) => each.key === "AP")) {
    return;
  }
  project("Apps", "AP");
  project("Backend", "BK");
  gk("folder", "create", "--name", "Clients");
  gk("folder", "move", "AP", "--folder", "Clients");
  gk("folder", "move", "BK", "--folder", "Clients");
  gk("task", "create", "--project", "BK", "--title", "API", "--start-date", day(2), "--due-date", day(4));
  gk("task", "create", "--project", "AP", "--title", "Screens", "--start-date", day(5), "--due-date", day(8));
  gk("task", "link", "BK-1", "--kind", "blocks", "--other", "AP-1");
}

async function openTimeline(page: Page) {
  await page.goto(PAGE);
  await expect(page.getByTestId("status-workspace")).toHaveText(/Personal/);
  // By icons and test IDs, so that it works in every language.
  await page.locator("nav button").filter({ has: page.locator("svg.lucide-square-kanban") }).first().click();
  await page.getByTestId("my-work-timeline").click();
  await expect(page.getByTestId("timeline-empty")).toBeVisible();
  await page.locator("[data-timeline] [role=toolbar] button").filter({ has: page.locator("svg.lucide-folder") }).click();
  await page.getByRole("menuitemradio", { name: "Clients" }).or(page.getByRole("menuitem", { name: "Clients" })).first().click();
  const grid = page.locator("[data-timeline] [role=treegrid]");
  await expect(grid).toBeVisible();
  return grid;
}

test("a folder's projects on one timeline: grouped, folding, linked across projects", async ({ page }) => {
  clients();
  const grid = await openTimeline(page);
  const groups = grid.locator("[data-group^='project:']");
  await expect(groups).toHaveCount(2);
  await expect(grid.locator('[data-group="project:AP"]')).toContainText("Apps");
  await expect(grid.locator('[data-bar="BK-1"]')).toHaveClass(/hue-/);
  await expect(grid.locator('[data-dependency="BK-1>AP-1"]')).toHaveCount(1);
  await axe(page);

  // Folding a project hides its rows; unfolding brings them back.
  // Placeables come in invisible isolation marks.
  await grid.getByRole("button", { name: /^Fold \u2068?Apps/ }).click();
  await expect(grid.locator('[data-row="AP-1"]')).toHaveCount(0);
  await expect(grid.getByRole("button", { name: /^Unfold \u2068?Apps/ })).toHaveAttribute("aria-expanded", "false");
  await grid.getByRole("button", { name: /^Unfold \u2068?Apps/ }).click();
  await expect(grid.locator('[data-row="AP-1"]')).toBeAttached();

  // Kept as a view of the workspace's chart.
  await page.getByRole("button", { name: "Save as…" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Name" }).fill("Clients plan");
  await dialog.getByRole("button", { name: "Save view" }).click();
  await expect(dialog).toBeHidden();
  await expect.poll(() => (gk("view", "list", "--kind", "gantt") as { items: { name: string; folder?: string }[] }).items.map((v) => `${v.name}:${v.folder ?? ""}`)).toContain("Clients plan:Clients");
});

test.describe("right to left", () => {
  test.use({ locale: "he-IL" });
  test("the timeline mirrors and stays accessible", async ({ page }) => {
    clients();
    const grid = await openTimeline(page);
    await expect(page.locator("[data-gantt]")).toHaveAttribute("dir", "rtl");
    const table = await grid.getByRole("columnheader").first().boundingBox();
    const frame = await grid.boundingBox();
    expect(table && frame && table.x > frame.x + frame.width / 2).toBe(true);
    await axe(page);
  });
});

test.describe("in the pseudo-locale", () => {
  test.use({ locale: "en-XA" });
  test("the timeline's own words come from the message files", async ({ page }) => {
    clients();
    await page.goto(PAGE);
    await page.locator("nav button").first().waitFor();
    const mark = /\[[^\]]*[áéíóúýƀçđĝĥĵķĺñþŕšţṽŵẋž]/u;
    test.skip(!mark.test(await page.locator("body").innerText()), "the page doesn't show the pseudo-locale");
    await openTimeline(page);
    const toolbar = page.locator("[data-timeline] [role=toolbar]");
    await expect(toolbar).toBeVisible();
    expect(mark.test(await toolbar.innerText())).toBe(true);
    await axe(page);
  });
});

test("a 200-task plan saved as PDF: pages across time with the table, vector text", async ({ page }, info) => {
  // Two hundred tasks from the command line take a while.
  test.setTimeout(300_000);
  project("Big plan", "BG");
  for (let n = 0; n < 200; n += 1) {
    gk("-q", "task", "create", "--project", "BG", "--title", `Step ${String(n + 1)}`, "--start-date", day(n % 40), "--due-date", day((n % 40) + 2));
  }
  // The browser has no file to print to: the print dialog stands in.
  await page.addInitScript(() => {
    window.print = () => {
      (window as unknown as { printed: number }).printed = ((window as unknown as { printed?: number }).printed ?? 0) + 1;
    };
  });
  await page.goto(PAGE);
  await expect(page.getByTestId("status-workspace")).toHaveText("Personal");
  await page.getByRole("navigation", { name: "Workspace" }).getByText("Big plan", { exact: true }).first().click();
  await page.getByRole("group", { name: "Project views" }).getByRole("button", { name: "Gantt" }).click();
  const grid = page.getByRole("treegrid", { name: "Gantt chart" });
  await expect(grid.locator("[data-row]")).not.toHaveCount(0);
  await page.getByRole("button", { name: "Export" }).click();
  await page.getByRole("menuitem", { name: "PDF file…" }).click();
  const dialog = page.getByRole("dialog", { name: "Save as PDF" });
  await dialog.getByRole("radio", { name: "A4" }).click();
  await dialog.getByRole("radio", { name: "Pages across time" }).click();
  const count = Number(/\d+/.exec(plain(await dialog.getByTestId("pdf-pages").textContent()))?.[0] ?? "0");
  expect(count).toBeGreaterThan(1);
  await axe(page);
  await dialog.getByRole("button", { name: "Save" }).click();
  await expect.poll(() => page.evaluate(() => (window as unknown as { printed?: number }).printed ?? 0)).toBe(1);
  await expect(page.locator("div[data-gantt-print] > section")).toHaveCount(count);

  // What the browser prints, as a file.
  await page.emulateMedia({ media: "print" });
  const pdf = await page.pdf({ preferCSSPageSize: true, printBackground: true });
  mkdirSync(info.outputDir, { recursive: true });
  const file = join(info.outputDir, "plan.pdf");
  writeFileSync(file, pdf);
  // The file's objects, with the compressed object streams opened up.
  const raw = pdf.toString("latin1");
  const opened: string[] = [raw];
  for (const match of raw.matchAll(/stream\r?\n/g)) {
    const from = match.index + match[0].length;
    const to = raw.indexOf("endstream", from);
    try {
      opened.push(inflateSync(pdf.subarray(from, to)).toString("latin1"));
    } catch {
      // Not a compressed stream: images, fonts.
    }
  }
  const text = opened.join("\n");
  expect(raw.startsWith("%PDF-")).toBe(true);
  const pages = text.match(/\/Type\s*\/Page(?![s\w])/g)?.length ?? 0;
  expect(pages).toBe(count);
  // Text as text, with the map back to characters that lets it be selected and searched.
  expect(text).toMatch(/\/Font/);
  expect(text).toMatch(/\/ToUnicode/);
  // Landscape A4: 842 by 595 points.
  expect(text).toMatch(/\/MediaBox\s*\[\s*0\s+0\s+84[12](\.\d+)?\s+59[45](\.\d+)?\s*\]/);
});
