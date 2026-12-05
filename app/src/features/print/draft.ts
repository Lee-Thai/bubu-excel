// The page setup dialog's fields as typed (margins in cm, breaks as lists),
// converted to and from the setup sent to Rust.
import type { PageSetupView } from "../../shared/api/types";
import { columnLetters } from "../../shared/address";
import { vi } from "../../shared/i18n/vi";

const t = vi.print;
const CM_PER_INCH = 2.54;
export const MARGINS = ["top", "bottom", "left", "right", "header", "footer"] as const;
export type MarginKey = (typeof MARGINS)[number];

/** What the user types, kept as text until OK. */
export interface Draft {
  view: PageSetupView;
  fit: boolean;
  percent: string;
  wide: string;
  tall: string;
  margins: Record<MarginKey, string>;
  rowBreaks: string;
  colBreaks: string;
}

const cm = (inches: number) => String(Math.round(inches * CM_PER_INCH * 100) / 100);

export function toDraft(view: PageSetupView): Draft {
  const s = view.setup;
  const fit = s.scaling.kind === "fit";
  return {
    view,
    fit,
    percent: String(s.scaling.kind === "percent" ? s.scaling.percent : 100),
    wide: String(s.scaling.kind === "fit" ? s.scaling.wide : 1),
    tall: String(s.scaling.kind === "fit" ? s.scaling.tall : 1),
    margins: Object.fromEntries(MARGINS.map((k) => [k, cm(s.margins[k])])) as Record<MarginKey, string>,
    rowBreaks: s.rowBreaks.join(", "),
    colBreaks: s.colBreaks.map(columnLetters).join(", "),
  };
}

function columnNumber(letters: string): number | null {
  if (!/^[A-Za-z]{1,3}$/.test(letters)) return null;
  let n = 0;
  for (const c of letters.toUpperCase()) n = n * 26 + (c.charCodeAt(0) - 64);
  return n <= 16384 ? n : null;
}

/** "20, 40" or "C, F" -> numbers; null if a part cannot be read. */
function parseList(text: string, read: (part: string) => number | null): number[] | null {
  const parts = text.split(/[,;\s]+/).filter(Boolean);
  const out = parts.map(read);
  return out.some((n) => n === null) ? null : (out as number[]);
}

const whole = (min: number, max: number) => (s: string) => {
  const n = Number(s.trim());
  return Number.isInteger(n) && n >= min && n <= max ? n : null;
};

/** The setup to send, or the label of the first field that cannot be read. */
export function fromDraft(d: Draft): PageSetupView | string {
  const percent = whole(10, 400)(d.percent);
  const wide = whole(0, 32767)(d.wide);
  const tall = whole(0, 32767)(d.tall);
  if (!d.fit && percent === null) return t.percent;
  if (d.fit && (wide === null || tall === null)) return t.fit;
  const margins = { ...d.view.setup.margins };
  for (const k of MARGINS) {
    const v = Number(d.margins[k].replace(",", "."));
    if (!Number.isFinite(v) || v < 0 || v > 50) return `${t.margins} – ${t[k]}`;
    margins[k] = v / CM_PER_INCH;
  }
  const rowBreaks = parseList(d.rowBreaks, whole(1, 1048575));
  if (!rowBreaks) return t.rowBreaks;
  const colBreaks = parseList(d.colBreaks, columnNumber);
  if (!colBreaks) return t.colBreaks;
  const scaling = d.fit ? { kind: "fit" as const, wide: wide!, tall: tall! } : { kind: "percent" as const, percent: percent! };
  return { ...d.view, setup: { ...d.view.setup, scaling, margins, rowBreaks, colBreaks } };
}

