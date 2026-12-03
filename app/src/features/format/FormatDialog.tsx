// Format Cells dialog (⌘1 / Ctrl+1), following artboard docs/design/reference/FormatCells.dc.html.
import { useEffect, useState } from "react";
import type { CellStyle, StylePatch } from "../../shared/api/types";
import { vi } from "../../shared/i18n/vi";
import { focusGrid } from "../../shared/state/focus";
import { useWorkbook } from "../../shared/state/workbook";
import { gridController } from "../grid/registry";
import { activeStyle, applyBorders, applyStyle, mergeSelection, unmergeSelection } from "./actions";
import { useFormatDialog } from "./dialogState";
import { NumberTab } from "./NumberTab";
import { buildFormat, readFormat, type NumberOptions } from "./numberFormats";
import { AlignTab, BorderTab, FillTab, FontTab, type BorderDraft } from "./OtherTabs";
import "./FormatDialog.css";

const f = vi.format;
type Tab = keyof typeof f.tabs;
type Draft = CellStyle & { merge: boolean };

/** Fields of the draft that differ from the original, as a patch. */
function diff(before: CellStyle, after: CellStyle): StylePatch {
  const p: StylePatch = {};
  const keys = ["fontName", "fontSize", "bold", "italic", "underline", "strike", "color", "fill", "hAlign", "vAlign", "wrap", "numFmt"] as const;
  for (const k of keys) if (before[k] !== after[k]) (p as Record<string, unknown>)[k] = after[k];
  return p;
}

function isMerged(): boolean {
  const st = useWorkbook.getState();
  const a = st.selection.active;
  return !!gridController()?.merged.at(a.row, a.col);
}

export function FormatDialog() {
  const { open, hide } = useFormatDialog();
  const [tab, setTab] = useState<Tab>("number");
  const [orig, setOrig] = useState<Draft | null>(null);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [num, setNum] = useState<NumberOptions | null>(null);
  const [border, setBorder] = useState<BorderDraft>({ preset: null, style: "thin", color: null });

  useEffect(() => {
    if (!open) return;
    let live = true;
    activeStyle()
      .then((s) => {
        if (!live) return;
        const d = { ...s, merge: isMerged() };
        setOrig(d);
        setDraft(d);
        setNum(readFormat(s.numFmt));
        setBorder({ preset: null, style: "thin", color: null });
      })
      .catch((e) => {
        useWorkbook.getState().reportError(e);
        hide();
      });
    return () => {
      live = false;
    };
  }, [open, hide]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") close();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  if (!open || !draft || !orig || !num) return null;

  function close() {
    hide();
    setDraft(null);
    focusGrid();
  }

  async function ok() {
    if (!draft || !orig || !num) return;
    const patch = diff(orig, { ...draft, numFmt: buildFormat(num) });
    close();
    if (Object.keys(patch).length) await applyStyle(patch);
    if (border.preset) await applyBorders(border.preset, { style: border.style, color: border.color });
    if (draft.merge !== orig.merge) await (draft.merge ? mergeSelection("cells") : unmergeSelection());
  }

  const update = (p: Partial<Draft>) => setDraft({ ...draft, ...p });

  return (
    <div className="fd-overlay" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <div className="fd" role="dialog" aria-modal="true" aria-label={f.title}>
        <div className="fd-title">{f.title}</div>
        <div className="fd-tabs" role="tablist">
          {(Object.keys(f.tabs) as Tab[]).map((k) => (
            <button key={k} type="button" role="tab" aria-selected={k === tab} className={k === tab ? "fd-tab on" : "fd-tab"} onClick={() => setTab(k)}>
              {f.tabs[k]}
            </button>
          ))}
        </div>
        {tab === "number" && <NumberTab value={num} onChange={setNum} />}
        {tab === "align" && <AlignTab value={draft} onChange={update} />}
        {tab === "font" && <FontTab value={draft} onChange={update} />}
        {tab === "border" && <BorderTab value={border} onChange={setBorder} />}
        {tab === "fill" && <FillTab value={draft} onChange={update} />}
        <div className="fd-footer">
          <button type="button" className="fd-btn" onClick={close}>
            {f.cancel}
          </button>
          <button type="button" className="fd-btn primary" onClick={() => void ok()}>
            {f.ok}
          </button>
        </div>
      </div>
    </div>
  );
}
