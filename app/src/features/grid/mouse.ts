// Mouse on the grid: select cells/ranges/rows/columns, drag to extend, drag to resize, double-click to edit.
import { backend } from "../../shared/api/backend";
import { useWorkbook } from "../../shared/state/workbook";
import { selectAll, selectCols, selectRows, single, type Selection } from "../../shared/state/selection";
import type { GridController } from "./controller";
import { hitTest } from "./hit";
import { COL_HEADER_H, ROW_HEADER_W } from "./theme";

type Drag =
  | { kind: "cells" | "rows" | "cols" }
  | { kind: "resize-col"; index: number; start: number; size: number }
  | { kind: "resize-row"; index: number; start: number; size: number };

const MIN_COL = 8;
const MIN_ROW = 10;

function local(ctl: GridController, e: MouseEvent) {
  const rect = ctl.scroller!.getBoundingClientRect();
  return { x: e.clientX - rect.left, y: e.clientY - rect.top };
}

/** Attaches mouse handlers to the scroll element. Returns a function that detaches them. */
export function attachMouse(ctl: GridController, focusEditor: () => void): () => void {
  const el = ctl.scroller!;
  let drag: Drag | null = null;
  let last = { x: 0, y: 0 };
  let timer = 0;

  const commitThen = (next: Selection) => {
    const st = useWorkbook.getState();
    if (st.editing) void st.commitEdit(next);
    else st.setSelection(next);
  };

  /** Auto-scrolls when a selection drag leaves the edge. Column drags only scroll horizontally, row drags only vertically
   *  (clicking a column header puts the mouse above the cells, which must not count as dragging up). */
  const autoScroll = () => {
    if (!drag) return;
    const { width, height, scrollX, scrollY } = ctl.vp;
    const horizontal = drag.kind === "cells" || drag.kind === "cols";
    const vertical = drag.kind === "cells" || drag.kind === "rows";
    const dx = !horizontal ? 0 : last.x < ROW_HEADER_W ? last.x - ROW_HEADER_W : last.x > width ? last.x - width : 0;
    const dy = !vertical ? 0 : last.y < COL_HEADER_H ? last.y - COL_HEADER_H : last.y > height ? last.y - height : 0;
    if (dx || dy) {
      ctl.setScroll(scrollX + dx, scrollY + dy);
      extend(last.x, last.y);
    }
  };

  const extend = (x: number, y: number) => {
    if (!drag) return;
    const st = useWorkbook.getState();
    const sel = st.selection;
    const col = ctl.cols.indexAt(x - ROW_HEADER_W + ctl.vp.scrollX);
    const row = ctl.rows.indexAt(y - COL_HEADER_H + ctl.vp.scrollY);
    if (drag.kind === "cells") st.setSelection({ ...sel, focus: { row, col } });
    else if (drag.kind === "rows") st.setSelection({ ...sel, focus: { row, col: sel.focus.col } });
    else if (drag.kind === "cols") st.setSelection({ ...sel, focus: { row: sel.focus.row, col } });
  };

  const onMove = (e: MouseEvent) => {
    last = local(ctl, e);
    if (!drag) return;
    // The macOS WebView sometimes drops mouseup (touchpad taps): stop dragging once no button is held.
    if (e.buttons === 0) {
      onUp();
      return;
    }
    if (drag.kind === "resize-col") {
      ctl.cols.set(drag.index, Math.max(MIN_COL, drag.size + e.clientX - drag.start));
      ctl.updateSpacer();
      ctl.requestDraw();
    } else if (drag.kind === "resize-row") {
      ctl.rows.set(drag.index, Math.max(MIN_ROW, drag.size + e.clientY - drag.start));
      ctl.updateSpacer();
      ctl.requestDraw();
    } else {
      extend(last.x, last.y);
    }
  };

  const onUp = () => {
    drag = null;
    window.clearInterval(timer);
    window.removeEventListener("mousemove", onMove);
    window.removeEventListener("mouseup", onUp);
  };

  const onDown = (e: MouseEvent) => {
    if (e.button !== 0) return;
    const { x, y } = local(ctl, e);
    // Ignore clicks on the scrollbar.
    if (x >= el.clientWidth || y >= el.clientHeight) return;
    e.preventDefault();
    focusEditor();
    last = { x, y };
    const st = useWorkbook.getState();
    const sel = st.selection;
    const hit = hitTest(x, y, ctl.vp, ctl.cols, ctl.rows);
    const firstRow = ctl.rows.indexAt(ctl.vp.scrollY);
    const firstCol = ctl.cols.indexAt(ctl.vp.scrollX);

    if (hit.area === "corner") {
      commitThen(selectAll());
      return;
    }
    if (hit.area === "col-header" && hit.resizeCol !== null) {
      drag = { kind: "resize-col", index: hit.resizeCol, start: e.clientX, size: ctl.cols.size(hit.resizeCol) };
    } else if (hit.area === "row-header" && hit.resizeRow !== null) {
      drag = { kind: "resize-row", index: hit.resizeRow, start: e.clientY, size: ctl.rows.size(hit.resizeRow) };
    } else if (hit.area === "col-header") {
      commitThen(selectCols(sel, hit.col, e.shiftKey, firstRow));
      drag = { kind: "cols" };
    } else if (hit.area === "row-header") {
      commitThen(selectRows(sel, hit.row, e.shiftKey, firstCol));
      drag = { kind: "rows" };
    } else if (hit.area === "cell") {
      const pos = { row: hit.row, col: hit.col };
      commitThen(e.shiftKey ? { ...sel, focus: pos, mode: "cells" } : single(pos));
      drag = { kind: "cells" };
    }
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
    if (drag && (drag.kind === "cells" || drag.kind === "rows" || drag.kind === "cols")) {
      timer = window.setInterval(autoScroll, 50);
    }
  };

  const onDouble = (e: MouseEvent) => {
    const { x, y } = local(ctl, e);
    const hit = hitTest(x, y, ctl.vp, ctl.cols, ctl.rows);
    if (hit.area !== "cell") return;
    const st = useWorkbook.getState();
    const { sheet } = st;
    backend
      .getCellInput(sheet, hit.row, hit.col)
      .then((text) => {
        useWorkbook.getState().setSelection(single({ row: hit.row, col: hit.col }));
        useWorkbook.getState().startEdit(text, "edit");
        focusEditor();
      })
      .catch((err) => st.reportError(err));
  };

  /** Changes the cursor over row/column header edges. */
  const onHover = (e: MouseEvent) => {
    if (drag) return;
    const { x, y } = local(ctl, e);
    const hit = hitTest(x, y, ctl.vp, ctl.cols, ctl.rows);
    el.style.cursor =
      hit.area === "col-header" && hit.resizeCol !== null
        ? "col-resize"
        : hit.area === "row-header" && hit.resizeRow !== null
          ? "row-resize"
          : "cell";
  };

  const onWheel = (e: WheelEvent) => {
    e.preventDefault();
    if (drag && e.buttons === 0) onUp();
    const unit = e.deltaMode === 1 ? ctl.rows.defaultSize : e.deltaMode === 2 ? ctl.vp.height : 1;
    // Shift + wheel: scroll horizontally.
    const dx = e.shiftKey && !e.deltaX ? e.deltaY : e.deltaX;
    const dy = e.shiftKey && !e.deltaX ? 0 : e.deltaY;
    ctl.setScroll(ctl.vp.scrollX + dx * unit, ctl.vp.scrollY + dy * unit);
  };

  window.addEventListener("blur", onUp);
  el.addEventListener("mousedown", onDown);
  el.addEventListener("dblclick", onDouble);
  el.addEventListener("mousemove", onHover);
  el.addEventListener("wheel", onWheel, { passive: false });
  return () => {
    onUp();
    window.removeEventListener("blur", onUp);
    el.removeEventListener("mousedown", onDown);
    el.removeEventListener("dblclick", onDouble);
    el.removeEventListener("mousemove", onHover);
    el.removeEventListener("wheel", onWheel);
  };
}
