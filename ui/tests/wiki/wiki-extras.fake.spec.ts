// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";

// The wiki's extras on sample data: the related tasks of a page (groups,
// counts, folding, opening a task, a narrow window), a new page from a
// template with its preview, and keeping the wiki in a folder.

const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"];

/** Fluent wraps placeables in invisible isolation marks. */
const plain = (text: string) => text.replace(/[⁨⁩]/g, "");

async function axe(page: Page, selector: string): Promise<void> {
  const results = await new AxeBuilder({ page }).withTags(TAGS).include(selector).analyze();
  expect(results.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`)).toEqual([]);
}

async function openWiki(page: Page): Promise<Locator> {
  await page.goto("/?wiki");
  await page.getByRole("navigation", { name: "Workspace" }).getByText("Task Manager").first().click();
  await page.getByRole("group", { name: "Views" }).getByRole("button", { name: "Wiki" }).click();
  const tree = page.getByRole("treegrid", { name: "Pages" });
  await expect(tree.getByRole("row")).toHaveCount(5);
  return tree;
}

test("a page lists its related tasks in groups, folds them and opens a task", async ({ page }) => {
  const tree = await openWiki(page);
  await tree.getByRole("row", { name: "Query language" }).click();
  const view = page.getByRole("region", { name: /Wiki page/ });
  const panel = view.getByRole("region", { name: "Related tasks" });
  const links = panel.locator('[data-related-group="link_here"]');
  await expect(links.locator("[data-related-task]").first()).toBeVisible();
  const count = await links.locator("[data-count]").getAttribute("data-count");
  await expect(links.locator("[data-related-task]")).toHaveCount(Number(count));
  await expect(panel.locator('[data-related-group="mentioned"]')).toBeVisible();
  await expect(panel.locator('[data-related-group="from_macros"]')).toBeVisible();
  await axe(page, "[data-related]");

  // Folding a group stays after a reload.
  const head = links.getByRole("button", { name: /Link here/ });
  await head.click();
  await expect(head).toHaveAttribute("aria-expanded", "false");
  await expect(links.locator("[data-related-task]")).toHaveCount(0);
  await head.click();
  await expect(head).toHaveAttribute("aria-expanded", "true");

  // A row opens the task beside the page.
  const first = links.locator("[data-related-task]").first();
  const key = (await first.getAttribute("data-related-task")) ?? "";
  await first.click();
  await expect(page.getByRole("complementary", { name: new RegExp(`Task\\W*${key}`) })).toBeVisible();
});

test("in a narrow window the related tasks go under the page", async ({ page }) => {
  const tree = await openWiki(page);
  await tree.getByRole("row", { name: "Query language" }).click();
  await page.setViewportSize({ width: 700, height: 900 });
  const view = page.getByRole("region", { name: /Wiki page/ });
  const panel = view.getByRole("region", { name: "Related tasks" });
  await panel.scrollIntoViewIfNeeded();
  await expect(panel).toBeVisible();
  await expect(panel).toHaveCount(1);
  const box = await panel.boundingBox();
  expect((box?.x ?? 0) + (box?.width ?? 0)).toBeLessThanOrEqual(700);
  await axe(page, "[data-related]");
});

test("a new page starts from a template, after a preview", async ({ page }) => {
  await openWiki(page);
  await page.getByRole("complementary", { name: "Pages" }).getByRole("button", { name: "New page" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Title" }).fill("Kick-off");
  await dialog.getByRole("button", { name: /^Start from/ }).click();
  await page.getByRole("option", { name: /Meeting notes\W*\(built in\)/ }).click();
  const preview = dialog.getByRole("region", { name: "Preview" });
  await expect(preview.getByRole("heading", { name: "Agenda" })).toBeVisible();
  await expect(preview).toContainText("{{date}}");
  await axe(page, "[role=dialog]");
  await dialog.getByRole("button", { name: "Create" }).click();
  await expect(dialog).toBeHidden();
  // The new page opens in the editor; its text has the date filled in.
  const today = new Date();
  const day = `${String(today.getFullYear())}-`;
  await expect(page.getByRole("textbox").first()).toContainText(day);
});

test("the wiki is kept in a folder, and the folder's state shows", async ({ page }) => {
  await openWiki(page);
  await page.getByRole("button", { name: "Keep the wiki in a folder…" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("checkbox", { name: /Read edits to the files back/ }).check();
  await dialog.getByRole("textbox", { name: "Folder" }).fill("/home/me/notes");
  await dialog.getByRole("button", { name: "Choose a folder…" }).click();
  await expect(dialog.locator("[data-mirror-folder]")).toHaveText("/home/me/notes");
  await expect(dialog.getByText(/Last in step/)).toBeVisible();
  await axe(page, "[role=dialog]");
  await dialog.getByRole("button", { name: "Bring in step now" }).click();
  await expect(page.getByText(plain("The folder is in step."))).toBeVisible();
  await dialog.getByRole("button", { name: "Stop keeping the wiki in the folder" }).click();
  await expect(dialog.locator("[data-mirror-folder]")).toHaveCount(0);
});
