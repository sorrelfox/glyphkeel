// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { expect, test, type Page } from "@playwright/test";

/** Fluent wraps placeables in invisible isolation marks. */
const plain = (text: string) => text.replace(/[⁨⁩]/g, "");

// Older closed cards stay in the engine until "Show older" asks for them;
// then they join the column, and the button goes.
test("Show older brings the column's older closed cards", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("row", { name: /Task Manager/ }).click();
  await expect(page.getByRole("group", { name: /Board of/ })).toBeVisible();

  const button = page.getByRole("button", { name: /Show older/ }).first();
  await expect(button).toBeVisible();
  const count = Number(/\((\d+)\)/.exec(plain(await button.innerText()))?.[1]);
  expect(count).toBeGreaterThan(0);
  const id = await page.locator("section[data-lane]").filter({ has: button }).getAttribute("data-lane");
  const lane = page.locator(`section[data-lane="${id ?? ""}"]`);
  const before = await lane.locator("[data-card]").count();

  await button.click();
  await expect(lane.locator("[data-card]")).toHaveCount(before + count);
  await expect(page.getByRole("button", { name: /Show older/ })).toHaveCount(0);
});

/** Sets the workspace's number of recently closed cards a Done column shows, in Preferences. */
async function setDoneCards(page: Page, value: number): Promise<void> {
  await page.getByRole("button", { name: "Main menu" }).click();
  await page.getByRole("menuitem", { name: /Preferences/ }).click();
  const dialog = page.getByRole("dialog", { name: "Preferences" });
  await dialog.getByRole("tab", { name: "Workspace" }).click();
  const field = dialog.getByRole("spinbutton", { name: "Recently closed cards in a Done column" });
  await expect(field).toHaveValue("50");
  await field.fill(String(value));
  await field.press("Enter");
  await expect(field).toHaveValue(String(value));
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
}

// A Done column shows at most the workspace's number of most recently closed
// cards; the others join the older ones behind "Show older".
test("a Done column shows only the most recently closed cards, the rest behind Show older", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("row", { name: /Task Manager/ }).click();
  await expect(page.getByRole("group", { name: /Board of/ })).toBeVisible();
  const button = page.getByRole("button", { name: /Show older/ }).first();
  const id = await page.locator("section[data-lane]").filter({ has: button }).getAttribute("data-lane");
  const lane = page.locator(`section[data-lane="${id ?? ""}"]`);
  const recent = await lane.locator("[data-card]").count();
  expect(recent).toBeGreaterThan(1);
  const older = Number(/\((\d+)\)/.exec(plain(await button.innerText()))?.[1]);

  await setDoneCards(page, 1);
  await expect(lane.locator("[data-card]")).toHaveCount(1);
  await expect.poll(async () => plain(await lane.getByRole("button", { name: /Show older/ }).innerText())).toBe(`Show older (${String(older + recent - 1)})`);

  await lane.getByRole("button", { name: /Show older/ }).click();
  await expect(lane.locator("[data-card]")).toHaveCount(recent + older);
  await expect(page.getByRole("button", { name: /Show older/ })).toHaveCount(0);
});

test("My work's Done column keeps to the same number across projects", async ({ page }) => {
  await page.goto("/");
  const nav = page.getByRole("navigation", { name: "Workspace" });
  await nav.getByRole("button", { name: "My work", exact: true }).click();
  const board = page.getByRole("group", { name: "My work across projects" });
  await expect(board).toBeVisible();
  // A cell of a swimlane is "<lane>\u001f<column>"; its count is the cards it shows.
  const cells = board.locator('[data-lane$="\u001fdone"]');
  await expect(cells.first()).toBeVisible();
  const shown = () => cells.evaluateAll((all) => all.reduce((sum, cell) => sum + Number(cell.firstElementChild?.textContent ?? 0), 0));
  const recent = await shown();
  expect(recent).toBeGreaterThan(2);
  const button = page.getByRole("button", { name: /older closed task/ });
  const older = Number(/\d+/.exec(plain(await button.innerText()))?.[0]);

  await setDoneCards(page, 2);
  await expect.poll(shown).toBe(2);
  await expect(cells.locator("[data-card]")).toHaveCount(2);
  await expect.poll(async () => plain(await button.innerText())).toBe(`Show ${String(older + recent - 2)} older closed tasks`);

  await button.click();
  await expect.poll(shown).toBe(older + recent);
  await expect(button).toHaveCount(0);
});
