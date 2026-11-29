// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// The interface's words in a language, for the flows that run in more than
// one: they find controls by the same messages the app shows, so a flow
// written once runs in every language. A message the language lacks is the
// English one, as in the app.

import { readdirSync, readFileSync } from "node:fs";

import { FluentBundle, FluentResource, type FluentVariable } from "@fluent/bundle";

const UI = new URL("../src/i18n/", import.meta.url);
const CRATES = new URL("../../crates/", import.meta.url);
/** The engine's, the query language's and the desktop app's messages, which the page shows too. */
const CRATE_FILES = ["gk-engine/i18n/{lang}/engine.ftl", "gk-query/i18n/{lang}/query.ftl", "gk-app/i18n/{lang}/app.ftl"];

function bundle(language: string): FluentBundle {
  const out = new FluentBundle(language, { useIsolating: false });
  const dir = new URL(`${language}/`, UI);
  for (const name of readdirSync(dir).filter((file) => file.endsWith(".ftl"))) {
    out.addResource(new FluentResource(readFileSync(new URL(name, dir), "utf8")));
  }
  for (const file of CRATE_FILES) {
    out.addResource(new FluentResource(readFileSync(new URL(file.replace("{lang}", language), CRATES), "utf8")));
  }
  return out;
}

export type Words = (id: string, args?: Record<string, FluentVariable>) => string;

/** The message `id` in the language of `locale` (`ru-RU`), else in English. */
export function words(locale: string): Words {
  const language = locale.split("-")[0] ?? "en";
  const bundles = language === "en" ? [bundle("en")] : [bundle(language), bundle("en")];
  return (id, args) => {
    for (const each of bundles) {
      const message = each.getMessage(id);
      if (message?.value) {
        return each.formatPattern(message.value, args ?? null);
      }
    }
    throw new Error(`no message ${id}`);
  };
}

/** `text` as a regular expression that matches it literally. */
export function literally(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/** Every English message ID with two hyphens or more, which nothing but a missing message shows. */
export function messageIds(): string[] {
  const dir = new URL("en/", UI);
  return readdirSync(dir)
    .filter((file) => file.endsWith(".ftl"))
    .flatMap((name) => new FluentResource(readFileSync(new URL(name, dir), "utf8")).body.map((entry) => entry.id))
    .filter((id) => id.split("-").length > 2);
}
