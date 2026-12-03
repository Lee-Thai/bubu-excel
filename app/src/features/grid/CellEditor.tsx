// A real input element placed over the active cell so Telex/VNI input methods work (decision 0003).
// When not editing it is transparent and only receives keys. When editing it shows the text.
import { useRef } from "react";
import { backend } from "../../shared/api/backend";
import { vi } from "../../shared/i18n/vi";
import { selectAll, selectionRange, type Selection } from "../../shared/state/selection";
import { useWorkbook } from "../../shared/state/workbook";
import type { GridController } from "./controller";
import { refitRows } from "./autofit";
import { navigate, TabReturn } from "./keys";
import { snapMove } from "./merged";
import { isMac } from "../../shared/platform";


interface Props {
  ctl: GridController;
}

/** Where a run of Tabs started (one editor per app). */
const tabReturn = new TabReturn();

export function CellEditor({ ctl }: Props) {
  const editing = useWorkbook((s) => s.editing);
  const composing = useRef(false);

  const moveTo = (raw: Selection) => {
    const next = snapMove(ctl.merged, useWorkbook.getState().selection, raw);
    useWorkbook.getState().setSelection(next);
    ctl.ensureVisible(next.focus.row !== next.active.row || next.focus.col !== next.active.col ? next.focus : next.active);
  };

  const onKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    // Composition in progress (macOS built-in input method): let it finish, do not interrupt.
    if (composing.current || e.nativeEvent.isComposing || e.keyCode === 229) return;
    const st = useWorkbook.getState();
    const mod = isMac ? e.metaKey : e.ctrlKey;
    const k = { key: e.key, shift: e.shiftKey, mod };

    if (st.editing) {
      const arrow = e.key.startsWith("Arrow");
      if (e.key === "Escape") {
        e.preventDefault();
        st.cancelEdit();
      } else if (e.key === "Enter" || e.key === "Tab" || (arrow && st.editing.source === "type")) {
        e.preventDefault();
        const raw = tabReturn.apply(st.selection, k, navigate(st.selection, { ...k, mod: false }, ctl.pageRows()));
        const next = raw && snapMove(ctl.merged, st.selection, raw);
        const row = st.editing.row;
        void st.commitEdit(next).then(() => {
          if (next) ctl.ensureVisible(next.active);
          void refitRows(ctl, row, row);
        });
      }
      return;
    }

    if (mod && e.key.toLowerCase() === "a") {
      e.preventDefault();
      st.setSelection(selectAll());
      return;
    }
    if (e.key === "F2") {
      e.preventDefault();
      const { active } = st.selection;
      backend
        .getCellInput(st.sheet, active.row, active.col)
        .then((text) => useWorkbook.getState().startEdit(text, "edit"))
        .catch((err) => st.reportError(err));
      return;
    }
    if (e.key === "Delete" || e.key === "Backspace") {
      e.preventDefault();
      backend
        .clearRanges(st.sheet, [selectionRange(st.selection)])
        .then(() => useWorkbook.getState().dataChanged())
        .catch((err) => st.reportError(err));
      return;
    }
    const next = tabReturn.apply(st.selection, k, navigate(st.selection, k, ctl.pageRows()));
    if (next) {
      e.preventDefault();
      moveTo(next);
    }
  };

  const onChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const st = useWorkbook.getState();
    if (st.editing) st.updateEdit(e.target.value);
    else {
      ctl.ensureVisible(st.selection.active);
      st.startEdit(e.target.value, "type");
    }
  };

  return (
    <input
      ref={(el) => {
        ctl.editor = el;
        ctl.requestDraw();
      }}
      className={editing ? "grid-editor editing" : "grid-editor"}
      value={editing?.text ?? ""}
      onChange={onChange}
      onKeyDown={onKeyDown}
      onCompositionStart={() => {
        composing.current = true;
        const st = useWorkbook.getState();
        if (!st.editing) st.startEdit("", "type");
      }}
      onCompositionEnd={() => {
        composing.current = false;
      }}
      onBlur={() => {
        composing.current = false;
      }}
      spellCheck={false}
      autoComplete="off"
      autoCorrect="off"
      autoCapitalize="off"
      aria-label={vi.grid.label}
    />
  );
}
