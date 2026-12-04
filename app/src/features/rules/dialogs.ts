// Which Sprint 7 dialog is open: conditional formatting, data validation, or Find / Replace.
import { create } from "zustand";
import { useWorkbook } from "../../shared/state/workbook";

export type RulesDialog = "condFormat" | "validation" | "find" | "replace";

export const useRulesDialog = create<{ open: RulesDialog | null; show(d: RulesDialog): void; hide(): void }>((set) => ({
  open: null,
  show: (d) => {
    const st = useWorkbook.getState();
    if (st.editing) void st.commitEdit(null);
    // Take focus from the grid so typing does not start editing a cell.
    (document.activeElement as HTMLElement | null)?.blur();
    set({ open: d });
  },
  hide: () => set({ open: null }),
}));

/** Runs an edit of the sheet's rules, then reloads the grid. Returns false on failure (reported). */
export async function editRules(action: (sheet: number) => Promise<unknown>): Promise<boolean> {
  const st = useWorkbook.getState();
  try {
    await action(st.sheet);
    useWorkbook.setState({ dirty: true });
    st.dataChanged();
    return true;
  } catch (e) {
    st.reportError(e);
    return false;
  }
}
