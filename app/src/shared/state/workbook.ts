// UI state shared by the grid, formula bar, sheet tabs and status bar.
import { create } from "zustand";
import { backend } from "../api/backend";
import type { RecalcDone, SheetInfo } from "../api/types";
import { single, type Pos, type Selection } from "./selection";

/** type: started by typing (arrow keys commit and move);
 *  edit: F2 or double-click (arrow keys move the text caret);
 *  formula-bar: typing in the formula bar. */
export type EditSource = "type" | "edit" | "formula-bar";

export interface Editing extends Pos {
  text: string;
  source: EditSource;
}

interface WorkbookState {
  /** Name of the open file, null for a new workbook. */
  fileName: string | null;
  /** Work in progress shown in the status bar (opening a file, background recalculation). */
  busy: "opening" | "recalculating" | null;
  /** Result of the self-check against Excel for the most recently opened file. */
  check: RecalcDone | null;
  /** Bumped when the grid must scroll to the active cell (e.g. clicking a mismatching cell). */
  revealVersion: number;
  sheet: number;
  sheets: SheetInfo[];
  selection: Selection;
  editing: Editing | null;
  /** Bumped whenever data changes so the grid, formula bar and status bar reload. */
  dataVersion: number;
  error: string | null;

  loadSheets(): Promise<void>;
  /** Open-xlsx dialog. */
  openFile(): Promise<void>;
  /** The background recalculation finished: reload the data. */
  recalculated(done: RecalcDone): void;
  /** Switches sheet, selects the cell and scrolls to it. */
  goToCell(sheet: number, row: number, col: number): void;
  setSheet(index: number): void;
  setSelection(sel: Selection): void;
  startEdit(text: string, source: EditSource): void;
  updateEdit(text: string): void;
  cancelEdit(): void;
  /** Commits the cell being edited, then moves to selection `next` (if any). */
  commitEdit(next: Selection | null): Promise<void>;
  dataChanged(): void;
  reportError(e: unknown): void;
}

/** The first visible sheet (0 if every sheet is hidden). */
export function firstVisibleSheet(sheets: SheetInfo[]): number {
  return sheets.find((s) => !s.hidden)?.index ?? 0;
}

export const useWorkbook = create<WorkbookState>((set, get) => ({
  fileName: null,
  busy: null,
  check: null,
  revealVersion: 0,
  sheet: 0,
  sheets: [],
  selection: single({ row: 1, col: 1 }),
  editing: null,
  dataVersion: 0,
  error: null,

  async loadSheets() {
    try {
      set({ sheets: await backend.sheetList() });
    } catch (e) {
      get().reportError(e);
    }
  },
  async openFile() {
    if (get().busy === "opening") return;
    if (get().editing) await get().commitEdit(null);
    set({ busy: "opening" });
    try {
      const opened = await backend.openWorkbook();
      if (!opened) {
        set({ busy: null });
        return;
      }
      const sheets = await backend.sheetList();
      set({
        fileName: opened.fileName,
        sheets,
        sheet: firstVisibleSheet(sheets),
        selection: single({ row: 1, col: 1 }),
        editing: null,
        busy: "recalculating",
        check: null,
      });
      get().dataChanged();
    } catch (e) {
      set({ busy: null });
      get().reportError(e);
    }
  },
  recalculated(done) {
    set({ busy: null, check: done.checked ? done : null });
    get().dataChanged();
  },
  goToCell(sheet, row, col) {
    set({
      sheet,
      selection: single({ row, col }),
      editing: null,
      revealVersion: get().revealVersion + 1,
    });
  },
  setSheet(index) {
    set({ sheet: index, selection: single({ row: 1, col: 1 }), editing: null });
  },
  setSelection(sel) {
    set({ selection: sel });
  },
  startEdit(text, source) {
    const { active } = get().selection;
    set({ editing: { row: active.row, col: active.col, text, source } });
  },
  updateEdit(text) {
    const editing = get().editing;
    if (editing) set({ editing: { ...editing, text } });
  },
  cancelEdit() {
    set({ editing: null });
  },
  async commitEdit(next) {
    const { editing, sheet } = get();
    if (!editing) return;
    set({ editing: null, ...(next ? { selection: next } : {}) });
    try {
      await backend.setCell(sheet, editing.row, editing.col, editing.text.normalize("NFC"));
      get().dataChanged();
    } catch (e) {
      get().reportError(e);
    }
  },
  dataChanged() {
    set({ dataVersion: get().dataVersion + 1 });
  },
  reportError(e) {
    // The error dialog comes in Sprint 5; log to the console for now.
    console.error(e);
    set({ error: e instanceof Error ? e.message : String(e) });
  },
}));
