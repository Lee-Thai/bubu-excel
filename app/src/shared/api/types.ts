// Data types exchanged with Rust (must match app/src-tauri/src/commands.rs).

export type CellKind = "number" | "text" | "bool" | "error";

export interface CellView {
  row: number;
  col: number;
  text: string;
  kind: CellKind;
}

export interface RangeArg {
  firstRow: number;
  firstCol: number;
  lastRow: number;
  lastCol: number;
}

export interface SheetInfo {
  index: number;
  name: string;
  /** Sheet hidden in the xlsx file: no tab is shown. */
  hidden: boolean;
}

export interface OpenedView {
  fileName: string;
}

export interface ValueView {
  kind: "empty" | "number" | "text" | "bool" | "error";
  text: string;
}

/** A cell the engine computes differently from the value Excel saved in the file. */
export interface MismatchView {
  sheet: number;
  row: number;
  col: number;
  excel: ValueView;
  engine: ValueView;
}

/** Result of the background recalculation after opening a file (must match app/src-tauri/src/workbook_file.rs). */
export interface RecalcDone {
  applied: boolean;
  checked: boolean;
  total: number;
  mismatches: MismatchView[];
}

export interface StatsView {
  count: number;
  numericCount: number;
  sum: number;
  average: number | null;
}

export interface Backend {
  sheetList(): Promise<SheetInfo[]>;
  getRange(sheet: number, range: RangeArg): Promise<CellView[]>;
  getCellInput(sheet: number, row: number, col: number): Promise<string>;
  setCell(sheet: number, row: number, col: number, input: string): Promise<void>;
  clearRanges(sheet: number, ranges: RangeArg[]): Promise<void>;
  selectionStats(sheet: number, ranges: RangeArg[]): Promise<StatsView>;
  /** Shows the xlsx file dialog and opens the file; null if cancelled. */
  openWorkbook(): Promise<OpenedView | null>;
  /** Calls `cb` when the background full recalculation finishes. Returns an unsubscribe function. */
  onRecalculated(cb: (done: RecalcDone) => void): Promise<() => void>;
  /** Dev only: fills fake data to test scrolling. */
  debugFillRows(sheet: number, rows: number): Promise<void>;
}
