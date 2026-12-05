// Page setup dialog (File > Page Setup): paper, orientation, scaling or fit to
// pages, margins in cm, centring, gridlines, header/footer, print area, rows
// and columns repeated on each page, and manual page breaks.
import { useEffect, useState } from "react";
import { backend } from "../../shared/api/backend";
import type { Orientation, PageSetupView, Paper } from "../../shared/api/types";
import { vi } from "../../shared/i18n/vi";
import { focusGrid } from "../../shared/state/focus";
import { showAlert } from "../../shared/state/alerts";
import { useWorkbook } from "../../shared/state/workbook";
import { exportCsv, exportPdf, usePageSetupDialog } from "./actions";
import { fromDraft, MARGINS, toDraft, type Draft } from "./draft";
import "../format/FormatDialog.css";
import "../rules/RulesDialog.css";

const t = vi.print;
/** Footer set by the "print page numbers" box: "Trang 1 / 5" centred. */
const PAGE_NUMBERS = "&CTrang &P / &N";

export function PageSetupDialog() {
  const open = usePageSetupDialog((s) => s.open);
  return open ? <Dialog /> : null;
}

function Radio({ on, label, onClick }: { on: boolean; label: string; onClick(): void }) {
  return (
    <label className="fd-radio" onClick={onClick}>
      <span className={on ? "fd-dot on" : "fd-dot"} />
      {label}
    </label>
  );
}

function Check({ label, value, onChange }: { label: string; value: boolean; onChange(v: boolean): void }) {
  return (
    <label className="fd-check">
      <input type="checkbox" checked={value} onChange={(e) => onChange(e.target.checked)} />
      {label}
    </label>
  );
}

function Text({ label, value, onChange, hint }: { label: string; value: string; onChange(v: string): void; hint?: string }) {
  return (
    <label className="fd-field">
      {label}
      <input value={value} placeholder={hint} spellCheck={false} onChange={(e) => onChange(e.target.value)} />
    </label>
  );
}

