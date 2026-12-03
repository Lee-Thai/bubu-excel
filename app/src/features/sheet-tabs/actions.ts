// Sheet operations from the tab bar. Each is one undo step in the engine.
import { backend } from "../../shared/api/backend";
import { vi } from "../../shared/i18n/vi";
import { firstVisibleSheet, useWorkbook } from "../../shared/state/workbook";
import { single } from "../../shared/state/selection";

/** Runs a sheet command, then reloads the tabs and shows `show(sheets)` (default: the current sheet if still visible). */
async function run(action: () => Promise<number | void>, show?: (result: number | void) => number) {
  const st = useWorkbook.getState();
  if (st.editing) await st.commitEdit(null);
  try {
    const result = await action();
    const sheets = await backend.sheetList();
    let sheet = show ? show(result) : st.sheet;
    if (!sheets.some((s) => s.index === sheet && !s.hidden)) sheet = firstVisibleSheet(sheets);
    const switched = sheet !== useWorkbook.getState().sheet;
    useWorkbook.setState({ sheets, sheet, dirty: true, ...(switched ? { selection: single({ row: 1, col: 1 }), editing: null } : {}) });
    st.dataChanged();
    st.layoutChanged();
  } catch (e) {
    st.reportError(e);
  }
}

export async function addSheet() {
  const after = useWorkbook.getState().sheet;
  await run(
    () => backend.addSheet(after),
    (index) => index as number,
  );
}

/** Asks first; warns when formulas in other sheets use this one (they would become #REF!). */
export async function deleteSheet(sheet: number) {
  const st = useWorkbook.getState();
  const name = st.sheets.find((s) => s.index === sheet)?.name ?? "";
  try {
    const refs = await backend.sheetReferences(sheet);
    const message = refs > 0 ? vi.sheetTabs.deleteUsed(name, refs) : vi.sheetTabs.deleteAsk(name);
    if (!(await backend.askConfirm(message, vi.sheetTabs.deleteOk, vi.format.cancel))) return;
  } catch (e) {
    st.reportError(e);
    return;
  }
  await run(() => backend.deleteSheet(sheet), () => Math.max(0, sheet - 1));
}

export async function renameSheet(sheet: number, name: string) {
  const old = useWorkbook.getState().sheets.find((s) => s.index === sheet)?.name;
  if (!name.trim() || name.trim() === old) return;
  await run(() => backend.renameSheet(sheet, name.trim()));
}

/** Moves the sheet to position `to`; the moved sheet stays selected. */
export async function moveSheet(from: number, to: number) {
  if (from === to) return;
  await run(() => backend.moveSheet(from, to), () => to);
}

export async function setSheetHidden(sheet: number, hidden: boolean) {
  await run(() => backend.setSheetHidden(sheet, hidden), hidden ? undefined : () => sheet);
}

export async function setSheetColor(sheet: number, color: string | null) {
  await run(() => backend.setSheetColor(sheet, color));
}
