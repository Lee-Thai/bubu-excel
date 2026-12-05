// Find (⌘F / Ctrl+F) and Replace (⌃H / Ctrl+H): a panel over the top-right of the grid
// that stays open while moving between matches. Case and Vietnamese diacritics can
// each be ignored ("duc" finds "Đức"); the engine compares (bubu-vi search.rs).
import { useEffect, useRef, useState } from "react";
import { backend } from "../../shared/api/backend";
import type { CellRef, FindArgs } from "../../shared/api/types";
import { vi } from "../../shared/i18n/vi";
import { focusGrid } from "../../shared/state/focus";
import { useWorkbook } from "../../shared/state/workbook";
import { useRulesDialog } from "../rules/dialogs";
import { searchOrder, stepFrom } from "./search";
import "../format/FormatDialog.css";
import "./FindPanel.css";

const t = vi.find;

interface Results {
  key: string;
  order: number[];
  cells: CellRef[];
  total: number;
}

export function FindPanel() {
  const open = useRulesDialog((s) => s.open);
  if (open !== "find" && open !== "replace") return null;
  return <Panel replace={open === "replace"} />;
}

function Panel({ replace }: { replace: boolean }) {
  const [query, setQuery] = useState("");
  const [replacement, setReplacement] = useState("");
  const [opts, setOpts] = useState<FindArgs>({ matchCase: false, matchMarks: false, wholeCell: false, inFormulas: true });
  const [wholeBook, setWholeBook] = useState(false);
  const [message, setMessage] = useState("");
  const results = useRef<Results | null>(null);
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => input.current?.focus(), [replace]);

  const close = () => {
    useRulesDialog.getState().hide();
    focusGrid();
  };

  /** The matches for the current text and options (searched again after any edit). */
  async function search(): Promise<Results> {
    const st = useWorkbook.getState();
    const order = searchOrder(st.sheets, st.sheet, wholeBook);
    const key = JSON.stringify([query, opts, order, st.book, st.dataVersion]);
    if (results.current?.key === key) return results.current;
    const found = await backend.findCells(order, query, opts);
    return (results.current = { key, order, ...found });
  }

  async function step(back: boolean) {
    if (!query.trim()) return;
    try {
      const r = await search();
      const st = useWorkbook.getState();
      const i = stepFrom(r.cells, r.order, { sheet: st.sheet, ...st.selection.active }, back);
      if (i < 0) return setMessage(t.notFound);
      const c = r.cells[i];
      st.goToCell(c.sheet, c.row, c.col);
      setMessage(t.position(i + 1, r.total, r.total > r.cells.length));
    } catch (e) {
      useWorkbook.getState().reportError(e);
    }
  }

  async function replaceOne() {
    if (!query.trim()) return;
    const st = useWorkbook.getState();
    const r = await search();
    const at = st.selection.active;
    const here = r.cells.find((c) => c.sheet === st.sheet && c.row === at.row && c.col === at.col);
    if (here) await run(() => backend.replaceCells(r.order, [here], query, replacement, opts), false);
    await step(false);
  }

  async function run(action: () => Promise<{ cells: number; skipped: number }>, report: boolean) {
    const st = useWorkbook.getState();
    try {
      const done = await action();
      if (done.cells > 0) {
        useWorkbook.setState({ dirty: true });
        st.dataChanged();
      }
      if (report || done.skipped) setMessage(t.replaced(done.cells, done.skipped));
    } catch (e) {
      st.reportError(e);
    }
  }

  const replaceAll = async () => {
    if (!query.trim()) return;
    const st = useWorkbook.getState();
    const order = searchOrder(st.sheets, st.sheet, wholeBook);
    await run(() => backend.replaceCells(order, null, query, replacement, opts), true);
  };

  const onKey = (e: React.KeyboardEvent) => {
    e.stopPropagation();
    if (e.key === "Escape") close();
    if (e.key === "Enter") {
      e.preventDefault();
      void step(e.shiftKey);
    }
  };
  const option = (k: keyof FindArgs, label: string) => (
    <label className="find-check">
      <input type="checkbox" checked={opts[k]} onChange={(e) => (setOpts({ ...opts, [k]: e.target.checked }), setMessage(""))} />
      {label}
    </label>
  );

  return (
    <div className="find" role="dialog" aria-label={replace ? t.replaceTitle : t.title} data-own-keys onKeyDown={onKey}>
      <div className="find-head">
        <span>{replace ? t.replaceTitle : t.title}</span>
        <button type="button" className="find-x" aria-label={t.close} onClick={close}>
          ×
        </button>
      </div>
      <label className="fd-field">
        {t.find}
        <input ref={input} value={query} spellCheck={false} onChange={(e) => (setQuery(e.target.value), setMessage(""))} />
      </label>
      {replace && (
        <label className="fd-field">
          {t.replaceWith}
          <input value={replacement} spellCheck={false} onChange={(e) => setReplacement(e.target.value)} />
        </label>
      )}
      <div className="find-options">
        {option("matchCase", t.matchCase)}
        {option("matchMarks", t.matchMarks)}
        {option("wholeCell", t.wholeCell)}
      </div>
      <div className="find-options">
        <label className="fd-field">
          {t.lookIn}
          <select value={opts.inFormulas ? "f" : "v"} onChange={(e) => (setOpts({ ...opts, inFormulas: e.target.value === "f" }), setMessage(""))} disabled={replace}>
            <option value="f">{t.formulas}</option>
            <option value="v">{t.values}</option>
          </select>
        </label>
        <label className="fd-field">
          {t.scope}
          <select value={wholeBook ? "b" : "s"} onChange={(e) => (setWholeBook(e.target.value === "b"), setMessage(""))}>
            <option value="s">{t.sheet}</option>
            <option value="b">{t.workbook}</option>
          </select>
        </label>
      </div>
      <div className="find-message" aria-live="polite">
        {message}
      </div>
      <div className="find-buttons">
        {replace && (
          <>
            <button type="button" className="fd-btn" onClick={() => void replaceAll()}>
              {t.replaceAll}
            </button>
            <button type="button" className="fd-btn" onClick={() => void replaceOne()}>
              {t.replace}
            </button>
          </>
        )}
        <button type="button" className="fd-btn" onClick={() => void step(true)}>
          {t.previous}
        </button>
        <button type="button" className="fd-btn primary" onClick={() => void step(false)}>
          {t.next}
        </button>
      </div>
    </div>
  );
}
