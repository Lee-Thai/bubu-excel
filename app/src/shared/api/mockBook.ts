// Helpers of the mock backend (mock.ts): formatting stand-ins and moving cells around.
import type { CellKind, CellStyle, RangeArg, StylePatch } from "./types";

export function kindOf(input: string): CellKind {
  return input.trim() !== "" && !Number.isNaN(Number(input)) ? "number" : "text";
}

export function inRange(row: number, col: number, r: RangeArg): boolean {
  return row >= r.firstRow && row <= r.lastRow && col >= r.firstCol && col <= r.lastCol;
}

export function overlaps(a: RangeArg, b: RangeArg): boolean {
  return a.firstRow <= b.lastRow && a.lastRow >= b.firstRow && a.firstCol <= b.lastCol && a.lastCol >= b.firstCol;
}

export const DEFAULT_STYLE: CellStyle = {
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

export function patched(s: CellStyle, p: StylePatch): CellStyle {
  const { borderLeft, borderRight, borderTop, borderBottom, ...rest } = p;
  const b = { ...s.borders };
  if (borderLeft !== undefined) b.left = borderLeft;
  if (borderRight !== undefined) b.right = borderRight;
  if (borderTop !== undefined) b.top = borderTop;
  if (borderBottom !== undefined) b.bottom = borderBottom;
  return { ...s, ...rest, borders: b } as CellStyle;
}

/** Rough stand-in for the engine's number formatting (thousands, decimals, %, [Red], parentheses). */
export function formatMock(n: number, fmt: string): { text: string; color?: string } {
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

export type Axis = "rows" | "cols";

/** Moves everything at index >= at by delta (delta < 0 deletes -delta rows/columns first). */
export function shiftBook(
  book: { cells: Map<string, { row: number; col: number; input: string }>; styles: Map<string, CellStyle>; hiddenRows: Set<number>; hiddenCols: Set<number> },
  axis: Axis,
  at: number,
  delta: number,
) {
  const move = (i: number) => (i < at ? i : delta < 0 && i < at - delta ? null : i + delta);
  const remap = <T,>(m: Map<string, T>, fix?: (v: T, row: number, col: number) => T) => {
    const out = new Map<string, T>();
    for (const [k, v] of m) {
      const [row, col] = k.split(":").map(Number);
      const i = move(axis === "rows" ? row : col);
      if (i === null) continue;
      const [r, c] = axis === "rows" ? [i, col] : [row, i];
      out.set(`${r}:${c}`, fix ? fix(v, r, c) : v);
    }
    m.clear();
    for (const [k, v] of out) m.set(k, v);
  };
  remap(book.cells, (v, row, col) => ({ ...v, row, col }));
  remap(book.styles);
  const set = axis === "rows" ? book.hiddenRows : book.hiddenCols;
  const kept = [...set].map(move).filter((i): i is number => i !== null);
  set.clear();
  for (const i of kept) set.add(i);
}

