// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// The in-memory engine's wiki extras, with the engine's rules: templates
// left out of lists and searches, placeholders filled in when a page starts
// from a template, and the templates that come with the program. Their text
// is sample data in English, as the engine's message file has it.

import { type FakeWikiPage } from "./state";

/** The templates that come with the program: name, title and text. */
export const BUILT_IN_TEMPLATES: readonly { name: string; title: string; body: string }[] = [
  { name: "meeting-notes", title: "Meeting notes", body: "{{date}} · {{project}}\n\n## Attendees\n\n- Name\n\n## Agenda\n\n1. Topic\n\n## Notes\n\n## Decisions\n\n## Action items\n\n- [ ] What, who, by when" },
  { name: "decision", title: "Decision", body: "- Date: {{date}}\n- Status: proposed\n- Version: {{version}}\n\n## Context\n\nWhat is the question, and why does it need an answer now?\n\n## Options\n\n1. First option: what speaks for it and against it.\n\n## Decision\n\nWhat was decided, and why.\n\n## Consequences\n\nWhat becomes easier or harder because of it." },
  { name: "runbook", title: "Runbook", body: "Last checked: {{date}}\n\n## Purpose\n\nWhat this runbook is for, and when to use it.\n\n## Before you start\n\n- [ ] Access and tools you need\n\n## Steps\n\n1. First step\n\n## Check that it worked\n\n## If something goes wrong\n\n## Who to ask" },
  { name: "retro", title: "Retrospective", body: "{{date}} · {{project}} · {{version}}\n\n## What went well\n\n-\n\n## What could go better\n\n-\n\n## What we learned\n\n-\n\n## Actions\n\n- [ ] What, who, by when" },
];

/** The pages of `pages` that are templates or lie inside one. */
export function inTemplates(pages: readonly FakeWikiPage[]): Set<string> {
  const byId = new Map(pages.map((page) => [page.id, page]));
  const out = new Set<string>();
  for (const page of pages) {
    for (let at: FakeWikiPage | undefined = page, depth = 0; at !== undefined && depth < 12; at = at.parentId === null ? undefined : byId.get(at.parentId), depth += 1) {
      if (at.template === true) {
        out.add(page.id);
        break;
      }
    }
  }
  return out;
}

/** `body` with `{{date}}`, `{{title}}`, `{{project}}` and `{{version}}` filled in; other `{{…}}` stay. */
export function fillPlaceholders(body: string, values: { date: string; title: string; project: string; version: string | undefined }): string {
  return body.replace(/(\\?)\{\{([^{}]*)\}\}/g, (whole, escaped: string, name: string) => {
    if (escaped !== "") {
      return whole;
    }
    const key = name.trim().toLowerCase();
    const value = key === "date" ? values.date : key === "title" ? values.title : key === "project" ? values.project : key === "version" ? values.version : undefined;
    return value ?? whole;
  });
}
