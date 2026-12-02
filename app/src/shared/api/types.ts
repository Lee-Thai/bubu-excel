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
  /** Sheet ẩn trong file xlsx: không hiện tab. */
  hidden: boolean;
}

export interface OpenedView {
  fileName: string;
}

export interface ValueView {
  kind: "empty" | "number" | "text" | "bool" | "error";
  text: string;
}

/** Ô engine tính khác giá trị Excel đã lưu trong file. */
export interface MismatchView {
  sheet: number;
  row: number;
  col: number;
  excel: ValueView;
  engine: ValueView;
}

/** Kết quả tính lại chạy nền sau khi mở file (khớp app/src-tauri/src/workbook_file.rs). */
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
  /** Hộp thoại chọn file xlsx rồi mở; null nếu bấm Huỷ. */
  openWorkbook(): Promise<OpenedView | null>;
  /** Gọi `cb` khi bản tính lại toàn bộ chạy nền đã xong. Trả hàm huỷ đăng ký. */
  onRecalculated(cb: (done: RecalcDone) => void): Promise<() => void>;
  /** Chỉ bản dev: điền dữ liệu giả để thử cuộn. */
  debugFillRows(sheet: number, rows: number): Promise<void>;
}
