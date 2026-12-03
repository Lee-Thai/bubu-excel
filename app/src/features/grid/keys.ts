// Navigation keys when not editing. Pure functions so they can be tested.
import { MAX_COLS, MAX_ROWS } from "../../shared/address";
import { clampPos, single, type Pos, type Selection } from "../../shared/state/selection";

export interface KeyInput {
  key: string;
  shift: boolean;
  /** Ctrl on Windows, Cmd on Mac. */
  mod: boolean;
}

const ARROWS: Record<string, Pos> = {
  ArrowUp: { row: -1, col: 0 },
  ArrowDown: { row: 1, col: 0 },
  ArrowLeft: { row: 0, col: -1 },
  ArrowRight: { row: 0, col: 1 },
};

function move(p: Pos, d: Pos, toEdge: boolean): Pos {
  if (!toEdge) return clampPos({ row: p.row + d.row, col: p.col + d.col });
  return {
    row: d.row < 0 ? 1 : d.row > 0 ? MAX_ROWS : p.row,
    col: d.col < 0 ? 1 : d.col > 0 ? MAX_COLS : p.col,
  };
}

/** Returns the new selection, or null if the key is not a navigation key. */
export function navigate(sel: Selection, k: KeyInput, pageRows: number): Selection | null {
  const arrow = ARROWS[k.key];
  if (arrow) {
    if (k.shift) return { ...sel, focus: move(sel.focus, arrow, k.mod), mode: "cells" };
    return single(move(sel.active, arrow, k.mod));
  }
  switch (k.key) {
    case "Enter":
      return single(move(sel.active, { row: k.shift ? -1 : 1, col: 0 }, false));
    case "Tab":
      return single(move(sel.active, { row: 0, col: k.shift ? -1 : 1 }, false));
    case "Home":
      return single(k.mod ? { row: 1, col: 1 } : { row: sel.active.row, col: 1 });
    case "PageDown":
    case "PageUp": {
      const d = { row: (k.key === "PageDown" ? 1 : -1) * pageRows, col: 0 };
      return k.shift ? { ...sel, focus: move(sel.focus, d, false), mode: "cells" } : single(move(sel.active, d, false));
    }
    default:
      return null;
  }
}

/** Excel's Tab-then-Enter: after typing along a row with Tab, Enter goes to the next row
 *  in the column where the Tabs started. Keeps where that was between keys. */
export class TabReturn {
  private start: Pos | null = null;

  /** Adjusts `next` (from `navigate`) for the key, and remembers or forgets the start. */
  apply(sel: Selection, k: KeyInput, next: Selection | null): Selection | null {
    const at = sel.active;
    if (this.start && this.start.row !== at.row) this.start = null;
    if (k.key === "Tab" && !k.shift) {
      this.start ??= at;
      return next;
    }
    if (k.key === "Enter" && !k.shift && this.start && next) {
      const col = this.start.col;
      this.start = null;
      return single(clampPos({ row: next.active.row, col }));
    }
    if (next) this.start = null;
    return next;
  }
}
