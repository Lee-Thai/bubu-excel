// Draws the grid on the canvas: only the visible part.
import { columnLetters } from "../../shared/address";
import { selectionRange, type Pos, type Selection } from "../../shared/state/selection";
import type { CellCache } from "./cellCache";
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

function drawCells(d: DrawInput, v: VisibleRange) {
  const { ctx, vp, cols, rows, cache, sel, theme } = d;
  const range = selectionRange(sel);
  const multi = range.firstRow !== range.lastRow || range.firstCol !== range.lastCol;

  // Selection background (except the active cell, which stays white).
  if (multi) {
    ctx.fillStyle = theme.selection;
    const r0 = Math.max(range.firstRow, v.firstRow);
    const r1 = Math.min(range.lastRow, v.lastRow);
    const c0 = Math.max(range.firstCol, v.firstCol);
    const c1 = Math.min(range.lastCol, v.lastCol);
    if (r0 <= r1 && c0 <= c1) {
      const a = cellRect(r0, c0, vp, cols, rows);
      const b = cellRect(r1, c1, vp, cols, rows);
      ctx.fillRect(a.x, a.y, b.x + b.w - a.x, b.y + b.h - a.y);
      // Cell range selection: the active cell stays white. Whole row/column: fill the whole band (artboard RowSelect).
      if (sel.mode === "cells") {
        const act = cellRect(sel.active.row, sel.active.col, vp, cols, rows);
        ctx.fillStyle = theme.surface;
        ctx.fillRect(act.x, act.y, act.w, act.h);
      }
    }
  }

  // Grid lines.
  ctx.strokeStyle = theme.gridLine;
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (let r = v.firstRow; r <= v.lastRow; r++) {
    const y = Math.round(COL_HEADER_H + rows.end(r) - vp.scrollY) - 0.5;
    ctx.moveTo(ROW_HEADER_W, y);
    ctx.lineTo(vp.width, y);
  }
  for (let c = v.firstCol; c <= v.lastCol; c++) {
    const x = Math.round(ROW_HEADER_W + cols.end(c) - vp.scrollX) - 0.5;
    ctx.moveTo(x, COL_HEADER_H);
    ctx.lineTo(x, vp.height);
  }
  ctx.stroke();

  // Cell text.
  ctx.font = font(theme, 400);
  ctx.textBaseline = "middle";
  ctx.fillStyle = theme.text;
  for (let r = v.firstRow; r <= v.lastRow; r++) {
    for (let c = v.firstCol; c <= v.lastCol; c++) {
      const cell = cache.get(r, c);
      if (!cell || (d.editing && d.editing.row === r && d.editing.col === c)) continue;
      const rect = cellRect(r, c, vp, cols, rows);
      let clipW = rect.w;
      if (cell.kind === "text") {
        // Long text overflows into empty cells to the right, like Excel.
        let next = c + 1;
        const textW = ctx.measureText(cell.text).width + CELL_PAD * 2;
        while (clipW < textW && next <= v.lastCol + 20 && !cache.get(r, next)) {
          clipW += cols.size(next);
          next++;
        }
      }
      ctx.save();
      ctx.beginPath();
      ctx.rect(rect.x + 1, rect.y, clipW - 2, rect.h);
      ctx.clip();
      const cy = rect.y + rect.h / 2;
      if (cell.kind === "number") {
        const fits = ctx.measureText(cell.text).width <= rect.w - CELL_PAD * 2;
        const text = fits ? cell.text : "#".repeat(Math.max(1, Math.floor((rect.w - 4) / 8)));
        ctx.textAlign = "right";
        ctx.fillText(text, rect.x + rect.w - CELL_PAD, cy);
      } else if (cell.kind === "text") {
        ctx.textAlign = "left";
        ctx.fillText(cell.text, rect.x + CELL_PAD, cy);
      } else {
        ctx.textAlign = "center";
        ctx.fillText(cell.text, rect.x + rect.w / 2, cy);
      }
      ctx.restore();
    }
  }

  // Blue frame: around the band for whole rows/columns, a 2px border for the active cell.
  ctx.strokeStyle = theme.accent;
  ctx.lineWidth = 2;
  if (sel.mode !== "cells") {
    const a = cellRect(range.firstRow, range.firstCol, vp, cols, rows);
    const b = cellRect(range.lastRow, range.lastCol, vp, cols, rows);
    ctx.strokeRect(a.x + 1, a.y + 1, b.x + b.w - a.x - 2, b.y + b.h - a.y - 2);
  } else if (!d.editing) {
    const act = cellRect(sel.active.row, sel.active.col, vp, cols, rows);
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
    const x = ROW_HEADER_W + cols.start(c) - vp.scrollX;
    drawHeaderCell(d, x, 0, cols.size(c), COL_HEADER_H, columnLetters(c), headerState(sel, "col", c));
  }
  for (let r = v.firstRow; r <= v.lastRow; r++) {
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
  drawCells(d, v);
  ctx.restore();
  drawHeaders(d, v);
}

