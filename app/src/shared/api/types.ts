// Data types exchanged with Rust (must match app/src-tauri/src/commands.rs).
import type { CellRef, CondFormat, CondHighlight, CondRule, DataBar, ErrorStyle, FindArgs, Found, ListItem, LookupMisses, Replaced, Validation } from "./rulesTypes";

export type * from "./rulesTypes";
export type * from "./printTypes";
import type { PrintBackend } from "./printTypes";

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
  /** Data bar from conditional formatting. */
  bar?: DataBar;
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
  | "hair"
  | "dashed"
  | "mediumDashed"
  | "dashDot"
  | "mediumDashDot"
  | "dashDotDot"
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
  /** Rows/columns kept in place while scrolling (0 = none). */
  frozenRows: number;
  frozenCols: number;
}

export interface RangeArg {
  firstRow: number;
  firstCol: number;
  lastRow: number;
  lastCol: number;
}

export interface SheetInfo {
  index: number;
  /** Stays the same when the sheet is renamed or moved. */
  id: number;
  name: string;
  /** Sheet hidden in the xlsx file: no tab is shown. */
  hidden: boolean;
  /** Tab colour "#RRGGBB". */
  color: string | null;
}

export interface OpenedView {
  fileName: string;
  /** A background recalculation was started (not for an .xls file, computed while opening). */
  recalculating: boolean;
  /** .xls only: formulas kept as their last value because the engine cannot read them. */
  formulasAsValues: number | null;
  /** Parts of the file a save over it would drop (keys of vi.alerts.parts). */
  unsupported: string[];
}

export interface SavedView {
  fileName: string;
}

/** Why a typed value was refused (syntax, missingSheet, partOfArray, invalid) or a warning after writing it (circular). */
export type FormulaIssue =
  | { kind: "syntax" }
  | { kind: "missingSheet"; sheet: string }
  | { kind: "partOfArray" }
  | { kind: "circular" }
  /** Refused by the cell's data validation; for warning/information the user may write it anyway (`force`). */
  | { kind: "invalid"; style: ErrorStyle; title: string; message: string };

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

/** What Paste Special pastes (must match app/src-tauri/src/clip_cmds.rs). */
export type PasteMode = "all" | "values" | "formulas" | "formats";

export interface HistoryView {
  canUndo: boolean;
  canRedo: boolean;
}

/** AutoFilter of a sheet: the ▾ buttons go on its first row (must match data_cmds.rs). */
export interface FilterView extends RangeArg {
  /** Columns with criteria. */
  filtered: number[];
}

export interface FilterValue {
  text: string;
  shown: boolean;
}

