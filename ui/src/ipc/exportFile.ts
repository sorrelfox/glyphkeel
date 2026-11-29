// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// Saving an export the page made. In the app, Rust shows the system's save
// dialog and writes the file; the page never names a path. In a plain
// browser (the development bridge, the sample data) the browser downloads it.

import { invoke } from "@tauri-apps/api/core";

import { OpFailure, toCallError } from "../data/transport";
import { inApp } from "./files";

/** Bytes as base64 text, the way they cross to Rust. */
function base64(bytes: Uint8Array): string {
  let text = "";
  const CHUNK = 0x8000;
  for (let at = 0; at < bytes.length; at += CHUNK) {
    text += String.fromCharCode(...bytes.subarray(at, at + CHUNK));
  }
  return btoa(text);
}

/** Thrown when an encrypted export is asked for outside the app, which alone can seal one. */
export class SealNeedsApp extends Error {
  constructor() {
    super("seal-needs-app");
  }
}

/**
 * Saves `contents` (text, or the bytes of a picture) as a file starting
 * with the name `name`; whether it was saved. `encrypt` is the person's
 * choice in an encrypted workspace (absent: the app's default, encrypted
 * when the workspace is). Only the app can encrypt: a browser refuses an
 * encrypted export rather than download it in plain text.
 */
export async function saveExport(name: string, contents: string | Uint8Array, type: string, encrypt?: boolean): Promise<boolean> {
  if (inApp()) {
    const sealed = encrypt === undefined ? {} : { encrypt };
    try {
      return await invoke<boolean>("save_export", typeof contents === "string" ? { name, contents, ...sealed } : { name, contents: base64(contents), base64: true, ...sealed });
    } catch (error: unknown) {
      throw new OpFailure("save_export", toCallError(error));
    }
  }
  if (encrypt === true) {
    throw new SealNeedsApp();
  }
  const url = URL.createObjectURL(new Blob([typeof contents === "string" ? contents : new Uint8Array(contents)], { type }));
  try {
    const link = document.createElement("a");
    link.href = url;
    link.download = name;
    link.hidden = true;
    document.body.append(link);
    link.click();
    link.remove();
  } finally {
    // The download has its own copy once it starts.
    setTimeout(() => {
      URL.revokeObjectURL(url);
    }, 1000);
  }
  return true;
}
