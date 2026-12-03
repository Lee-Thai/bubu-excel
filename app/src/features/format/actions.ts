// Formatting actions on the current selection (toolbar, menu, shortcuts, Format Cells dialog).
import { backend } from "../../shared/api/backend";
import type { BorderLine, CellStyle, RangeArg, StylePatch } from "../../shared/api/types";
import { vi } from "../../shared/i18n/vi";
import { selectionRange } from "../../shared/state/selection";
import { useWorkbook } from "../../shared/state/workbook";
import { gridController } from "../grid/registry";
import { refitRows } from "../grid/autofit";

function current(): { sheet: number; range: RangeArg } {
  const st = useWorkbook.getState();
  const range = selectionRange(st.selection);
  const ctl = gridController();
  return { sheet: st.sheet, range: ctl && st.selection.mode === "cells" ? ctl.merged.expand(range) : range };
}

/** Style of the active cell (for the toolbar and dialog). */
export async function activeStyle(): Promise<CellStyle> {
  const st = useWorkbook.getState();
  return backend.cellStyle(st.sheet, st.selection.active.row, st.selection.active.col);
}

export async function applyStyle(patch: StylePatch) {
  const st = useWorkbook.getState();
  if (st.editing) await st.commitEdit(null);
  const { sheet, range } = current();
  try {
    await backend.applyStyle(sheet, [range], patch);
    useWorkbook.setState({ dirty: true });
    st.dataChanged();
    const ctl = gridController();
    const affectsHeight = patch.wrap !== undefined || patch.fontSize !== undefined || patch.fontName !== undefined;
    // Turning wrap on grows even rows sized by hand, so no text is cut off (only grows, never shrinks).
    if (ctl && affectsHeight)
      await refitRows(ctl, range.firstRow, range.lastRow, patch.wrap === true);
  } catch (e) {
    st.reportError(e);
  }
}

/** Toggles a font flag based on the active cell (like Excel's B/I/U buttons). */
export async function toggle(flag: "bold" | "italic" | "underline" | "strike" | "wrap") {
  const s = await activeStyle().catch(() => null);
  if (s) await applyStyle({ [flag]: !s[flag] });
}

export type BorderPreset = "all" | "outside" | "bottom" | "thickBottom" | "none";

/** Applies a border preset to the selection. Inner lines go on every cell; outer ones only on the edges. */
export async function applyBorders(preset: BorderPreset, line: BorderLine = { style: "thin", color: null }) {
  const st = useWorkbook.getState();
  const { sheet, range: r } = current();
  const edge = (first: number, last: number) => ({ ...r, ...(first ? { firstRow: first, lastRow: last } : {}) });
  const calls: [RangeArg, StylePatch][] = [];
  if (preset === "none") {
    calls.push([r, { borderLeft: null, borderRight: null, borderTop: null, borderBottom: null }]);
  } else if (preset === "all") {
    calls.push([r, { borderLeft: line, borderRight: line, borderTop: line, borderBottom: line }]);
  } else if (preset === "bottom" || preset === "thickBottom") {
    const l = preset === "thickBottom" ? { ...line, style: "thick" as const } : line;
    calls.push([edge(r.lastRow, r.lastRow), { borderBottom: l }]);
  } else {
    calls.push([edge(r.firstRow, r.firstRow), { borderTop: line }]);
    calls.push([edge(r.lastRow, r.lastRow), { borderBottom: line }]);
    calls.push([{ ...r, lastCol: r.firstCol }, { borderLeft: line }]);
    calls.push([{ ...r, firstCol: r.lastCol }, { borderRight: line }]);
  }
  try {
    for (const [range, patch] of calls) await backend.applyStyle(sheet, [range], patch);
    useWorkbook.setState({ dirty: true });
    st.dataChanged();
  } catch (e) {
    st.reportError(e);
  }
}

export type MergeMode = "center" | "across" | "cells";

/** Merge button: unmerges if the selection holds merged cells, otherwise merges and centers. */
export async function toggleMerge() {
  const { range } = current();
  const ctl = gridController();
  if (ctl && ctl.merged.overlapping(range).length > 0) await unmergeSelection();
  else await mergeSelection("center");
}

/**
 * Merges the selection like Excel: "center" (Merge & Center), "across" (each row of the
 * selection on its own) or "cells" (no alignment change). Asks first if values would be lost.
 */
export async function mergeSelection(mode: MergeMode) {
  const st = useWorkbook.getState();
  if (st.editing) await st.commitEdit(null);
  const { sheet, range } = current();
  const parts =
    mode === "across"
      ? Array.from({ length: range.lastRow - range.firstRow + 1 }, (_, i) => ({ ...range, firstRow: range.firstRow + i, lastRow: range.firstRow + i }))
      : [range];
  const merges = parts.filter((r) => r.firstCol !== r.lastCol || r.firstRow !== r.lastRow);
  if (!merges.length) return;
  try {
    let loses = false;
    for (const r of merges) if (!loses && (await backend.mergeLosesData(sheet, r))) loses = true;
    if (loses && !(await backend.askConfirm(vi.format.mergeLosesData, vi.format.mergeOk, vi.format.cancel))) return;
    // Merged cells already inside the selection are replaced by the new merge.
    await backend.unmergeCells(sheet, range);
    for (const r of merges) await backend.mergeCells(sheet, r);
    if (mode === "center") await backend.applyStyle(sheet, [range], { hAlign: "center" });
    useWorkbook.setState({ dirty: true });
    st.dataChanged();
    st.layoutChanged();
  } catch (e) {
    st.reportError(e);
  }
}

/** Splits every merged cell that touches the selection. */
export async function unmergeSelection() {
  const st = useWorkbook.getState();
  if (st.editing) await st.commitEdit(null);
  const { sheet, range } = current();
  try {
    await backend.unmergeCells(sheet, range);
    useWorkbook.setState({ dirty: true });
    st.dataChanged();
    st.layoutChanged();
  } catch (e) {
    st.reportError(e);
  }
}
