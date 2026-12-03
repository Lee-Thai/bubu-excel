// Frozen panes. With rows/columns frozen the grid is drawn as up to four panes:
// the frozen corner (never scrolls), the frozen rows (scroll sideways only), the
// frozen columns (scroll up/down only) and the rest. Each pane gets its own viewport
// whose scroll is 0 on the frozen axes, so the drawing code itself knows nothing about freezing.
import type { Viewport, VisibleRange } from "./draw";
import type { AxisSizes } from "./geometry";
import { COL_HEADER_H, ROW_HEADER_W } from "./theme";

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Pane {
  /** Screen area of the pane's cells (headers excluded). */
  clip: Rect;
  vp: Viewport;
  v: VisibleRange;
}

/** Width of the frozen columns and height of the frozen rows, in pixels. */
export function frozenPx(vp: Viewport, cols: AxisSizes, rows: AxisSizes) {
  return {
    w: vp.freezeCols > 0 ? cols.start(vp.freezeCols + 1) : 0,
    h: vp.freezeRows > 0 ? rows.start(vp.freezeRows + 1) : 0,
  };
}

interface Band {
  from: number;
  to: number;
  first: number;
  last: number;
  scrolls: boolean;
}

function bands(frozen: number, frozenPxSize: number, header: number, size: number, scroll: number, axis: AxisSizes): Band[] {
  const out: Band[] = [];
  if (frozen > 0) out.push({ from: header, to: header + frozenPxSize, first: 1, last: frozen, scrolls: false });
  out.push({
    from: header + frozenPxSize,
    to: size,
    first: Math.max(frozen + 1, axis.indexAt(scroll + frozenPxSize)),
    last: axis.indexAt(scroll + Math.max(0, size - header)),
    scrolls: true,
  });
  return out;
}

/** The panes to draw, frozen ones first. */
export function panes(vp: Viewport, cols: AxisSizes, rows: AxisSizes): Pane[] {
  const f = frozenPx(vp, cols, rows);
  const out: Pane[] = [];
  for (const r of bands(vp.freezeRows, f.h, COL_HEADER_H, vp.height, vp.scrollY, rows)) {
    for (const c of bands(vp.freezeCols, f.w, ROW_HEADER_W, vp.width, vp.scrollX, cols)) {
      out.push({
        clip: { x: c.from, y: r.from, w: Math.max(0, c.to - c.from), h: Math.max(0, r.to - r.from) },
        vp: { ...vp, scrollX: c.scrolls ? vp.scrollX : 0, scrollY: r.scrolls ? vp.scrollY : 0 },
        v: { firstRow: r.first, lastRow: r.last, firstCol: c.first, lastCol: c.last },
      });
    }
  }
  return out;
}

/** Viewport of the pane holding screen point (x, y), for hit testing. */
export function vpAtPoint(vp: Viewport, x: number, y: number, cols: AxisSizes, rows: AxisSizes): Viewport {
  const f = frozenPx(vp, cols, rows);
  return {
    ...vp,
    scrollX: vp.freezeCols > 0 && x < ROW_HEADER_W + f.w ? 0 : vp.scrollX,
    scrollY: vp.freezeRows > 0 && y < COL_HEADER_H + f.h ? 0 : vp.scrollY,
  };
}

/** Viewport of the pane holding a cell, for placing the cell editor. */
export function vpForCell(vp: Viewport, row: number, col: number): Viewport {
  return {
    ...vp,
    scrollX: col <= vp.freezeCols ? 0 : vp.scrollX,
    scrollY: row <= vp.freezeRows ? 0 : vp.scrollY,
  };
}

/** Cells to load for drawing: the scrolled area plus the frozen rows/columns, which stay
 *  on screen however far the sheet is scrolled. */
export function rangeToLoad(v: VisibleRange, vp: Viewport): VisibleRange {
  return {
    firstRow: vp.freezeRows > 0 ? 1 : v.firstRow,
    lastRow: Math.max(v.lastRow, vp.freezeRows),
    firstCol: vp.freezeCols > 0 ? 1 : v.firstCol,
    lastCol: Math.max(v.lastCol, vp.freezeCols),
  };
}
