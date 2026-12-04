// Mock of conditional formatting, data validation and Find for the browser (UI
// development only): rules are kept but not applied, Find compares plain text.
import type { Backend, CellRef, CondFormat, Validation } from "./types";

type RulesPart = Pick<
  Backend,
  | "condFormats"
  | "addCondFormat"
  | "deleteCondFormat"
  | "validations"
  | "validationAt"
  | "setValidation"
  | "validationList"
  | "lookupMisses"
  | "findCells"
  | "replaceCells"
>;

interface MockCell {
  row: number;
  col: number;
  input: string;
}

const a1 = (r: { firstRow: number; firstCol: number; lastRow: number; lastCol: number }) => {
  const col = (c: number) => {
    let s = "";
    for (let n = c; n > 0; n = Math.floor((n - 1) / 26)) s = String.fromCharCode(65 + ((n - 1) % 26)) + s;
    return s;
  };
  return `${col(r.firstCol)}${r.firstRow}:${col(r.lastCol)}${r.lastRow}`;
};

/** `cellsOf(sheet)` gives the mock's cells of a sheet; `write` sets one. */
export function mockRules(cellsOf: (sheet: number) => MockCell[], write: (c: CellRef, input: string) => void): RulesPart {
  const cf = new Map<number, CondFormat[]>();
  const dv = new Map<number, { area: { firstRow: number; firstCol: number; lastRow: number; lastCol: number }; rule: Validation }[]>();
  const fold = (s: string, opts: { matchCase: boolean; matchMarks: boolean }) => {
    let t = opts.matchCase ? s : s.toLowerCase();
    if (!opts.matchMarks) t = t.normalize("NFD").replace(/[̀-ͯ]/g, "").replace(/đ/g, "d").replace(/Đ/g, "D");
    return t;
  };
  return {
    async condFormats(sheet) {
      return cf.get(sheet) ?? [];
    },
    async addCondFormat(sheet, ranges, rule, highlight) {
      const list = cf.get(sheet) ?? [];
      list.push({ index: list.length, range: ranges.map(a1).join(" "), rule, highlight: rule.kind === "dataBar" ? null : highlight });
      cf.set(sheet, list);
    },
    async deleteCondFormat(sheet, index) {
      cf.set(sheet, (cf.get(sheet) ?? []).filter((r) => r.index !== index).map((r, i) => ({ ...r, index: i })));
    },
    async validations(sheet) {
      return (dv.get(sheet) ?? []).map((v) => v.rule);
    },
    async validationAt(sheet, row, col) {
      const hit = (dv.get(sheet) ?? []).find(({ area: a }) => row >= a.firstRow && row <= a.lastRow && col >= a.firstCol && col <= a.lastCol);
      return hit?.rule ?? null;
    },
    async setValidation(sheet, ranges, rule) {
      const list = dv.get(sheet) ?? [];
      for (const area of ranges) if (rule) list.push({ area, rule: { ...rule, range: a1(area) } });
      dv.set(sheet, rule ? list : []);
    },
    async validationList(sheet, row, col) {
      const rule = await this.validationAt(sheet, row, col);
      if (!rule || rule.kind !== "list" || !rule.dropdown || rule.value1.startsWith("=")) return null;
      return rule.value1.split(",").map((t) => ({ text: t.trim(), input: t.trim() }));
    },
    async lookupMisses() {
      return { rows: [], cells: 0 };
    },
    async findCells(sheets, query, opts) {
      const q = fold(query, opts);
      const cells: CellRef[] = [];
      if (!q.trim()) return { cells, total: 0 };
      for (const sheet of sheets) {
        const found = cellsOf(sheet).filter((c) => (opts.wholeCell ? fold(c.input, opts) === q : fold(c.input, opts).includes(q)));
        found.sort((a, b) => a.row - b.row || a.col - b.col);
        cells.push(...found.map((c) => ({ sheet, row: c.row, col: c.col })));
      }
      return { cells, total: cells.length };
    },
    async replaceCells(sheets, cells, query, replacement, opts) {
      const targets = cells ?? (await this.findCells(sheets, query, opts)).cells;
      for (const t of targets) {
        const c = cellsOf(t.sheet).find((x) => x.row === t.row && x.col === t.col);
        if (c) write(t, opts.wholeCell ? replacement : c.input.split(query).join(replacement));
      }
      return { cells: targets.length, skipped: 0 };
    },
  };
}
