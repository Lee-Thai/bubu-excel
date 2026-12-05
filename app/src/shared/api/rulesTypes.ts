// Types of conditional formatting, data validation, lookup misses and Find
// (must match bubu-model cond.rs / validation.rs and app/src-tauri rules_cmds.rs, find_cmds.rs).

export type CompareOp = "greater" | "greaterOrEqual" | "less" | "lessOrEqual" | "equal" | "notEqual" | "between" | "notBetween";

export type CondRule =
  | { kind: "duplicate" }
  | { kind: "unique" }
  | { kind: "compare"; op: CompareOp; value: string; value2?: string }
  | { kind: "formula"; formula: string }
  | { kind: "dataBar"; color: string }
  | { kind: "other"; name: string };

export interface CondHighlight {
  fill: string | null;
  fontColor: string | null;
  bold: boolean;
}

export interface CondFormat {
  index: number;
  /** "A1:B10 D2:D20" */
  range: string;
  rule: CondRule;
  highlight: CondHighlight | null;
}

/** A data bar to draw in a cell: the bar runs from `axis` to `value` (0..1 of the width). */
export interface DataBar {
  color: string;
  negativeColor: string;
  value: number;
  axis: number;
  gradient: boolean;
  showValue: boolean;
}

export type ValidationKind = "any" | "list" | "whole" | "decimal" | "date" | "time" | "textLength" | "custom";
export type ErrorStyle = "stop" | "warning" | "information";

export interface Validation {
  range: string;
  kind: ValidationKind;
  op: CompareOp;
  value1: string;
  value2: string;
  allowBlank: boolean;
  dropdown: boolean;
  showInput: boolean;
  promptTitle: string;
  prompt: string;
  showError: boolean;
  errorStyle: ErrorStyle;
  errorTitle: string;
  error: string;
}

/** An item of a drop-down list: the text shown, and what to type to enter it. */
export interface ListItem {
  text: string;
  input: string;
}

/** Lookup formulas of a sheet whose key was not found. */
export interface LookupMisses {
  rows: number[];
  cells: number;
}

export interface FindArgs {
  matchCase: boolean;
  /** "đức" and "duc" differ. */
  matchMarks: boolean;
  wholeCell: boolean;
  /** Search what was typed (formulas) rather than the text shown. */
  inFormulas: boolean;
}

export interface CellRef {
  sheet: number;
  row: number;
  col: number;
}

export interface Found {
  cells: CellRef[];
  total: number;
}

export interface Replaced {
  cells: number;
  /** Formulas left alone because the replacement would break them. */
  skipped: number;
}
