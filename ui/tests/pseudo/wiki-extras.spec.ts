// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { mkdirSync } from "node:fs";
import { join } from "node:path";

import { expect, test, type Locator, type Page } from "@playwright/test";

// The wiki's related tasks, its new-page dialog with templates and its
// mirror dialog in the pseudo-locale: every word of theirs comes from the
// message files. Navigation goes by structure and by the sample data's
// names, never by the interface's own words.

const SHOTS = process.env["GK_SCREENSHOT_DIR"] ?? "test-results/pseudo";
const LOCALE = process.env["GK_PSEUDO_LOCALE"] ?? "en-XA";
const PSEUDO_TEXT = /\[[^\]]*[áéíóúýƀçđĝĥĵķĺñþŕšţṽŵẋž]/u;

async function shot(page: Page, name: string): Promise<void> {
  mkdirSync(SHOTS, { recursive: true });
  await page.screenshot({ path: join(SHOTS, `${name}.png`), fullPage: false });
}

/** Every text node of `root` that holds letters, outside the sample data's names and keys. */
async function untranslated(root: Locator, allowed: readonly string[]): Promise<string[]> {
  return root.evaluate((element, keep) => {
    const out: string[] = [];
    const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
      const text = (node.textContent ?? "").replace(/[⁨⁩]/g, "").trim();
      const parent = node.parentElement;
      if (text === "" || !/[A-Za-z]{3}/.test(text) || parent?.closest(".key, .chip, [data-related-task] .muted, [data-mirror-folder], .md") !== null) {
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
  await page.goto("/?wiki");
  await page.waitForLoadState("networkidle");
  const text = await page.locator("body").innerText();
  test.skip(!PSEUDO_TEXT.test(text), `the page doesn't show the pseudo-locale ${LOCALE}`);
});

test("the wiki's related tasks, templates and mirror in the pseudo-locale", async ({ page }) => {
  await page.getByRole("row", { name: /Task Manager/ }).first().click();
  await page.locator(".seg[role=group] button:has(svg.lucide-book-open)").click();
  const tree = page.locator("[role=treegrid]");
  await tree.getByRole("row", { name: "Query language" }).click();

  const related = page.locator("[data-related]").first();
  await expect(related.locator("[data-related-task]").first()).toBeVisible();
  await expect(related).toContainText(PSEUDO_TEXT);
  expect(await untranslated(related, [])).toEqual([]);
  await shot(page, "wiki-related-tasks");

  // The new-page dialog with the template list open.
  await page.locator("aside:has([role=treegrid]) button:has(svg.lucide-plus)").first().click();
  const dialog = page.getByRole("dialog");
  await dialog.locator("button:has(svg)").filter({ hasText: PSEUDO_TEXT }).last().click();
  const options = page.getByRole("option");
  await expect(options.first()).toBeVisible();
  for (const option of await options.allInnerTexts()) {
    expect(option, option).toMatch(PSEUDO_TEXT);
  }
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");

  // The mirror dialog.
  await page.locator("[data-mirror-open]").click();
  const mirror = page.getByRole("dialog");
  await expect(mirror.locator("[data-mirror]")).toBeVisible();
  expect(await untranslated(mirror, [])).toEqual([]);
  await shot(page, "wiki-mirror");
});
