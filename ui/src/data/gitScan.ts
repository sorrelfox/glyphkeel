// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef } from "react";

import { useToasts } from "../components/Toasts";
import { type GitScan } from "../generated/ops";
import { useT } from "../i18n/I18n";
import { useCall } from "./hooks";
import { opPrefix } from "./queries";

/** How long the app waits between scans when it comes to the front. */
export const FOCUS_SCAN_EVERY_MS = 5 * 60 * 1000;

/** Whether a scan is due at `now` after the last one at `last`. */
export function scanDue(last: number | null, now: number): boolean {
  return last === null || now - last >= FOCUS_SCAN_EVERY_MS;
}

/** What a focus scanner needs from the app. */
export interface FocusScanHooks {
  scan: () => Promise<GitScan>;
  /** A scan added commits. */
  onNewCommits: () => unknown;
  /** Git could not be started; called once. */
  onGitMissing: () => void;
  now?: () => number;
}

/**
 * Runs a scan when it is due. Without git, it says so once and stops: the
 * window coming to the front doesn't try again until the app starts again.
 * **Scan now** in a project's settings still does, and shows the error.
 */
export function focusScanner({ scan, onNewCommits, onGitMissing, now = Date.now }: FocusScanHooks): () => Promise<void> {
  let last: number | null = null;
  let running = false;
  let stopped = false;
  return async () => {
    const at = now();
    if (stopped || running || !scanDue(last, at)) {
      return;
    }
    last = at;
    running = true;
    try {
      const result = await scan();
      if (result.git_missing === true) {
        stopped = true;
        onGitMissing();
      } else if (result.new_commits > 0) {
        await onNewCommits();
      }
    } catch {
      // Failures stay quiet here; the repository's setting shows the last
      // scan's error.
    } finally {
      running = false;
    }
  };
}

/**
 * Reads new commits of the linked repositories when the window comes to
 * the front, at most every few minutes: git runs on this computer, and
 * nothing is fetched.
 */
export function useScanOnFocus(): void {
  const call = useCall();
  const client = useQueryClient();
  const toasts = useToasts();
  const t = useT();
  // The translation changes with the language; the scanner stays.
  const latest = useRef({ toasts, t });
  useEffect(() => {
    latest.current = { toasts, t };
  });
  useEffect(() => {
    const scan = focusScanner({
      scan: () => call("git.scan", {}),
      onNewCommits: () => Promise.all((["git.commits", "git.get", "task.search"] as const).map((op) => client.invalidateQueries({ queryKey: opPrefix(op) }))),
      onGitMissing: () => {
        const { toasts, t } = latest.current;
        toasts.show({ tone: "info", text: t("git-missing-toast"), detail: t("git-missing-toast-detail") });
        void client.invalidateQueries({ queryKey: opPrefix("git.get") });
      },
    });
    const onFocus = () => {
      void scan();
    };
    window.addEventListener("focus", onFocus);
    return () => {
      window.removeEventListener("focus", onFocus);
    };
  }, [call, client]);
}
