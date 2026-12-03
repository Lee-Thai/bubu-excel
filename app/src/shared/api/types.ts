// Data types exchanged with Rust (must match app/src-tauri/src/commands.rs).

export type CellKind = "number" | "text" | "bool" | "error" | "empty";

export interface CellView {
  row: number;
  col: number;
  /** Display text; "\u0001" marks where an accounting format fills the cell. */
  text: string;
  /** "empty": no value but a fill or borders to draw. */
  kind: CellKind;
  /** Index into RangeData.styles. */
  style: number;
  /** Colour picked by the number format, e.g. [Red]. */
  color?: string;
}

/** Cells of a range plus the styles they use (must match commands.rs RangeData). */
export interface RangeData {
  cells: CellView[];
  styles: CellStyle[];
}

export type HAlign = "general" | "left" | "center" | "right" | "fill" | "justify" | "centerContinuous" | "distributed";
export type VAlign = "top" | "center" | "bottom" | "justify" | "distributed";
export type LineStyle =
  | "thin"
  | "medium"
  | "thick"
  | "double"
  | "dotted"
  | "dashed"
  | "mediumDashed"
  | "dashDot"
  | "mediumDashDot"
  | "mediumDashDotDot"
  | "slantDashDot";

export interface BorderLine {
  style: LineStyle;
  /** "#RRGGBB" or null for automatic (black). */
  color: string | null;
}

export interface Borders {
  left: BorderLine | null;
  right: BorderLine | null;
  top: BorderLine | null;
  bottom: BorderLine | null;
}

/** Cell formatting (bubu-model CellStyle). Colours are "#RRGGBB". */
export interface CellStyle {
  fontName: string;
  fontSize: number;
  bold: boolean;
  italic: boolean;
  underline: boolean;
  strike: boolean;
  color: string | null;
  fill: string | null;
  hAlign: HAlign;
  vAlign: VAlign;
  wrap: boolean;
  numFmt: string;
  borders: Borders;
}

/** A formatting change: only the fields given are applied; null removes a colour or border. */
export interface StylePatch {
  fontName?: string;
  fontSize?: number;
  bold?: boolean;
  italic?: boolean;
  underline?: boolean;
  strike?: boolean;
  color?: string | null;
  fill?: string | null;
  hAlign?: HAlign;
  vAlign?: VAlign;
  wrap?: boolean;
  numFmt?: string;
  borderLeft?: BorderLine | null;
  borderRight?: BorderLine | null;
  borderTop?: BorderLine | null;
  borderBottom?: BorderLine | null;
}

/** Run of rows/columns with a stored size (pixels). */
export interface AxisView {
  first: number;
  last: number;
  size: number;
  /** Set by the user; rows without it grow to fit wrapped text. */
  custom: boolean;
  hidden: boolean;
}

export interface LayoutView {
  defaultColWidth: number;
  defaultRowHeight: number;
  columns: AxisView[];
  rows: AxisView[];
  merged: RangeArg[];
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

export type SavedView = OpenedView;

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
  getRange(sheet: number, range: RangeArg): Promise<RangeData>;
  sheetLayout(sheet: number): Promise<LayoutView>;
  cellStyle(sheet: number, row: number, col: number): Promise<CellStyle>;
  applyStyle(sheet: number, ranges: RangeArg[], patch: StylePatch): Promise<void>;
  mergeLosesData(sheet: number, range: RangeArg): Promise<boolean>;
  mergeCells(sheet: number, range: RangeArg): Promise<void>;
  unmergeCells(sheet: number, range: RangeArg): Promise<void>;
  setColWidth(sheet: number, first: number, last: number, px: number): Promise<void>;
  setRowHeight(sheet: number, first: number, last: number, px: number, custom: boolean): Promise<void>;
  /** Formats a sample number with a format code (Format Cells preview). */
  formatPreview(value: number, numFmt: string): Promise<CellView>;
  /** Saves over the open file (Save As for a new workbook); null if cancelled. */
  saveWorkbook(): Promise<SavedView | null>;
  saveWorkbookAs(): Promise<SavedView | null>;
  /** Native OK/cancel question; true when the user picks OK. */
  askConfirm(message: string, ok: string, cancel: string): Promise<boolean>;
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
