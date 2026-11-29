// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// Saving the Gantt chart as a PDF file: the paper (A4 or Letter, in
// landscape) and whether the chart fits one page or runs over pages across
// time, with the table of tasks repeated on each. The pages print in the
// light theme, as vector drawings with their text as text.

import { useState } from "react";
import { Button, useLocale } from "react-aria-components";

import { Dialog } from "../../components/Dialog";
import { Segmented } from "../../components/Segmented";
import { useT } from "../../i18n/I18n";
import { type Paper } from "../../ipc/print";
import { type PdfLayout } from "./pdf";
import styles from "./Gantt.module.css";

/** Regions that print on Letter paper by default. */
const LETTER_REGIONS = new Set(["US", "CA", "MX", "PH", "CL", "CO", "VE", "GT", "PR"]);

/** The paper the person's region prints on by default. */
export function defaultPaper(locale: string): Paper {
  try {
    const region = new Intl.Locale(locale).maximize().region;
    return region !== undefined && LETTER_REGIONS.has(region) ? "letter" : "a4";
  } catch {
    return "a4";
  }
}

/** The PDF export's choices; `pages(paper, layout)` says how many pages they make. */
export function PdfDialog({ pages, onSave, onClose }: { pages: (paper: Paper, layout: PdfLayout) => number; onSave: (paper: Paper, layout: PdfLayout) => void; onClose: () => void }) {
  const t = useT();
  const { locale } = useLocale();
  const [paper, setPaper] = useState<Paper>(() => defaultPaper(locale));
  const [layout, setLayout] = useState<PdfLayout>("pages");
  const count = pages(paper, layout);
  return (
    <Dialog
      title={t("gantt-pdf-title")}
      isOpen
      onOpenChange={(open) => {
        if (!open) {
          onClose();
        }
      }}
      footer={
        <>
          <Button className="btn" onPress={onClose}>
            {t("dialog-cancel")}
          </Button>
          <Button
            className="btn primary"
            onPress={() => {
              onSave(paper, layout);
            }}
          >
            {t("gantt-pdf-save")}
          </Button>
        </>
      }
    >
      <div className={styles.baselineForm} data-pdf-dialog="">
        <Segmented
          label={t("gantt-pdf-paper")}
          segments={[
            { id: "a4", label: t("gantt-pdf-paper-a4") },
            { id: "letter", label: t("gantt-pdf-paper-letter") },
          ]}
          value={paper}
          onChange={setPaper}
        />
        <Segmented
          label={t("gantt-pdf-layout")}
          segments={[
            { id: "pages", label: t("gantt-pdf-layout-pages") },
            { id: "fit", label: t("gantt-pdf-layout-fit") },
          ]}
          value={layout}
          onChange={setLayout}
        />
        <p role="status" data-testid="pdf-pages">
          {t("gantt-pdf-pages", { count })}
        </p>
        <p className="muted">{t("gantt-pdf-about")}</p>
      </div>
    </Dialog>
  );
}
