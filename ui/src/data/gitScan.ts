// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";

import { useCall } from "./hooks";
import { opPrefix } from "./queries";

/** How long the app waits between scans when it comes to the front. */
export const FOCUS_SCAN_EVERY_MS = 5 * 60 * 1000;

/** Whether a scan is due at `now` after the last one at `last`. */
export function scanDue(last: number | null, now: number): boolean {
  return last === null || now - last >= FOCUS_SCAN_EVERY_MS;
}

/**
 * Reads new commits of the linked repositories when the window comes to
 * the front, at most every few minutes: git runs on this computer, and
 * nothing is fetched. Failures stay quiet here; the repository's setting
 * shows the last scan's error.
 */
export function useScanOnFocus(): void {
  const call = useCall();
  const client = useQueryClient();
  useEffect(() => {
    let last: number | null = null;
    let running = false;
    const scan = () => {
      const now = Date.now();
      if (running || !scanDue(last, now)) {
        return;
      }
      last = now;
      running = true;
      call("git.scan", {})
        .then(async (result) => {
          if (result.new_commits > 0) {
            await Promise.all((["git.commits", "git.get", "task.search"] as const).map((op) => client.invalidateQueries({ queryKey: opPrefix(op) })));
          }
        })
        .catch(() => undefined)
        .finally(() => {
          running = false;
        });
    };
    window.addEventListener("focus", scan);
    return () => {
      window.removeEventListener("focus", scan);
    };
  }, [call, client]);
}
