// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { describe, expect, it, vi } from "vitest";

import { type GitScan } from "../generated/ops";
import { FOCUS_SCAN_EVERY_MS, focusScanner } from "./gitScan";

const missing: GitScan = {
  items: [{ id: "r1", project: "TM", name: "app", path: "/src/app", new_commits: 0, commits: 3, error: "Git could not be started: not found" }],
  new_commits: 0,
  git_missing: true,
};

describe("the scan when the window comes to the front", () => {
  it("without git, says so once and doesn't try again", async () => {
    let clock = 0;
    const scan = vi.fn(() => Promise.resolve(missing));
    const onGitMissing = vi.fn();
    const onNewCommits = vi.fn();
    const focus = focusScanner({ scan, onGitMissing, onNewCommits, now: () => clock });
    for (let i = 0; i < 5; i++) {
      await focus();
      clock += FOCUS_SCAN_EVERY_MS;
    }
    expect(scan).toHaveBeenCalledTimes(1);
    expect(onGitMissing).toHaveBeenCalledTimes(1);
    expect(onNewCommits).not.toHaveBeenCalled();
  });

  it("with git, scans at most every few minutes and refreshes on new commits", async () => {
    let clock = 0;
    const scan = vi.fn(() => Promise.resolve({ items: [], new_commits: 2 } satisfies GitScan));
    const onGitMissing = vi.fn();
    const onNewCommits = vi.fn();
    const focus = focusScanner({ scan, onGitMissing, onNewCommits, now: () => clock });
    await focus();
    clock += FOCUS_SCAN_EVERY_MS - 1;
    await focus();
    clock += 1;
    await focus();
    expect(scan).toHaveBeenCalledTimes(2);
    expect(onNewCommits).toHaveBeenCalledTimes(2);
    expect(onGitMissing).not.toHaveBeenCalled();
  });

  it("stays quiet when a scan fails, and tries again later", async () => {
    let clock = 0;
    const scan = vi.fn(() => Promise.reject(new Error("locked")));
    const onGitMissing = vi.fn();
    const focus = focusScanner({ scan, onGitMissing, onNewCommits: vi.fn(), now: () => clock });
    await focus();
    clock += FOCUS_SCAN_EVERY_MS;
    await focus();
    expect(scan).toHaveBeenCalledTimes(2);
    expect(onGitMissing).not.toHaveBeenCalled();
  });
});
