// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

// The sample workspace links Task Manager to a repository on Codeberg
// (a Forgejo host) with commits naming TM-1 and TM-2 already read.

/** The WCAG 2.0, 2.1 and 2.2 rules at levels A and AA. */
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"];
const BASE = "https://codeberg.org/example/task-manager";
const NEWEST = "8c7b6a5f4e3d2c1b0a9f8e7d6c5b4a3f2e1d0c9b";

async function axeClean(page: Page, selector: string) {
  const results = await new AxeBuilder({ page }).withTags(TAGS).include(selector).analyze();
  expect(results.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`)).toEqual([]);
}

const clipboard = (page: Page) => page.evaluate(() => navigator.clipboard.readText());

/** Opens task `key` from the search, without reloading the page (the sample data lives in it). */
async function openCommits(page: Page, key: string) {
  const field = page.getByRole("navigation", { name: "Workspace" }).getByRole("combobox", { name: "Search the workspace" });
  await field.fill(key);
  await field.press("Enter");
  await page.getByRole("list", { name: "Search results" }).getByRole("button", { name: new RegExp(`^Task ${key} `) }).click();
  const panel = page.getByRole("complementary", { name: new RegExp(`^Task \\W*${key}\\W*$`) });
  const section = panel.getByRole("region", { name: "Commits" });
  const toggle = section.getByRole("button", { name: "Commits" });
  await expect(toggle).toHaveAttribute("aria-expanded", "false");
  await expect(section.locator("[data-commit]")).toHaveCount(0);
  await toggle.click();
  await expect(toggle).toHaveAttribute("aria-expanded", "true");
  return { panel, section };
}

test("a task's commits show newest first, with links that copy", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await page.goto("/");
  const { panel, section } = await openCommits(page, "TM-1");
  const commits = section.getByRole("list", { name: "Commits that name the task" }).locator("[data-commit]");
  await expect(commits).toHaveCount(2);
  const newest = commits.first();
  await expect(newest).toHaveAttribute("data-commit", NEWEST);
  await expect(newest).toContainText("keep the column widths");
  await expect(newest).toContainText("Ada Tester");

  await newest.getByRole("button", { name: /^Copy the hash/ }).click();
  await expect.poll(() => clipboard(page)).toBe(NEWEST);
  await newest.getByRole("button", { name: /^Copy the link: \W*Commit\W*$/ }).click();
  await expect.poll(() => clipboard(page)).toBe(`${BASE}/commit/${NEWEST}`);
  await newest.getByRole("button", { name: /^Copy the link: \W*PR #\W*12\W*$/ }).click();
  await expect.poll(() => clipboard(page)).toBe(`${BASE}/pulls/12`);

  const branches = section.getByRole("list", { name: "The task's branches" });
  const feature = branches.locator('[data-branch="feature/TM-1-board-columns"]');
  await feature.getByRole("button", { name: /^Copy the link: \W*Compare\W*$/ }).click();
  await expect.poll(() => clipboard(page)).toBe(`${BASE}/compare/main...feature/TM-1-board-columns`);
  await axeClean(page, "[data-commits]");

  // The task menu copies the branch name the template gives, the same
  // name as the branch not made yet in the list, and opens the branch.
  const planned = (await branches.locator("[data-branch]").last().getAttribute("data-branch")) ?? "";
  expect(planned).toMatch(/^[a-z0-9-]+\/TM-1-[a-z0-9-]+$/);
  await panel.getByRole("button", { name: "Task menu" }).click();
  await expect(page.getByRole("menuitem", { name: /^Open the branch in \W*Forgejo\W*$/ })).toBeVisible();
  await page.getByRole("menuitem", { name: "Copy branch name" }).click();
  await expect.poll(() => clipboard(page)).toBe(planned);
});

test("without a web home the commits have no links, and the settings say what is linked", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("navigation", { name: "Workspace" }).getByText("Task Manager").first().click();
  await page.getByRole("button", { name: /Task Manager.*project menu/ }).click();
  await page.getByRole("menuitem", { name: /Project settings/ }).click();
  const settings = page.getByRole("dialog");
  await settings.getByRole("tab", { name: "Git" }).click();
  const repository = settings.locator('[data-repository="task-manager"]');
  await expect(repository).toContainText("commits name tasks");
  await expect(settings.locator("[data-branch-example]")).toContainText("/TM-41-login-form");
  await axeClean(page, "[role=dialog]");
  await repository.getByRole("button", { name: /^Web home/ }).click();
  await page.getByRole("option", { name: "None" }).click();
  await expect(repository.getByRole("button", { name: "Use it" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(settings).toHaveCount(0);

  const { section } = await openCommits(page, "TM-2");
  const commits = section.locator("[data-commit]");
  await expect(commits).toHaveCount(1);
  await expect(commits.first()).toContainText("the list sorts by due date");
  await expect(section.getByRole("button", { name: /^Copy the link/ })).toHaveCount(0);
  await expect(section.getByText("PR #", { exact: false })).toHaveCount(0);
  await axeClean(page, "[data-commits]");
});
