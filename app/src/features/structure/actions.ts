// Rows and columns: insert, delete, hide, unhide; frozen panes. The engine does the work.
import { backend } from "../../shared/api/backend";
import { MAX_COLS, MAX_ROWS } from "../../shared/address";
import { selectionRange } from "../../shared/state/selection";
import { useWorkbook } from "../../shared/state/workbook";

export type Axis = "rows" | "cols";

/** More rows/columns than this at once is surely a whole-sheet selection by mistake. */
const MAX_AT_ONCE = 10_000;

/** The selected rows or columns (first, count), or null when the whole other axis is selected. */
function selected(axis: Axis): { first: number; count: number } | null {
  const st = useWorkbook.getState();
  const r = selectionRange(st.selection);
  const [first, last, all] = axis === "rows" ? [r.firstRow, r.lastRow, MAX_ROWS] : [r.firstCol, r.lastCol, MAX_COLS];
  const count = last - first + 1;
  if (count >= all || count > MAX_AT_ONCE) return null;
  return { first, count };
}

async function run(action: (sheet: number) => Promise<void>) {
  const st = useWorkbook.getState();
  if (st.editing) await st.commitEdit(null);
  try {
    await action(st.sheet);
    useWorkbook.setState({ dirty: true, copied: null });
    st.dataChanged();
    st.layoutChanged();
  } catch (e) {
    st.reportError(e);
  }
}

/** Inserts as many rows/columns as are selected, before the selection (like Excel). */
export async function insertAtSelection(axis: Axis) {
  const s = selected(axis);
  if (s) await run((sheet) => backend.insertCells(sheet, axis, s.first, s.count));
}

export async function deleteSelection(axis: Axis) {
  const s = selected(axis);
  if (s) await run((sheet) => backend.deleteCells(sheet, axis, s.first, s.count));
}

export async function hideSelection(axis: Axis, hidden: boolean) {
  const s = selected(axis);
  if (s) await run((sheet) => backend.setHidden(sheet, axis, s.first, s.first + s.count - 1, hidden));
}

/** Freezes rows above and columns left of the active cell; (0, 0) unfreezes. */
export async function freeze(rows: number, cols: number) {
  await run((sheet) => backend.setFrozen(sheet, rows, cols));
}

export async function freezeAtActiveCell() {
  const { active } = useWorkbook.getState().selection;
  await freeze(active.row - 1, active.col - 1);
}
