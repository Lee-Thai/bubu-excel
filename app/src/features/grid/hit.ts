// Works out where the mouse is on the grid (cell, header, edge for resizing).
import type { AxisSizes } from "./geometry";
import type { Viewport } from "./draw";
import { COL_HEADER_H, ROW_HEADER_W } from "./theme";
import { vpAtPoint } from "./panes";

export type Hit =
  | { area: "corner" }
  | { area: "col-header"; col: number; resizeCol: number | null }
  | { area: "row-header"; row: number; resizeRow: number | null }
  | { area: "cell"; row: number; col: number };

const EDGE = 4;

export function hitTest(x: number, y: number, full: Viewport, cols: AxisSizes, rows: AxisSizes): Hit {
  // With frozen panes, the point's pane decides how far it is scrolled.
  const vp = vpAtPoint(full, x, y, cols, rows);
  const col = cols.indexAt(x - ROW_HEADER_W + vp.scrollX);
  const row = rows.indexAt(y - COL_HEADER_H + vp.scrollY);
  if (x < ROW_HEADER_W && y < COL_HEADER_H) return { area: "corner" };
  if (y < COL_HEADER_H) {
    const lx = x - ROW_HEADER_W + vp.scrollX;
    // Near the right edge of this column, or the right edge of the column to its left.
    let resizeCol: number | null = null;
    if (Math.abs(cols.end(col) - lx) <= EDGE) resizeCol = col;
    else if (col > 1 && Math.abs(cols.start(col) - lx) <= EDGE) resizeCol = col - 1;
    return { area: "col-header", col, resizeCol };
  }
  if (x < ROW_HEADER_W) {
    const ly = y - COL_HEADER_H + vp.scrollY;
    let resizeRow: number | null = null;
    if (Math.abs(rows.end(row) - ly) <= EDGE) resizeRow = row;
    else if (row > 1 && Math.abs(rows.start(row) - ly) <= EDGE) resizeRow = row - 1;
    return { area: "row-header", row, resizeRow };
  }
  return { area: "cell", row, col };
}
