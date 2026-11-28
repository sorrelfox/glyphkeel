// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

/** Fluent wraps placeables in invisible isolation marks. */
const plain = (text: string) => text.replace(/[⁨⁩]/g, "");
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22a", "wcag22aa"];

async function violations(page: Page): Promise<string[]> {
  const results = await new AxeBuilder({ page }).include("[role=dialog]").withTags(TAGS).analyze();
  return results.violations.flatMap((violation) => violation.nodes.map((node) => `${violation.id}: ${node.target.join(" ")}`));
}

test("a Trello board is checked, its lists mapped, and imported from the project menu, then undone", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("row", { name: /Task Manager/ }).first().click();
  await page.getByRole("button", { name: /Task Manager.*project menu/ }).click();
  await page.getByRole("menuitem", { name: /Import from another tool/ }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("heading", { name: /Import from another tool into/ })).toBeVisible();

  await dialog.getByRole("textbox", { name: "File in the exports folder" }).fill("board.json");
  await dialog.getByRole("button", { name: "Check" }).click();

  const summary = dialog.getByTestId("tool-summary");
  await expect.poll(async () => plain(await summary.innerText())).toContain("4 new tasks");
  await expect.poll(async () => plain(await summary.innerText())).toContain("One item left out");
  const tree = dialog.getByTestId("tool-tree");
  await expect(tree.getByText("Plan the spring beds")).toBeVisible();
  await expect(tree.getByText("Archived; it is left out.")).toBeVisible();
  await expect(tree.locator("[data-outcome=skipped]")).toHaveCount(1);

  // A list goes to another status here.
  const doing = dialog.locator("[data-status=Doing]");
  await expect(doing.getByText("New")).toBeVisible();
  await doing.getByRole("textbox").fill("In progress");
  await expect(doing.getByText("New")).toBeHidden();

  expect(await violations(page)).toEqual([]);

  const start = dialog.getByRole("button", { name: /Import .?4.? tasks/ });
  await expect(start).toBeEnabled();
  await start.click();
  await expect(dialog).toBeHidden();
  const toast = page.getByRole("status").filter({ hasText: /Imported .?4.? tasks/ });
  await expect(toast).toBeVisible();
  await expect(page.locator("[data-card]").filter({ hasText: "Order seed potatoes" })).toBeVisible();
  await toast.getByRole("button", { name: "Undo" }).click();
  await expect(page.locator("[data-card]").filter({ hasText: "Order seed potatoes" })).toBeHidden();
});

test("pasted Markdown shows its tree before it is imported, with axe ok", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Main menu" }).click();
  await page.getByRole("menuitem", { name: /Import from another tool/ }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("heading", { name: "Import from another tool" })).toBeVisible();
  await dialog.getByRole("button", { name: /^Exported from:/ }).click();
  await page.getByRole("option", { name: "Markdown notes" }).click();

  await dialog.getByRole("textbox", { name: "Or paste the note" }).fill("# Move\n\n- [ ] Book the van #move\n  - [ ] Compare prices\n- [x] Tell the landlord\n- [ ] Pack due 2026-12-10");
  await dialog.getByRole("button", { name: "Check" }).last().click();
  const tree = dialog.getByTestId("tool-tree");
  await expect(tree.getByText("Compare prices")).toBeVisible();
  await expect(tree.locator("[data-depth='1']")).toHaveCount(1);
  await expect(tree.getByText("Tell the landlord")).toBeVisible();
  await expect(tree.getByText(/Due .?Dec 10/)).toBeVisible();
  await expect.poll(async () => plain(await dialog.getByTestId("tool-summary").innerText())).toContain("4 new tasks");
  expect(await violations(page)).toEqual([]);

  await dialog.getByRole("button", { name: /Import .?4.? tasks/ }).click();
  await expect(dialog).toBeHidden();
  await expect(page.getByRole("status").filter({ hasText: /Imported .?4.? tasks/ })).toBeVisible();
});

test("GitHub issues go to a new project with a chosen key", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Main menu" }).click();
  await page.getByRole("menuitem", { name: /Import from another tool/ }).click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("button", { name: /^Exported from:/ }).click();
  await page.getByRole("option", { name: "GitHub issues (JSON)" }).click();
  await dialog.getByRole("button", { name: /^Project:/ }).click();
  await page.getByRole("option", { name: "New project" }).click();
  await dialog.getByRole("textbox", { name: "Key of the new project" }).fill("NK");
  await dialog.getByRole("textbox", { name: "File in the exports folder" }).fill("issues.json");
  await dialog.getByRole("button", { name: "Check" }).click();
  await expect.poll(async () => plain(await dialog.getByTestId("tool-summary").innerText())).toContain("New project NK");
  await dialog.getByRole("button", { name: /Import .?3.? tasks/ }).click();
  await expect(page.getByRole("status").filter({ hasText: /Imported .?3.? tasks into .?NK/ })).toBeVisible();
});
