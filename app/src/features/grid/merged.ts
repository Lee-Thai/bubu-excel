// Merged cells of the current sheet: lookups by cell.
import type { RangeArg } from "../../shared/api/types";
import { single, type Pos, type Selection } from "../../shared/state/selection";

export class MergedCells {
  constructor(readonly ranges: RangeArg[] = []) {}

  /** The merged range containing the cell, if any. */
  at(row: number, col: number): RangeArg | undefined {
    return this.ranges.find((r) => row >= r.firstRow && row <= r.lastRow && col >= r.firstCol && col <= r.lastCol);
  }

  /** Merged ranges overlapping the area. */
  overlapping(a: RangeArg): RangeArg[] {
    return this.ranges.filter(
      (r) => r.firstRow <= a.lastRow && r.lastRow >= a.firstRow && r.firstCol <= a.lastCol && r.lastCol >= a.firstCol,
    );
  }

  /** Grows `a` until no merged range sticks out of it (as Excel extends a selection). */
  expand(a: RangeArg): RangeArg {
    const r = { ...a };
    for (let changed = true; changed; ) {
      changed = false;
      for (const m of this.overlapping(r)) {
        if (m.firstRow < r.firstRow || m.lastRow > r.lastRow || m.firstCol < r.firstCol || m.lastCol > r.lastCol) {
          r.firstRow = Math.min(r.firstRow, m.firstRow);
          r.lastRow = Math.max(r.lastRow, m.lastRow);
          r.firstCol = Math.min(r.firstCol, m.firstCol);
          r.lastCol = Math.max(r.lastCol, m.lastCol);
          changed = true;
        }
      }
    }
    return r;
  }
}

/** Selecting a cell: inside a merge, the whole merge with its top-left cell active. */
export function selectCell(merged: MergedCells, pos: Pos): Selection {
  const m = merged.at(pos.row, pos.col);
  if (!m) return single(pos);
  const anchor = { row: m.firstRow, col: m.firstCol };
  return { active: anchor, anchor, focus: { row: m.lastRow, col: m.lastCol }, mode: "cells" };
}

/** Keyboard moves across merges: landing inside a merge selects it; moving out of a merge
 *  starts from its far edge (so Down from a 3-row merge goes to the row below it). */
export function snapMove(merged: MergedCells, prev: Selection, next: Selection): Selection {
  if (next.mode !== "cells" || next.anchor !== next.focus) return next;
  let pos = next.active;
  const from = merged.at(prev.active.row, prev.active.col);
  if (from && merged.at(pos.row, pos.col) === from) {
    const dr = Math.sign(pos.row - prev.active.row);
    const dc = Math.sign(pos.col - prev.active.col);
    pos = {
      row: dr > 0 ? from.lastRow + 1 : dr < 0 ? from.firstRow - 1 : pos.row,
      col: dc > 0 ? from.lastCol + 1 : dc < 0 ? from.firstCol - 1 : pos.col,
    };
    if (pos.row < 1 || pos.col < 1) return selectCell(merged, prev.active);
  }
  return selectCell(merged, pos);
}
