// Conditional formatting dialog: the rules of the sheet (with Delete) and a form to add
// one to the selection: duplicates, greater/less/between/equal, a formula, or data bars.
import { useEffect, useState } from "react";
import { backend } from "../../shared/api/backend";
import type { CondFormat, CondRule } from "../../shared/api/types";
import { vi } from "../../shared/i18n/vi";
import { focusGrid } from "../../shared/state/focus";
import { selectionRange } from "../../shared/state/selection";
import { useWorkbook } from "../../shared/state/workbook";
import { BAR_COLORS, COND_STYLES } from "../format/palette";
import { editRules, useRulesDialog } from "../rules/dialogs";
import { rangeText } from "../rules/rangeText";
import { describeRule } from "./describe";
import "../format/FormatDialog.css";
import "../rules/RulesDialog.css";

const t = vi.condFormat;
type Kind = keyof typeof t.kinds;
type Style = keyof typeof COND_STYLES;

function ruleOf(kind: Kind, a: string, b: string, formula: string, bar: string): CondRule {
  switch (kind) {
    case "duplicate":
    case "unique":
      return { kind };
    case "formula":
      return { kind: "formula", formula: formula.trim().startsWith("=") ? formula.trim() : `=${formula.trim()}` };
    case "dataBar":
      return { kind: "dataBar", color: bar };
    case "between":
      return { kind: "compare", op: "between", value: a.trim(), value2: b.trim() };
    default:
      return { kind: "compare", op: kind, value: a.trim() };
  }
}

export function CondFormatDialog() {
  const open = useRulesDialog((s) => s.open === "condFormat");
  if (!open) return null;
  return <Dialog />;
}

function Dialog() {
  const sheet = useWorkbook((s) => s.sheet);
  const range = selectionRange(useWorkbook.getState().selection);
  const [rules, setRules] = useState<CondFormat[] | null>(null);
  const [kind, setKind] = useState<Kind>("duplicate");
  const [a, setA] = useState("");
  const [b, setB] = useState("");
  const [formula, setFormula] = useState("");
  const [style, setStyle] = useState<Style>("red");
  const [bar, setBar] = useState(BAR_COLORS[0]);

  const reload = () =>
    backend
      .condFormats(sheet)
      .then(setRules)
      .catch((e) => useWorkbook.getState().reportError(e));

  useEffect(() => {
    void reload();
    const esc = (e: KeyboardEvent) => e.key === "Escape" && close();
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
    // Loaded once per opening.
  }, []);

  function close() {
    useRulesDialog.getState().hide();
    focusGrid();
  }

  const needsValue = kind === "greater" || kind === "less" || kind === "between" || kind === "equal";
  const ready = needsValue ? a.trim() !== "" && (kind !== "between" || b.trim() !== "") : kind !== "formula" || formula.trim() !== "";

  async function add() {
    const rule = ruleOf(kind, a, b, formula, bar);
    if (await editRules((s) => backend.addCondFormat(s, [range], rule, COND_STYLES[style]))) await reload();
  }

  async function remove(index: number) {
    if (await editRules((s) => backend.deleteCondFormat(s, index))) await reload();
  }

  return (
    <div className="fd-overlay" onMouseDown={(e) => e.target === e.currentTarget && close()}>
      <div className="rd" role="dialog" aria-modal="true" aria-label={t.title} data-own-keys>
        <div className="fd-title">{t.title}</div>
        <div className="rd-body">
          <div className="fd-card">
            <span className="fd-label">{t.rules.toUpperCase()}</span>
            <div className="rd-rules">
              {rules?.length === 0 && <div className="fd-note">{t.none}</div>}
              {rules?.map((r) => (
                <div key={r.index} className="rd-rule">
                  <span
                    className="rd-swatch"
                    style={{ background: r.rule.kind === "dataBar" ? r.rule.color : (r.highlight?.fill ?? undefined), color: r.highlight?.fontColor ?? undefined }}
                  >
                    {r.highlight ? "Aa" : ""}
                  </span>
                  <span className="rd-rule-text" title={describeRule(r.rule)}>
                    {describeRule(r.rule)}
                  </span>
                  <span className="rd-range">{r.range}</span>
                  <button type="button" className="fd-btn rd-small" onClick={() => void remove(r.index)}>
                    {t.delete}
                  </button>
                </div>
              ))}
            </div>
          </div>
          <div className="fd-card">
            <span className="fd-label">{t.add(rangeText(range)).toUpperCase()}</span>
            <div className="rd-fields">
              <label className="fd-field">
                {t.kind}
                <select value={kind} onChange={(e) => setKind(e.target.value as Kind)} autoFocus>
                  {(Object.keys(t.kinds) as Kind[]).map((k) => (
                    <option key={k} value={k}>
                      {t.kinds[k]}
                    </option>
                  ))}
                </select>
              </label>
              {needsValue && (
                <label className="fd-field">
                  {t.value}
                  <input value={a} onChange={(e) => setA(e.target.value)} />
                </label>
              )}
              {kind === "between" && (
                <label className="fd-field">
                  {t.and}
                  <input value={b} onChange={(e) => setB(e.target.value)} />
                </label>
              )}
            </div>
            {kind === "formula" && (
              <label className="fd-field">
                {t.formula}
                <input value={formula} onChange={(e) => setFormula(e.target.value)} spellCheck={false} />
              </label>
            )}
            {kind === "dataBar" ? (
              <div className="fd-field">
                {t.barColor}
                <div className="fd-row fd-wrap">
                  {BAR_COLORS.map((c) => (
                    <button key={c} type="button" className={c === bar ? "fd-chip on" : "fd-chip"} onClick={() => setBar(c)} aria-label={c}>
                      <span className="rd-swatch" style={{ display: "block", background: c }} />
                    </button>
                  ))}
                </div>
              </div>
            ) : (
              <label className="fd-field">
                {t.style}
                <select value={style} onChange={(e) => setStyle(e.target.value as Style)}>
                  {(Object.keys(t.styles) as Style[]).map((k) => (
                    <option key={k} value={k}>
                      {t.styles[k]}
                    </option>
                  ))}
                </select>
              </label>
            )}
            <div className="fd-row rd-end">
              <button type="button" className="fd-btn primary" disabled={!ready} onClick={() => void add()}>
                {t.addOk}
              </button>
            </div>
          </div>
        </div>
        <div className="fd-footer">
          <button type="button" className="fd-btn" onClick={close}>
            {t.close}
          </button>
        </div>
      </div>
    </div>
  );
}
