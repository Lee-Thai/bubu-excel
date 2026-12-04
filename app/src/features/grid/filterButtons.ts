// The ▾ buttons of the AutoFilter, on the first row of its range (drawn on the canvas).
import type { FilterView } from "../../shared/api/types";
import type { AxisSizes } from "./geometry";
import { cellRect, type Viewport } from "./draw";
import type { GridTheme } from "./theme";
import { vpForCell } from "./panes";

const SIZE = 16;
const INSET = 2;

/** Screen rectangle of the button in column `col`. */
export function filterButtonRect(f: FilterView, col: number, vp: Viewport, cols: AxisSizes, rows: AxisSizes) {
  const c = cellRect(f.firstRow, col, vpForCell(vp, f.firstRow, col), cols, rows);
  const s = Math.min(SIZE, c.h - INSET * 2, c.w - INSET * 2);
  return { x: c.x + c.w - s - INSET, y: c.y + (c.h - s) / 2, w: s, h: s };
}

/** Width kept free at the right of a cell for its ▾ button, so the text is not hidden
 *  under it (0 outside the filter's header row). `lastCol` is the cell's last column
 *  (a merge's right edge), where the button sits. */
export function filterReserve(f: FilterView | null, row: number, lastCol: number, w: number, h: number): number {
  if (!f || row !== f.firstRow || lastCol < f.firstCol || lastCol > f.lastCol) return 0;
  const s = Math.min(SIZE, h - INSET * 2, w - INSET * 2);
  return s > 0 ? s + INSET : 0;
}

/** Column of the button under the point, or null. */
export function filterButtonAt(f: FilterView | null, x: number, y: number, vp: Viewport, cols: AxisSizes, rows: AxisSizes) {
  if (!f || rows.size(f.firstRow) === 0) return null;
  for (let col = f.firstCol; col <= f.lastCol; col++) {
    if (cols.size(col) === 0) continue;
    const r = filterButtonRect(f, col, vp, cols, rows);
    if (x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h) return col;
  }
  return null;
}

/** Draws the buttons of the visible columns; filtered columns are filled with the accent colour. */
export function drawFilterButtons(
  ctx: CanvasRenderingContext2D,
  f: FilterView,
  vp: Viewport,
  cols: AxisSizes,
  rows: AxisSizes,
  theme: GridTheme,
  firstCol: number,
  lastCol: number,
) {
  if (rows.size(f.firstRow) === 0) return;
  for (let col = Math.max(f.firstCol, firstCol); col <= Math.min(f.lastCol, lastCol); col++) {
    if (cols.size(col) === 0) continue;
    const r = filterButtonRect(f, col, vp, cols, rows);
    const on = f.filtered.includes(col);
    ctx.fillStyle = on ? theme.accent : theme.header;
    ctx.strokeStyle = on ? theme.accent : theme.gridLine;
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.roundRect(Math.round(r.x) + 0.5, Math.round(r.y) + 0.5, r.w - 1, r.h - 1, 3);
    ctx.fill();
    ctx.stroke();
    // Small downward triangle.
    const cx = r.x + r.w / 2;
    const cy = r.y + r.h / 2;
    ctx.fillStyle = on ? theme.surface : theme.textSecondary;
    ctx.beginPath();
    ctx.moveTo(cx - 3.5, cy - 1.5);
    ctx.lineTo(cx + 3.5, cy - 1.5);
    ctx.lineTo(cx, cy + 2.5);
    ctx.closePath();
    ctx.fill();
  }
}
