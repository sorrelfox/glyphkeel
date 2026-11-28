// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { describe, expect, it } from "vitest";

import { readMarkdown } from "../../data/fake/tools";
import { toolRequestOf, type ToolSettings } from "./ToolImportDialog";

const base: ToolSettings = {
  kind: "trello",
  project: "TM",
  newKey: "",
  keepDates: true,
  archived: false,
  members: false,
  pullRequests: false,
  sectionsAs: "statuses",
  headingsAs: "labels",
  priorities: "none",
  writeBack: false,
  statuses: {},
  categories: {},
};

describe("the import's input", () => {
  it("names the project, the kind's own choices and the dates", () => {
    expect(toolRequestOf({ ...base, archived: true, statuses: { Doing: "In progress", Done: " " } }, null, true)).toEqual({
      project: "TM",
      statuses: { Doing: "In progress" },
      archived: true,
      members: false,
      keep_dates: true,
      dry_run: true,
    });
  });

  it("makes a new project with the key typed, and writes back only files on a real import", () => {
    const markdown = { ...base, kind: "markdown" as const, project: "\u0000new", newKey: "nk", writeBack: true };
    expect(toolRequestOf(markdown, null, true)).toMatchObject({ new_key: "NK", write_back: false, headings_as: "labels" });
    expect(toolRequestOf(markdown, null, false)).toMatchObject({ write_back: true });
    expect(toolRequestOf(markdown, "- [ ] x", false)).toMatchObject({ text: "- [ ] x", write_back: false });
    expect(toolRequestOf({ ...markdown, newKey: "" }, null, true)).not.toHaveProperty("new_key");
  });
});

describe("the sample engine's Markdown", () => {
  it("reads checkboxes, nesting, tags, headings and due dates", () => {
    const items = readMarkdown("# Move\n- [ ] Book the van #move\n  - [x] Compare prices\n- [ ] Pack due 2026-12-10\n- plain line");
    expect(items.map((item) => [item.title, item.parent, item.closed === true, item.labels, item.due])).toEqual([
      ["Book the van", undefined, false, ["Move", "move"], undefined],
      ["Compare prices", 0, true, ["Move"], undefined],
      ["Pack", undefined, false, ["Move"], "2026-12-10"],
    ]);
  });
});
