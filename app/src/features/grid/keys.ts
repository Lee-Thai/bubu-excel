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
