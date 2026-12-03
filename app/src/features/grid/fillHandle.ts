// Fill handle: the small square at the bottom-right corner of the selection.
// Dragging it extends the selection in one direction; the engine fills the new cells.
import type { RangeArg } from "../../shared/api/types";
import type { Selection } from "../../shared/state/selection";
import { rangeRect, type Viewport } from "./draw";
import type { AxisSizes } from "./geometry";
import type { MergedCells } from "./merged";
import { selectionRange } from "../../shared/state/selection";

/** Size of the square, in CSS pixels. */
export const HANDLE = 7;

/** The selection the handle belongs to (cell ranges only, merged cells expanded). */
export function fillSource(sel: Selection, merged: MergedCells): RangeArg | null {
  if (sel.mode !== "cells") return null;
  return merged.expand(selectionRange(sel));
}

/** Screen rectangle of the handle, or null when there is none. */
export function handleRect(source: RangeArg | null, vp: Viewport, cols: AxisSizes, rows: AxisSizes) {
  if (!source) return null;
  const r = rangeRect(source, vp, cols, rows);
  return { x: r.x + r.w - HANDLE / 2 - 1, y: r.y + r.h - HANDLE / 2 - 1, w: HANDLE, h: HANDLE };
}

/** Whether (x, y) is on the handle (with a little slack, it is small). */
export function onHandle(x: number, y: number, rect: ReturnType<typeof handleRect>): boolean {
  if (!rect) return false;
  return x >= rect.x - 2 && x <= rect.x + rect.w + 2 && y >= rect.y - 2 && y <= rect.y + rect.h + 2;
}

/**
 * Range covered when the handle is dragged to (row, col): the source grown either
 * vertically or horizontally, whichever way the mouse went further, like Excel.
 */
export function fillTarget(source: RangeArg, row: number, col: number): RangeArg {
  const down = row > source.lastRow ? row - source.lastRow : row < source.firstRow ? source.firstRow - row : 0;
  const across = col > source.lastCol ? col - source.lastCol : col < source.firstCol ? source.firstCol - col : 0;
  if (down === 0 && across === 0) return source;
  if (down >= across) {
    return row > source.lastRow ? { ...source, lastRow: row } : { ...source, firstRow: row };
  }
  return col > source.lastCol ? { ...source, lastCol: col } : { ...source, firstCol: col };
}
