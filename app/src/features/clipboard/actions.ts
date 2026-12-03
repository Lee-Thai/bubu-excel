// Copy, cut, paste and Paste Special on the current selection. The work is done in Rust
// (system clipboard + engine); here we only pick the range and refresh the grid.
import { backend } from "../../shared/api/backend";
import type { PasteMode, RangeArg } from "../../shared/api/types";
import { selectionRange } from "../../shared/state/selection";
import { useWorkbook } from "../../shared/state/workbook";
import { gridController } from "../grid/registry";

function current(): { sheet: number; range: RangeArg } {
  const st = useWorkbook.getState();
  const range = selectionRange(st.selection);
  const ctl = gridController();
  return { sheet: st.sheet, range: ctl && st.selection.mode === "cells" ? ctl.merged.expand(range) : range };
}

/** ⌘C / ⌘X: copies the selection and marks it with a dashed frame. */
export async function copySelection(cut: boolean) {
  const st = useWorkbook.getState();
  const { sheet, range } = current();
  try {
    await backend.copyRange(sheet, range, cut);
    useWorkbook.setState({ copied: { sheet, range, cut } });
  } catch (e) {
    st.reportError(e);
  }
}

/** ⌘V and Paste Special: pastes at the selection, then selects what was pasted. */
export async function pasteSelection(mode: PasteMode) {
  const st = useWorkbook.getState();
  if (st.editing) await st.commitEdit(null);
  const { sheet, range } = current();
  try {
    const pasted = await backend.pasteRange(sheet, range, mode);
    if (!pasted) return;
    const copied = useWorkbook.getState().copied;
    const active = { row: pasted.firstRow, col: pasted.firstCol };
    useWorkbook.setState({
      dirty: true,
      // A cut is pasted only once.
      copied: copied?.cut ? null : copied,
      selection: { active, anchor: active, focus: { row: pasted.lastRow, col: pasted.lastCol }, mode: "cells" },
    });
    st.dataChanged();
    st.layoutChanged();
  } catch (e) {
    st.reportError(e);
  }
}

/** Esc, or the user edited a cell: drop the dashed frame (and a pending cut). */
export function clearCopied() {
  const copied = useWorkbook.getState().copied;
  if (!copied) return;
  useWorkbook.setState({ copied: null });
  if (copied.cut) void backend.forgetCopy();
}
