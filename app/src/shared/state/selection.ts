// Vùng chọn: ô đang chọn (active) và vùng từ anchor tới focus.
import type { RangeArg } from "../api/types";
import { MAX_COLS, MAX_ROWS } from "../address";

export interface Pos {
  row: number;
  col: number;
}

export type SelectMode = "cells" | "rows" | "cols" | "all";

export interface Selection {
  active: Pos;
  anchor: Pos;
  focus: Pos;
  mode: SelectMode;
}

export function single(pos: Pos): Selection {
  return { active: pos, anchor: pos, focus: pos, mode: "cells" };
}

export function clampPos(p: Pos): Pos {
  return {
    row: Math.min(Math.max(p.row, 1), MAX_ROWS),
    col: Math.min(Math.max(p.col, 1), MAX_COLS),
  };
}

export function selectionRange(sel: Selection): RangeArg {
  const r: RangeArg = {
    firstRow: Math.min(sel.anchor.row, sel.focus.row),
    lastRow: Math.max(sel.anchor.row, sel.focus.row),
    firstCol: Math.min(sel.anchor.col, sel.focus.col),
    lastCol: Math.max(sel.anchor.col, sel.focus.col),
  };
  if (sel.mode === "rows" || sel.mode === "all") {
    r.firstCol = 1;
    r.lastCol = MAX_COLS;
  }
  if (sel.mode === "cols" || sel.mode === "all") {
    r.firstRow = 1;
    r.lastRow = MAX_ROWS;
  }
  return r;
}

export function inSelection(sel: Selection, row: number, col: number): boolean {
  const r = selectionRange(sel);
  return row >= r.firstRow && row <= r.lastRow && col >= r.firstCol && col <= r.lastCol;
}

export function isSingleCell(sel: Selection): boolean {
  const r = selectionRange(sel);
  return r.firstRow === r.lastRow && r.firstCol === r.lastCol;
}

/** Bấm số hàng: chọn cả hàng; giữ Shift để mở rộng từ hàng anchor. */
export function selectRows(sel: Selection, row: number, extend: boolean, firstVisibleCol: number): Selection {
  if (extend && sel.mode === "rows") return { ...sel, focus: { row, col: sel.focus.col } };
  const pos = { row, col: firstVisibleCol };
  return { active: pos, anchor: pos, focus: pos, mode: "rows" };
}

export function selectCols(sel: Selection, col: number, extend: boolean, firstVisibleRow: number): Selection {
  if (extend && sel.mode === "cols") return { ...sel, focus: { row: sel.focus.row, col } };
  const pos = { row: firstVisibleRow, col };
  return { active: pos, anchor: pos, focus: pos, mode: "cols" };
}

export function selectAll(): Selection {
  const pos = { row: 1, col: 1 };
  return { active: pos, anchor: pos, focus: { row: MAX_ROWS, col: MAX_COLS }, mode: "all" };
}
