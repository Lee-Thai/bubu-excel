// Mock backend for the browser during UI development. It does not compute formulas:
// it only stores what the user types. The real logic lives in Rust.
import type { Backend, CellKind, CellView, RangeArg } from "./types";

function kindOf(input: string): CellKind {
  return input.trim() !== "" && !Number.isNaN(Number(input)) ? "number" : "text";
}

function inRange(row: number, col: number, r: RangeArg): boolean {
  return row >= r.firstRow && row <= r.lastRow && col >= r.firstCol && col <= r.lastCol;
}

export function createMockBackend(): Backend {
  const cells = new Map<string, { row: number; col: number; input: string }>();
  const key = (row: number, col: number) => `${row}:${col}`;

  const inRanges = (ranges: RangeArg[]) =>
    [...cells.values()].filter((c) => ranges.some((r) => inRange(c.row, c.col, r)));

  return {
    async sheetList() {
      return [{ index: 0, name: "Sheet1", hidden: false }];
    },
    async openWorkbook() {
      // A plain browser cannot open local files; only the Tauri app can.
      return null;
    },
    async onRecalculated() {
      return () => {};
    },
    async getRange(_sheet, range) {
      const out: CellView[] = [];
      for (let row = range.firstRow; row <= range.lastRow; row++) {
        for (let col = range.firstCol; col <= range.lastCol; col++) {
          const c = cells.get(key(row, col));
          if (c) out.push({ row, col, text: c.input, kind: kindOf(c.input) });
        }
      }
      return out;
    },
    async getCellInput(_sheet, row, col) {
      return cells.get(key(row, col))?.input ?? "";
    },
    async setCell(_sheet, row, col, input) {
      if (input === "") cells.delete(key(row, col));
      else cells.set(key(row, col), { row, col, input: input.normalize("NFC") });
    },
    async clearRanges(_sheet, ranges) {
      for (const c of inRanges(ranges)) cells.delete(key(c.row, c.col));
    },
    async selectionStats(_sheet, ranges) {
      const found = inRanges(ranges);
      const nums = found.filter((c) => kindOf(c.input) === "number").map((c) => Number(c.input));
      const sum = nums.reduce((a, b) => a + b, 0);
      return {
        count: found.length,
        numericCount: nums.length,
        sum,
        average: nums.length ? sum / nums.length : null,
      };
    },
    async debugFillRows(_sheet, rows) {
      for (let r = 1; r <= rows; r++) {
        cells.set(key(r, 1), { row: r, col: 1, input: `Dòng thử ${r}` });
        cells.set(key(r, 2), { row: r, col: 2, input: String(r * 1000) });
        cells.set(key(r, 3), { row: r, col: 3, input: String((r % 97) * -250) });
        cells.set(key(r, 4), { row: r, col: 4, input: `Ghi chú ${r % 13}` });
      }
    },
  };
}
