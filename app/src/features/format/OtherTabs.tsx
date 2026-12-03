// Alignment, font, border and fill tabs of Format Cells.
import type { CellStyle, HAlign, LineStyle, VAlign } from "../../shared/api/types";
import { vi } from "../../shared/i18n/vi";
import type { BorderPreset } from "./actions";
import { ColorGrid } from "./ColorGrid";
import { FONT_NAMES, FONT_SIZES } from "./palette";

const f = vi.format;

type Draft = CellStyle & { merge: boolean };
interface TabProps {
  value: Draft;
  onChange(p: Partial<Draft>): void;
}

export function AlignTab({ value, onChange }: TabProps) {
  return (
    <div className="fd-body fd-column">
      <div className="fd-card fd-row">
        <label className="fd-field">
          {f.hAlign}
          <select value={value.hAlign} onChange={(e) => onChange({ hAlign: e.target.value as HAlign })}>
            {(Object.keys(f.hAligns) as HAlign[]).map((k) => (
              <option key={k} value={k}>
                {f.hAligns[k]}
              </option>
            ))}
          </select>
        </label>
        <label className="fd-field">
          {f.vAlign}
          <select value={value.vAlign} onChange={(e) => onChange({ vAlign: e.target.value as VAlign })}>
            {(Object.keys(f.vAligns) as VAlign[]).map((k) => (
              <option key={k} value={k}>
                {f.vAligns[k]}
              </option>
            ))}
          </select>
        </label>
      </div>
      <label className="fd-check">
        <input type="checkbox" checked={value.wrap} onChange={(e) => onChange({ wrap: e.target.checked })} />
        {f.wrap}
      </label>
      <label className="fd-check">
        <input type="checkbox" checked={value.merge} onChange={(e) => onChange({ merge: e.target.checked })} />
        {f.merge}
      </label>
    </div>
  );
}

export function FontTab({ value, onChange }: TabProps) {
  const flags = ["bold", "italic", "underline", "strike"] as const;
  return (
    <div className="fd-body fd-column">
      <div className="fd-card fd-row">
        <label className="fd-field fd-grow">
          {f.fontName}
          <select value={value.fontName} onChange={(e) => onChange({ fontName: e.target.value })}>
            {[...new Set([value.fontName, ...FONT_NAMES])].map((n) => (
              <option key={n}>{n}</option>
            ))}
          </select>
        </label>
        <label className="fd-field">
          {f.fontSize}
          <select value={String(value.fontSize)} onChange={(e) => onChange({ fontSize: Number(e.target.value) })}>
            {[...new Set([value.fontSize, ...FONT_SIZES])].sort((a, b) => a - b).map((n) => (
              <option key={n}>{n}</option>
            ))}
          </select>
        </label>
      </div>
      <div className="fd-card fd-row">
        {flags.map((k) => (
          <label key={k} className="fd-check">
            <input type="checkbox" checked={value[k]} onChange={(e) => onChange({ [k]: e.target.checked })} />
            {f[k]}
          </label>
        ))}
      </div>
      <div className="fd-row">
        <div className="fd-card">
          <span className="fd-label">{f.color.toUpperCase()}</span>
          <ColorGrid value={value.color} noneLabel={vi.toolbar.automatic} onPick={(c) => onChange({ color: c })} />
        </div>
        <div className="fd-card fd-grow">
          <span className="fd-label">{f.preview.toUpperCase()}</span>
          <div
            className="fd-font-preview"
            style={{
              fontFamily: `"${value.fontName}", var(--font-ui)`,
              fontSize: `${(value.fontSize * 96) / 72}px`,
              fontWeight: value.bold ? 700 : 400,
              fontStyle: value.italic ? "italic" : "normal",
              textDecoration: [value.underline && "underline", value.strike && "line-through"].filter(Boolean).join(" ") || "none",
              color: value.color ?? undefined,
            }}
          >
            AaBbCc Tiền Việt 123
          </div>
        </div>
      </div>
    </div>
  );
}

export interface BorderDraft {
  preset: BorderPreset | null;
  style: LineStyle;
  color: string | null;
}

const PRESETS: BorderPreset[] = ["none", "outside", "all", "bottom", "thickBottom"];
const PRESET_LABEL: Record<BorderPreset, string> = {
  none: vi.toolbar.borderNone,
  outside: vi.toolbar.borderOutside,
  all: vi.toolbar.borderAll,
  bottom: vi.toolbar.borderBottom,
  thickBottom: vi.toolbar.borderThickBottom,
};

export function BorderTab({ value, onChange }: { value: BorderDraft; onChange(b: BorderDraft): void }) {
  return (
    <div className="fd-body fd-column">
      <div className="fd-card">
        <span className="fd-label">{f.presets.toUpperCase()}</span>
        <div className="fd-row fd-wrap">
          {PRESETS.map((p) => (
            <button
              key={p}
              type="button"
              className={value.preset === p ? "fd-chip on" : "fd-chip"}
              onClick={() => onChange({ ...value, preset: p })}
            >
              {PRESET_LABEL[p]}
            </button>
          ))}
        </div>
      </div>
      <div className="fd-row">
        <label className="fd-field">
          {f.lineStyle}
          <select value={value.style} onChange={(e) => onChange({ ...value, style: e.target.value as LineStyle })}>
            {(Object.keys(f.lineStyles) as LineStyle[]).map((k) => (
              <option key={k} value={k}>
                {f.lineStyles[k]}
              </option>
            ))}
          </select>
        </label>
        <div className="fd-card">
          <span className="fd-label">{f.lineColor.toUpperCase()}</span>
          <ColorGrid value={value.color} noneLabel={vi.toolbar.automatic} onPick={(c) => onChange({ ...value, color: c })} />
        </div>
      </div>
    </div>
  );
}

export function FillTab({ value, onChange }: TabProps) {
  return (
    <div className="fd-body fd-column">
      <div className="fd-card">
        <span className="fd-label">{f.fillColor.toUpperCase()}</span>
        <ColorGrid value={value.fill} noneLabel={vi.toolbar.noColor} onPick={(c) => onChange({ fill: c })} />
      </div>
      <div className="fd-card">
        <span className="fd-label">{f.preview.toUpperCase()}</span>
        <div className="fd-fill-preview" style={{ background: value.fill ?? undefined }} />
      </div>
    </div>
  );
}
