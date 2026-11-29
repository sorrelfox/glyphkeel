// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";

import { datesOf, day, gk, openView, project } from "./engine";

// Automatic scheduling on the engine: the chart shades the days off of the
// project's calendar (its weekend and a holiday), the project's switch is
// on the toolbar, moving a task moves the one after it on working days as
// one change for Undo, and Reschedule all shows what would move before it
// moves anything.

/** The WCAG 2.0, 2.1 and 2.2 rules at levels A and AA. */
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"];

async function axe(page: Page) {
  const results = await new AxeBuilder({ page }).withTags(TAGS).analyze();
  expect(results.violations.map((violation) => `${violation.id}: ${violation.nodes.map((node) => node.target.join(" ")).join(", ")}`)).toEqual([]);
}

const row = (grid: Locator, key: string) => grid.locator(`[data-row="${key}"]`);

/** The next day from `from` days on that is a Monday. */
function nextMonday(from: number): number {
  for (let n = from; n < from + 7; n += 1) {
    const at = new Date();
    at.setDate(at.getDate() + n);
    if (at.getDay() === 1) {
      return n;
    }
  }
  return from;
}

test("days off are shaded, a move pushes the next task over the weekend and a holiday, and Reschedule all previews", async ({ page }) => {
  // A week from a Monday: A runs Monday to Wednesday, B (after A) Thursday
  // and Friday; the next Monday is a holiday.
  const monday = nextMonday(7);
  project("Launch", "LN");
  gk("project", "edit", "LN", "--schedule-automatically", "true");
  gk("holiday", "add", "--project", "LN", "--day", day(monday + 7), "--name", "Founders' day");
  gk("task", "create", "--project", "LN", "--title", "Build", "--start-date", day(monday), "--due-date", day(monday + 2));
  gk("task", "create", "--project", "LN", "--title", "Test", "--start-date", day(monday + 3), "--due-date", day(monday + 4));
  gk("task", "link", "LN-1", "--kind", "blocks", "--other", "LN-2");

  await openView(page, "Launch", "Gantt");
  const grid = page.getByRole("treegrid", { name: "Gantt chart" });
  await expect(grid).toBeVisible();
  await expect(page.getByRole("switch", { name: "Schedule automatically" })).toBeChecked();
  // "Also move dependents" has nothing to do while the project schedules automatically.
  await expect(page.getByRole("switch", { name: "Also move dependents" })).toHaveCount(0);
  await expect(page.locator(`[data-off="holiday"][data-day="${day(monday + 7)}"]`)).toBeAttached();
  await expect(page.locator(`[data-off="weekday"][data-day="${day(monday + 5)}"]`)).toBeAttached();
  await expect(page.locator(`[data-off][data-day="${day(monday + 3)}"]`)).toHaveCount(0);
  await axe(page);

  // Alt+Right moves Build a day later: Test begins on the working day after
  // it, Friday, and runs on over the weekend and the holiday to Tuesday.
  await row(grid, "LN-1").getByRole("gridcell").first().click();
  await expect(grid).toBeFocused();
  await page.keyboard.press("Alt+ArrowRight");
  await expect.poll(() => datesOf("LN-1")).toEqual([day(monday + 1), day(monday + 3)]);
  await expect.poll(() => datesOf("LN-2")).toEqual([day(monday + 4), day(monday + 8)]);
  // Placeables come in invisible isolation marks.
  await expect(page.getByText(/LN-1\u2069? and one dependent task moved/)).toBeVisible();
  // One Undo takes both back.
  await page.keyboard.press("Control+z");
  await expect.poll(() => datesOf("LN-1")).toEqual([day(monday), day(monday + 2)]);
  expect(datesOf("LN-2")).toEqual([day(monday + 3), day(monday + 4)]);

  // Switched off, a change elsewhere leaves Test too early; Reschedule all
  // shows the move first, then makes it.
  await page.getByRole("switch", { name: "Schedule automatically" }).click({ force: true });
  await expect.poll(() => (gk("workdays", "--project", "LN") as { schedule_automatically?: boolean }).schedule_automatically ?? false).toBe(false);
  gk("task", "edit", "LN-1", "--due-date", day(monday + 3));
  await expect.poll(() => datesOf("LN-2")).toEqual([day(monday + 3), day(monday + 4)]);
  await page.getByRole("button", { name: "Reschedule all…" }).click();
  const dialog = page.getByRole("dialog", { name: "Reschedule all" });
  await expect(dialog.getByTestId("reschedule-summary")).toHaveText("One task would move:");
  await expect(dialog.locator('[data-moved="LN-2"]')).toBeVisible();
  await axe(page);
  expect(datesOf("LN-2")).toEqual([day(monday + 3), day(monday + 4)]);
  await dialog.getByRole("button", { name: "Move one task" }).click();
  await expect.poll(() => datesOf("LN-2")).toEqual([day(monday + 4), day(monday + 8)]);
});

test("the project's calendar in its settings: own working days and holidays", async ({ page }) => {
  project("Gulf", "GU");
  await openView(page, "Gulf", "Gantt");
  await page.getByRole("button", { name: /Gulf.*project menu/ }).click();
  await page.getByRole("menuitem", { name: /Project settings/ }).click();
  const settings = page.getByRole("dialog");
  await settings.getByRole("tab", { name: "Schedule" }).click();
  const calendar = settings.locator("[data-work-calendar]");
  await calendar.getByRole("switch", { name: "Own working days" }).click({ force: true });
  await expect.poll(() => (gk("workdays", "--project", "GU") as { own_work_days?: boolean }).own_work_days ?? false).toBe(true);
  // A Sunday to Thursday week: Friday off, Sunday on.
  await calendar.locator('[data-weekday="fri"]').click();
  await expect.poll(() => (gk("workdays", "--project", "GU") as { work_days: string[] }).work_days).toEqual(["mon", "tue", "wed", "thu"]);
  await calendar.locator('[data-weekday="sun"]').click();
  await expect.poll(() => (gk("workdays", "--project", "GU") as { work_days: string[] }).work_days).toEqual(["mon", "tue", "wed", "thu", "sun"]);
  await calendar.getByLabel("Day", { exact: true }).fill(day(20));
  await calendar.getByLabel("Name", { exact: true }).fill("Day off");
  await calendar.getByRole("button", { name: "Add", exact: true }).click();
  await expect.poll(() => (gk("workdays", "--project", "GU") as { holidays: { day: string }[] }).holidays.map((h) => h.day)).toContain(day(20));
  await axe(page);
});