export interface Backend extends PrintBackend {
  sheetList(): Promise<SheetInfo[]>;
  getRange(sheet: number, range: RangeArg): Promise<RangeData>;
  sheetLayout(sheet: number): Promise<LayoutView>;
  cellStyle(sheet: number, row: number, col: number): Promise<CellStyle>;
  applyStyle(sheet: number, ranges: RangeArg[], patch: StylePatch): Promise<void>;
  mergeLosesData(sheet: number, range: RangeArg): Promise<boolean>;
  /** Merges the range (centered if `center`), replacing merged cells inside it. */
  mergeCells(sheet: number, range: RangeArg, center: boolean): Promise<void>;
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
  /** The formula of the dynamic array spilled into the cell, null for other cells. */
  getSpillFormula(sheet: number, row: number, col: number): Promise<string | null>;
  /** `force` writes a value that a warning/information validation rule refused. */
  setCell(sheet: number, row: number, col: number, input: string, force?: boolean): Promise<FormulaIssue | null>;
  clearRanges(sheet: number, ranges: RangeArg[]): Promise<void>;
  selectionStats(sheet: number, ranges: RangeArg[]): Promise<StatsView>;
  /** Shows the xlsx file dialog and opens the file; null if cancelled. */
  openWorkbook(): Promise<OpenedView | null>;
  /** Opens the workbook at `path` (a file double-clicked in Finder/Explorer). */
  openWorkbookAt(path: string): Promise<OpenedView>;
  /** The double-clicked file waiting to be opened, if any (taking it clears it). */
  takePendingOpen(): Promise<string | null>;
  /** A double-clicked file is waiting: call `takePendingOpen`. */
  onOpenFile(cb: () => void): Promise<() => void>;
  /** Calls `cb` when the background full recalculation finishes. Returns an unsubscribe function. */
  onRecalculated(cb: (done: RecalcDone) => void): Promise<() => void>;
  /** The window is closing or the app quitting with unsaved changes: ask, then `quitApp` or do nothing. */
  onCloseRequested(cb: () => void): Promise<() => void>;
  quitApp(): Promise<void>;
  /** Copies (or cuts) the range to the system clipboard. */
  copyRange(sheet: number, range: RangeArg, cut: boolean): Promise<void>;
  /** Pastes the clipboard at the range; returns the pasted range, or null. */
  pasteRange(sheet: number, range: RangeArg, mode: PasteMode): Promise<RangeArg | null>;
  forgetCopy(): Promise<void>;
  /** Fill handle: fills `target` (the source grown in one direction) from `source`. */
  autoFill(sheet: number, source: RangeArg, target: RangeArg): Promise<void>;
  /** Inserts `count` rows/columns before `at`. */
  insertCells(sheet: number, axis: "rows" | "cols", at: number, count: number): Promise<void>;
  deleteCells(sheet: number, axis: "rows" | "cols", at: number, count: number): Promise<void>;
  setHidden(sheet: number, axis: "rows" | "cols", first: number, last: number, hidden: boolean): Promise<void>;
  /** Freezes the first `rows` rows and `cols` columns (0, 0 unfreezes). */
  setFrozen(sheet: number, rows: number, cols: number): Promise<void>;
  /** Adds an empty sheet after `after`; returns its index. */
  addSheet(after: number): Promise<number>;
  /** Number of formulas in other sheets that use this sheet. */
  sheetReferences(sheet: number): Promise<number>;
  deleteSheet(sheet: number): Promise<void>;
  renameSheet(sheet: number, name: string): Promise<void>;
  moveSheet(from: number, to: number): Promise<void>;
  setSheetHidden(sheet: number, hidden: boolean): Promise<void>;
  setSheetColor(sheet: number, color: string | null): Promise<void>;
  /** Sorts the data around the selection (or the selected range) by column `col`. */
  sortRange(sheet: number, range: RangeArg, col: number, descending: boolean): Promise<void>;
  /** Turns the AutoFilter off, or on over the data around the selection. */
  toggleFilter(sheet: number, range: RangeArg): Promise<void>;
  autoFilter(sheet: number): Promise<FilterView | null>;
  filterValues(sheet: number, col: number): Promise<FilterValue[]>;
  /** Hides rows showing `hidden` in column `col` (empty clears the column's criteria). */
  filterColumn(sheet: number, col: number, hidden: string[]): Promise<void>;
  condFormats(sheet: number): Promise<CondFormat[]>;
  addCondFormat(sheet: number, ranges: RangeArg[], rule: CondRule, highlight: CondHighlight): Promise<void>;
  deleteCondFormat(sheet: number, index: number): Promise<void>;
  validations(sheet: number): Promise<Validation[]>;
  validationAt(sheet: number, row: number, col: number): Promise<Validation | null>;
  /** Puts `rule` on the ranges, or removes their validation when null. */
  setValidation(sheet: number, ranges: RangeArg[], rule: Validation | null): Promise<void>;
  /** The ▾ list of a cell, or null. */
  validationList(sheet: number, row: number, col: number): Promise<ListItem[] | null>;
  lookupMisses(sheet: number): Promise<LookupMisses>;
  findCells(sheets: number[], query: string, opts: FindArgs): Promise<Found>;
  /** Replaces in `cells`, or in every match of `sheets` when null. */
  replaceCells(sheets: number[], cells: CellRef[] | null, query: string, replacement: string, opts: FindArgs): Promise<Replaced>;
  historyState(): Promise<HistoryView>;
  /** Undoes the last edit; false if there was nothing to undo. */
  undo(): Promise<boolean>;
  redo(): Promise<boolean>;
  /** Dev only: fills fake data to test scrolling. */
  debugFillRows(sheet: number, rows: number): Promise<void>;
}
