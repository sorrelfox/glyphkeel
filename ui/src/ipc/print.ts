// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// Saving the page's print sheet as a PDF file. In the app on Linux, Rust
// shows the system's save dialog and the web view prints the sheet to the
// file, without a print dialog. Elsewhere (other systems, a plain browser)
// the system's print dialog opens, which saves PDF files too.

import { invoke } from "@tauri-apps/api/core";

import { OpFailure, toCallError } from "../data/transport";
import { inApp } from "./files";

export type Paper = "a4" | "letter";

/**
 * Prints the page as it prints now to a PDF file named `name` to begin
 * with, encrypted or not as `encrypt` says (left out: as the workspace):
 * true once saved, false when the person cancelled, null when the print
 * dialog has to do it (`window.print()` is called then).
 */
export async function savePdf(name: string, paper: Paper, encrypt?: boolean): Promise<boolean | null> {
  if (inApp()) {
    try {
      const saved = await invoke<boolean | null>("save_pdf", { name, paper, ...(encrypt === undefined ? {} : { encrypt }) });
      if (saved !== null) {
        return saved;
      }
    } catch (error: unknown) {
      throw new OpFailure("save_pdf", toCallError(error));
    }
  }
  window.print();
  return null;
}
