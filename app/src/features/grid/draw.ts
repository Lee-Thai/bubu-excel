// Draws the grid on the canvas: only the visible part.
import { columnLetters } from "../../shared/address";
import { selectionRange, type Pos, type Selection } from "../../shared/state/selection";
import type { RangeArg } from "../../shared/api/types";
import type { CellCache } from "./cellCache";
import { drawCellLayer } from "./cells";
import type { MergedCells } from "./merged";
import type { AxisSizes } from "./geometry";
import { CELL_PAD, COL_HEADER_H, ROW_HEADER_W, type GridTheme } from "./theme";

export interface Viewport {
  width: number;
  height: number;
  scrollX: number;
  scrollY: number;
}

export interface DrawInput {
  ctx: CanvasRenderingContext2D;
  vp: Viewport;
  cols: AxisSizes;
  rows: AxisSizes;
  cache: CellCache;
  merged: MergedCells;
  sel: Selection;
  editing: Pos | null;
  theme: GridTheme;
}

export interface VisibleRange {
  firstRow: number;
  lastRow: number;
  firstCol: number;
  lastCol: number;
}

export function visibleRange(vp: Viewport, cols: AxisSizes, rows: AxisSizes): VisibleRange {
  return {
    firstRow: rows.indexAt(vp.scrollY),
    lastRow: rows.indexAt(vp.scrollY + Math.max(0, vp.height - COL_HEADER_H)),
    firstCol: cols.indexAt(vp.scrollX),
    lastCol: cols.indexAt(vp.scrollX + Math.max(0, vp.width - ROW_HEADER_W)),
  };
}

/** Screen rectangle of a cell (from the canvas's top-left corner). */
export function cellRect(row: number, col: number, vp: Viewport, cols: AxisSizes, rows: AxisSizes) {
  return {
    x: ROW_HEADER_W + cols.start(col) - vp.scrollX,
    y: COL_HEADER_H + rows.start(row) - vp.scrollY,
    w: cols.size(col),
    h: rows.size(row),
  };
}

function font(theme: GridTheme, weight: number) {
  return `${weight} ${theme.fontSize} ${theme.fontFamily}`;
}

/** Screen rectangle of a range. */
export function rangeRect(r: RangeArg, vp: Viewport, cols: AxisSizes, rows: AxisSizes) {
  const a = cellRect(r.firstRow, r.firstCol, vp, cols, rows);
  const b = cellRect(r.lastRow, r.lastCol, vp, cols, rows);
  return { x: a.x, y: a.y, w: b.x + b.w - a.x, h: b.y + b.h - a.y };
}

/** Selection tint over the cells (multiplied, so fills and text show through); the active cell stays clear. */
function drawSelection(d: DrawInput) {
  const { ctx, vp, cols, rows, sel, theme, merged } = d;
  const range = selectionRange(sel);
  const multi = range.firstRow !== range.lastRow || range.firstCol !== range.lastCol;
  const active = merged.at(sel.active.row, sel.active.col) ?? {
    firstRow: sel.active.row,
    lastRow: sel.active.row,
    firstCol: sel.active.col,
    lastCol: sel.active.col,
  };
  const act = rangeRect(active, vp, cols, rows);
  const shown = sel.mode === "cells" ? merged.expand(range) : range;
  const sameAsActive =
    shown.firstRow === active.firstRow &&
    shown.lastRow === active.lastRow &&
    shown.firstCol === active.firstCol &&
    shown.lastCol === active.lastCol;
  if (multi && !sameAsActive) {
    const v = visibleRange(vp, cols, rows);
    const clipped = {
      firstRow: Math.max(shown.firstRow, v.firstRow),
      lastRow: Math.min(shown.lastRow, v.lastRow),
      firstCol: Math.max(shown.firstCol, v.firstCol),
      lastCol: Math.min(shown.lastCol, v.lastCol),
    };
    if (clipped.firstRow <= clipped.lastRow && clipped.firstCol <= clipped.lastCol) {
      const a = rangeRect(clipped, vp, cols, rows);
      ctx.save();
      ctx.globalCompositeOperation = "multiply";
      ctx.fillStyle = theme.selection;
      ctx.beginPath();
      ctx.rect(a.x, a.y, a.w, a.h);
      // Whole rows/columns: fill the whole band (artboard RowSelect); cell ranges: the active cell stays clear.
      if (sel.mode === "cells") ctx.rect(act.x + act.w, act.y, -act.w, act.h);
      ctx.fill("evenodd");
      ctx.restore();
    }
  }

  // Blue frame: around the band for whole rows/columns, a 2px border for the active cell.
  ctx.strokeStyle = theme.accent;
  ctx.lineWidth = 2;
  if (sel.mode !== "cells") {
    const a = rangeRect(range, vp, cols, rows);
    ctx.strokeRect(a.x + 1, a.y + 1, a.w - 2, a.h - 2);
  } else if (!d.editing) {
    ctx.strokeRect(act.x + 1, act.y + 1, act.w - 2, act.h - 2);
  }
}

