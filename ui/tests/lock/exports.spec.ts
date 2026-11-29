// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

// The exports the window saves itself, on the sample workspace: in an
// encrypted workspace each one first offers "Encrypt this export", on by
// default; only the app can encrypt, so a browser refuses to download an
// encrypted one and downloads it only when the person turns encryption
// off. A plain workspace downloads at once, as before. The wiki export
// dialog has the same checkbox.

const TODAY = "2026-11-16";
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

async function start(page: Page, query = ""): Promise<void> {
  await page.clock.setFixedTime(new Date(`${TODAY}T10:00:00`));
  await page.goto(`/${query}`);
  await expect(page.getByRole("navigation", { name: "Workspace" })).toBeVisible();
}

/** Encrypts the sample workspace from Preferences, Security. */
async function encrypt(page: Page): Promise<void> {
  await page.keyboard.press("Control+,");
  const dialog = page.getByRole("dialog", { name: "Preferences" });
  await dialog.getByRole("tab", { name: "Security" }).click();
  await dialog.getByRole("button", { name: "Encrypt…" }).click();
  await dialog.getByLabel("New passphrase").fill("sea glass");
  await dialog.getByLabel("The same passphrase again").fill("sea glass");
  await dialog.getByRole("button", { name: "Encrypt", exact: true }).click();
  await expect(dialog.getByText("The workspace is encrypted.")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
}

async function axe(page: Page): Promise<void> {
  const results = await new AxeBuilder({ page }).include("[role=dialog]").withTags(TAGS).analyze();
  expect(results.violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`)).toEqual([]);
}

/**
 * The save dialog of an encrypted workspace: encryption is on by default;
 * kept on, a browser refuses and downloads nothing; turned off, the file
 * downloads in plain text. Returns the downloaded file's name.
 */
async function saveBothWays(page: Page, open: () => Promise<void>, check = false): Promise<string> {
  let downloads = 0;
  page.on("download", () => {
    downloads += 1;
  });
  await open();
  const dialog = page.getByRole("dialog", { name: "Save the export" });
  const box = dialog.getByRole("checkbox", { name: "Encrypt this export" });
  await expect(box).toBeChecked();
  await expect(dialog.getByText(/opens only in Glyphkeel/)).toBeVisible();
  await expect(dialog.getByTestId("save-export-name")).toHaveText(/\.encrypted$/);
  if (check) {
    await axe(page);
  }
  const refusals = page.getByText("Only the desktop app can encrypt an export.", { exact: false });
  const before = await refusals.count();
  await dialog.getByRole("button", { name: "Download" }).click();
  await expect(refusals).toHaveCount(before + 1);
  await expect(dialog).toHaveCount(0);
  expect(downloads).toBe(0);

  await open();
  await expect(box).toBeChecked();
  await box.uncheck();
  await expect(dialog.getByText("The file is saved unencrypted.", { exact: false })).toBeVisible();
  await expect(dialog.getByTestId("save-export-name")).not.toHaveText(/\.encrypted$/);
  if (check) {
    await axe(page);
  }
  const download = page.waitForEvent("download");
  await dialog.getByRole("button", { name: "Download" }).click();
  const file = await download;
  await expect(dialog).toHaveCount(0);
  return file.suggestedFilename();
}

async function openList(page: Page): Promise<void> {
  await page.getByRole("row", { name: /Task Manager/ }).click();
  await page.getByRole("group", { name: "Project views" }).getByRole("button", { name: "List" }).click();
  await expect(page.getByRole("button", { name: "Export" })).toBeVisible();
}

test("a plain workspace downloads a list export at once, as before", async ({ page }) => {
  await start(page);
  await openList(page);
  const download = page.waitForEvent("download");
  await page.getByRole("button", { name: "Export" }).click();
  await page.getByRole("menuitem", { name: "Export as CSV" }).click();
  expect((await download).suggestedFilename()).toMatch(/\.csv$/);
  await expect(page.getByRole("dialog", { name: "Save the export" })).toHaveCount(0);
});

test("the list's CSV and JSON exports offer encryption in an encrypted workspace", async ({ page }) => {
  await start(page);
  await encrypt(page);
  await openList(page);
  const csv = await saveBothWays(
    page,
    async () => {
      await page.getByRole("button", { name: "Export" }).click();
      await page.getByRole("menuitem", { name: "Export as CSV" }).click();
    },
    true,
  );
  expect(csv).toMatch(/\.csv$/);
  const json = await saveBothWays(page, async () => {
    await page.getByRole("button", { name: "Export" }).click();
    await page.getByRole("menuitem", { name: "Export as JSON" }).click();
  });
  expect(json).toMatch(/\.json$/);
});

test("the Gantt picture offers encryption in an encrypted workspace", async ({ page }) => {
  await start(page);
  await encrypt(page);
  await page.getByRole("row", { name: /Task Manager/ }).click();
  await page.getByRole("group", { name: "Project views" }).getByRole("button", { name: "Gantt" }).click();
  await expect(page.getByRole("treegrid", { name: "Gantt chart" }).locator("[data-bar]").first()).toBeAttached();
  const png = await saveBothWays(page, async () => {
    await page.getByRole("button", { name: "Export" }).click();
    await page.getByRole("menuitem", { name: "PNG image" }).click();
  });
  expect(png).toMatch(/\.png$/);
});

test("the time and flow reports' CSV exports offer encryption in an encrypted workspace", async ({ page }) => {
  await start(page);
  await encrypt(page);
  await page.getByRole("navigation").getByText("Time report", { exact: true }).click();
  await expect(page.getByRole("region", { name: "Time report" })).toBeVisible();
  const time = await saveBothWays(page, async () => {
    await page.getByRole("button", { name: "Export" }).click();
    await page.getByRole("menuitem", { name: "Export the entries as CSV" }).click();
  });
  expect(time).toMatch(/^time-entries-.*\.csv$/);

  await page.getByRole("navigation").getByText("Reports", { exact: true }).click();
  await expect(page.getByRole("region", { name: "Reports" })).toBeVisible();
  const flow = await saveBothWays(page, async () => {
    await page.getByRole("button", { name: "Export as CSV" }).click();
  });
  expect(flow).toMatch(/\.csv$/);
});

test("the wiki export dialog offers encryption in an encrypted workspace only", async ({ page }) => {
  await start(page, "?wiki");
  await page.getByRole("navigation", { name: "Workspace" }).getByText("Task Manager").first().click();
  await page.getByRole("group", { name: "Views" }).getByRole("button", { name: "Wiki" }).click();
  const tree = page.getByRole("treegrid", { name: "Pages" });
  await expect(tree.getByRole("row").first()).toBeVisible();
  const openExport = async () => {
    await tree.getByRole("row").first().click();
    await page.getByRole("button", { name: "Page menu" }).click();
    await page.getByRole("menuitem", { name: "Export…" }).click();
    return page.getByRole("dialog", { name: /^Export\W/ });
  };
  // A plain workspace: no checkbox.
  let dialog = await openExport();
  await expect(dialog.getByRole("checkbox", { name: "Encrypt this export" })).toHaveCount(0);
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(dialog).toHaveCount(0);

  await encrypt(page);
  dialog = await openExport();
  const box = dialog.getByRole("checkbox", { name: "Encrypt this export" });
  await expect(box).toBeChecked();
  await expect(dialog.getByText(/opens only with this workspace's passphrase/)).toBeVisible();
  await axe(page);
  await dialog.getByRole("button", { name: "Export" }).click();
  await expect(page.getByText("Page exported as Markdown")).toBeVisible();

  dialog = await openExport();
  await box.uncheck();
  await expect(dialog.getByText("The export is saved unencrypted.", { exact: false })).toBeVisible();
  await axe(page);
  await dialog.getByRole("button", { name: "Export" }).click();
  await expect(dialog).toHaveCount(0);
});
