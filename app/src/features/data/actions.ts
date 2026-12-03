// Data menu: sort and AutoFilter. The engine decides the rows (bubu-engine sort.rs, filter.rs).
import { backend } from "../../shared/api/backend";
import { selectionRange } from "../../shared/state/selection";
import { useWorkbook } from "../../shared/state/workbook";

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

/** Sorts the data around the selection by the active cell's column (or `col`). */
export async function sortSelection(descending: boolean, col?: number) {
  const st = useWorkbook.getState();
  const range = selectionRange(st.selection);
  await run((sheet) => backend.sortRange(sheet, range, col ?? st.selection.active.col, descending));
}

/** Turns the AutoFilter on over the data around the selection, or off. */
export async function toggleFilter() {
  const range = selectionRange(useWorkbook.getState().selection);
  await run((sheet) => backend.toggleFilter(sheet, range));
}

/** Hides the rows showing `hidden` in column `col`. */
export async function filterColumn(col: number, hidden: string[]) {
  await run((sheet) => backend.filterColumn(sheet, col, hidden));
}
