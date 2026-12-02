// Kiểu dữ liệu trao đổi với Rust (khớp app/src-tauri/src/commands.rs).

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
  /** Chỉ bản dev: điền dữ liệu giả để thử cuộn. */
  debugFillRows(sheet: number, rows: number): Promise<void>;
}
