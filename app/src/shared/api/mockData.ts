// Sorting and AutoFilter for the mock backend (mock.ts). Rough stand-ins: the real
// rules (Vietnamese order, header detection) live in Rust (bubu-engine sort.rs, filter.rs).
import type { CellStyle, RangeArg } from "./types";

export interface DataBook {
  cells: Map<string, { row: number; col: number; input: string }>;
  styles: Map<string, CellStyle>;
  hiddenRows: Set<number>;
  filter: { range: RangeArg; hidden: Record<number, string[]> } | null;
}

const key = (row: number, col: number) => `${row}:${col}`;
const text = (b: DataBook, row: number, col: number) => b.cells.get(key(row, col))?.input.trim() ?? "";

/** The filled block around a cell (the selection itself if it spans several cells). */
export function region(b: DataBook, sel: RangeArg): RangeArg {
  if (sel.firstRow !== sel.lastRow || sel.firstCol !== sel.lastCol) return sel;
  const r = { ...sel };
  for (let grown = true; grown; ) {
    grown = false;
    const has = (row: number, c0: number, c1: number) => {
      for (let c = c0; c <= c1; c++) if (text(b, row, c)) return true;
      return false;
    };
    const hasCol = (col: number) => {
      for (let row = Math.max(1, r.firstRow - 1); row <= r.lastRow + 1; row++) if (text(b, row, col)) return true;
      return false;
    };
    const [l, rt] = [Math.max(1, r.firstCol - 1), r.lastCol + 1];
    if (r.firstRow > 1 && has(r.firstRow - 1, l, rt)) (r.firstRow--, (grown = true));
    if (has(r.lastRow + 1, l, rt)) (r.lastRow++, (grown = true));
    if (r.firstCol > 1 && hasCol(r.firstCol - 1)) (r.firstCol--, (grown = true));
    if (hasCol(r.lastCol + 1)) (r.lastCol++, (grown = true));
  }
  return r;
}

const compare = (a: string, b: string) => {
  if (!a || !b) return a ? -1 : b ? 1 : 0;
  const [x, y] = [Number(a), Number(b)];
  if (!Number.isNaN(x) && !Number.isNaN(y)) return x - y;
  if (!Number.isNaN(x)) return -1;
  if (!Number.isNaN(y)) return 1;
  return a.localeCompare(b, "vi", { sensitivity: "base" });
};

/** Sorts the rows under the first row of the region around `sel` by `col`. */
export function sortBook(b: DataBook, sel: RangeArg, col: number, descending: boolean) {
  const single = sel.firstRow === sel.lastRow && sel.firstCol === sel.lastCol;
  const r = b.filter && single ? b.filter.range : region(b, sel);
  const first = single ? r.firstRow + 1 : r.firstRow;
  const rows = [];
  for (let row = first; row <= r.lastRow; row++) {
    const line = [];
    for (let c = r.firstCol; c <= r.lastCol; c++) line.push({ cell: b.cells.get(key(row, c)), style: b.styles.get(key(row, c)) });
    rows.push({ k: text(b, row, col), line });
  }
  rows.sort((p, q) => (!p.k || !q.k ? compare(p.k, q.k) : (descending ? -1 : 1) * compare(p.k, q.k)));
  rows.forEach(({ line }, i) => {
    const row = first + i;
    line.forEach(({ cell, style }, j) => {
      const c = r.firstCol + j;
      if (cell) b.cells.set(key(row, c), { ...cell, row, col: c });
      else b.cells.delete(key(row, c));
      if (style) b.styles.set(key(row, c), style);
      else b.styles.delete(key(row, c));
    });
  });
}

/** Distinct texts of a filter column with whether each is shown. */
export function filterValues(b: DataBook, col: number) {
  if (!b.filter) return [];
  const hidden = new Set(b.filter.hidden[col] ?? []);
  const seen = new Set<string>();
  for (let row = b.filter.range.firstRow + 1; row <= b.filter.range.lastRow; row++) seen.add(text(b, row, col));
  return [...seen].sort(compare).map((t) => ({ text: t, shown: !hidden.has(t) }));
}

/** Hides the data rows failing a criterion. */
export function applyFilter(b: DataBook) {
  const f = b.filter;
  if (!f) return;
  for (let row = f.range.firstRow + 1; row <= f.range.lastRow; row++) {
    const hide = Object.entries(f.hidden).some(([c, h]) => h.includes(text(b, row, Number(c))));
    if (hide) b.hiddenRows.add(row);
    else b.hiddenRows.delete(row);
  }
}
