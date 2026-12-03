// Fitting column widths and row heights to their content (double-click on a header
// edge), and growing rows when wrapped text needs more lines, like Excel.
import { MAX_COLS, MAX_ROWS } from "../../shared/address";
import { backend } from "../../shared/api/backend";
import { useWorkbook } from "../../shared/state/workbook";
import type { CachedCell } from "./cellCache";
import { cellFont, TEXT_PAD } from "./cells";
import type { GridController } from "./controller";
import { excelWidth, EXCEL_PAD, lineHeight, ptToPx, wrapLines } from "./textFit";
import { readTheme } from "./theme";

/** Most rows fitted by one double-click on a row edge (every row is measured, empty or not). */
const MAX_FORCED_ROWS = 100_000;

let measureCtx: CanvasRenderingContext2D | null = null;
function measurer(): CanvasRenderingContext2D {
  measureCtx ??= document.createElement("canvas").getContext("2d")!;
  return measureCtx;
}

async function cellsOf(sheet: number, range: { firstRow: number; lastRow: number; firstCol: number; lastCol: number }) {
  const data = await backend.getRange(sheet, range);
  return data.cells.filter((c) => c.kind !== "empty").map((c) => ({ ...c, s: data.styles[c.style] }) as CachedCell);
}

/** Width a cell's content needs, in pixels. */
function contentWidth(cell: CachedCell): number {
  const ctx = measurer();
  const { font, px } = cellFont(cell, readTheme());
  ctx.font = font;
  const text = cell.text.replace(/\u0001/g, " ");
  const longest = cell.s.wrap ? Math.max(...text.split("\n").map((l) => ctx.measureText(l).width)) : ctx.measureText(text).width;
  const own = Math.ceil(longest) + TEXT_PAD * 2 + 1;
  // Numbers must also fit Excel's own measure, or Excel would show ####.
  return cell.kind === "number" ? Math.max(own, excelWidth(text, px) + EXCEL_PAD + 1) : own;
}

/** Height a cell's content needs in a column `width` px wide. */
function contentHeight(cell: CachedCell, width: number): number {
  const ctx = measurer();
  const { font, px } = cellFont(cell, readTheme());
  ctx.font = font;
  const lh = lineHeight(px);
  if (!cell.s.wrap || cell.kind !== "text") return lh;
  return wrapLines(cell.text, width - TEXT_PAD * 2, (s) => ctx.measureText(s).width).length * lh;
}

/** Double-click on a column edge: fit the columns to their longest content. */
export async function autoFitColumns(ctl: GridController, first: number, last: number) {
  const st = useWorkbook.getState();
  const sheet = st.sheet;
  try {
    for (let col = first; col <= last; col++) {
      const cells = await cellsOf(sheet, { firstRow: 1, lastRow: MAX_ROWS, firstCol: col, lastCol: col });
      // Merged cells do not count, as in Excel.
      const widths = cells.filter((c) => !ctl.merged.at(c.row, c.col)).map(contentWidth);
      const px = widths.length ? Math.max(...widths) : ctl.cols.defaultSize;
      ctl.cols.set(col, px);
      await backend.setColWidth(sheet, col, col, px);
    }
    useWorkbook.setState({ dirty: true });
    ctl.updateSpacer();
    ctl.requestDraw();
  } catch (e) {
    st.reportError(e);
  }
}

/** Height of one row's cells (at least one line of the default font). */
function rowHeight(ctl: GridController, cells: CachedCell[]): number {
  let h = lineHeight(ptToPx(11));
  for (const c of cells) {
    const m = ctl.merged.at(c.row, c.col);
    if (m && m.firstRow !== m.lastRow) continue;
    const width = m ? ctl.cols.end(m.lastCol) - ctl.cols.start(m.firstCol) : ctl.cols.size(c.col);
    h = Math.max(h, contentHeight(c, width));
  }
  return h;
}

/** Double-click on a row edge: fit the rows to their content (they keep fitting afterwards). */
export async function autoFitRows(ctl: GridController, first: number, last: number) {
  await fitRows(ctl, first, Math.min(last, first + MAX_FORCED_ROWS - 1), true);
}

/**
 * After an edit or formatting change: rows grow to fit wrapped text. Rows the user (or the
 * file) sized are left alone unless `sizedToo` is set, which turning wrap on does so the
 * wrapped text shows at once instead of being cut off.
 */
export async function refitRows(ctl: GridController, first: number, last: number, sizedToo = false) {
  await fitRows(ctl, first, last, false, sizedToo);
}

async function fitRows(ctl: GridController, first: number, last: number, force: boolean, sizedToo = false) {
  const st = useWorkbook.getState();
  const sheet = st.sheet;
  try {
    // One read for the whole block: only cells with content come back, so rows not loaded
    // on screen yet (or far below) are fitted too, and empty rows cost nothing.
    const byRow = new Map<number, CachedCell[]>();
    for (const c of await cellsOf(sheet, { firstRow: first, lastRow: last, firstCol: 1, lastCol: MAX_COLS })) {
      const list = byRow.get(c.row);
      if (list) list.push(c);
      else byRow.set(c.row, [c]);
    }
    const rows = force ? Array.from({ length: last - first + 1 }, (_, i) => first + i) : [...byRow.keys()].sort((a, b) => a - b);
    const changed: [number, number][] = [];
    for (const row of rows) {
      if (!force && ((!sizedToo && ctl.customRows.has(row)) || ctl.rows.size(row) === 0)) continue;
      const px = rowHeight(ctl, byRow.get(row) ?? []);
      // Only grow automatically: the grid font differs from Excel's, so shrinking could undo Excel's own fit.
      if (!force && px <= ctl.rows.size(row)) continue;
      if (force && px === ctl.rows.size(row) && !ctl.customRows.has(row)) continue;
      ctl.rows.set(row, px);
      ctl.customRows.delete(row);
      changed.push([row, px]);
    }
    if (!changed.length) return;
    // Save runs of neighbouring rows with the same height in one call.
    for (let i = 0; i < changed.length; ) {
      let j = i;
      while (j + 1 < changed.length && changed[j + 1][0] === changed[j][0] + 1 && changed[j + 1][1] === changed[i][1]) j++;
      await backend.setRowHeight(sheet, changed[i][0], changed[j][0], changed[i][1], false);
      i = j + 1;
    }
    useWorkbook.setState({ dirty: true });
    ctl.updateSpacer();
    ctl.requestDraw();
  } catch (e) {
    st.reportError(e);
  }
}
