// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { readFileSync } from "node:fs";

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";

const token = process.env.GK_BRIDGE_TOKEN ?? "";
const PAGE = `/?bridge=${process.env.GK_BRIDGE_PORT ?? ""}&token=${token}`;
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"];

/** Fluent wraps placeables in invisible isolation marks. */
const plain = (text: string) => text.replace(/[⁨⁩]/g, "");

/** Errors the page reported; a flow fails on any. */
const errors: string[] = [];

test.beforeEach(({ page }) => {
  errors.length = 0;
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (message.type() === "error") {
      errors.push(message.text());
    }
  });
});

test.afterEach(() => {
  expect(errors).toEqual([]);
});

async function openPreferences(page: Page, tab: string): Promise<Locator> {
  await page.goto(PAGE);
  await expect(page.getByTestId("status-workspace")).toHaveText("Personal");
  await page.getByRole("navigation", { name: "Workspace" }).getByRole("button", { name: /Preferences/ }).click();
  const dialog = page.getByRole("dialog", { name: "Preferences" });
  await dialog.getByRole("tab", { name: tab }).click();
  return dialog;
}

/** The WCAG 2.2 AA findings inside the Preferences dialog, as short lines. */
async function violations(page: Page): Promise<string[]> {
  const results = await new AxeBuilder({ page }).include('[role="dialog"]').withTags(TAGS).analyze();
  return results.violations.flatMap((violation) => violation.nodes.map((node) => `${violation.id}: ${node.target.join(" ")}`));
}

/** A switch is toggled through its label, which covers the hidden input. */
async function toggle(control: Locator): Promise<void> {
  await control.locator("xpath=ancestor::label[1]").click();
}

async function chooseOption(page: Page, group: Locator, label: string, option: string) {
  await group.getByRole("button", { name: new RegExp(label) }).click();
  await page.getByRole("option", { name: option, exact: true }).click();
}

test("automatic backups: a weekly schedule at a time, the keep rules, a run and its result", async ({ page }) => {
  const dialog = await openPreferences(page, "Data and backups");
  const group = dialog.getByRole("region", { name: "Automatic backups" });
  await expect(group).toBeVisible();
  await expect(group.getByTestId("last-automatic")).toHaveText("None yet");

  await chooseOption(page, group, "Schedule", "Weekly");
  await expect(group.getByRole("button", { name: /Day/ })).toBeVisible();
  await chooseOption(page, group, "Day", "Friday");
  await toggle(group.getByRole("switch", { name: "At a set time" }));
  const time = group.getByRole("textbox", { name: "Time of day" }).or(group.getByLabel("Time of day"));
  await expect(time).toHaveValue("03:00");
  await time.fill("18:30");
  await time.blur();
  const daily = group.getByRole("spinbutton", { name: "Daily backups kept" });
  await daily.fill("10");
  await daily.press("Enter");
  // The engine kept every part of the schedule.
  await page.reload();
  const again = await openPreferences(page, "Data and backups");
  const kept = again.getByRole("region", { name: "Automatic backups" });
  await expect(kept.getByRole("button", { name: /Schedule/ })).toContainText("Weekly");
  await expect(kept.getByRole("button", { name: /Day/ })).toContainText("Friday");
  await expect(kept.getByLabel("Time of day")).toHaveValue("18:30");
  await expect(kept.getByRole("spinbutton", { name: "Daily backups kept" })).toHaveValue("10");
  await expect(kept.getByTestId("next-backup")).not.toHaveText(/None/);

  // Run now makes the automatic backup and shows its result.
  await kept.getByRole("button", { name: "Run now" }).click();
  await expect(page.getByRole("status").filter({ hasText: "Backup made" })).toBeVisible();
  await expect(kept.getByTestId("last-automatic")).not.toHaveText("None yet");
  const table = again.getByRole("table", { name: "Backups kept" });
  await expect(table.getByRole("cell", { name: "Weekly", exact: true })).toBeVisible();

  // Off: nothing is next.
  await chooseOption(page, kept, "Schedule", "Off");
  await expect(kept.getByTestId("next-backup")).toHaveText("None: the schedule is off");
  expect(await violations(page)).toEqual([]);
});

test("calendar feeds: made, written to a file, changed and deleted", async ({ page }) => {
  const dialog = await openPreferences(page, "Calendar feeds");
  const feeds = dialog.getByRole("region", { name: "Calendar feeds" });
  await expect(feeds).toContainText("No calendar feeds yet.");
  await feeds.getByRole("button", { name: "New calendar feed" }).click();
  const form = dialog.getByRole("form", { name: "New calendar feed" });
  await form.getByRole("textbox", { name: "Name" }).fill("Garden dates");
  await form.getByRole("textbox", { name: "Query" }).fill("has:due");
  await form.getByRole("checkbox", { name: "Sprints" }).check();
  expect(await violations(page)).toEqual([]);
  await form.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByRole("status").filter({ hasText: "Calendar feed saved" })).toBeVisible();

  const file = feeds.getByTestId("feed-file");
  await expect(file).toHaveText(/exports[/\\]garden-dates\.ics$/);
  await expect(feeds.getByRole("status").filter({ hasText: /^\s*Written/ })).toBeVisible();
  const path = plain((await file.textContent()) ?? "");
  const text = readFileSync(path, "utf8");
  expect(text.startsWith("BEGIN:VCALENDAR\r\n")).toBe(true);
  expect(text).toContain("X-WR-CALNAME:Garden dates\r\n");

  // Edit: hide the titles.
  await feeds.getByRole("button", { name: /^Edit \W?Garden dates\W?$/ }).click();
  const edit = dialog.getByRole("form", { name: "Edit calendar feed" });
  await expect(edit.getByRole("textbox", { name: "Name" })).toHaveValue("Garden dates");
  await edit.getByRole("checkbox", { name: "Hide titles" }).check();
  await edit.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByRole("status").filter({ hasText: "Calendar feed saved" }).first()).toBeVisible();
  // A query with a mistake is refused in the form, which stays open.
  await feeds.getByRole("button", { name: /^Edit \W?Garden dates\W?$/ }).click();
  const bad = dialog.getByRole("form", { name: "Edit calendar feed" });
  await bad.getByRole("textbox", { name: "Query" }).fill("status:");
  await bad.getByRole("button", { name: "Save", exact: true }).click();
  await expect(bad.getByRole("alert")).toBeVisible();
  await bad.getByRole("button", { name: "Cancel" }).click();

  // The set-up steps for calendar programs are on the page.
  await expect(dialog.getByRole("region", { name: "Adding a feed to a calendar program" })).toContainText("Thunderbird");
  expect(await violations(page)).toEqual([]);

  // Deleting the feed removes its file.
  await feeds.getByRole("button", { name: /^Delete \W?Garden dates\W?$/ }).click();
  await expect(page.getByRole("status").filter({ hasText: "Calendar feed deleted" })).toBeVisible();
  await expect(feeds).toContainText("No calendar feeds yet.");
  expect(() => readFileSync(path, "utf8")).toThrow();
});
