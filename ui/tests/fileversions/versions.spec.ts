// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";

/** The WCAG 2.0, 2.1 and 2.2 rules at levels A and AA. */
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"];

async function clean(page: Page, selector: string): Promise<void> {
  const result = await new AxeBuilder({ page }).include(selector).withTags(TAGS).analyze();
  expect(result.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`)).toEqual([]);
}

/** Opens the first card's task and returns its Files section. */
async function filesOfATask(page: Page): Promise<Locator> {
  await page.goto("/");
  await page.getByRole("navigation", { name: "Workspace" }).getByText("Task Manager").first().click();
  await expect(page.locator("section[data-lane]").first()).toBeVisible();
  await page.locator("section[data-lane] [data-card]").first().dblclick();
  const panel = page.getByRole("complementary", { name: /^Task / });
  return panel.getByRole("region", { name: "Files" });
}

/** A name as Fluent gives it, with invisible isolation marks around placeables. */
function marked(pattern: string): RegExp {
  return new RegExp(pattern.replace(/\{\}/g, "[\u2068\u2069]*"));
}

/** The version badge of file `name` at version `n`. */
const badgeOf = (files: Locator, name: string, n: number) => files.getByRole("button", { name: marked(`^Versions of {}${name.replace(".", "\\.")}{}, now version {}${String(n)}{}`) });

const text = (name: string, body: string) => ({ name, mimeType: "text/plain", buffer: Buffer.from(body) });

// Attaching a file of a name the task has asks whether it is a new
// version; the row then shows its version and date; the versions popover
// lists them with Restore and Delete; the file's menu uploads a new
// version, which Undo takes back; and the question and the popover pass
// axe.
test("a file's versions: the same-name question, the popover, Restore, Delete and Undo", async ({ page }) => {
  const files = await filesOfATask(page);
  const field = files.locator("input[type=file]");
  await field.setInputFiles(text("plan.txt", "First plan"));
  await expect(files.getByText("plan.txt")).toBeVisible();
  // A file of one version shows no version.
  await expect(files.getByRole("button", { name: marked("^Versions of {}plan\\.txt") })).toHaveCount(0);

  await field.setInputFiles(text("plan.txt", "Second plan"));
  const question = page.getByRole("dialog", { name: "A file of this name is attached" });
  await expect(question).toBeVisible();
  await clean(page, ".dialogWindow");
  await question.getByRole("button", { name: "New version" }).click();
  await expect(question).toHaveCount(0);
  const badge = badgeOf(files, "plan.txt", 2);
  await expect(badge).toBeVisible();
  await expect(badge).toContainText(marked("v{}2"));
  await expect(files.getByText("plan.txt", { exact: true })).toHaveCount(1);

  await badge.click();
  const list = page.getByRole("list", { name: marked("^Versions of {}plan\\.txt") });
  await expect(list.getByRole("listitem")).toHaveCount(2);
  await expect(list.getByRole("listitem").first()).toContainText("Current");
  await clean(page, "[class*=versions]");
  // The current version has no Restore or Delete.
  await expect(list.getByRole("button", { name: marked("^Restore version {}2") })).toHaveCount(0);
  await list.getByRole("button", { name: marked("^Restore version {}1") }).click();
  await expect(list.getByRole("listitem")).toHaveCount(3);
  await list.getByRole("button", { name: marked("^Delete version {}2{} for good") }).click();
  await expect(list.getByRole("listitem")).toHaveCount(2);
  await page.keyboard.press("Escape");
  await expect(badgeOf(files, "plan.txt", 3)).toBeVisible();

  // A new version from the file's menu, and Undo.
  const chooser = page.waitForEvent("filechooser");
  await files.getByRole("button", { name: marked("^File {}plan\\.txt") }).click();
  await page.getByRole("menuitem", { name: "Upload new version…" }).click();
  await (await chooser).setFiles(text("plan-final.txt", "Fourth plan"));
  await expect(badgeOf(files, "plan.txt", 4)).toBeVisible();
  // The file keeps its name.
  await expect(files.getByText("plan.txt", { exact: true })).toHaveCount(1);
  await page.getByRole("button", { name: "Undo" }).first().click();
  await expect(badgeOf(files, "plan.txt", 3)).toBeVisible();

  // A separate file of the same name, when the person says so.
  await field.setInputFiles(text("plan.txt", "A copy"));
  await page.getByRole("dialog", { name: "A file of this name is attached" }).getByRole("button", { name: "Separate file" }).click();
  await expect(files.getByText("plan.txt", { exact: true })).toHaveCount(2);
});

// "Do the same for the rest of this session" answers the question once.
test("the same-name answer can be kept for the session", async ({ page }) => {
  const files = await filesOfATask(page);
  const field = files.locator("input[type=file]");
  await field.setInputFiles(text("notes.txt", "one"));
  await expect(files.getByText("notes.txt")).toBeVisible();
  await field.setInputFiles(text("notes.txt", "two"));
  const question = page.getByRole("dialog", { name: "A file of this name is attached" });
  await question.getByRole("checkbox", { name: "Do the same for the rest of this session" }).check();
  await question.getByRole("button", { name: "New version" }).click();
  await expect(badgeOf(files, "notes.txt", 2)).toBeVisible();
  await field.setInputFiles(text("notes.txt", "three"));
  await expect(badgeOf(files, "notes.txt", 3)).toBeVisible();
  await expect(question).toHaveCount(0);
});
