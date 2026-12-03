// The ▾ list of an AutoFilter column: sort, then tick the values to show.
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { create } from "zustand";
import { backend } from "../../shared/api/backend";
import type { FilterValue } from "../../shared/api/types";
import { vi } from "../../shared/i18n/vi";
import { useWorkbook } from "../../shared/state/workbook";
import { filterColumn, sortSelection } from "./actions";
import "./FilterPopup.css";

interface PopupState {
  /** `row` is the filter's header row. */
  open: { row: number; col: number; x: number; y: number } | null;
}

const usePopup = create<PopupState>(() => ({ open: null }));

/** Opens the list of column `col` (header in `row`) with its top-left corner at (x, y) in the window. */
export function openFilterPopup(row: number, col: number, x: number, y: number) {
  usePopup.setState({ open: { row, col, x, y } });
}

const close = () => usePopup.setState({ open: null });

export function FilterPopup() {
  const open = usePopup((s) => s.open);
  if (!open) return null;
  return <Popup key={`${open.col}:${open.x}:${open.y}`} {...open} />;
}

function Popup({ row, col, x, y }: { row: number; col: number; x: number; y: number }) {
  const t = vi.filter;
  const ref = useRef<HTMLDivElement>(null);
  const [values, setValues] = useState<FilterValue[] | null>(null);
  const [shown, setShown] = useState<Set<string>>(new Set());
  const [search, setSearch] = useState("");
  const [pos, setPos] = useState({ x, y });

  useEffect(() => {
    const st = useWorkbook.getState();
    backend
      .filterValues(st.sheet, col)
      .then((v) => {
        setValues(v);
        setShown(new Set(v.filter((x) => x.shown).map((x) => x.text)));
      })
      .catch((e) => {
        close();
        st.reportError(e);
      });
  }, [col]);

  useEffect(() => {
    const outside = (e: MouseEvent) => !ref.current?.contains(e.target as Node) && close();
    const esc = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.stopPropagation();
      close();
    };
    window.addEventListener("mousedown", outside, true);
    window.addEventListener("keydown", esc, true);
    return () => {
      window.removeEventListener("mousedown", outside, true);
      window.removeEventListener("keydown", esc, true);
    };
  }, []);

  // Keep the panel inside the window.
  useLayoutEffect(() => {
    const r = ref.current?.getBoundingClientRect();
    if (!r) return;
    setPos({ x: Math.max(4, Math.min(x, window.innerWidth - r.width - 4)), y: Math.max(4, Math.min(y, window.innerHeight - r.height - 4)) });
  }, [x, y, values]);

  const visible = useMemo(() => {
    const q = search.trim().toLocaleLowerCase("vi");
    return (values ?? []).filter((v) => !q || v.text.toLocaleLowerCase("vi").includes(q));
  }, [values, search]);
  const allOn = visible.every((v) => shown.has(v.text));

  const toggle = (text: string) => {
    const next = new Set(shown);
    if (next.has(text)) next.delete(text);
    else next.add(text);
    setShown(next);
  };
  const toggleAll = () => {
    const next = new Set(shown);
    for (const v of visible) {
      if (allOn) next.delete(v.text);
      else next.add(v.text);
    }
    setShown(next);
  };
  const ok = () => {
    close();
    // While searching, only the matching values that are ticked stay shown.
    const keep = search.trim() ? new Set(visible.filter((v) => shown.has(v.text)).map((v) => v.text)) : shown;
    void filterColumn(col, (values ?? []).filter((v) => !keep.has(v.text)).map((v) => v.text));
  };
  const sort = (descending: boolean) => {
    close();
    // The filter's rows, wherever the selection is.
    void sortSelection(descending, col, { firstRow: row, lastRow: row, firstCol: col, lastCol: col });
  };

  return (
    <div ref={ref} className="filter-popup" data-own-keys style={{ left: pos.x, top: pos.y }} onContextMenu={(e) => e.preventDefault()}>
      <button type="button" className="menu-entry" onClick={() => sort(false)}>
        {t.sortAsc}
      </button>
      <button type="button" className="menu-entry" onClick={() => sort(true)}>
        {t.sortDesc}
      </button>
      <div className="filter-sep" />
      <input
        className="filter-search"
        placeholder={t.search}
        value={search}
        autoFocus
        onChange={(e) => setSearch(e.target.value)}
        onKeyDown={(e) => {
          e.stopPropagation();
          if (e.key === "Enter") ok();
          if (e.key === "Escape") close();
        }}
      />
      <div className="filter-list">
        {values === null ? (
          <div className="filter-note">{t.loading}</div>
        ) : (
          <>
            <label className="filter-item">
              <input type="checkbox" checked={allOn} onChange={toggleAll} />
              {t.selectAll}
            </label>
            {visible.map((v) => (
              <label key={v.text} className="filter-item">
                <input type="checkbox" checked={shown.has(v.text)} onChange={() => toggle(v.text)} />
                {v.text === "" ? t.blank : v.text}
              </label>
            ))}
          </>
        )}
      </div>
      <div className="filter-buttons">
        <button type="button" className="filter-btn" onClick={close}>
          {t.cancel}
        </button>
        <button type="button" className="filter-btn primary" disabled={!values} onClick={ok}>
          {t.ok}
        </button>
      </div>
    </div>
  );
}
