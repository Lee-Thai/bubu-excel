// Formula bar: name box (cell address) and cell content, kept in sync with the cell being edited.
import { useEffect, useState } from "react";
import { a1 } from "../../shared/address";
import { backend } from "../../shared/api/backend";
import { vi } from "../../shared/i18n/vi";
import { focusGrid } from "../../shared/state/focus";
import { useWorkbook } from "../../shared/state/workbook";
import { navigate } from "../grid/keys";
import "./FormulaBar.css";

export function FormulaBar() {
  const active = useWorkbook((s) => s.selection.active);
  const editing = useWorkbook((s) => s.editing);
  const sheet = useWorkbook((s) => s.sheet);
  const version = useWorkbook((s) => s.dataVersion);
  const [content, setContent] = useState("");
  // A cell filled by a dynamic array: its formula, greyed like Excel (the cell itself has no input).
  const [spill, setSpill] = useState<string | null>(null);

  useEffect(() => {
    let alive = true;
    Promise.all([backend.getCellInput(sheet, active.row, active.col), backend.getSpillFormula(sheet, active.row, active.col)])
      .then(([text, formula]) => {
        if (!alive) return;
        setContent(text);
        setSpill(formula);
      })
      .catch((e) => useWorkbook.getState().reportError(e));
    return () => {
      alive = false;
    };
  }, [sheet, active.row, active.col, version]);

  const onKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.nativeEvent.isComposing || e.keyCode === 229) return;
    const st = useWorkbook.getState();
    if (e.key === "Escape") {
      e.preventDefault();
      st.cancelEdit();
      focusGrid();
    } else if (e.key === "Enter" || e.key === "Tab") {
      e.preventDefault();
      const next = navigate(st.selection, { key: e.key, shift: e.shiftKey, mod: false }, 1);
      void st.commitEdit(next);
      focusGrid();
    }
  };

  return (
    <div className="formula-bar">
      <div className="name-box" aria-label={vi.formulaBar.nameBox}>
        {a1(active.row, active.col)}
      </div>
      <span className="fx" aria-hidden="true">
        fx
      </span>
      <input
        className="formula-input"
        aria-label={vi.formulaBar.input}
        value={editing ? editing.text : content}
        placeholder={spill ?? undefined}
        spellCheck={false}
        autoComplete="off"
        onFocus={() => {
          const st = useWorkbook.getState();
          if (!st.editing) st.startEdit(content, "formula-bar");
        }}
        onChange={(e) => {
          const st = useWorkbook.getState();
          if (st.editing) st.updateEdit(e.target.value);
          else st.startEdit(e.target.value, "formula-bar");
        }}
        onKeyDown={onKeyDown}
      />
    </div>
  );
}
