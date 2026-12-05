// Data validation dialog: what may be typed into the selection (a list, numbers,
// dates, times, a text length or a formula), the input message and the error alert.
import { useEffect, useState } from "react";
import { backend } from "../../shared/api/backend";
import type { CompareOp, ErrorStyle, Validation, ValidationKind } from "../../shared/api/types";
import { vi } from "../../shared/i18n/vi";
import { focusGrid } from "../../shared/state/focus";
import { selectionRange } from "../../shared/state/selection";
import { useWorkbook } from "../../shared/state/workbook";
import { editRules, useRulesDialog } from "../rules/dialogs";
import { rangeText } from "../rules/rangeText";
import "../format/FormatDialog.css";
import "../rules/RulesDialog.css";

const t = vi.validation;

const EMPTY: Validation = {
  range: "",
  kind: "list",
  op: "between",
  value1: "",
  value2: "",
  allowBlank: true,
  dropdown: true,
  showInput: true,
  promptTitle: "",
  prompt: "",
  showError: true,
  errorStyle: "stop",
  errorTitle: "",
  error: "",
};

const BOUNDED: ValidationKind[] = ["whole", "decimal", "date", "time", "textLength"];

export function ValidationDialog() {
  const open = useRulesDialog((s) => s.open === "validation");
  if (!open) return null;
  return <Dialog />;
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
  const range = selectionRange(useWorkbook.getState().selection);
  const [draft, setDraft] = useState<Validation | null>(null);
  const [existed, setExisted] = useState(false);

  useEffect(() => {
    const st = useWorkbook.getState();
    const { row, col } = st.selection.active;
    backend
      .validationAt(st.sheet, row, col)
      .then((v) => {
        setExisted(v !== null);
        setDraft(v ?? EMPTY);
      })
      .catch((e) => {
        st.reportError(e);
        close();
      });
    const esc = (e: KeyboardEvent) => e.key === "Escape" && close();
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
  }, []);

  function close() {
    useRulesDialog.getState().hide();
    focusGrid();
  }

  if (!draft) return null;
  const set = (p: Partial<Validation>) => setDraft({ ...draft, ...p });
  const bounded = BOUNDED.includes(draft.kind);
  const two = bounded && (draft.op === "between" || draft.op === "notBetween");
  const hint = draft.kind === "date" ? t.hintDate : draft.kind === "time" ? t.hintTime : undefined;

  async function save(rule: Validation | null) {
    if (await editRules((s) => backend.setValidation(s, [range], rule))) close();
  }

  return (
    <div className="fd-overlay" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <div className="rd" role="dialog" aria-modal="true" aria-label={t.title} data-own-keys>
        <div className="fd-title">
          {t.title} · {rangeText(range)}
        </div>
        <div className="rd-body">
          <div className="fd-card">
            <div className="rd-fields">
              <label className="fd-field">
                {t.allow}
                <select value={draft.kind} autoFocus onChange={(e) => set({ kind: e.target.value as ValidationKind })}>
                  {(Object.keys(t.kinds) as ValidationKind[]).map((k) => (
                    <option key={k} value={k}>
                      {t.kinds[k]}
                    </option>
                  ))}
                </select>
              </label>
              {bounded && (
                <label className="fd-field">
                  {t.op}
                  <select value={draft.op} onChange={(e) => set({ op: e.target.value as CompareOp })}>
                    {(Object.keys(t.ops) as CompareOp[]).map((k) => (
                      <option key={k} value={k}>
                        {t.ops[k]}
                      </option>
                    ))}
                  </select>
                </label>
              )}
            </div>
            {bounded && (
              <div className="rd-fields">
                <Text label={two ? t.min : t.value} value={draft.value1} hint={hint} onChange={(v) => set({ value1: v })} />
                {two && <Text label={t.max} value={draft.value2} hint={hint} onChange={(v) => set({ value2: v })} />}
              </div>
            )}
            {draft.kind === "list" && <Text label={t.listSource} value={draft.value1} onChange={(v) => set({ value1: v })} />}
            {draft.kind === "custom" && <Text label={t.customFormula} value={draft.value1} onChange={(v) => set({ value1: v })} />}
            {draft.kind !== "any" && <Check label={t.allowBlank} value={draft.allowBlank} onChange={(v) => set({ allowBlank: v })} />}
            {draft.kind === "list" && <Check label={t.dropdown} value={draft.dropdown} onChange={(v) => set({ dropdown: v })} />}
          </div>
          <div className="fd-card">
            <span className="fd-label">{t.inputTab.toUpperCase()}</span>
            <Check label={t.showInput} value={draft.showInput} onChange={(v) => set({ showInput: v })} />
            {draft.showInput && (
              <div className="rd-fields">
                <Text label={t.promptTitle} value={draft.promptTitle} onChange={(v) => set({ promptTitle: v })} />
                <Text label={t.prompt} value={draft.prompt} onChange={(v) => set({ prompt: v })} />
              </div>
            )}
          </div>
          {draft.kind !== "any" && (
            <div className="fd-card">
              <span className="fd-label">{t.errorTab.toUpperCase()}</span>
              <Check label={t.showError} value={draft.showError} onChange={(v) => set({ showError: v })} />
              {draft.showError && (
                <>
                  <label className="fd-field">
                    {t.errorStyle}
                    <select value={draft.errorStyle} onChange={(e) => set({ errorStyle: e.target.value as ErrorStyle })}>
                      {(Object.keys(t.styles) as ErrorStyle[]).map((k) => (
                        <option key={k} value={k}>
                          {t.styles[k]}
                        </option>
                      ))}
                    </select>
                  </label>
                  <div className="rd-fields">
                    <Text label={t.errorTitle} value={draft.errorTitle} onChange={(v) => set({ errorTitle: v })} />
                    <Text label={t.error} value={draft.error} onChange={(v) => set({ error: v })} />
                  </div>
                </>
              )}
            </div>
          )}
        </div>
        <div className="fd-footer">
          {existed && (
            <button type="button" className="fd-btn rd-footer-left" onClick={() => void save(null)}>
              {t.clear}
            </button>
          )}
          <button type="button" className="fd-btn" onClick={close}>
            {t.cancel}
          </button>
          <button type="button" className="fd-btn primary" onClick={() => void save(draft)}>
            {t.ok}
          </button>
        </div>
      </div>
    </div>
  );
}
