// Mock backend for the browser during UI development. It does not compute formulas
// or format numbers like the engine: it only stores what the user types and the
// formatting applied. The real logic lives in Rust.
import type { Backend, CellStyle, CellView, LayoutView, RangeArg, SheetInfo } from "./types";
import { applyFilter, filterValues, region, sortBook, type DataBook } from "./mockData";
import { mockRules } from "./mockRules";
import { mockPrint } from "./mockPrint";
import { DEFAULT_STYLE, formatMock, inRange, kindOf, overlaps, patched, shiftBook } from "./mockBook";

export function createMockBackend(): Backend {
  // Undo keeps whole copies of the (small) mock workbook.
  const fresh = () => ({
    cells: new Map<string, { row: number; col: number; input: string }>(),
    styles: new Map<string, CellStyle>(),
    colWidths: new Map<number, number>(),
    rowHeights: new Map<number, { size: number; custom: boolean }>(),
    merged: [] as RangeArg[],
    hiddenRows: new Set<number>(),
    hiddenCols: new Set<number>(),
    frozen: { rows: 0, cols: 0 },
    filter: null as DataBook["filter"],
  });
  type Book = ReturnType<typeof fresh>;
  type Sheet = { id: number; name: string; hidden: boolean; color: string | null; book: Book };
  let wb: { sheets: Sheet[] } = { sheets: [{ id: 1, name: "Sheet1", hidden: false, color: null, book: fresh() }] };
  let book: Book = wb.sheets[0].book;
  let { cells, styles, colWidths, rowHeights } = book;
  const undoStack: (typeof wb)[] = [];
  const redoStack: (typeof wb)[] = [];
  /** Points the helpers at sheet i's cells. */
  const pick = (i: number) => {
    book = (wb.sheets[i] ?? wb.sheets[0]).book;
    ({ cells, styles, colWidths, rowHeights } = book);
  };
  /** Call before an edit: saves the current state as an undo step. */
  const record = () => {
    undoStack.push(structuredClone(wb));
    if (undoStack.length > 200) undoStack.shift();
    redoStack.length = 0;
  };
  const key = (row: number, col: number) => `${row}:${col}`;
  let held: { range: RangeArg; cut: boolean; grid: { input: string; style?: CellStyle }[][]; text: string } | null = null;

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

  const rules = mockRules(
    (sheet) => [...(wb.sheets[sheet]?.book.cells.values() ?? [])],
    (c, input) => {
      const target = wb.sheets[c.sheet]?.book.cells;
      if (!target) return;
      if (input) target.set(key(c.row, c.col), { row: c.row, col: c.col, input });
      else target.delete(key(c.row, c.col));
    },
  );

  return {
    ...rules,
    ...mockPrint(),
    async sheetList(): Promise<SheetInfo[]> {
      return wb.sheets.map((s, index) => ({ index, id: s.id, name: s.name, hidden: s.hidden, color: s.color }));
    },
    async openWorkbook() {
      // A plain browser cannot open local files; only the Tauri app can.
      return null;
    },
    async openWorkbookAt() {
      throw new Error("mock: cannot open local files");
    },
    async takePendingOpen() {
      return null;
    },
    async onOpenFile() {
      return () => {};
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
    async onCloseRequested() {
      return () => {};
    },
    async quitApp() {},
    async getRange(sheet, range) {
      pick(sheet);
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
    async sheetLayout(sheet): Promise<LayoutView> {
      pick(sheet);
      return {
        defaultColWidth: 64,
        defaultRowHeight: 20,
        columns: [
          ...[...colWidths].filter(([c]) => !book.hiddenCols.has(c)).map(([c, size]) => ({ first: c, last: c, size, custom: true, hidden: false })),
          ...[...book.hiddenCols].map((c) => ({ first: c, last: c, size: 0, custom: true, hidden: true })),
        ],
        rows: [
          ...[...rowHeights].filter(([r]) => !book.hiddenRows.has(r)).map(([r, h]) => ({ first: r, last: r, size: h.size, custom: h.custom, hidden: false })),
          ...[...book.hiddenRows].map((r) => ({ first: r, last: r, size: 0, custom: true, hidden: true })),
        ],
        merged: book.merged,
        frozenRows: book.frozen.rows,
        frozenCols: book.frozen.cols,
      };
    },
    async cellStyle(sheet, row, col) {
      pick(sheet);
      return styles.get(key(row, col)) ?? DEFAULT_STYLE;
    },
    async applyStyle(sheet, ranges, patch) {
      pick(sheet);
      record();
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
    async mergeLosesData(sheet, range) {
      pick(sheet);
      return inRanges([range]).some((c) => c.row !== range.firstRow || c.col !== range.firstCol);
    },
    async mergeCells(sheet, range, center) {
      pick(sheet);
      record();
      for (const c of inRanges([range])) {
        if (c.row !== range.firstRow || c.col !== range.firstCol) cells.delete(key(c.row, c.col));
      }
      book.merged = [...book.merged.filter((m) => !overlaps(m, range)), range];
      if (center) styles.set(key(range.firstRow, range.firstCol), { ...(styles.get(key(range.firstRow, range.firstCol)) ?? DEFAULT_STYLE), hAlign: "center" });
    },
    async unmergeCells(sheet, range) {
      pick(sheet);
      record();
      book.merged = book.merged.filter((m) => !overlaps(m, range));
    },
    async setColWidth(sheet, first, last, px) {
      pick(sheet);
      record();
      for (let c = first; c <= last; c++) colWidths.set(c, px);
    },
    async setRowHeight(sheet, first, last, px, custom) {
      pick(sheet);
      // Heights fitted to the content are not undo steps (like the engine).
      if (custom) record();
      for (let r = first; r <= last; r++) rowHeights.set(r, { size: px, custom });
    },
    async formatPreview(value, numFmt) {
      const f = formatMock(value, numFmt);
      return { row: 0, col: 0, text: f.text, kind: "number", style: 0, color: f.color };
    },
    async getCellInput(sheet, row, col) {
      pick(sheet);
      return cells.get(key(row, col))?.input ?? "";
    },
    async getSpillFormula() {
      return null;
    },
    async setCell(sheet, row, col, input) {
      pick(sheet);
      record();
      if (input === "") cells.delete(key(row, col));
      else cells.set(key(row, col), { row, col, input: input.normalize("NFC") });
      return null;
    },
    async clearRanges(sheet, ranges) {
      pick(sheet);
      record();
      for (const c of inRanges(ranges)) cells.delete(key(c.row, c.col));
    },
    async selectionStats(sheet, ranges) {
      pick(sheet);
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
    async copyRange(sheet, range, cut) {
      pick(sheet);
      const lastRow = Math.min(range.lastRow, range.firstRow + 2000);
      const lastCol = Math.min(range.lastCol, range.firstCol + 200);
      const grid: { input: string; style?: CellStyle }[][] = [];
      for (let r = range.firstRow; r <= lastRow; r++) {
        const row = [];
        for (let c = range.firstCol; c <= lastCol; c++) row.push({ input: cells.get(key(r, c))?.input ?? "", style: styles.get(key(r, c)) });
        grid.push(row);
      }
      const text = grid.map((row) => row.map((c) => c.input).join("\t")).join("\n");
      held = { range, cut, grid, text };
      await navigator.clipboard?.writeText(text).catch(() => {});
    },
    async pasteRange(sheet, range, mode) {
      pick(sheet);
      // The mock pastes only its own copy, and does not shift formulas.
      if (!held) return null;
      const { grid, cut, range: from } = held;
      record();
      if (cut) for (const c of inRanges([from])) cells.delete(key(c.row, c.col));
      grid.forEach((row, dr) =>
        row.forEach((c, dc) => {
          const k = key(range.firstRow + dr, range.firstCol + dc);
          if (mode !== "formats") {
            if (c.input) cells.set(k, { row: range.firstRow + dr, col: range.firstCol + dc, input: c.input });
            else cells.delete(k);
          }
          if ((mode === "all" || mode === "formats") && c.style) styles.set(k, c.style);
        }),
      );
      if (cut) held = null;
      return { firstRow: range.firstRow, firstCol: range.firstCol, lastRow: range.firstRow + grid.length - 1, lastCol: range.firstCol + grid[0].length - 1 };
    },
    async autoFill(sheet, source, target) {
      pick(sheet);
      // The mock repeats the source cells (no series, no formula shifting).
      record();
      const h = source.lastRow - source.firstRow + 1;
      const w = source.lastCol - source.firstCol + 1;
      for (let r = target.firstRow; r <= target.lastRow; r++) {
        for (let c = target.firstCol; c <= target.lastCol; c++) {
          const sr = source.firstRow + ((((r - source.firstRow) % h) + h) % h);
          const sc = source.firstCol + ((((c - source.firstCol) % w) + w) % w);
          const from = cells.get(key(sr, sc));
          if (from) cells.set(key(r, c), { row: r, col: c, input: from.input });
          else cells.delete(key(r, c));
        }
      }
    },
    async forgetCopy() {
      held = null;
    },
    async insertCells(sheet, axis, at, count) {
      pick(sheet);
      record();
      shiftBook(book, axis, at, count);
    },
    async deleteCells(sheet, axis, at, count) {
      pick(sheet);
      record();
      shiftBook(book, axis, at, -count);
    },
    async setHidden(sheet, axis, first, last, hidden) {
      pick(sheet);
      record();
      const set = axis === "rows" ? book.hiddenRows : book.hiddenCols;
      for (let i = first; i <= Math.min(last, first + 5000); i++) {
        if (hidden) set.add(i);
        else set.delete(i);
      }
    },
    async setFrozen(sheet, rows, cols) {
      pick(sheet);
      record();
      book.frozen = { rows, cols };
    },
    async historyState() {
      return { canUndo: undoStack.length > 0, canRedo: redoStack.length > 0 };
    },
    async sortRange(sheet, range, col, descending) {
      pick(sheet);
      record();
      sortBook(book, range, col, descending);
      applyFilter(book);
    },
    async toggleFilter(sheet, range) {
      pick(sheet);
      record();
      if (book.filter) {
        for (let r = book.filter.range.firstRow + 1; r <= book.filter.range.lastRow; r++) book.hiddenRows.delete(r);
        book.filter = null;
      } else {
        book.filter = { range: region(book, range), hidden: {} };
      }
    },
    async autoFilter(sheet) {
      pick(sheet);
      const f = book.filter;
      return f && { ...f.range, filtered: Object.keys(f.hidden).map(Number) };
    },
    async filterValues(sheet, col) {
      pick(sheet);
      return filterValues(book, col);
    },
    async filterColumn(sheet, col, hidden) {
      pick(sheet);
      if (!book.filter) return;
      record();
      if (hidden.length) book.filter.hidden[col] = hidden;
      else delete book.filter.hidden[col];
      applyFilter(book);
    },
    async undo() {
      const prev = undoStack.pop();
      if (!prev) return false;
      redoStack.push(wb);
      wb = prev;
      return true;
    },
    async redo() {
      const next = redoStack.pop();
      if (!next) return false;
      undoStack.push(wb);
      wb = next;
      return true;
    },
    async addSheet(after) {
      record();
      let n = 1;
      while (wb.sheets.some((s) => s.name.toLowerCase() === `sheet${n}`)) n++;
      wb.sheets.splice(after + 1, 0, { id: Math.max(...wb.sheets.map((s) => s.id)) + 1, name: `Sheet${n}`, hidden: false, color: null, book: fresh() });
      return after + 1;
    },
    async sheetReferences() {
      return 0;
    },
    async deleteSheet(sheet) {
      if (wb.sheets.filter((s) => !s.hidden).length <= 1) throw new Error("không thể xoá sheet duy nhất");
      record();
      wb.sheets.splice(sheet, 1);
    },
    async renameSheet(sheet, name) {
      if (wb.sheets.some((s, i) => i !== sheet && s.name.toLowerCase() === name.toLowerCase())) throw new Error("trùng tên sheet");
      record();
      wb.sheets[sheet].name = name;
    },
    async moveSheet(from, to) {
      record();
      const [s] = wb.sheets.splice(from, 1);
      wb.sheets.splice(to, 0, s);
    },
    async setSheetHidden(sheet, hidden) {
      if (hidden && wb.sheets.filter((s) => !s.hidden).length <= 1) throw new Error("phải còn một sheet hiện");
      record();
      wb.sheets[sheet].hidden = hidden;
    },
    async setSheetColor(sheet, color) {
      record();
      wb.sheets[sheet].color = color;
    },
    async debugFillRows(sheet, rows) {
      pick(sheet);
      for (let r = 1; r <= rows; r++) {
        cells.set(key(r, 1), { row: r, col: 1, input: `Dòng thử ${r}` });
        cells.set(key(r, 2), { row: r, col: 2, input: String(r * 1000) });
        cells.set(key(r, 3), { row: r, col: 3, input: String((r % 97) * -250) });
        cells.set(key(r, 4), { row: r, col: 4, input: `Ghi chú ${r % 13}` });
      }
    },
  };
}
