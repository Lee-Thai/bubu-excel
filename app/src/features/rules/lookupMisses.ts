// Rows of the current sheet whose VLOOKUP/MATCH/XLOOKUP did not find its key
// (bubu-engine lookup_misses.rs). The grid tints them; the status bar counts them.
import { create } from "zustand";
import { backend } from "../../shared/api/backend";
import { useWorkbook } from "../../shared/state/workbook";

interface MissState {
  /** `book:sheet:dataVersion` the rows were loaded for. */
  key: string;
  sheet: number;
  rows: number[];
  /** Same rows, for drawing. */
  set: Set<number>;
  cells: number;
  load(key: string, sheet: number): Promise<void>;
}

export const useLookupMisses = create<MissState>((set, get) => ({
  key: "",
  sheet: -1,
  rows: [],
  set: new Set(),
  cells: 0,
  async load(key, sheet) {
    if (get().key === key) return;
    set({ key });
    try {
      const m = await backend.lookupMisses(sheet);
      if (get().key === key) set({ sheet, rows: m.rows, set: new Set(m.rows), cells: m.cells });
    } catch {
      // Only a hint: the next change tries again.
      if (get().key === key) set({ sheet, rows: [], set: new Set(), cells: 0 });
    }
  },
}));

/** The first missing row after `row` (wrapping around), or null. */
export function nextMissRow(rows: number[], row: number): number | null {
  if (rows.length === 0) return null;
  return rows.find((r) => r > row) ?? rows[0];
}

/** Selects the next row of the current sheet whose lookup key was not found. */
export function goToNextMiss() {
  const st = useWorkbook.getState();
  const m = useLookupMisses.getState();
  if (m.sheet !== st.sheet) return;
  const row = nextMissRow(m.rows, st.selection.active.row);
  if (row !== null) st.goToCell(st.sheet, row, st.selection.active.col);
}
