// Building and reading number format codes for the Format Cells dialog and toolbar.

export type Category =
  | "general"
  | "number"
  | "currency"
  | "accounting"
  | "date"
  | "time"
  | "percent"
  | "fraction"
  | "text"
  | "custom";

export type Negative = "minus" | "parens" | "red";

export interface NumberOptions {
  category: Category;
  decimals: number;
  thousands: boolean;
  negative: Negative;
  /** Currency symbol: "₫" goes after the number, "$" before it. */
  symbol: "₫" | "$" | "";
  date: string;
  time: string;
  custom: string;
}

export const DATE_FORMATS = ["dd/mm/yyyy", "d/m/yyyy", "dd/mm/yy", "dd-mm-yyyy", "mm/yyyy", "dd/mm/yyyy hh:mm"];
export const TIME_FORMATS = ["hh:mm", "hh:mm:ss", "h:mm AM/PM"];

export const DEFAULT_OPTIONS: NumberOptions = {
  category: "general",
  decimals: 2,
  thousands: true,
  negative: "minus",
  symbol: "₫",
  date: DATE_FORMATS[0],
  time: TIME_FORMATS[0],
  custom: "General",
};

function core(o: NumberOptions): string {
  const int = o.thousands ? "#,##0" : "0";
  return o.decimals > 0 ? `${int}.${"0".repeat(o.decimals)}` : int;
}

function withNegative(pos: string, neg: Negative): string {
  if (neg === "parens") return `${pos}_);(${pos})`;
  if (neg === "red") return `${pos};[Red]-${pos}`;
  return pos;
}

/** The format code for the options. */
export function buildFormat(o: NumberOptions): string {
  const n = core(o);
  const money = (x: string) => (o.symbol === "$" ? `"$"${x}` : o.symbol ? `${x} "${o.symbol}"` : x);
  switch (o.category) {
    case "general":
      return "General";
    case "number":
      return withNegative(n, o.negative);
    case "currency":
      return withNegative(money(n), o.negative);
    case "accounting": {
      const zero = o.decimals > 0 ? `"-"${"?".repeat(o.decimals)}` : `"-"`;
      if (o.symbol === "$") return `_("$"* ${n}_);_("$"* (${n});_("$"* ${zero}_);_(@_)`;
      const sym = o.symbol ? ` "${o.symbol}"` : "";
      return `_-* ${n}${sym}_-;-* ${n}${sym}_-;_-* ${zero}${sym}_-;_-@_-`;
    }
    case "date":
      return o.date;
    case "time":
      return o.time;
    case "percent":
      return o.decimals > 0 ? `0.${"0".repeat(o.decimals)}%` : "0%";
    case "fraction":
      return "# ?/?";
    case "text":
      return "@";
    case "custom":
      return o.custom;
  }
}

/** Splits a format into its sections (`;` outside quotes). */
function sections(fmt: string): string[] {
  const out = [""];
  let quoted = false;
  for (let i = 0; i < fmt.length; i++) {
    const c = fmt[i];
    if (c === '"') quoted = !quoted;
    if (c === "\\" && !quoted) {
      out[out.length - 1] += c + (fmt[++i] ?? "");
      continue;
    }
    if (c === ";" && !quoted) out.push("");
    else out[out.length - 1] += c;
  }
  return out;
}

/** Best guess of the dialog options that produce `fmt` (custom when nothing matches exactly). */
export function readFormat(fmt: string): NumberOptions {
  const base = { ...DEFAULT_OPTIONS, custom: fmt };
  if (/^general$/i.test(fmt)) return { ...base, category: "general" };
  if (fmt === "@") return { ...base, category: "text" };
  const first = sections(fmt)[0];
  const dec = /0\.(0+)/.exec(first)?.[1].length ?? 0;
  const thousands = first.includes("#,##0");
  const symbol: NumberOptions["symbol"] = fmt.includes("₫") ? "₫" : fmt.includes("$") ? "$" : "";
  const negative: Negative = fmt.includes("[Red]") ? "red" : fmt.includes("(") && fmt.includes(")") ? "parens" : "minus";
  const candidates: NumberOptions[] = [];
  for (const category of ["number", "currency", "accounting", "percent", "fraction"] as Category[]) {
    for (const neg of ["minus", "parens", "red"] as Negative[]) {
      candidates.push({ ...base, category, decimals: dec, thousands, symbol, negative: neg });
    }
  }
  candidates.push({ ...base, category: "date", date: fmt }, { ...base, category: "time", time: fmt });
  const exact = candidates.find(
    (c) =>
      buildFormat(c) === fmt &&
      (c.category !== "date" || DATE_FORMATS.includes(fmt)) &&
      (c.category !== "time" || TIME_FORMATS.includes(fmt)),
  );
  return exact ?? { ...base, category: "custom", decimals: dec, thousands, symbol, negative };
}

/** Adds (delta 1) or removes (delta -1) one decimal place in every numeric section. */
export function adjustDecimals(fmt: string, delta: 1 | -1): string {
  if (/^general$/i.test(fmt)) return delta > 0 ? "0.0" : "0";
  return sections(fmt)
    .map((sec) => {
      const re = /0(\.0*)?(?![0-9])/g;
      let last: RegExpExecArray | null = null;
      for (let m = re.exec(sec); m; m = re.exec(sec)) last = m;
      if (!last) return sec;
      const decs = last[1] ? last[1].length - 1 : 0;
      const next = Math.max(0, decs + delta);
      const repl = next > 0 ? `0.${"0".repeat(next)}` : "0";
      return sec.slice(0, last.index) + repl + sec.slice(last.index + last[0].length);
    })
    .join(";");
}
