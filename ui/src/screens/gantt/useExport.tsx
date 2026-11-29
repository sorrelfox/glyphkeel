// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// The chart's exports, for a project's chart and for the timeline of
// several projects: a PNG picture, the print dialog, and a PDF file laid
// out in pages.

import { useState, type ReactNode, type RefObject } from "react";
import { useLocale } from "react-aria-components";

import { useToasts } from "../../components/Toasts";
import { errorToast } from "../../data/hooks";
import { type Schedule } from "../../generated/ops";
import { useT } from "../../i18n/I18n";
import { inApp } from "../../ipc/files";
import { savePdf, type Paper } from "../../ipc/print";
import { isoDay } from "../board/model";
import { asDate, firstDayOfWeek } from "../calendar/model";
import { chartSvg, exportSpan, lightPalette, printSvg, svgToPng, type ExportInput } from "./export";
import { groupText, headerText, noteOf, useFormats, type GanttHandle } from "./Gantt";
import { PdfDialog } from "./PdfDialog";
import { pageCount, pdfPages, placePages, type PdfLayout } from "./pdf";
import { daysOff, type Zoom } from "./scale";
import { useSaveExport } from "../safety/SaveExport";

export interface ChartExport {
  /** Saves a PNG picture of the chart, or prints it through the print dialog. */
  exportAs: (kind: "png" | "print" | "pdf") => void;
  /** The PDF dialog, while it is open. */
  dialog: ReactNode;
}

/**
 * The exports of the chart `chart` shows of `schedule`: `name` heads the
 * picture and starts the file's name (`file` makes it, from the name and
 * today's date).
 */
export function useChartExport({
  chart,
  schedule,
  zoom,
  name,
  file,
  colours = false,
}: {
  chart: RefObject<GanttHandle | null>;
  schedule: Schedule | undefined;
  zoom: Zoom;
  name: string;
  file: (extension: "png" | "pdf") => string;
  /** Bars in their project's colour. */
  colours?: boolean;
}): ChartExport {
  const t = useT();
  const { locale, direction } = useLocale();
  const toasts = useToasts();
  const fmt = useFormats(locale, schedule?.today ?? isoDay(new Date()));
  const [pdfOpen, setPdfOpen] = useState(false);
  // Pictures follow the export rules: an encrypted workspace offers to encrypt them.
  const saveFile = useSaveExport();
  const rangeFormat = new Intl.DateTimeFormat(locale, { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" });

  const input = (shown: Schedule): ExportInput => {
    const rows = chart.current?.rows() ?? [];
    const { from, to } = exportSpan(shown, zoom);
    const off = daysOff(shown.calendar, locale);
    const palette = lightPalette();
    let hues: Map<string, string> | undefined;
    if (colours) {
      // The light theme's project colours, as the bars show them.
      const probe = document.createElement("span");
      probe.setAttribute("data-theme", "light");
      probe.style.visibility = "hidden";
      document.body.append(probe);
      hues = new Map(
        (shown.projects ?? []).map((project) => {
          probe.style.color = `color-mix(in srgb, var(--hue-${project.hue}) 55%, ${palette.surface})`;
          return [project.key, getComputedStyle(probe).color];
        }),
      );
      probe.remove();
    }
    return {
      schedule: shown,
      rows,
      zoom,
      rtl: direction === "rtl",
      weekStart: firstDayOfWeek(locale),
      weekend: off.weekdays,
      holidays: new Set(off.holidays.keys()),
      hues,
      palette,
      font: getComputedStyle(document.body).fontFamily,
      text: {
        title: t("gantt-export-title", { project: name, range: rangeFormat.formatRange(asDate(from), asDate(to)) }),
        columns: { key: t("gantt-col-key"), title: t("gantt-col-title"), start: t("gantt-col-start"), due: t("gantt-col-due"), progress: t("gantt-col-progress") },
        cell: (cell, top) => headerText(cell, top, fmt, t),
        day: (day) => fmt.cell(day),
        percent: (share) => fmt.percent.format(share),
        group: (row) => groupText(t, row),
        note: (task) => noteOf(task, shown.today, t, fmt.percent) ?? undefined,
      },
    };
  };

  // A file name, without the marks that keep a placeable's direction on screen.
  const plainFile = (extension: "png" | "pdf") => file(extension).replace(/[⁨⁩]/g, "");

  const savePages = (paper: Paper, layout: PdfLayout) => {
    setPdfOpen(false);
    if (!schedule) {
      return;
    }
    const base = input(schedule);
    const pages = pdfPages(base, paper, layout, (page, count) => t("gantt-pdf-page-title", { title: base.text.title, page, count }));
    const name = plainFile("pdf");
    // In an encrypted workspace, the app asks first whether to encrypt it (only the app prints to a file).
    const asked = inApp() ? saveFile.ask(name) : Promise.resolve(undefined);
    void asked.then((encrypt) => {
      if (encrypt === null) {
        return;
      }
      const remove = placePages(pages, paper);
      // The sheet lays out before it prints.
      requestAnimationFrame(() => {
        savePdf(name, paper, encrypt)
          .then((saved) => {
            if (saved !== null) {
              remove();
            }
            if (saved === true) {
              toasts.show({ tone: "info", text: t("gantt-exported", { file: encrypt === true ? `${name}.encrypted` : name }) });
            }
          })
          .catch((error: unknown) => {
            remove();
            toasts.show(errorToast(t, error));
          });
      });
    });
  };

  const exportAs = (kind: "png" | "print" | "pdf") => {
    if (!schedule) {
      return;
    }
    if (kind === "pdf") {
      setPdfOpen(true);
      return;
    }
    const { svg, width, height } = chartSvg(input(schedule));
    if (kind === "print") {
      printSvg(svg);
      return;
    }
    const name = plainFile("png");
    svgToPng(svg, width, height)
      .then((bytes) => saveFile.save(name, bytes, "image/png"))
      .then((saved) => {
        if (saved) {
          toasts.show({ tone: "info", text: t("gantt-exported", { file: name }) });
        }
      })
      .catch((error: unknown) => {
        toasts.show(error instanceof Error && (error.message === "canvas" || error.message === "png") ? { tone: "error", text: t("gantt-export-failed") } : errorToast(t, error));
      });
  };

  const pdfDialog =
    pdfOpen && schedule ? (
      <PdfDialog
        pages={(paper, layout) => (layout === "fit" ? 1 : pageCount(schedule, chart.current?.rows().length ?? 0, zoom, paper))}
        onSave={savePages}
        onClose={() => {
          setPdfOpen(false);
        }}
      />
    ) : null;
  const dialog = (
    <>
      {pdfDialog}
      {saveFile.dialog}
    </>
  );
  return { exportAs, dialog };
}