type HeaderState = "none" | "partial" | "full";

function headerState(sel: Selection, axis: "row" | "col", i: number): HeaderState {
  const r = selectionRange(sel);
  const inside = axis === "row" ? i >= r.firstRow && i <= r.lastRow : i >= r.firstCol && i <= r.lastCol;
  if (!inside) return "none";
  const full = sel.mode === "all" || (axis === "row" ? sel.mode === "rows" : sel.mode === "cols");
  return full ? "full" : "partial";
}

function drawHeaderCell(d: DrawInput, x: number, y: number, w: number, h: number, label: string, st: HeaderState) {
  const { ctx, theme } = d;
  ctx.fillStyle = st === "full" ? theme.accent : st === "partial" ? theme.headerSelected : theme.header;
  ctx.fillRect(x, y, w, h);
  ctx.strokeStyle = theme.gridLine;
  ctx.lineWidth = 1;
  ctx.strokeRect(Math.round(x) - 0.5, Math.round(y) - 0.5, Math.round(w), Math.round(h));
  ctx.fillStyle = st === "full" ? theme.surface : theme.textSecondary;
  ctx.font = font(theme, st === "full" ? 700 : st === "partial" ? 600 : 500);
  ctx.textAlign = "left";
  ctx.textBaseline = "middle";
  // Long row numbers (up to 1048576) get less padding to fit the row header.
  const pad = Math.max(2, Math.min(CELL_PAD, (w - ctx.measureText(label).width) / 2));
  ctx.fillText(label, x + pad, y + h / 2);
}

function drawHeaders(d: DrawInput, v: VisibleRange) {
  const { ctx, vp, cols, rows, sel } = d;
  for (let c = v.firstCol; c <= v.lastCol; c++) {
    if (cols.size(c) === 0) continue;
    const x = ROW_HEADER_W + cols.start(c) - vp.scrollX;
    drawHeaderCell(d, x, 0, cols.size(c), COL_HEADER_H, columnLetters(c), headerState(sel, "col", c));
  }
  for (let r = v.firstRow; r <= v.lastRow; r++) {
    if (rows.size(r) === 0) continue;
    const y = COL_HEADER_H + rows.start(r) - vp.scrollY;
    drawHeaderCell(d, 0, y, ROW_HEADER_W, rows.size(r), String(r), headerState(sel, "row", r));
  }
  drawHeaderCell(d, 0, 0, ROW_HEADER_W, COL_HEADER_H, "", sel.mode === "all" ? "full" : "none");
  ctx.lineWidth = 1;
}

export function drawGrid(d: DrawInput) {
  const { ctx, vp, theme } = d;
  ctx.fillStyle = theme.surface;
  ctx.fillRect(0, 0, vp.width, vp.height);
  const v = visibleRange(vp, d.cols, d.rows);
  ctx.save();
  ctx.beginPath();
  ctx.rect(ROW_HEADER_W, COL_HEADER_H, vp.width - ROW_HEADER_W, vp.height - COL_HEADER_H);
  ctx.clip();
  drawCellLayer(d, v);
  drawSelection(d);
  ctx.restore();
  drawHeaders(d, v);
}

