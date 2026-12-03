// UI state shared by the grid, formula bar, sheet tabs and status bar.
import { create } from "zustand";
import { backend } from "../api/backend";
import type { RangeArg, RecalcDone, SavedView, SheetInfo } from "../api/types";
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
  busy: "opening" | "recalculating" | "saving" | null;
  /** Result of the self-check against Excel for the most recently opened file. */
  check: RecalcDone | null;
  /** Bumped when the grid must scroll to the active cell (e.g. clicking a mismatching cell). */
  revealVersion: number;
  sheet: number;
  sheets: SheetInfo[];
  /** Bumped when another file is opened (sheet ids start over). */
  book: number;
  selection: Selection;
  editing: Editing | null;
  /** Bumped whenever data changes so the grid, formula bar and status bar reload. */
  dataVersion: number;
  /** Bumped when column widths, row heights or merged cells change (the grid reloads the layout). */
  layoutVersion: number;
  /** Changed since the last open or save. */
  dirty: boolean;
  canUndo: boolean;
  canRedo: boolean;
  /** Range last copied or cut (dashed frame on the grid), until Esc or an edit. */
  copied: { sheet: number; range: RangeArg; cut: boolean } | null;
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
  layoutChanged(): void;
  /** Undo (⌘Z) or redo (⇧⌘Z / ⌘Y) the last edit. */
  undo(): Promise<void>;
  redo(): Promise<void>;
  /** Save (⌘S): over the open file, or Save As for a new workbook. */
  saveFile(): Promise<void>;
  /** Save As (⇧⌘S). */
  saveFileAs(): Promise<void>;
  reportError(e: unknown): void;
}

type Get = () => WorkbookState;
type Set = (partial: Partial<WorkbookState>) => void;

async function save(get: Get, set: Set, run: () => Promise<SavedView | null>) {
  if (get().busy === "saving") return;
  if (get().editing) await get().commitEdit(null);
  const before = get().busy;
  set({ busy: "saving" });
  try {
    const saved = await run();
    if (saved) set({ fileName: saved.fileName, dirty: false });
  } catch (e) {
    get().reportError(e);
  } finally {
    set({ busy: get().busy === "saving" ? (before === "recalculating" ? before : null) : get().busy });
  }
}

async function refreshHistory(set: Set) {
  try {
    const h = await backend.historyState();
    set({ canUndo: h.canUndo, canRedo: h.canRedo });
  } catch {
    // Only enables the buttons; the next edit tries again.
  }
}

/** Undo or redo, then reload everything: a step can change cells, sizes and sheets. */
async function step(get: Get, set: Set, run: () => Promise<boolean>) {
  // Like Excel, undo while typing in a cell just drops the typing.
  if (get().editing) {
    get().cancelEdit();
    return;
  }
  try {
    if (!(await run())) return;
    const sheets = await backend.sheetList();
    const sheet = sheets.some((s) => s.index === get().sheet && !s.hidden) ? get().sheet : firstVisibleSheet(sheets);
    set({ sheets, sheet, dirty: true });
    get().dataChanged();
    get().layoutChanged();
  } catch (e) {
    get().reportError(e);
  }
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
  book: 0,
  selection: single({ row: 1, col: 1 }),
  editing: null,
  dataVersion: 0,
  layoutVersion: 0,
  dirty: false,
  canUndo: false,
  canRedo: false,
  copied: null,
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
      // A small file can finish its background recalculation before we get here:
      // recalculated() then already cleared "opening", so keep its result.
      const recalcDone = get().busy !== "opening";
      set({
        fileName: opened.fileName,
        sheets,
        book: get().book + 1,
        sheet: firstVisibleSheet(sheets),
        selection: single({ row: 1, col: 1 }),
        editing: null,
        busy: recalcDone ? null : "recalculating",
        check: recalcDone ? get().check : null,
        dirty: false,
        copied: null,
      });
      get().dataChanged();
      get().layoutChanged();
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
    // Like Excel, editing a cell drops the copy frame and cancels a pending cut.
    const copied = get().copied;
    if (copied) {
      set({ copied: null });
      if (copied.cut) void backend.forgetCopy();
    }
    try {
      await backend.setCell(sheet, editing.row, editing.col, editing.text.normalize("NFC"));
      set({ dirty: true });
      get().dataChanged();
    } catch (e) {
      get().reportError(e);
    }
  },
  dataChanged() {
    set({ dataVersion: get().dataVersion + 1 });
    void refreshHistory(set);
  },
  layoutChanged() {
    set({ layoutVersion: get().layoutVersion + 1 });
    void refreshHistory(set);
  },
  async undo() {
    await step(get, set, () => backend.undo());
  },
  async redo() {
    await step(get, set, () => backend.redo());
  },
  async saveFile() {
    await save(get, set, () => backend.saveWorkbook());
  },
  async saveFileAs() {
    await save(get, set, () => backend.saveWorkbookAs());
  },
  reportError(e) {
    // The error dialog comes in Sprint 5; log to the console for now.
    console.error(e);
    set({ error: e instanceof Error ? e.message : String(e) });
  },
}));
