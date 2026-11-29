// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { mkdirSync } from "node:fs";
import { join } from "node:path";

import { expect, test, type Locator, type Page } from "@playwright/test";

// A file's versions in the pseudo-locale: the question when a file of the
// same name is attached, the file's row with its version and the versions
// popover take every word from the message files. Navigation goes by
// structure and by the sample data's names, never by the interface's own
// words.

const SHOTS = process.env["GK_SCREENSHOT_DIR"] ?? "test-results/pseudo";
const LOCALE = process.env["GK_PSEUDO_LOCALE"] ?? "en-XA";
const PSEUDO_TEXT = /\[[^\]]*[áéíóúýƀçđĝĥĵķĺñþŕšţṽŵẋž]/u;

async function shot(page: Page, name: string): Promise<void> {
  mkdirSync(SHOTS, { recursive: true });
  await page.screenshot({ path: join(SHOTS, `${name}.png`), fullPage: false });
}

/** Every text node of `root` that holds letters, apart from the file's name and the dates. */
async function untranslated(root: Locator, allowed: readonly string[]): Promise<string[]> {
  return root.evaluate((element, keep) => {
    const out: string[] = [];
    const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
      const text = (node.textContent ?? "").replace(/[⁨⁩]/g, "").trim();
      if (text === "" || !/[A-Za-z]{3}/.test(text)) {
        continue;
      }
      if (!text.startsWith("[") && !keep.some((name) => text.includes(name))) {
        out.push(text);
      }
    }
    return out;
  }, allowed);
}

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await page.waitForLoadState("networkidle");
  const text = await page.locator("body").innerText();
  test.skip(!PSEUDO_TEXT.test(text), `the page doesn't show the pseudo-locale ${LOCALE}`);
});

test("a file's versions in the pseudo-locale", async ({ page }) => {
  await page.getByRole("row", { name: /Task Manager/ }).first().click();
  await expect(page.locator("section[data-lane]").first()).toBeVisible();
  await page.locator("section[data-lane] [data-card]").first().dblclick();
  const files = page.locator("section:has(input[data-attach-field])");
  const field = files.locator("input[type=file]");
  const file = (body: string) => ({ name: "plan.txt", mimeType: "text/plain", buffer: Buffer.from(body) });
  await field.setInputFiles(file("one"));
  await expect(files.getByText("plan.txt")).toBeVisible();
  await field.setInputFiles(file("two"));

  const question = page.locator(".dialogWindow");
  await expect(question).toBeVisible();
  await expect(question).toContainText(PSEUDO_TEXT);
  expect(await untranslated(question, ["plan.txt"])).toEqual([]);
  await shot(page, "file-versions-question");
  await question.locator("footer button").last().click();

  const badge = files.locator("button[class*=versionBadge]");
  await expect(badge).toBeVisible();
  await expect(badge).toHaveAttribute("aria-label", PSEUDO_TEXT);
  await badge.click();
  const popover = page.locator("[class*=versions]").first();
  await expect(popover.locator("li")).toHaveCount(2);
  await expect(popover).toContainText(PSEUDO_TEXT);
  // The dates are the locale's own; month names aside, nothing is English.
  const left = await untranslated(popover, ["plan.txt"]);
  expect(left.filter((text) => !/\d/.test(text))).toEqual([]);
  for (const button of await popover.locator("button").all()) {
    await expect(button).toHaveAttribute("aria-label", PSEUDO_TEXT);
  }
  await shot(page, "file-versions-popover");
});
