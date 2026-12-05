// Moving through Find results: which sheets to search, and the next match after a cell.
import type { CellRef, SheetInfo } from "../../shared/api/types";

/** Sheets to search, starting with the current one (hidden sheets are skipped). */
export function searchOrder(sheets: SheetInfo[], current: number, wholeBook: boolean): number[] {
  if (!wholeBook) return [current];
  const shown = sheets.filter((s) => !s.hidden).map((s) => s.index);
  const at = Math.max(0, shown.indexOf(current));
  return [...shown.slice(at), ...shown.slice(0, at)];
}

/** Index of the match after (or before) `at`, wrapping around. `order` is the sheet order searched. */
export function stepFrom(found: CellRef[], order: number[], at: CellRef, back: boolean): number {
  if (found.length === 0) return -1;
  const rank = (c: CellRef) => [order.indexOf(c.sheet), c.row, c.col];
  const cmp = (x: CellRef, y: CellRef) => {
    const [a, b] = [rank(x), rank(y)];
    return a[0] - b[0] || a[1] - b[1] || a[2] - b[2];
  };
  if (back) {
    for (let i = found.length - 1; i >= 0; i--) if (cmp(found[i], at) < 0) return i;
    return found.length - 1;
  }
  const i = found.findIndex((c) => cmp(c, at) > 0);
  return i >= 0 ? i : 0;
}
