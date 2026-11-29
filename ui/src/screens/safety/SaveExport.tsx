// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

import { useRef, useState, type ReactNode } from "react";
import { Button } from "react-aria-components";

import { classes } from "../../classes";
import { Dialog } from "../../components/Dialog";
import { useToasts } from "../../components/Toasts";
import { useT } from "../../i18n/I18n";
import { saveExport, SealNeedsApp } from "../../ipc/exportFile";
import { inApp } from "../../ipc/files";
import { useLock } from "../../ipc/lock";
import styles from "./Safety.module.css";

/** Saves an export the window made; whether it was saved. */
export type SaveExport = (name: string, contents: string | Uint8Array, type: string) => Promise<boolean>;

interface Asking {
  name: string;
  answer: (encrypt: boolean | null) => void;
}

/**
 * Saving the exports the window makes itself (a list's tasks as CSV or
 * JSON, a report as CSV, the Gantt chart as a picture) by the rule of the
 * archive export: in an encrypted workspace a dialog first offers "Encrypt
 * this export", on by default; a plain workspace saves at once, as before.
 * Render `dialog` where the hook is used. `ask` asks the question alone,
 * for an export saved another way (a PDF the web view prints): the choice,
 * null when cancelled, undefined in a plain workspace (nothing to ask).
 */
export function useSaveExport(): { save: SaveExport; ask: (name: string) => Promise<boolean | null | undefined>; dialog: ReactNode } {
  const t = useT();
  const toasts = useToasts();
  const encrypted = useLock().data?.encryption?.encrypted === true;
  const [asking, setAsking] = useState<Asking | null>(null);
  const [plain, setPlain] = useState(false);
  const pending = useRef<Asking | null>(null);

  const answer = (encrypt: boolean | null) => {
    const now = pending.current;
    pending.current = null;
    setAsking(null);
    now?.answer(encrypt);
  };
  const ask = async (name: string): Promise<boolean | null | undefined> => {
    if (!encrypted) {
      return undefined;
    }
    // One question at a time: a new one cancels the one still open.
    pending.current?.answer(null);
    return new Promise<boolean | null>((resolve) => {
      const next = { name, answer: resolve };
      pending.current = next;
      setPlain(false);
      setAsking(next);
    });
  };
  const save: SaveExport = async (name, contents, type) => {
    if (!encrypted) {
      return saveExport(name, contents, type);
    }
    const encrypt = await ask(name);
    if (encrypt === null) {
      return false;
    }
    try {
      return await saveExport(name, contents, type, encrypt);
    } catch (error: unknown) {
      if (error instanceof SealNeedsApp) {
        toasts.show({ tone: "error", text: t("export-file-encrypt-browser") });
        return false;
      }
      throw error;
    }
  };
  const encrypt = !plain;
  const dialog = (
    <Dialog
      title={t("export-file-title")}
      isOpen={asking !== null}
      onOpenChange={(open) => {
        if (!open) {
          answer(null);
        }
      }}
      footer={
        <>
          <Button
            className="btn"
            onPress={() => {
              answer(null);
            }}
          >
            {t("dialog-cancel")}
          </Button>
          <Button
            className="btn primary"
            onPress={() => {
              answer(encrypt);
            }}
          >
            {t(inApp() ? "transfer-export-choose" : "export-file-download")}
          </Button>
        </>
      }
    >
      <div className={styles.form} data-testid="save-export">
        {/* An encrypted export's name says so: the app adds the same ending. */}
        <p className={classes("selectable", styles.path)} data-testid="save-export-name">
          {asking === null ? "" : encrypt ? `${asking.name}.encrypted` : asking.name}
        </p>
        <label className={styles.check}>
          <input
            type="checkbox"
            className="check"
            checked={encrypt}
            onChange={(event) => {
              setPlain(!event.target.checked);
            }}
          />
          <span>{t("transfer-encrypt")}</span>
        </label>
        <p className={classes("faint", styles.small)} role={encrypt ? undefined : "note"}>
          {t(encrypt ? "export-file-encrypt-about" : "export-file-plain-about")}
        </p>
      </div>
    </Dialog>
  );
  return { save, ask, dialog };
}
