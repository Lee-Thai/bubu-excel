// UI state shared by the grid, formula bar, sheet tabs and status bar.
import { create } from "zustand";
import { backend } from "../api/backend";
import type { OpenedView, RangeArg, RecalcDone, SavedView, SheetInfo } from "../api/types";
import { vi } from "../i18n/vi";
import { a1 } from "../address";
import { single, type Pos, type Selection } from "./selection";
import { askSaveChanges, circularWarning, errorAlert, formulaRefused, openFailed, partsWouldBeLost, saveFailed, validationRefused, xlsOpened } from "./workbookAlerts";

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
  /** Parts of the open file that saving over it would drop (charts, images...); empty once saved. */
  unsupported: string[];
  canUndo: boolean;
  canRedo: boolean;
  /** Range last copied or cut (dashed frame on the grid), until Esc or an edit. */
  copied: { sheet: number; range: RangeArg; cut: boolean } | null;
  error: string | null;

  loadSheets(): Promise<void>;
  /** Open-xlsx dialog. */
  openFile(): Promise<void>;
  /** Opens the workbook at `path` (double-clicked in Finder/Explorer). */
  openPath(path: string): Promise<void>;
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
    // The saved file no longer has the unsupported parts; the original keeps them.
    if (saved) set({ fileName: saved.fileName, dirty: false, unsupported: [] });
  } catch (e) {
    console.error(e);
    set({ busy: get().busy === "saving" ? (before === "recalculating" ? before : null) : get().busy });
    if (await saveFailed()) await get().saveFileAs();
    return;
  }
  set({ busy: get().busy === "saving" ? (before === "recalculating" ? before : null) : get().busy });
}

/** Opens a workbook (dialog or path), asking first to save unsaved changes. */
async function open(get: Get, set: Set, run: () => Promise<OpenedView | null>) {
  if (get().busy === "opening") return;
  if (get().editing) await get().commitEdit(null);
  if (get().dirty && !(await saveOrDiscard(get))) return;
  set({ busy: "opening" });
  try {
    const opened = await run();
    if (!opened) {
      set({ busy: null });
      return;
    }
    const sheets = await backend.sheetList();
    // A small file can finish its background recalculation before we get here:
    // recalculated() then already cleared "opening", so keep its result.
    // An .xls file was recalculated while opening.
    const recalcDone = get().busy !== "opening" || !opened.recalculating;
    set({
      fileName: opened.fileName,
      sheets,
      book: get().book + 1,
      sheet: firstVisibleSheet(sheets),
      selection: single({ row: 1, col: 1 }),
      editing: null,
      busy: recalcDone ? null : "recalculating",
      check: recalcDone && opened.recalculating ? get().check : null,
      dirty: false,
      unsupported: opened.unsupported,
      copied: null,
    });
    get().dataChanged();
    get().layoutChanged();
    if (opened.formulasAsValues !== null) await xlsOpened(opened.formulasAsValues);
  } catch (e) {
    console.error(e);
    set({ busy: null });
    await openFailed();
  }
}

/** "Lưu thay đổi trước khi đóng?" before the open workbook is replaced or closed.
 *  Resolves true to go on (saved, or the user chose not to save). */
export async function saveOrDiscard(get: Get): Promise<boolean> {
  const answer = await askSaveChanges(get().fileName ?? vi.untitled);
  if (answer === "discard") return true;
  if (answer !== "save") return false;
  await get().saveFile();
  // Still unsaved: Save As was cancelled or saving failed.
  return !get().dirty;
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
  unsupported: [],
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
    await open(get, set, () => backend.openWorkbook());
  },
  async openPath(path) {
    await open(get, set, () => backend.openWorkbookAt(path));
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
    const text = editing.text.normalize("NFC");
    const back = (reopen: boolean) => {
      if (get().sheet !== sheet) return;
      set({ selection: single({ row: editing.row, col: editing.col }), ...(reopen ? { editing: { ...editing, text, source: "edit" as const } } : {}) });
    };
    try {
      let issue = await backend.setCell(sheet, editing.row, editing.col, text);
      if (issue?.kind === "invalid") {
        // Refused by data validation: stay on the cell; a warning may be overridden.
        const answer = await validationRefused(issue);
        if (answer !== "force") return back(answer === "retry");
        issue = await backend.setCell(sheet, editing.row, editing.col, text, true);
        if (issue?.kind === "invalid") return back(false);
      }
      if (issue && issue.kind !== "circular") {
        // Not written: stay on the cell and, like Excel, offer to go back and fix the formula.
        return back(await formulaRefused(issue, text));
      }
      set({ dirty: true });
      get().dataChanged();
      if (issue && (await circularWarning(a1(editing.row, editing.col), text))) get().goToCell(sheet, editing.row, editing.col);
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
    const parts = get().unsupported;
    if (parts.length > 0 && get().fileName !== null) {
      const answer = await partsWouldBeLost(parts);
      if (answer === "copy") return get().saveFileAs();
      if (answer !== "save") return;
    }
    await save(get, set, () => backend.saveWorkbook());
  },
  async saveFileAs() {
    await save(get, set, () => backend.saveWorkbookAs());
  },
  reportError(e) {
    console.error(e);
    const message = e instanceof Error ? e.message : String(e);
    set({ error: message });
    void errorAlert(message);
  },
}));
