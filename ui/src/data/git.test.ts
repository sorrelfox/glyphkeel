// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { describe, expect, it } from "vitest";

import cases from "./branchNames.cases.json";
import { branchName, sanitizeRef, slug, templateOk } from "./git";

describe("branch names", () => {
  it("are the ones the engine and glyphkeel start make, for every shared case", () => {
    expect(cases.length).toBeGreaterThanOrEqual(10);
    for (const c of cases) {
      expect(branchName(c.template, { key: c.key, type: c.type, title: c.title }), JSON.stringify(c)).toBe(c.branch);
    }
  });

  it("fall back to the default template when one can't be used", () => {
    expect(templateOk("{type}/{key}-{slug}")).toBe(true);
    expect(templateOk("{type}/{slug}")).toBe(false);
    expect(templateOk("{key}-{nope}")).toBe(false);
    expect(templateOk("{key")).toBe(false);
    expect(branchName(undefined, { key: "TM-1", type: "Bug", title: "Crash" })).toBe("bug/TM-1-crash");
  });

  it("keep slugs short and refs valid", () => {
    expect(slug("Über Straße: café")).toBe("uber-strasse-cafe");
    expect(sanitizeRef("/a//b/")).toBe("a/b");
    expect(sanitizeRef("x@{y")).toBe("x-y");
  });
});
