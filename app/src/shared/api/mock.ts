// Mock backend for the browser during UI development. It does not compute formulas
// or format numbers like the engine: it only stores what the user types and the
// formatting applied. The real logic lives in Rust.
import type { Backend, CellKind, CellStyle, CellView, LayoutView, RangeArg, StylePatch } from "./types";

function kindOf(input: string): CellKind {
  return input.trim() !== "" && !Number.isNaN(Number(input)) ? "number" : "text";
}

function inRange(row: number, col: number, r: RangeArg): boolean {
  return row >= r.firstRow && row <= r.lastRow && col >= r.firstCol && col <= r.lastCol;
}

const DEFAULT_STYLE: CellStyle = {
  fontName: "Calibri",
  fontSize: 11,
  bold: false,
  italic: false,
  underline: false,
  strike: false,
  color: null,
  fill: null,
  hAlign: "general",
  vAlign: "bottom",
  wrap: false,
  numFmt: "General",
  borders: { left: null, right: null, top: null, bottom: null },
};

function patched(s: CellStyle, p: StylePatch): CellStyle {
  const { borderLeft, borderRight, borderTop, borderBottom, ...rest } = p;
  const b = { ...s.borders };
  if (borderLeft !== undefined) b.left = borderLeft;
  if (borderRight !== undefined) b.right = borderRight;
  if (borderTop !== undefined) b.top = borderTop;
  if (borderBottom !== undefined) b.bottom = borderBottom;
  return { ...s, ...rest, borders: b } as CellStyle;
}

/** Rough stand-in for the engine's number formatting (thousands, decimals, %, [Red], parentheses). */
function formatMock(n: number, fmt: string): { text: string; color?: string } {
  if (/^general$/i.test(fmt)) return { text: String(n) };
  const sections = fmt.split(";");
  const neg = n < 0 && sections.length > 1;
  const sec = neg ? sections[1] : sections[0];
  const decimals = /0\.(0+)/.exec(sec)?.[1].length ?? 0;
  const pct = sec.includes("%");
  const v = Math.abs(n) * (pct ? 100 : 1);
  let text = sec.includes(",")
    ? v.toLocaleString("en-US", { minimumFractionDigits: decimals, maximumFractionDigits: decimals })
    : v.toFixed(decimals);
  if (pct) text += "%";
  if (sec.includes("₫")) text += " ₫";
  if (n < 0 && !(neg && sec.includes("("))) text = `-${text}`;
  if (neg && sec.includes("(")) text = `(${text})`;
  if (sec.includes("*")) text = `\u0001${text}`;
  return { text, color: sec.includes("[Red]") ? "#FF0000" : undefined };
}

export function createMockBackend(): Backend {
  const cells = new Map<string, { row: number; col: number; input: string }>();
  const styles = new Map<string, CellStyle>();
  const colWidths = new Map<number, number>();
  const rowHeights = new Map<number, { size: number; custom: boolean }>();
  let merged: RangeArg[] = [];
  const key = (row: number, col: number) => `${row}:${col}`;

  const inRanges = (ranges: RangeArg[]) =>
    [...cells.values()].filter((c) => ranges.some((r) => inRange(c.row, c.col, r)));

  const view = (row: number, col: number): { view: CellView; style: CellStyle } | null => {
    const c = cells.get(key(row, col));
    const style = styles.get(key(row, col)) ?? DEFAULT_STYLE;
    if (!c && !style.fill && !Object.values(style.borders).some(Boolean)) return null;
    const kind = c ? kindOf(c.input) : "empty";
    const f = c && kind === "number" ? formatMock(Number(c.input), style.numFmt) : { text: c?.input ?? "" };
    return { view: { row, col, text: f.text, kind, style: 0, color: f.color }, style };
  };

  return {
    async sheetList() {
      return [{ index: 0, name: "Sheet1", hidden: false }];
    },
    async openWorkbook() {
      // A plain browser cannot open local files; only the Tauri app can.
      return null;
    },
    async saveWorkbook() {
      return null;
    },
    async askConfirm(message: string) {
      return window.confirm(message);
    },
    async saveWorkbookAs() {
      return null;
    },
    async onRecalculated() {
      return () => {};
    },
    async getRange(_sheet, range) {
      const out: CellView[] = [];
      const list: CellStyle[] = [];
      const keys = new Set([...cells.keys(), ...styles.keys()]);
      for (const k of keys) {
        const [row, col] = k.split(":").map(Number);
        if (!inRange(row, col, range)) continue;
        const v = view(row, col);
        if (!v) continue;
        list.push(v.style);
        out.push({ ...v.view, style: list.length - 1 });
      }
      return { cells: out, styles: list };
    },
    async sheetLayout(): Promise<LayoutView> {
      return {
        defaultColWidth: 64,
        defaultRowHeight: 20,
        columns: [...colWidths].map(([c, size]) => ({ first: c, last: c, size, custom: true, hidden: false })),
        rows: [...rowHeights].map(([r, h]) => ({ first: r, last: r, size: h.size, custom: h.custom, hidden: false })),
        merged,
      };
    },
    async cellStyle(_sheet, row, col) {
      return styles.get(key(row, col)) ?? DEFAULT_STYLE;
    },
    async applyStyle(_sheet, ranges, patch) {
      for (const r of ranges) {
        const lastRow = Math.min(r.lastRow, r.firstRow + 2000);
        const lastCol = Math.min(r.lastCol, r.firstCol + 200);
        for (let row = r.firstRow; row <= lastRow; row++) {
          for (let col = r.firstCol; col <= lastCol; col++) {
            styles.set(key(row, col), patched(styles.get(key(row, col)) ?? DEFAULT_STYLE, patch));
          }
        }
      }
    },
    async mergeLosesData(_sheet, range) {
      return inRanges([range]).some((c) => c.row !== range.firstRow || c.col !== range.firstCol);
    },
    async mergeCells(_sheet, range) {
      for (const c of inRanges([range])) {
        if (c.row !== range.firstRow || c.col !== range.firstCol) cells.delete(key(c.row, c.col));
      }
      merged = [...merged.filter((m) => !(m.firstRow <= range.lastRow && m.lastRow >= range.firstRow && m.firstCol <= range.lastCol && m.lastCol >= range.firstCol)), range];
    },
    async unmergeCells(_sheet, range) {
      merged = merged.filter((m) => !(m.firstRow <= range.lastRow && m.lastRow >= range.firstRow && m.firstCol <= range.lastCol && m.lastCol >= range.firstCol));
    },
    async setColWidth(_sheet, first, last, px) {
      for (let c = first; c <= last; c++) colWidths.set(c, px);
    },
    async setRowHeight(_sheet, first, last, px, custom) {
      for (let r = first; r <= last; r++) rowHeights.set(r, { size: px, custom });
    },
    async formatPreview(value, numFmt) {
      const f = formatMock(value, numFmt);
      return { row: 0, col: 0, text: f.text, kind: "number", style: 0, color: f.color };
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
