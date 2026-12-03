// "Số" tab of Format Cells: category list, preview and options (artboard FormatCells).
import { useEffect, useState } from "react";
import { backend } from "../../shared/api/backend";
import { vi } from "../../shared/i18n/vi";
import { buildFormat, DATE_FORMATS, TIME_FORMATS, type Category, type NumberOptions } from "./numberFormats";

const f = vi.format;
const CATEGORIES = Object.keys(f.categories) as Category[];

/** Sample values shown in the preview, per category. */
function sample(c: Category): number {
  if (c === "date") return 45366.40625;
  if (c === "time") return 0.5625;
  if (c === "percent") return 0.1234;
  if (c === "fraction") return 1.25;
  return -4000000;
}

function Radio({ on, label, onClick }: { on: boolean; label: string; onClick(): void }) {
  return (
    <label className="fd-radio" onClick={onClick}>
      <span className={on ? "fd-dot on" : "fd-dot"} />
      {label}
    </label>
  );
}

export function NumberTab({ value, onChange }: { value: NumberOptions; onChange(o: NumberOptions): void }) {
  const [preview, setPreview] = useState<{ text: string; color?: string }>({ text: "" });
  const code = buildFormat(value);
  const c = value.category;
  const set = (p: Partial<NumberOptions>) => onChange({ ...value, ...p });

  useEffect(() => {
    let live = true;
    backend
      .formatPreview(sample(c), code)
      .then((v) => live && setPreview({ text: v.text.replace(/\u0001/g, " "), color: v.color }))
      .catch(() => live && setPreview({ text: "" }));
    return () => {
      live = false;
    };
  }, [c, code]);

  const numeric = c === "number" || c === "currency" || c === "accounting" || c === "percent";
  const negatives: [NumberOptions["negative"], string][] = [
    ["minus", "-1,234"],
    ["parens", "(1,234)"],
    ["red", "-1,234"],
  ];

  return (
    <div className="fd-body">
      <div className="fd-list" role="listbox">
        {CATEGORIES.map((k) => (
          <div
            key={k}
            role="option"
            aria-selected={k === c}
            className={k === c ? "fd-list-item on" : "fd-list-item"}
            onClick={() => set({ category: k, symbol: (k === "currency" || k === "accounting") && !value.symbol ? "₫" : value.symbol })}
          >
            {f.categories[k]}
          </div>
        ))}
      </div>
      <div className="fd-pane">
        <div className="fd-card fd-sample">
          <span className="fd-label">{f.sample.toUpperCase()}</span>
          <span className="fd-sample-text" style={{ color: preview.color }}>
            {c === "text" || c === "general" ? "-4000000" : preview.text}
          </span>
        </div>
        {numeric && (
          <div className="fd-card fd-row">
            <label className="fd-field">
              {f.decimals}
              <input
                type="number"
                min={0}
                max={10}
                value={value.decimals}
                onChange={(e) => set({ decimals: Math.max(0, Math.min(10, Number(e.target.value) || 0)) })}
              />
            </label>
            {(c === "currency" || c === "accounting") && (
              <label className="fd-field">
                {f.symbol}
                <select value={value.symbol} onChange={(e) => set({ symbol: e.target.value as NumberOptions["symbol"] })}>
                  {(Object.keys(f.symbols) as NumberOptions["symbol"][]).map((s) => (
                    <option key={s} value={s}>
                      {f.symbols[s]}
                    </option>
                  ))}
                </select>
              </label>
            )}
          </div>
        )}
        {(c === "number" || c === "currency") && (
          <div className="fd-card">
            <span className="fd-label">{f.negatives.toUpperCase()}</span>
            {negatives.map(([k, label]) => (
              <Radio key={k} on={value.negative === k} label={label} onClick={() => set({ negative: k })} />
            ))}
          </div>
        )}
        {(c === "number" || c === "currency") && (
          <label className="fd-check">
            <input type="checkbox" checked={value.thousands} onChange={(e) => set({ thousands: e.target.checked })} />
            {f.thousands}
          </label>
        )}
        {(c === "date" || c === "time") && (
          <div className="fd-card">
            <span className="fd-label">{f.dateType.toUpperCase()}</span>
            {(c === "date" ? DATE_FORMATS : TIME_FORMATS).map((d) => (
              <Radio key={d} on={(c === "date" ? value.date : value.time) === d} label={d} onClick={() => set(c === "date" ? { date: d } : { time: d })} />
            ))}
          </div>
        )}
        {c === "custom" && (
          <label className="fd-field">
            {f.customCode}
            <input type="text" value={value.custom} spellCheck={false} onChange={(e) => set({ custom: e.target.value })} />
          </label>
        )}
        {c === "accounting" && <div className="fd-note">{f.accountingNote}</div>}
        {c === "general" && <div className="fd-note">{f.generalNote}</div>}
        {c === "text" && <div className="fd-note">{f.textNote}</div>}
      </div>
    </div>
  );
}
