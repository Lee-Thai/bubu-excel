// Printing and export commands of the File menu, the toolbar and ⌘P, and
// page breaks at the active cell. Each works on the sheet being shown.
import { create } from "zustand";
import { backend } from "../../shared/api/backend";
import { vi } from "../../shared/i18n/vi";
import { showAlert } from "../../shared/state/alerts";
import { useWorkbook } from "../../shared/state/workbook";

const t = vi.print;

/** Whether the page setup dialog is open. */
export const usePageSetupDialog = create<{ open: boolean; show(): void; hide(): void }>((set) => ({
  open: false,
  show: () => {
    const st = useWorkbook.getState();
    if (st.editing) void st.commitEdit(null);
    (document.activeElement as HTMLElement | null)?.blur();
    set({ open: true });
  },
  hide: () => set({ open: false }),
}));

/** Commits typing first, then runs `action` on the shown sheet; errors are reported. */
async function onSheet<T>(action: (sheet: number) => Promise<T>): Promise<T | undefined> {
  const st = useWorkbook.getState();
  if (st.editing) await st.commitEdit(null);
  try {
    return await action(useWorkbook.getState().sheet);
  } catch (e) {
    useWorkbook.getState().reportError(e);
    return undefined;
  }
}

function info(title: string, message: string) {
  return showAlert({ icon: "info", title, message, buttons: [{ id: "ok", label: vi.alerts.ok, primary: true }] });
}

export async function printSheet() {
  const pages = await onSheet((s) => backend.printSheet(s));
  if (pages !== undefined) await info(t.printTitle, t.printing(pages));
}

export async function exportPdf() {
  const pages = await onSheet((s) => backend.exportPdf(s));
  if (pages != null) await info(t.doneTitle, t.exportedPdf(pages));
}

export async function exportCsv() {
  const done = await onSheet((s) => backend.exportCsv(s));
  if (done) await info(t.doneTitle, t.exportedCsv);
}

/** Page break above and left of the active cell (Excel's Insert Page Break). */
export async function insertPageBreak() {
  const { row, col } = useWorkbook.getState().selection.active;
  const done = await onSheet((s) => backend.insertPageBreak(s, row, col));
  if (done !== undefined) useWorkbook.setState({ dirty: true });
}

export async function removePageBreak() {
  const { row, col } = useWorkbook.getState().selection.active;
  const removed = await onSheet((s) => backend.removePageBreak(s, row, col));
  if (removed) useWorkbook.setState({ dirty: true });
  else if (removed === false) await info(t.removeBreak, t.noBreak);
}
