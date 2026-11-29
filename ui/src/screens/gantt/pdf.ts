// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

// The Gantt chart as pages for a PDF file: the whole chart fitted on one
// page, or pages across time and down the rows, each with the table of
// tasks and the header of days repeated, on A4 or Letter paper in
// landscape. The pages are SVG drawings with real text, so the PDF the web
// view prints is vector and its text can be selected and searched.

import { type Paper } from "../../ipc/print";
import { addDays, daysBetween, type Day } from "../calendar/model";
import { chartSvg, exportSpan, type ExportInput } from "./export";
import { ROW, type Row } from "./model";
import { PX_PER_DAY } from "./scale";

export type PdfLayout = "fit" | "pages";

/** A page's printable size in millimetres, landscape, within 10 mm margins. */
export const PAGE_MM: Readonly<Record<Paper, { width: number; height: number }>> = {
  a4: { width: 297 - 20, height: 210 - 20 },
  letter: { width: 279.4 - 20, height: 215.9 - 20 },
};

/** CSS pixels per millimetre. */
const PX_PER_MM = 96 / 25.4;
/** How much the drawing shrinks on paper, so that more of it fits a page and its text stays readable (12 px type prints at about 7 pt). */
const PAPER_SCALE = 0.8;
/** The picture's header above the rows: the title, then two rows of day cells (as `chartSvg` draws them). */
const HEADER = 40 + 48;
/** Space below the rows. */
const PAD = 8;
/** The width of the table of tasks in the picture. */
const TABLE = 90 + 280 + 100 + 100 + 56;

/** One page of the PDF: its drawing, and its size in millimetres. */
export interface PdfPage {
  svg: string;
  width: number;
  height: number;
}

/** How a chart is cut into pages: the rows per page and the days per page. */
export function pageGrid(paper: Paper, zoom: ExportInput["zoom"]): { rows: number; days: number } {
  const page = PAGE_MM[paper];
  const width = (page.width * PX_PER_MM) / PAPER_SCALE;
  const height = (page.height * PX_PER_MM) / PAPER_SCALE;
  return {
    rows: Math.max(1, Math.floor((height - HEADER - PAD) / ROW)),
    days: Math.max(1, Math.floor((width - TABLE) / PX_PER_DAY[zoom])),
  };
}

/** How many pages `pages` lays a chart of `rows` rows out on. */
export function pageCount(schedule: ExportInput["schedule"], rows: number, zoom: ExportInput["zoom"], paper: Paper): number {
  const grid = pageGrid(paper, zoom);
  const span = exportSpan(schedule, zoom);
  const days = daysBetween(span.from, span.to) + 1;
  return Math.ceil(days / grid.days) * Math.max(1, Math.ceil(rows / grid.rows));
}

/**
 * The chart as PDF pages: `fit`, the whole chart on one page; `pages`,
 * across time then down the rows, each page with the table and the header
 * repeated and its number in the title (`pageTitle`).
 */
export function pdfPages(input: ExportInput, paper: Paper, layout: PdfLayout, pageTitle: (page: number, pages: number) => string): PdfPage[] {
  const page = PAGE_MM[paper];
  if (layout === "fit") {
    const { svg } = chartSvg(input);
    return [{ svg, width: page.width, height: page.height }];
  }
  const grid = pageGrid(paper, input.zoom);
  const span = exportSpan(input.schedule, input.zoom);
  const total = daysBetween(span.from, span.to) + 1;
  const windows: { from: Day; to: Day }[] = [];
  for (let at = 0; at < total; at += grid.days) {
    windows.push({ from: addDays(span.from, at), to: addDays(span.from, Math.min(total, at + grid.days) - 1) });
  }
  const chunks: Row[][] = [];
  for (let at = 0; at < Math.max(1, input.rows.length); at += grid.rows) {
    chunks.push(input.rows.slice(at, at + grid.rows));
  }
  const count = windows.length * chunks.length;
  const out: PdfPage[] = [];
  for (const rows of chunks) {
    for (const window of windows) {
      const title = pageTitle(out.length + 1, count);
      const { svg } = chartSvg({ ...input, rows, window, text: { ...input.text, title } });
      out.push({ svg, width: page.width, height: page.height });
    }
  }
  return out;
}

/** The attribute that marks the print sheet. */
const PRINT_MARK = "data-gantt-print";

/**
 * Puts the pages in place for printing: while printing, the page shows only
 * them, one per sheet of `paper` in landscape. Returns what takes them away.
 */
export function placePages(pages: readonly PdfPage[], paper: Paper): () => void {
  document.querySelectorAll(`[${PRINT_MARK}]`).forEach((old) => {
    old.remove();
  });
  const sheet = document.createElement("div");
  sheet.setAttribute(PRINT_MARK, "");
  sheet.setAttribute("aria-hidden", "true");
  for (const page of pages) {
    const section = document.createElement("section");
    section.className = "gantt-pdf-page";
    section.style.inlineSize = `${String(page.width)}mm`;
    section.style.blockSize = `${String(page.height)}mm`;
    // Parsed as SVG, so that the text stays text when it prints.
    const svg = new DOMParser().parseFromString(page.svg, "image/svg+xml").documentElement;
    svg.removeAttribute("width");
    svg.removeAttribute("height");
    svg.setAttribute("preserveAspectRatio", "xMinYMin meet");
    section.append(document.importNode(svg, true));
    sheet.append(section);
  }
  const style = document.createElement("style");
  style.setAttribute(PRINT_MARK, "");
  const size = paper === "letter" ? "letter" : "A4";
  style.textContent = `@media screen { div[${PRINT_MARK}] { display: none; } }
@media print {
  @page { size: ${size} landscape; margin: 10mm; }
  html, body { background: #fff !important; block-size: auto !important; overflow: visible !important; display: block !important; }
  body > :not([${PRINT_MARK}]) { display: none !important; }
  div[${PRINT_MARK}] { display: block; }
  div[${PRINT_MARK}] > section { break-after: page; overflow: hidden; }
  div[${PRINT_MARK}] > section:last-child { break-after: auto; }
  div[${PRINT_MARK}] svg { display: block; inline-size: 100%; block-size: 100%; }
}`;
  document.head.append(style);
  document.body.append(sheet);
  let gone = false;
  const remove = () => {
    if (!gone) {
      gone = true;
      sheet.remove();
      style.remove();
      window.removeEventListener("afterprint", remove);
    }
  };
  window.addEventListener("afterprint", remove);
  return remove;
}
