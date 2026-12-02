// Trạng thái giao diện dùng chung giữa lưới, thanh công thức, tab sheet và thanh trạng thái.
import { create } from "zustand";
import { backend } from "../api/backend";
import type { SheetInfo } from "../api/types";
import { single, type Pos, type Selection } from "./selection";

/** type: bắt đầu bằng gõ phím (mũi tên sẽ ghi và di chuyển);
 *  edit: F2 hoặc bấm đúp (mũi tên di chuyển con trỏ chữ);
 *  formula-bar: đang gõ ở thanh công thức. */
export type EditSource = "type" | "edit" | "formula-bar";

export interface Editing extends Pos {
  text: string;
  source: EditSource;
}

interface WorkbookState {
  sheet: number;
  sheets: SheetInfo[];
  selection: Selection;
  editing: Editing | null;
  /** Tăng mỗi khi dữ liệu đổi để lưới, thanh công thức, thanh trạng thái tải lại. */
  dataVersion: number;
  error: string | null;

  loadSheets(): Promise<void>;
  setSheet(index: number): void;
  setSelection(sel: Selection): void;
  startEdit(text: string, source: EditSource): void;
  updateEdit(text: string): void;
  cancelEdit(): void;
  /** Ghi ô đang sửa rồi chuyển sang vùng chọn `next` (nếu có). */
  commitEdit(next: Selection | null): Promise<void>;
  dataChanged(): void;
  reportError(e: unknown): void;
}

export const useWorkbook = create<WorkbookState>((set, get) => ({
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
    // Hộp thoại báo lỗi làm ở Sprint 5; tạm ghi ra console.
    console.error(e);
    set({ error: e instanceof Error ? e.message : String(e) });
  },
}));
