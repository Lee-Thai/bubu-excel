// Ô input thật nằm đúng trên ô đang chọn để bộ gõ Telex/VNI hoạt động (decision 0003).
// Khi không sửa: trong suốt, chỉ nhận phím. Khi sửa: hiện chữ.
import { useRef } from "react";
import { backend } from "../../shared/api/backend";
import { vi } from "../../shared/i18n/vi";
import { selectAll, selectionRange, type Selection } from "../../shared/state/selection";
import { useWorkbook } from "../../shared/state/workbook";
import type { GridController } from "./controller";
import { navigate } from "./keys";

const isMac = navigator.userAgent.includes("Mac");

interface Props {
  ctl: GridController;
}

export function CellEditor({ ctl }: Props) {
  const editing = useWorkbook((s) => s.editing);
  const composing = useRef(false);

  const moveTo = (next: Selection) => {
    useWorkbook.getState().setSelection(next);
    ctl.ensureVisible(next.focus.row !== next.active.row || next.focus.col !== next.active.col ? next.focus : next.active);
  };

  const onKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    // Đang ghép chữ (bộ gõ có sẵn của macOS): để bộ gõ xử lý, không cắt ngang.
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
        const next = navigate(st.selection, { ...k, mod: false }, ctl.pageRows());
        void st.commitEdit(next).then(() => next && ctl.ensureVisible(next.active));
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
    const next = navigate(st.selection, k, ctl.pageRows());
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
