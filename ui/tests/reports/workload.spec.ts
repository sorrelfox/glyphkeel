// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Browser, type Page } from "@playwright/test";

// The workload on the sample data, with the clock fixed on Wednesday 11
// November 2026: the weeks as a chart that reads by keyboard and as a table
// with the same figures; a week's tasks, one of whose dates moves through
// the day picker; a week over capacity once the working day is shorter,
// said in words and drawn hatched; dark and right to left without
// accessibility findings; and the Gantt chart's strip on the same days as
// the chart, both ways round.

const TODAY = "2026-11-11";
/** The WCAG 2.0, 2.1 and 2.2 rules at levels A and AA. */
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"];
/** Pixels per day at the Gantt chart's day zoom. */
const DAY_PX = 32;

/** Fluent wraps placeables in invisible isolation marks. */
const plain = (text: string | null) => (text ?? "").replace(/[⁨⁩]/g, "");

async function noFindings(page: Page) {
  const results = await new AxeBuilder({ page }).withTags(TAGS).analyze();
  expect(results.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`)).toEqual([]);
}

async function openWorkload(page: Page) {
  await page.clock.setFixedTime(new Date(`${TODAY}T10:00:00`));
  await page.goto("/");
  await page.locator("nav button").filter({ has: page.locator("svg.lucide-chart-area") }).click();
  await page.getByRole("tab", { name: "Workload" }).click();
  await expect(page.getByRole("tab", { name: "Workload", selected: true })).toBeVisible();
  await expect(page.locator("[data-chart]")).toBeVisible();
}

test("the weeks read as a chart and a table, and a task's date moves from its week", async ({ page }) => {
  await openWorkload(page);
  await expect(page.locator("[data-line=capacity]")).toHaveCount(6);
  await expect(page.locator("[data-workload-week]")).toHaveCount(6);
  const chart = page.getByRole("group", { name: /Planned work against capacity per week/ });
  await chart.focus();
  await page.keyboard.press("Home");
  const readout = page.locator("[data-chart-readout]");
  await expect.poll(async () => plain(await readout.textContent())).toMatch(/^Nov 9 – 15: [\d.]+ hr planned of 24 hr, [\d.]+ hr free, \d+ tasks$/);
  const first = plain(await readout.textContent());
  await noFindings(page);

  await page.getByText("Show as a table", { exact: true }).click();
  const table = page.getByRole("table", { name: /Planned work against capacity/ });
  await expect(table.getByRole("row")).toHaveCount(7);
  const row = table.getByRole("row").nth(1);
  // The table's figures are the chart's.
  const planned = /: ([\d.]+ hr) planned/.exec(first)?.[1] ?? "";
  await expect(row.getByRole("cell").nth(2)).toHaveText(planned);
  await expect(row.getByRole("cell").nth(1)).toHaveText("24 hr");
  await noFindings(page);

  await row.getByRole("button", { name: /Show .?\d+.? tasks/ }).click();
  const tasks = page.getByRole("table", { name: /Tasks of the week/ });
  await expect(tasks.locator("[data-load-task=TM-69]")).toBeVisible();
  await tasks.getByRole("button", { name: /Move the due date of .?TM-69/ }).click();
  const picker = page.getByRole("dialog", { name: /Due date of .?TM-69/ });
  await expect(picker).toBeVisible();
  const words = picker.getByRole("textbox");
  await words.fill("2026-11-24");
  await words.press("Enter");
  await expect(picker).toHaveCount(0);
  // Due on the 24th now: out of this week, into the week of the 23rd.
  await expect(tasks.locator("[data-load-task=TM-69]")).toHaveCount(0);
  await page.getByRole("button", { name: /^Week(?!s)/ }).click();
  await page.getByRole("option", { name: /Nov 23 – 29/ }).click();
  await expect(page.getByRole("table", { name: /Tasks of the week .?Nov 23/ }).locator("[data-load-task=TM-69]")).toBeVisible();
  await noFindings(page);
});

test("a week over capacity says so in words and is hatched, in light and dark", async ({ page }) => {
  await page.clock.setFixedTime(new Date(`${TODAY}T10:00:00`));
  await page.goto("/");
  await page.getByRole("button", { name: "Main menu" }).click();
  await page.getByRole("menuitem", { name: /Preferences/ }).click();
  const prefs = page.getByRole("dialog", { name: "Preferences" });
  await prefs.getByRole("tab", { name: "Time" }).click();
  const hours = prefs.getByRole("spinbutton", { name: "Working hours per day" });
  await hours.fill("1");
  await hours.press("Enter");
  await page.keyboard.press("Escape");
  await expect(prefs).toHaveCount(0);
  await page.locator("nav button").filter({ has: page.locator("svg.lucide-chart-area") }).click();
  await page.getByRole("tab", { name: "Workload" }).click();
  // Wednesday to Friday of 1 hour: 3 hours, less than the week holds.
  const over = page.locator("[data-workload-week='2026-11-09'][data-over]");
  await expect(over).toHaveCount(1);
  await expect(over.locator("[data-bar=over]")).toHaveCount(1);
  await expect(page.locator("svg text").filter({ hasText: "(over)" }).first()).toBeVisible();
  await page.getByText("Show as a table", { exact: true }).click();
  const row = page.locator("tr[data-workload-week='2026-11-09']");
  await expect.poll(async () => plain(await row.textContent())).toMatch(/Over by [\d.]+ hr/);
  await expect(row.getByRole("cell").nth(1)).toHaveText("3 hr");
  await noFindings(page);
  await page.emulateMedia({ colorScheme: "dark" });
  await page.getByText("Show as a table", { exact: true }).click();
  await expect(over.locator("[data-bar=over]")).toHaveCount(1);
  await noFindings(page);
});

/** The Gantt chart at the day zoom with the workload strip on, in a locale; the strip's week holding today, and today's header cell. */
async function strip(browser: Browser, baseURL: string | undefined, locale: string) {
  const context = await browser.newContext({ baseURL, locale, viewport: { width: 1400, height: 900 } });
  const page = await context.newPage();
  await page.clock.setFixedTime(new Date(`${TODAY}T10:00:00`));
  await page.goto("/");
  await page.getByRole("row", { name: /Task Manager/ }).click();
  await expect(page.locator("section[data-lane]").first()).toBeVisible();
  const views = page.locator("[role=group]").filter({ has: page.locator("button[aria-current=page]") }).first();
  await views.getByRole("button").nth(3).click();
  await expect(page.getByRole("treegrid")).toBeVisible();
  await page.locator("label", { has: page.getByRole("switch", { name: "Workload" }) }).click();
  await expect(page.locator("[data-gantt-strip]")).toBeVisible();
  await expect(page.locator("[data-gantt]")).toHaveAttribute("data-zoom", "day");
  // Weeks begin on Sunday in both locales: today's week began on the 8th.
  const week = page.locator("[data-strip-week='2026-11-08']");
  await expect(week).toBeVisible();
  await expect(page.locator("table[data-gantt-workload-table] tbody tr").first()).toBeAttached();
  const weekBox = await week.boundingBox();
  const todayBox = await page.locator("[data-gantt] [data-today]").boundingBox();
  const text = await week.textContent();
  const findings = (await new AxeBuilder({ page }).withTags(TAGS).analyze()).violations.map((v) => v.id);
  await context.close();
  return { weekBox, todayBox, text, findings };
}

test("the Gantt chart's workload strip lies on the chart's days, left to right and right to left", async ({ browser }, info) => {
  const { baseURL } = info.project.use;
  const ltr = await strip(browser, baseURL, "en-US");
  const rtl = await strip(browser, baseURL, "he-IL");
  for (const side of [ltr, rtl]) {
    expect(side.weekBox?.width ?? 0).toBeCloseTo(7 * DAY_PX, 0);
    // Planned of capacity, in the locale's own hours.
    expect(side.text).toMatch(/\d.* .*\d/);
    expect(side.findings).toEqual([]);
  }
  // Sunday the 8th to Wednesday the 11th: today's cell is three days into the week, in the reading direction.
  expect((ltr.todayBox?.x ?? 0) - (ltr.weekBox?.x ?? 0)).toBeCloseTo(3 * DAY_PX, 0);
  const rtlWeekEnd = (rtl.weekBox?.x ?? 0) + (rtl.weekBox?.width ?? 0);
  const rtlTodayEnd = (rtl.todayBox?.x ?? 0) + (rtl.todayBox?.width ?? 0);
  expect(rtlWeekEnd - rtlTodayEnd).toBeCloseTo(3 * DAY_PX, 0);
});