function Dialog() {
  const sheet = useWorkbook((s) => s.sheet);
  const [draft, setDraft] = useState<Draft | null>(null);
  const [pages, setPages] = useState<number | null>(null);

  useEffect(() => {
    backend
      .getPageSetup(sheet)
      .then((v) => setDraft(toDraft(v)))
      .catch((e) => {
        useWorkbook.getState().reportError(e);
        close();
      });
    const esc = (e: KeyboardEvent) => e.key === "Escape" && close();
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
  }, [sheet]);

  // Pages with the settings as typed, so the count follows each change.
  useEffect(() => {
    if (!draft) return;
    const view = fromDraft(draft);
    if (typeof view === "string") return setPages(null);
    let live = true;
    const timer = setTimeout(() => {
      backend.previewPageCount(sheet, view).then(
        (n) => live && setPages(n),
        () => live && setPages(null),
      );
    }, 150);
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [draft, sheet]);

  function close() {
    usePageSetupDialog.getState().hide();
    focusGrid();
  }

  if (!draft) return null;
  const set = (p: Partial<Draft>) => setDraft({ ...draft, ...p });
  const setView = (p: Partial<PageSetupView>) => set({ view: { ...draft.view, ...p } });
  const setup = draft.view.setup;
  const setSetup = (p: Partial<PageSetupView["setup"]>) => setView({ setup: { ...setup, ...p } });

  /** Applies the settings and closes; false if a field cannot be read. */
  async function save(): Promise<boolean> {
    const view = fromDraft(draft!);
    if (typeof view === "string") {
      await showAlert({ icon: "error", title: t.title, message: t.badValue(view), buttons: [{ id: "ok", label: t.ok, primary: true }] });
      return false;
    }
    try {
      await backend.setPageSetup(sheet, view);
      useWorkbook.setState({ dirty: true });
      close();
      return true;
    } catch (e) {
      useWorkbook.getState().reportError(e);
      return false;
    }
  }

  /** OK, then export with the settings just applied. */
  async function saveThen(action: () => Promise<void>) {
    if (await save()) await action();
  }

  return (
    <div className="fd-overlay" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <div className="rd" role="dialog" aria-modal="true" aria-label={t.title} data-own-keys>
        <div className="fd-title">{t.title}</div>
        <div className="rd-body">
          <div className="fd-card">
            <span className="fd-label">{t.page.toUpperCase()}</span>
            <div className="rd-fields">
              <label className="fd-field">
                {t.paper}
                <select value={setup.paper} autoFocus onChange={(e) => setSetup({ paper: e.target.value as Paper })}>
                  {(Object.keys(t.papers) as Paper[]).map((p) => (
                    <option key={p} value={p}>
                      {t.papers[p]}
                    </option>
                  ))}
                </select>
              </label>
              <label className="fd-field">
                {t.orientation}
                <select value={setup.orientation} onChange={(e) => setSetup({ orientation: e.target.value as Orientation })}>
                  <option value="portrait">{t.portrait}</option>
                  <option value="landscape">{t.landscape}</option>
                </select>
              </label>
            </div>
            <Radio on={!draft.fit} label={t.percent} onClick={() => set({ fit: false })} />
            {!draft.fit && <Text label={`${t.scaling} (%)`} value={draft.percent} onChange={(v) => set({ percent: v })} />}
            <Radio on={draft.fit} label={t.fit} onClick={() => set({ fit: true })} />
            {draft.fit && (
              <div className="rd-fields">
                <Text label={t.wide} value={draft.wide} onChange={(v) => set({ wide: v })} />
                <Text label={t.tall} value={draft.tall} onChange={(v) => set({ tall: v })} />
              </div>
            )}
          </div>
          <div className="fd-card">
            <span className="fd-label">{t.margins.toUpperCase()}</span>
            <div className="rd-fields">
              {MARGINS.map((k) => (
                <Text key={k} label={t[k]} value={draft.margins[k]} onChange={(v) => set({ margins: { ...draft.margins, [k]: v } })} />
              ))}
            </div>
            <Check label={t.centerH} value={setup.centerHorizontally} onChange={(v) => setSetup({ centerHorizontally: v })} />
            <Check label={t.centerV} value={setup.centerVertically} onChange={(v) => setSetup({ centerVertically: v })} />
            <Check label={t.gridlines} value={setup.gridlines} onChange={(v) => setSetup({ gridlines: v })} />
          </div>
          <div className="fd-card">
            <span className="fd-label">{`${t.header} / ${t.footer}`.toUpperCase()}</span>
            <div className="rd-fields">
              <Text label={t.header} value={setup.header} onChange={(v) => setSetup({ header: v })} />
              <Text label={t.footer} value={setup.footer} onChange={(v) => setSetup({ footer: v })} hint={PAGE_NUMBERS} />
            </div>
            <Check
              label={t.pageNumbers}
              value={setup.footer.includes("&P")}
              onChange={(on) => setSetup({ footer: on ? PAGE_NUMBERS : "" })}
            />
            <div className="fd-note">{t.hfHint}</div>
          </div>
          <div className="fd-card">
            <span className="fd-label">{t.sheet.toUpperCase()}</span>
            <Text label={t.area} value={draft.view.printArea} hint={t.areaHint} onChange={(v) => setView({ printArea: v })} />
            <div className="rd-fields">
              <Text label={t.titleRows} value={draft.view.titleRows} hint={t.titleRowsHint} onChange={(v) => setView({ titleRows: v })} />
              <Text label={t.titleCols} value={draft.view.titleCols} hint={t.titleColsHint} onChange={(v) => setView({ titleCols: v })} />
            </div>
            <div className="rd-fields">
              <Text label={t.rowBreaks} value={draft.rowBreaks} hint={t.breaksHint} onChange={(v) => set({ rowBreaks: v })} />
              <Text label={t.colBreaks} value={draft.colBreaks} hint={t.colBreaksHint} onChange={(v) => set({ colBreaks: v })} />
            </div>
          </div>
        </div>
        <div className="fd-footer">
          {pages !== null && <span className="rd-range rd-footer-left">{t.pages(pages)}</span>}
          <button type="button" className="fd-btn" onClick={close}>
            {t.cancel}
          </button>
          <button type="button" className="fd-btn" onClick={() => void saveThen(exportPdf)}>
            {vi.fileMenu.exportPdf}
          </button>
          <button type="button" className="fd-btn" onClick={() => void saveThen(exportCsv)}>
            {vi.fileMenu.exportCsv}
          </button>
          <button type="button" className="fd-btn primary" onClick={() => void save()}>
            {t.ok}
          </button>
        </div>
      </div>
    </div>
  );
}
